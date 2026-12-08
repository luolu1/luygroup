use std::sync::Arc;
use teloxide::prelude::*;
use teloxide::types::{ChatId, ChatPermissions, InlineKeyboardButton, InlineKeyboardMarkup, InputFile, UserId};
use crate::config::Config;
use crate::db::{DbPool, utcnow_naive};
use crate::models::{Group, Member, RequiredChannel, Verification, add_log, bump_stat};
use super::captcha;

const CAPTCHA_MAX_ATTEMPTS: i32 = 3;

pub async fn handle_message(bot: Bot, msg: Message, cfg: Arc<Config>, pool: DbPool) -> ResponseResult<()> {
    if let Some(new_members) = msg.new_chat_members() {
        let me = bot.get_me().await.map_err(log_err)?;
        for user in new_members {
            if user.id == me.id {
                let _ = Group::upsert_basic(&pool, msg.chat.id.0, msg.chat.title().unwrap_or(""), "", "supergroup").await;
                let _ = bot.send_message(ChatId(msg.chat.id.0), "👋 我是 luygroup 群组管理机器人（Rust 版）。请把我设为管理员。").await;
                continue;
            }
            if user.is_bot {
                continue;
            }
            let _ = process_join(&bot, &cfg, &pool, msg.chat.id.0, &user).await;
        }
        return Ok(());
    }

    if msg.chat.is_group() || msg.chat.is_supergroup() {
        if let Some(from) = msg.from() {
            let _ = Group::upsert_basic(&pool, msg.chat.id.0, msg.chat.title().unwrap_or(""), "", "supergroup").await;
            let _ = Member::ensure(&pool, msg.chat.id.0, from.id.0 as i64, from.username.as_deref().unwrap_or(""), from.first_name.as_str()).await;
            let _ = bump_stat(&pool, msg.chat.id.0, "messages").await;
            let _ = crate::bot::moderation::process_message(&bot, &cfg, &pool, &msg).await;
        }
    }
    Ok(())
}

fn log_err(e: teloxide::RequestError) -> teloxide::RequestError {
    tracing::warn!("telegram api error: {:?}", e);
    e
}

fn get_secret(cfg: &Config) -> String {
    if cfg.web.secret_key.is_empty() { "groupguard".into() } else { cfg.web.secret_key.clone() }
}

pub async fn handle_callback(bot: Bot, q: CallbackQuery, pool: DbPool) -> ResponseResult<()> {
    let data = q.data.clone().unwrap_or_default();
    let user = &q.from;
    let bot2 = bot.clone();
    let answer = move |text: String, alert: bool| {
        let mut b = bot2.answer_callback_query(q.id.clone());
        b = b.text(text);
        if alert { b = b.show_alert(true); }
        async move { b.await.map_err(log_err) }
    };

    if let Some(rest) = data.strip_prefix("verify:") {
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() < 2 {
            let _ = answer("验证按钮已更新，请发送 /verify 获取新验证码。".into(), true).await;
            return Ok(());
        }
        let token = parts[0];
        let idx: usize = parts[1].parse().unwrap_or(usize::MAX);

        let v = match Verification::by_token(&pool, token).await {
            Ok(Some(v)) => v,
            _ => { let _ = answer("验证信息不存在或已失效。".into(), true).await; return Ok(()); }
        };
        if v.user_id != user.id.0 as i64 {
            let _ = answer("这不是你的验证按钮。".into(), true).await;
            return Ok(());
        }
        if v.status != "pending" {
            let _ = answer("该验证已处理。".into(), true).await;
            return Ok(());
        }

        // 需要secret来校验——从config读取
        let secret = crate::config::Config::load().map(|c| c.web.secret_key).unwrap_or_else(|_| "groupguard".into());
        let expected = captcha::captcha_code(token, &secret);
        let options = captcha::captcha_options(token, &secret);
        if idx >= options.len() {
            let _ = answer("验证码选项无效。".into(), true).await;
            return Ok(());
        }
        if options[idx] != expected {
            let attempts = v.failed_attempts.unwrap_or(0) + 1;
            sqlx::query("UPDATE verifications SET failed_attempts = ? WHERE id = ?")
                .bind(attempts).bind(v.id)
                .execute(&pool).await.ok();
            let _ = answer(format!("❌ 验证码错误。还可尝试 {} 次。", (CAPTCHA_MAX_ATTEMPTS - attempts).max(0)), true).await;
            return Ok(());
        }

        sqlx::query("UPDATE verifications SET status = 'passed', passed_at = ? WHERE id = ?")
            .bind(utcnow_naive()).bind(v.id)
            .execute(&pool).await.ok();
        let _ = Member::ensure(&pool, v.group_id, v.user_id, user.username.as_deref().unwrap_or(""), user.first_name.as_str()).await;
        sqlx::query("UPDATE members SET is_verified = 1, verification_restricted = 0 WHERE group_id = ? AND user_id = ?")
            .bind(v.group_id).bind(v.user_id)
            .execute(&pool).await.ok();
        unmute(&bot, v.group_id, v.user_id).await;
        let _ = add_log(&pool, v.group_id, None, "verify_passed", Some(v.user_id), "rust").await;
        let _ = answer("✅ 验证通过，欢迎加入！".into(), false).await;
        if let Some(mid) = v.message_id {
            let _ = bot.delete_message(ChatId(v.message_chat_id.unwrap_or(v.group_id)), teloxide::types::MessageId(mid as i32)).await;
        }
    } else if data.starts_with("verifynew:") {
        let _ = answer("🔄 请发送 /verify 重新获取验证码。".into(), false).await;
    }
    Ok(())
}

