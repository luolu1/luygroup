use teloxide::prelude::*;
use crate::config::Config;
use crate::db::DbPool;
use crate::models::{bump_stat, Group, Whitelist};

/// 本地反广告规则（内置关键词，与 Python detect.py 对齐的简化版）
pub fn builtin_ad_hit(text: &str) -> Option<&'static str> {
    let t = text.to_lowercase();
    let rules: &[(&str, &str)] = &[
        ("加微信", "联系方式"), ("加 qq", "联系方式"), ("加vx", "联系方式"),
        ("薇信", "联系方式"), ("威信", "联系方式"), ("v信", "联系方式"),
        ("兼职", "兼职广告"), ("刷单", "刷单广告"),
        ("日赚", "收益诱导"), ("稳赚", "收益诱导"), ("带你赚", "收益诱导"),
        ("博彩", "博彩"), ("赌球", "博彩"), ("彩票计划", "博彩"),
        ("usdt", "币圈"), ("比特币", "币圈"), ("挖矿", "币圈"), ("空投", "币圈"),
        ("贷款", "贷款广告"), ("办证", "黑产"), ("代开发票", "黑产"),
        ("信用卡提额", "金融欺诈"), ("批发", "批发广告"), ("代发", "代发广告"),
        ("低价出", "低价售卖"), ("出单", "批量订单"),
    ];
    for (kw, label) in rules {
        if t.contains(kw) {
            return Some(label);
        }
    }
    None
}

pub async fn process_message(bot: &Bot, _cfg: &Config, pool: &DbPool, msg: &Message) -> anyhow::Result<()> {
    let chat = &msg.chat;
    if !chat.is_group() && !chat.is_supergroup() { return Ok(()); }
    let from = match msg.from() {
        Some(f) => f,
        None => return Ok(()),
    };
    if from.is_bot { return Ok(()); }

    let group = match Group::by_id(pool, chat.id.0).await? {
        Some(g) => g,
        None => return Ok(()),
    };
    if !group.anti_ad_enabled { return Ok(()); }

    if let Ok(Some(_)) = sqlx::query_as::<_, Whitelist>(
        "SELECT * FROM whitelist WHERE group_id = ? AND user_id = ?",
    ).bind(chat.id.0).bind(from.id.0 as i64).fetch_optional(pool).await {
        return Ok(());
    }
    if super::is_admin_in_group(pool, bot, chat.id.0, from.id.0 as i64).await {
        return Ok(());
    }

    let text = msg.text().or_else(|| msg.caption()).unwrap_or("");
    if text.is_empty() { return Ok(()); }

    if group.max_message_length > 0 && text.chars().count() as i32 > group.max_message_length {
        let _ = bot.delete_message(chat.id, msg.id).await;
        let _ = bump_stat(pool, chat.id.0, "deletes").await;
        return Ok(());
    }

    if let Some(label) = builtin_ad_hit(text) {
        let _ = bot.delete_message(chat.id, msg.id).await;
        let _ = bump_stat(pool, chat.id.0, "deletes").await;
        record_warning(pool, chat.id.0, from.id.0 as i64, text, "builtin", label).await?;
        let _ = bot.send_message(chat.id, format!(
            "🛡 <a href='tg://user?id={}'>{}</a> 的消息疑似广告（{}），已删除。",
            from.id.0, from.first_name.as_str(), label,
        )).parse_mode(teloxide::types::ParseMode::Html).await;
        return Ok(());
    }

    let keywords: Vec<crate::models::Keyword> = sqlx::query_as(
        "SELECT * FROM keywords WHERE group_id = ? AND enabled = 1",
    ).bind(chat.id.0).fetch_all(pool).await.unwrap_or_default();
    for kw in &keywords {
        let hit = if kw.is_regex {
            regex::Regex::new(&kw.pattern).map(|re| re.is_match(text)).unwrap_or(false)
        } else {
            text.to_lowercase().contains(&kw.pattern.to_lowercase())
        };
        if hit {
            if kw.action != "reply" {
                let _ = bot.delete_message(chat.id, msg.id).await;
                let _ = bump_stat(pool, chat.id.0, "deletes").await;
            }
            if kw.action == "reply" && !kw.reply_text.is_empty() {
                let _ = bot.send_message(chat.id, kw.reply_text.clone()).await;
            } else {
                record_warning(pool, chat.id.0, from.id.0 as i64, text, "keyword", &kw.pattern).await?;
                let _ = bot.send_message(chat.id, format!(
                    "🛡 <a href='tg://user?id={}'>{}</a> 触发关键词「{}」，已处理。",
                    from.id.0, from.first_name.as_str(), kw.pattern,
                )).parse_mode(teloxide::types::ParseMode::Html).await;
            }
            return Ok(());
        }
    }
    Ok(())
}

pub async fn record_warning(pool: &DbPool, group_id: i64, user_id: i64, content: &str, source: &str, reason: &str) -> anyhow::Result<()> {
    let now = crate::db::utcnow_naive();
    let code = now.format("%Y%m%d%H%M").to_string();
    sqlx::query(
        "INSERT INTO warnings (group_id, user_id, code, reason, content, source, action, active, created_at) \
         VALUES (?, ?, ?, ?, ?, ?, 'warn', 1, ?)",
    )
    .bind(group_id).bind(user_id).bind(code).bind(reason).bind(content).bind(source).bind(now)
    .execute(pool).await?;
    bump_stat(pool, group_id, "warns").await?;
    Ok(())
}