pub async fn handle_my_chat_member(_bot: Bot, u: ChatMemberUpdated, pool: DbPool) -> ResponseResult<()> {
    let chat = &u.chat;
    let chat_type = match &chat.kind { teloxide::types::ChatKind::Public(_) => "supergroup", teloxide::types::ChatKind::Private(_) => "private" };
    if chat_type == "private" { return Ok(()); }
    let _ = Group::upsert_basic(&pool, chat.id.0, chat.title().unwrap_or(""), "", chat_type).await;
    let _ = add_log(&pool, chat.id.0, Some(u.from.id.0 as i64), "bot_added", None, "机器人加入").await;
    Ok(())
}

pub async fn handle_chat_member(bot: Bot, u: ChatMemberUpdated, cfg: Arc<Config>, pool: DbPool) -> ResponseResult<()> {
    let user = &u.new_chat_member.user;
    if user.is_bot { return Ok(()); }
    let chat_id = u.chat.id.0;

    let old = status_str(&u.old_chat_member);
    let new = status_str(&u.new_chat_member);
    let joined = matches!(old.as_str(), "left" | "kicked")
        && matches!(new.as_str(), "member" | "restricted" | "administrator" | "creator");
    if joined {
        let _ = process_join(&bot, &cfg, &pool, chat_id, user).await;
    }
    Ok(())
}

fn status_str(m: &teloxide::types::ChatMember) -> String {
    use teloxide::types::ChatMemberStatus::*;
    match m.status() {
        Owner { .. } => "creator".into(),
        Administrator { .. } => "administrator".into(),
        Member => "member".into(),
        Restricted => "restricted".into(),
        Left => "left".into(),
        Banned => "kicked".into(),
    }
}

async fn unmute(bot: &Bot, group_id: i64, user_id: i64) {
    let perms = ChatPermissions::all();
    let _ = bot.restrict_chat_member(ChatId(group_id), UserId(user_id as u64), perms).await;
}

async fn mute_for_verification(bot: &Bot, group_id: i64, user_id: i64) {
    let perms = ChatPermissions::empty();
    let _ = bot.restrict_chat_member(ChatId(group_id), UserId(user_id as u64), perms).await;
}

pub async fn process_join(bot: &Bot, cfg: &Config, pool: &DbPool, chat_id: i64, user: &teloxide::types::User) -> anyhow::Result<()> {
    let group = Group::upsert_basic(pool, chat_id, "", "", "supergroup").await?;
    let _ = Member::ensure(pool, chat_id, user.id.0 as i64, user.username.as_deref().unwrap_or(""), user.first_name.as_str()).await;
    bump_stat(pool, chat_id, "joins").await?;

    if !group.verify_enabled {
        sqlx::query("UPDATE members SET is_verified = 1 WHERE group_id = ? AND user_id = ?")
            .bind(chat_id).bind(user.id.0 as i64)
            .execute(pool).await?;
        return Ok(());
    }

    let token = gen_token();
    let secret = get_secret(cfg);
    let use_slider = (group.verification_mode == "webapp" || group.verification_mode == "hybrid")
        && !group.verification_webapp_url.is_empty();
    let gap_x = if use_slider {
        let (_, gx) = captcha::render_slider_puzzle(&token);
        Some(gx)
    } else { None };

    sqlx::query(
        "INSERT INTO verifications (group_id, user_id, token, status, created_at, failed_attempts, webapp_gap_x) \
         VALUES (?, ?, ?, 'pending', ?, 0, ?)",
    )
    .bind(chat_id)
    .bind(user.id.0 as i64)
    .bind(&token)
    .bind(utcnow_naive())
    .bind(gap_x)
    .execute(pool)
    .await?;

    let channels: Vec<RequiredChannel> = sqlx::query_as(
        "SELECT * FROM required_channels WHERE group_id = ?",
    )
    .bind(chat_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    mute_for_verification(bot, chat_id, user.id.0 as i64).await;

    let code = captcha::captcha_code(&token, &secret);
    let options = captcha::captcha_options(&token, &secret);
    let image = captcha::render_captcha(&code);

    let timeout_minutes = (group.verify_timeout.max(1) / 60).max(1);
    let mut text = format!(
        "🛡 <a href='tg://user?id={}'>{}</a>，欢迎加入！\n\n请阅读图片中的 {} 位验证码，点击下方对应按钮。\n\n⏱️ {} 分钟内有效，累计选错 {} 次将被移出群组。",
        user.id.0, user.first_name.as_str(), code.len(), timeout_minutes, CAPTCHA_MAX_ATTEMPTS,
    );
    if !channels.is_empty() {
        let labels: Vec<String> = channels.iter()
            .map(|c| if c.title.is_empty() { format!("-{}", c.channel_id) } else { c.title.clone() })
            .collect();
        text.push_str(&format!("\n📢 请先点击下方按钮关注必关频道：{}", labels.join("、")));
    }

    let mut kb: Vec<Vec<InlineKeyboardButton>> = vec![];
    for c in &channels {
        let link = if !c.invite_link.is_empty() {
            c.invite_link.clone()
        } else if !c.username.is_empty() {
            format!("https://t.me/{}", c.username)
        } else { continue };
        let label = if c.title.is_empty() { format!("频道 {}", c.channel_id) } else { c.title.clone() };
        kb.push(vec![InlineKeyboardButton::url(
            format!("❌ 点击关注频道：{}", label),
            reqwest::Url::parse(&link).unwrap_or_else(|_| reqwest::Url::parse("https://t.me").unwrap()),
        )]);
    }
    for (i, chunk) in options.chunks(2).enumerate() {
        let mut row = vec![];
        for (j, opt) in chunk.iter().enumerate() {
            let idx = i * 2 + j;
            row.push(InlineKeyboardButton::callback(
                format!("🔤 {}", opt),
                format!("verify:{}:{}", token, idx),
            ));
        }
        if !row.is_empty() { kb.push(row); }
    }

    let markup = InlineKeyboardMarkup::new(kb);
    let file = InputFile::memory(image).file_name("captcha.png");
    match bot.send_photo(ChatId(user.id.0 as i64), file)
        .caption(text)
        .parse_mode(teloxide::types::ParseMode::Html)
        .reply_markup(markup)
        .await
    {
        Ok(sent) => {
            sqlx::query("UPDATE verifications SET message_id = ?, message_chat_id = ? WHERE token = ?")
                .bind(sent.id.0 as i64).bind(user.id.0 as i64).bind(&token)
                .execute(pool).await?;
        }
        Err(_) => {
            let bot_username = bot.get_me().await
                .map(|me| me.username.clone().map(|u| u.to_string()).unwrap_or_else(|| "bot".into()))
                .unwrap_or_else(|_| "bot".into());
            let _ = bot.send_message(ChatId(chat_id), format!(
                "🔐 <a href='tg://user?id={}'>{}</a>，请点击按钮打开机器人私聊完成入群验证。",
                user.id.0, user.first_name.as_str(),
            ))
            .parse_mode(teloxide::types::ParseMode::Html)
            .reply_markup(InlineKeyboardMarkup::new(
                [[InlineKeyboardButton::url(
                    "🔐 开始私聊验证",
                    reqwest::Url::parse(&format!("https://t.me/{}?start=verify_{}", bot_username, token)).unwrap(),
                )]]
            ))
            .await;
        }
    }
    Ok(())
}

fn gen_token() -> String {
    use rand::RngCore;
    let mut b = [0u8; 18];
    rand::thread_rng().fill_bytes(&mut b);
    b.iter().map(|x| format!("{:02x}", x)).collect()
}
