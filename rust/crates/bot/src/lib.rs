//! Telegram bot (teloxide): long polling, join verification and callbacks.
#![deny(unsafe_code)]

use anyhow::{Context, Result};
use lg_core::captcha::{captcha_code, captcha_options, render_captcha};
use lg_db::{repo, PgPool};
use rand::{Rng, distributions::Alphanumeric};
use teloxide::{
    prelude::*,
    types::{
        ChatId, ChatMemberKind, ChatPermissions, InlineKeyboardButton, InlineKeyboardMarkup, InputFile,
        User, UserId,
    },
};

const MAX_ATTEMPTS: i32 = 3;

/// Shared state handed to every handler.
#[derive(Clone)]
pub struct BotState {
    pub pool: PgPool,
    pub secret: String,
    pub admin_ids: Vec<i64>,
    pub base_url: String,
}

/// Start Telegram long polling until Ctrl-C / SIGTERM.
pub async fn run(
    token: String,
    pool: PgPool,
    secret: String,
    admin_ids: Vec<i64>,
    base_url: String,
) -> Result<()> {
    let bot = Bot::new(token);
    let ticker_bot = bot.clone();
    let ticker_pool = pool.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(20));
        loop {
            tick.tick().await;
            if let Err(error) = expire_verifications(&ticker_bot, &ticker_pool).await {
                tracing::warn!(%error, "expire_verifications failed");
            }
        }
    });
    let handler = dptree::entry()
        .branch(Update::filter_message().endpoint(handle_message))
        .branch(Update::filter_callback_query().endpoint(handle_callback));
    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![BotState { pool, secret, admin_ids, base_url }])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
    Ok(())
}

fn is_member_kind(kind: &ChatMemberKind) -> bool {
    matches!(
        kind,
        ChatMemberKind::Owner(_) | ChatMemberKind::Administrator(_) | ChatMemberKind::Member(_)
    )
}

async fn expire_verifications(bot: &Bot, pool: &PgPool) -> Result<()> {
    let rows = sqlx::query_as::<_, (String, i64, i64)>(
        "SELECT v.token, v.group_id, v.user_id FROM verifications v \
         JOIN groups g ON g.id = v.group_id \
         WHERE v.status = 'pending' AND v.created_at IS NOT NULL \
           AND v.created_at + (COALESCE(g.verify_timeout, 300) * INTERVAL '1 second') < NOW()",
    )
    .fetch_all(pool)
    .await
    .context("select expired verifications")?;
    for (token, group_id, user_id) in rows {
        let uid = u64::try_from(user_id).unwrap_or(0);
        let _ = bot.ban_chat_member(ChatId(group_id), UserId(uid)).await;
        let _ = bot.unban_chat_member(ChatId(group_id), UserId(uid)).await;
        let _ = repo::set_verification_status(pool, &token, "timeout").await;
        let _ = repo::add_log(pool, group_id, None, "verify_timeout", Some(user_id), "").await;
    }
    Ok(())
}

async fn send_welcome(bot: &Bot, state: &BotState, group_id: i64, user: &User) {
    let Some(group) = repo::get_group(&state.pool, group_id).await.ok().flatten() else {
        return;
    };
    if !group.welcome_enabled.unwrap_or(true) {
        return;
    }
    let template = group
        .welcome_text
        .clone()
        .unwrap_or_else(|| "欢迎 {name} 加入 {group}！".to_owned());
    let group_title = group.title.clone().unwrap_or_else(|| "本群".to_owned());
    let text = template
        .replace("{name}", &user.first_name)
        .replace("{group}", &group_title)
        .replace("{id}", &user.id.0.to_string());
    let _ = bot.send_message(ChatId(group_id), text).await;
}

async fn handle_message(bot: Bot, msg: Message, state: BotState) -> Result<()> {
    if let Some(members) = msg.new_chat_members() {
        let me = bot.get_me().await?;
        for user in members {
            if user.is_bot || user.id == me.id {
                continue;
            }
            process_join(&bot, &state, msg.chat.id, user).await?;
        }
        return Ok(());
    }
    if (msg.chat.is_group() || msg.chat.is_supergroup())
        && msg.from.as_ref().is_some_and(|u| !u.is_bot)
    {
        if let Err(error) = moderate(&bot, &state, &msg).await {
            tracing::warn!(%error, "moderation failed");
        }
    }
    if let Some(text) = msg.text() {
        if let Some((command, rest)) = parse_command(text) {
            handle_command(&bot, &state, &msg, command, rest).await?;
        }
    }
    Ok(())
}

fn parse_command(text: &str) -> Option<(&str, &str)> {
    let mut parts = text.splitn(2, char::is_whitespace);
    let head = parts.next()?;
    if !head.starts_with('/') {
        return None;
    }
    let command = head.split('@').next().unwrap_or("");
    let rest = parts.next().unwrap_or("");
    Some((command, rest))
}

async fn handle_command(
    bot: &Bot,
    state: &BotState,
    msg: &Message,
    command: &str,
    rest: &str,
) -> Result<()> {
    match command {
        "/id" | "/start" => {
            let user_id = msg.from.as_ref().map_or(0, |u| u.id.0);
            let reply = format!("chat_id={} user_id={user_id}", msg.chat.id.0);
            bot.send_message(msg.chat.id, reply).await?;
        }
        "/verify" => {
            if !(msg.chat.is_group() || msg.chat.is_supergroup()) {
                bot.send_message(msg.chat.id, "请在群组中使用。").await?;
                return Ok(());
            }
            let Some(user) = msg.from.as_ref() else { return Ok(()) };
            let group = repo::ensure_group(&state.pool, msg.chat.id.0, "", "", "supergroup").await?;
            let uid = i64::try_from(user.id.0).unwrap_or(0);
            let token = match repo::latest_pending_verification(&state.pool, group.id, uid).await? {
                Some(existing) => existing.token.unwrap_or_default(),
                None => new_challenge(state, group.id, uid, 0)
                    .await?
                    .token
                    .unwrap_or_default(),
            };
            let _ = send_challenge(bot, state, user.id, &token).await;
        }
        "/ban" | "/mute" | "/unmute" | "/warn" => {
            handle_admin_action(bot, state, msg, command, rest).await?;
        }
        "/jf" | "/points" | "/checkin" | "/sign" | "/shop" | "/buy" => {
            handle_points_command(bot, state, msg, command, rest).await?;
        }
        "/redpacket" | "/rp" => {
            handle_redpacket(bot, state, msg, rest).await?;
        }
        "/cj" | "/lottery" => {
            handle_lottery_create(bot, state, msg, rest).await?;
        }
        "/cjdraw" => {
            handle_lottery_draw(bot, state, msg, rest).await?;
        }
        "/jp" | "/auction" => {
            handle_auction_create(bot, state, msg, rest).await?;
        }
        "/bid" => {
            handle_bid(bot, state, msg, rest).await?;
        }
        "/finish" | "/aucfinish" => {
            handle_auction_finish(bot, state, msg, rest).await?;
        }
        "/token" | "/console" | "/panel" | "/panel_token" => {
            handle_console_token(bot, state, msg).await?;
        }
        _ => {}
    }
    Ok(())
}

async fn handle_console_token(bot: &Bot, state: &BotState, msg: &Message) -> Result<()> {
    if !msg.chat.is_private() {
        bot.send_message(msg.chat.id, "🔒 Token 不会在群聊中显示，请私聊机器人发送 /console。")
            .await?;
        return Ok(());
    }
    let Some(user) = msg.from.as_ref() else { return Ok(()) };
    let tg = i64::try_from(user.id.0).unwrap_or(0);
    let role = if state.admin_ids.contains(&tg) { "superadmin" } else { "user" };
    let console_user = repo::ensure_console_user(
        &state.pool,
        tg,
        user.username.as_deref().unwrap_or(""),
        &user.first_name,
        role,
    )
    .await?;
    if !console_user.is_active.unwrap_or(true) {
        bot.send_message(msg.chat.id, "账号已被停用，请联系超级管理员。").await?;
        return Ok(());
    }
    let token: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(32)
        .map(char::from)
        .collect();
    let token_hash = lg_core::hash::sha256_hex(&token);
    repo::set_console_token(&state.pool, console_user.id, &token_hash, 15).await?;
    let url = format!("{}/console?token={token}", state.base_url.trim_end_matches('/'));
    let text = format!(
        "🔑 登录码（15 分钟内有效，仅可使用一次）：\n<code>{token}</code>\n\n控制台登录：{url}"
    );
    bot.send_message(msg.chat.id, text)
        .parse_mode(teloxide::types::ParseMode::Html)
        .await?;
    Ok(())
}

async fn handle_auction_create(
    bot: &Bot,
    state: &BotState,
    msg: &Message,
    rest: &str,
) -> Result<()> {
    if !(msg.chat.is_group() || msg.chat.is_supergroup()) {
        bot.send_message(msg.chat.id, "请在群组中使用。").await?;
        return Ok(());
    }
    let Some(sender) = msg.from.as_ref() else { return Ok(()) };
    if !is_admin(bot, msg.chat.id, sender.id).await {
        bot.send_message(msg.chat.id, "只有管理员可以发起竞拍。").await?;
        return Ok(());
    }
    let parts: Vec<&str> = rest.split('|').map(str::trim).collect();
    if parts.len() < 4 {
        bot.send_message(msg.chat.id, "用法：/jp 物品 | 起拍价 | 加价幅度 | 持续分钟").await?;
        return Ok(());
    }
    let item = parts[0];
    let start: i32 = parts[1].parse().unwrap_or(0);
    let step: i32 = parts[2].parse().unwrap_or(0);
    let minutes: i32 = parts[3].parse().unwrap_or(0);
    if item.is_empty() || start < 0 || step <= 0 || minutes <= 0 {
        bot.send_message(msg.chat.id, "参数无效：起拍价>=0，加价幅度>0，分钟>0。").await?;
        return Ok(());
    }
    let group_id = msg.chat.id.0;
    let creator = i64::try_from(sender.id.0).unwrap_or(0);
    repo::ensure_group(&state.pool, group_id, "", "", "supergroup").await?;
    let id = repo::create_auction(&state.pool, group_id, creator, item, item, start, step, minutes).await?;
    bot.send_message(
        msg.chat.id,
        format!("🔨 竞拍开始 #{id}：{item}\n起拍价 {start} 积分，加价 {step}，持续 {minutes} 分钟。\n发送 /bid {id} 金额 出价。"),
    )
    .await?;
    Ok(())
}

async fn handle_bid(bot: &Bot, state: &BotState, msg: &Message, rest: &str) -> Result<()> {
    let Some(sender) = msg.from.as_ref() else { return Ok(()) };
    let mut args = rest.split_whitespace();
    let (Some(id_raw), Some(amount_raw)) = (args.next(), args.next()) else {
        bot.send_message(msg.chat.id, "用法：/bid 竞拍编号 金额").await?;
        return Ok(());
    };
    let (Ok(id), Ok(amount)) = (id_raw.parse::<i32>(), amount_raw.parse::<i32>()) else {
        bot.send_message(msg.chat.id, "竞拍编号和金额必须是整数。").await?;
        return Ok(());
    };
    let bidder = i64::try_from(sender.id.0).unwrap_or(0);
    repo::ensure_group(&state.pool, msg.chat.id.0, "", "", "supergroup").await?;
    repo::ensure_member(&state.pool, msg.chat.id.0, bidder, sender.username.as_deref().unwrap_or(""), &sender.first_name).await?;
    match repo::place_bid(&state.pool, id, bidder, amount).await? {
        Ok(price) => {
            bot.send_message(msg.chat.id, format!("💰 {} 出价 {price} 积分，当前领先。", sender.first_name))
                .await?;
        }
        Err(reason) => {
            bot.send_message(msg.chat.id, format!("❌ 出价失败：{reason}")).await?;
        }
    }
    Ok(())
}

async fn handle_auction_finish(
    bot: &Bot,
    state: &BotState,
    msg: &Message,
    rest: &str,
) -> Result<()> {
    let Some(sender) = msg.from.as_ref() else { return Ok(()) };
    if !is_admin(bot, msg.chat.id, sender.id).await {
        bot.send_message(msg.chat.id, "只有管理员可以结束竞拍。").await?;
        return Ok(());
    }
    let Some(id) = rest.split_whitespace().next().and_then(|v| v.parse::<i32>().ok()) else {
        bot.send_message(msg.chat.id, "用法：/finish 竞拍编号").await?;
        return Ok(());
    };
    let winner = repo::finish_auction(&state.pool, id).await.unwrap_or(None);
    let text = match winner {
        Some(uid) => format!("🔨 竞拍 #{id} 结束，成交给 <a href=\"tg://user?id={uid}\">{uid}</a>。"),
        None => format!("🔨 竞拍 #{id} 结束：无人出价或已结束。"),
    };
    bot.send_message(msg.chat.id, text)
        .parse_mode(teloxide::types::ParseMode::Html)
        .await?;
    Ok(())
}

async fn handle_lottery_create(
    bot: &Bot,
    state: &BotState,
    msg: &Message,
    rest: &str,
) -> Result<()> {
    if !(msg.chat.is_group() || msg.chat.is_supergroup()) {
        bot.send_message(msg.chat.id, "请在群组中使用。").await?;
        return Ok(());
    }
    let Some(sender) = msg.from.as_ref() else { return Ok(()) };
    if !is_admin(bot, msg.chat.id, sender.id).await {
        bot.send_message(msg.chat.id, "只有管理员可以发起抽奖。").await?;
        return Ok(());
    }
    let parts: Vec<&str> = rest.split('|').map(str::trim).collect();
    if parts.len() < 3 {
        bot.send_message(msg.chat.id, "用法：/cj 标题 | 奖品 | 中奖人数 [领奖联系人]").await?;
        return Ok(());
    }
    let title = parts[0];
    let prize = parts[1];
    let winners: i32 = parts[2].parse().unwrap_or(0);
    if title.is_empty() || prize.is_empty() || winners <= 0 {
        bot.send_message(msg.chat.id, "标题/奖品不能为空，中奖人数需为正整数。").await?;
        return Ok(());
    }
    let contact = parts.get(3).copied().unwrap_or("");
    let group_id = msg.chat.id.0;
    let creator = i64::try_from(sender.id.0).unwrap_or(0);
    repo::ensure_group(&state.pool, group_id, "", "", "supergroup").await?;
    let id = repo::create_lottery(&state.pool, group_id, creator, title, prize, winners, contact).await?;
    let text = format!("🎟 抽奖开始：{title}\n奖品：{prize}\n中奖人数：{winners}");
    let keyboard = InlineKeyboardMarkup::new(vec![vec![InlineKeyboardButton::callback(
        "🎟 参与抽奖",
        format!("lot:{id}"),
    )]]);
    bot.send_message(msg.chat.id, text).reply_markup(keyboard).await?;
    Ok(())
}

async fn handle_lottery_draw(
    bot: &Bot,
    state: &BotState,
    msg: &Message,
    rest: &str,
) -> Result<()> {
    let Some(sender) = msg.from.as_ref() else { return Ok(()) };
    if !is_admin(bot, msg.chat.id, sender.id).await {
        bot.send_message(msg.chat.id, "只有管理员可以开奖。").await?;
        return Ok(());
    }
    let Some(id) = rest.split_whitespace().next().and_then(|v| v.parse::<i32>().ok()) else {
        bot.send_message(msg.chat.id, "用法：/cjdraw 抽奖编号").await?;
        return Ok(());
    };
    let winners = repo::draw_lottery(&state.pool, id).await.unwrap_or_default();
    if winners.is_empty() {
        bot.send_message(msg.chat.id, "开奖失败：抽奖不存在、已开奖或无人参与。").await?;
        return Ok(());
    }
    let list = winners
        .iter()
        .map(|uid| format!("<a href=\"tg://user?id={uid}\">{uid}</a>"))
        .collect::<Vec<_>>()
        .join("、");
    bot.send_message(msg.chat.id, format!("🎉 抽奖 #{id} 开奖，中奖者：{list}"))
        .parse_mode(teloxide::types::ParseMode::Html)
        .await?;
    Ok(())
}

async fn handle_redpacket(
    bot: &Bot,
    state: &BotState,
    msg: &Message,
    rest: &str,
) -> Result<()> {
    if !(msg.chat.is_group() || msg.chat.is_supergroup()) {
        bot.send_message(msg.chat.id, "请在群组中使用。").await?;
        return Ok(());
    }
    let Some(user) = msg.from.as_ref() else { return Ok(()) };
    let mut args = rest.split_whitespace();
    let total: i32 = match args.next().and_then(|v| v.parse().ok()) {
        Some(value) => value,
        None => {
            bot.send_message(msg.chat.id, "用法：/redpacket 总积分 个数 [备注]").await?;
            return Ok(());
        }
    };
    let count: i32 = match args.next().and_then(|v| v.parse().ok()) {
        Some(value) => value,
        None => {
            bot.send_message(msg.chat.id, "用法：/redpacket 总积分 个数 [备注]").await?;
            return Ok(());
        }
    };
    let note: String = args.collect::<Vec<_>>().join(" ");
    let group_id = msg.chat.id.0;
    let uid = i64::try_from(user.id.0).unwrap_or(0);
    let group = repo::ensure_group(&state.pool, group_id, "", "", "supergroup").await?;
    if !group.points_enabled.unwrap_or(true) {
        bot.send_message(msg.chat.id, "本群未开启积分系统。").await?;
        return Ok(());
    }
    repo::ensure_member(&state.pool, group_id, uid, user.username.as_deref().unwrap_or(""), &user.first_name)
        .await?;
    match repo::create_red_packet(&state.pool, group_id, uid, total, count, &note).await? {
        Ok(packet_id) => {
            let name = group.points_name.clone().unwrap_or_else(|| "积分".to_owned());
            let text = format!(
                "🧧 {} 发了红包：总额 {total} {name}，共 {count} 个，先到先得！{}",
                user.first_name,
                if note.is_empty() { String::new() } else { format!("\n备注：{note}") }
            );
            let keyboard = InlineKeyboardMarkup::new(vec![vec![InlineKeyboardButton::callback(
                "🧧 领取红包",
                format!("rp:{packet_id}"),
            )]]);
            bot.send_message(msg.chat.id, text)
                .reply_markup(keyboard)
                .await?;
        }
        Err(reason) => {
            bot.send_message(msg.chat.id, format!("❌ 发红包失败：{reason}")).await?;
        }
    }
    Ok(())
}

async fn handle_points_command(
    bot: &Bot,
    state: &BotState,
    msg: &Message,
    command: &str,
    rest: &str,
) -> Result<()> {
    if !(msg.chat.is_group() || msg.chat.is_supergroup()) {
        bot.send_message(msg.chat.id, "请在群组中使用。").await?;
        return Ok(());
    }
    let Some(user) = msg.from.as_ref() else { return Ok(()) };
    let group_id = msg.chat.id.0;
    let uid = i64::try_from(user.id.0).unwrap_or(0);
    let group = repo::ensure_group(&state.pool, group_id, "", "", "supergroup").await?;
    if !group.points_enabled.unwrap_or(true) {
        bot.send_message(msg.chat.id, "本群未开启积分系统。").await?;
        return Ok(());
    }
    let name = group.points_name.clone().unwrap_or_else(|| "积分".to_owned());
    let username = user.username.as_deref().unwrap_or("");
    match command {
        "/jf" | "/points" => {
            let balance = repo::member_points(&state.pool, group_id, uid).await.unwrap_or(0);
            bot.send_message(msg.chat.id, format!("{} 当前 {name}：{balance}", user.first_name))
                .await?;
        }
        "/checkin" | "/sign" => {
            repo::ensure_member(&state.pool, group_id, uid, username, &user.first_name).await?;
            let bonus = group.daily_bonus.unwrap_or(5).max(0);
            let result = repo::daily_checkin(&state.pool, group_id, uid, bonus).await?;
            let text = if result.awarded {
                format!(
                    "✅ 签到成功，获得 {} {name}，当前共 {} {name}。",
                    result.bonus, result.balance
                )
            } else {
                format!("今天已经签到过了，当前共 {} {name}。", result.balance)
            };
            bot.send_message(msg.chat.id, text).await?;
        }
        "/shop" => {
            let items = repo::shop_list(&state.pool, group_id).await.unwrap_or_default();
            if items.is_empty() {
                bot.send_message(msg.chat.id, "商城暂无可兑换商品。").await?;
                return Ok(());
            }
            let lines = items
                .iter()
                .map(|item| {
                    format!(
                        "#{} {} · {} {name} · 库存 {}",
                        item.id,
                        item.name.clone().unwrap_or_default(),
                        item.cost.unwrap_or(0),
                        item.stock.unwrap_or(0)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            bot.send_message(msg.chat.id, format!("🛒 积分商城\n{lines}\n\n发送 /buy 编号 兑换"))
                .await?;
        }
        "/buy" => {
            let Some(item_id) = rest.split_whitespace().next().and_then(|v| v.parse::<i32>().ok())
            else {
                bot.send_message(msg.chat.id, "用法：/buy 商品编号").await?;
                return Ok(());
            };
            repo::ensure_member(&state.pool, group_id, uid, username, &user.first_name).await?;
            match repo::shop_buy(&state.pool, group_id, uid, item_id).await? {
                Ok(balance) => {
                    bot.send_message(msg.chat.id, format!("✅ 兑换成功，剩余 {balance} {name}。"))
                        .await?;
                }
                Err(reason) => {
                    bot.send_message(msg.chat.id, format!("❌ 兑换失败：{reason}")).await?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

async fn handle_admin_action(
    bot: &Bot,
    state: &BotState,
    msg: &Message,
    command: &str,
    rest: &str,
) -> Result<()> {
    let Some(sender) = msg.from.as_ref() else { return Ok(()) };
    if !is_admin(bot, msg.chat.id, sender.id).await {
        bot.send_message(msg.chat.id, "只有管理员可以使用该命令。").await?;
        return Ok(());
    }
    let target = msg.reply_to_message().and_then(|m| m.from.as_ref());
    let Some(target) = target else {
        bot.send_message(msg.chat.id, "请回复一条目标用户的消息。").await?;
        return Ok(());
    };
    let group_id = msg.chat.id.0;
    let target_id = i64::try_from(target.id.0).unwrap_or(0);
    let admin_id = Some(i64::try_from(sender.id.0).unwrap_or(0));
    match command {
        "/ban" => {
            bot.ban_chat_member(msg.chat.id, target.id).await?;
            repo::add_log(&state.pool, group_id, admin_id, "ban", Some(target_id), "").await?;
            bot.send_message(msg.chat.id, format!("🚫 已封禁 {}", target.first_name)).await?;
        }
        "/unmute" => {
            bot.restrict_chat_member(msg.chat.id, target.id, ChatPermissions::all()).await?;
            repo::add_log(&state.pool, group_id, admin_id, "unmute", Some(target_id), "").await?;
            bot.send_message(msg.chat.id, format!("✅ 已解除 {} 的禁言", target.first_name)).await?;
        }
        "/mute" => {
            let minutes: i64 = rest
                .split_whitespace()
                .next()
                .and_then(|value| value.parse().ok())
                .unwrap_or(10);
            let until = chrono::Utc::now() + chrono::Duration::minutes(minutes);
            bot.restrict_chat_member(msg.chat.id, target.id, ChatPermissions::empty())
                .until_date(until)
                .await?;
            repo::add_log(&state.pool, group_id, admin_id, "mute", Some(target_id), &format!("{minutes}m"))
                .await?;
            bot.send_message(msg.chat.id, format!("🔇 已禁言 {} {minutes} 分钟", target.first_name))
                .await?;
        }
        "/warn" => {
            let reason = rest.trim();
            let id = repo::add_warning(&state.pool, group_id, target_id, admin_id, reason).await?;
            bot.send_message(msg.chat.id, format!("⚠️ 已警告 {}（记录 #{id}）", target.first_name))
                .await?;
        }
        _ => {}
    }
    Ok(())
}

fn split_list(raw: Option<&str>) -> Vec<String> {
    raw.unwrap_or("")
        .split([',', '\n', '、'])
        .map(|item| item.trim().to_owned())
        .filter(|item| !item.is_empty())
        .collect()
}

async fn is_admin(bot: &Bot, chat: ChatId, user: UserId) -> bool {
    match bot.get_chat_member(chat, user).await {
        Ok(member) => matches!(
            member.kind,
            ChatMemberKind::Owner(_) | ChatMemberKind::Administrator(_)
        ),
        Err(_) => false,
    }
}

async fn moderate(bot: &Bot, state: &BotState, msg: &Message) -> Result<()> {
    let Some(text) = msg.text() else { return Ok(()) };
    if text.starts_with('/') {
        return Ok(());
    }
    let Some(user) = msg.from.as_ref() else { return Ok(()) };
    let group_id = msg.chat.id.0;
    let Some(group) = repo::get_group(&state.pool, group_id).await? else {
        return Ok(());
    };
    if !group.anti_ad_enabled.unwrap_or(true) {
        return Ok(());
    }
    let policy = lg_core::detect::AdPolicy {
        keywords: split_list(group.ad_keywords.as_deref()),
        allowed_domains: split_list(group.allowed_domains.as_deref()),
        max_length: usize::try_from(group.max_message_length.unwrap_or(0).max(0)).unwrap_or(0),
        block_forwarded: group.block_forwarded.unwrap_or(false),
    };
    let forwarded = msg.forward_origin().is_some();
    let detection = lg_core::detect::check_local(text, &policy, forwarded);
    if !detection.hit {
        return Ok(());
    }
    if is_admin(bot, msg.chat.id, user.id).await {
        return Ok(());
    }
    let _ = bot.delete_message(msg.chat.id, msg.id).await;
    repo::add_log(
        &state.pool,
        group_id,
        None,
        "auto_ad",
        Some(i64::try_from(user.id.0).unwrap_or(0)),
        &format!("{}：{}", detection.source, detection.reason),
    )
    .await?;
    Ok(())
}

async fn process_join(bot: &Bot, state: &BotState, chat_id: ChatId, user: &User) -> Result<()> {
    let group = repo::ensure_group(
        &state.pool,
        chat_id.0,
        &chat_id.0.to_string(),
        user.username.as_deref().unwrap_or(""),
        "supergroup",
    )
    .await?;
    repo::ensure_member(
        &state.pool,
        group.id,
        i64::try_from(user.id.0).unwrap_or(0),
        user.username.as_deref().unwrap_or(""),
        &user.first_name,
    )
    .await?;

    bot.restrict_chat_member(chat_id, user.id, ChatPermissions::empty())
        .await
        .context("restrict new member")?;

    let verification = new_challenge(state, group.id, i64::try_from(user.id.0).unwrap_or(0), 0).await?;
    if let Err(error) = send_challenge(bot, state, user.id, verification.token.as_deref().unwrap_or_default()).await {
        tracing::warn!(%error, "failed to DM verification, posting in group instead");
        let notice = format!(
            "🔐 {}，请先私聊机器人发送 /start，再完成入群验证。",
            user.first_name
        );
        let _ = bot.send_message(chat_id, notice).await;
    }
    Ok(())
}

async fn new_challenge(
    state: &BotState,
    group_id: i64,
    user_id: i64,
    failed_attempts: i32,
) -> Result<lg_db::models::Verifications> {
    let token: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(24)
        .map(char::from)
        .collect();
    repo::create_verification(&state.pool, group_id, user_id, &token, failed_attempts, None)
        .await
}

async fn send_challenge(
    bot: &Bot,
    state: &BotState,
    user_id: UserId,
    token: &str,
) -> Result<()> {
    let code = captcha_code(&state.secret, token);
    let options = captcha_options(&state.secret, token);
    let png = render_captcha(&code);

    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
    for (index, option) in options.iter().enumerate() {
        let button = InlineKeyboardButton::callback(
            format!("🔤 {option}"),
            format!("verify:{token}:{index}"),
        );
        if index % 2 == 0 {
            rows.push(vec![button]);
        } else if let Some(last) = rows.last_mut() {
            last.push(button);
        }
    }
    let keyboard = InlineKeyboardMarkup::new(rows);
    let caption = format!(
        "🛡 欢迎加入！请阅读图片中的 {code_len} 位验证码并点击对应按钮。\n每个验证码仅可尝试一次，选错后会立即更换。",
        code_len = code.len()
    );
    bot.send_photo(user_id, InputFile::memory(png).file_name("captcha.png"))
        .caption(caption)
        .reply_markup(keyboard)
        .await
        .context("send challenge photo")?;
    Ok(())
}

async fn handle_callback(bot: Bot, query: CallbackQuery, state: BotState) -> Result<()> {
    let Some(data) = query.data.as_deref() else {
        return Ok(());
    };
    if let Some(rest) = data.strip_prefix("lot:") {
        let lottery_id: i32 = rest.trim().parse().unwrap_or(0);
        let uid = i64::try_from(query.from.id.0).unwrap_or(0);
        let joined = repo::enter_lottery(&state.pool, lottery_id, uid).await.unwrap_or(false);
        let text = if joined {
            "🎟 已参与抽奖！".to_owned()
        } else {
            "未能参与（可能已参与过或抽奖已结束）。".to_owned()
        };
        bot.answer_callback_query(query.id).text(text).await?;
        return Ok(());
    }
    if let Some(rest) = data.strip_prefix("rp:") {
        let packet_id: i32 = rest.trim().parse().unwrap_or(0);
        let uid = i64::try_from(query.from.id.0).unwrap_or(0);
        let outcome = repo::claim_red_packet(&state.pool, packet_id, uid).await?;
        let text = match outcome {
            repo::ClaimOutcome::Claimed { amount } => format!("🧧 领取成功：{amount} 积分"),
            repo::ClaimOutcome::AlreadyClaimed { amount } => format!("你已经领过 {amount} 积分了。"),
            repo::ClaimOutcome::Finished => "红包已领完。".to_owned(),
            repo::ClaimOutcome::NotFound => "红包不存在。".to_owned(),
        };
        bot.answer_callback_query(query.id).text(text).await?;
        return Ok(());
    }
    let Some(rest) = data.strip_prefix("verify:") else {
        bot.answer_callback_query(query.id).await?;
        return Ok(());
    };
    let mut parts = rest.splitn(2, ':');
    let token = parts.next().unwrap_or_default().to_owned();
    let index: usize = parts.next().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);

    let Some(verification) = repo::verification_by_token(&state.pool, &token).await? else {
        bot.answer_callback_query(query.id).text("验证信息不存在或已失效。").await?;
        return Ok(());
    };
    if i64::try_from(query.from.id.0).unwrap_or(0) != verification.user_id.unwrap_or(0) {
        bot.answer_callback_query(query.id).text("这不是你的验证按钮。").await?;
        return Ok(());
    }
    if verification.status.as_deref() != Some("pending") {
        bot.answer_callback_query(query.id).text("该验证已处理。").await?;
        return Ok(());
    }

    let group_id = verification.group_id.unwrap_or(0);
    let user_id = query.from.id;
    let correct = captcha_code(&state.secret, &token);
    let options = captcha_options(&state.secret, &token);
    let picked = options.get(index).cloned().unwrap_or_default();

    let channels = repo::channels_for_group(&state.pool, group_id).await.unwrap_or_default();
    let mut missing: Vec<String> = Vec::new();
    for channel in &channels {
        if let Some(channel_id) = channel.channel_id {
            let joined = match bot.get_chat_member(ChatId(channel_id), user_id).await {
                Ok(member) => is_member_kind(&member.kind),
                Err(_) => false,
            };
            if !joined {
                missing.push(channel.title.clone().unwrap_or_else(|| channel_id.to_string()));
            }
        }
    }
    if !missing.is_empty() {
        let _ = bot
            .answer_callback_query(query.id)
            .text(format!("还未关注必关频道：{}。请先关注后再验证。", missing.join("、")))
            .await;
        return Ok(());
    }

    if picked == correct {
        repo::set_verification_status(&state.pool, &token, "passed").await?;
        bot.restrict_chat_member(ChatId(group_id), user_id, ChatPermissions::all())
            .await
            .context("lift restriction")?;
        let _ = bot.answer_callback_query(query.id).text("✅ 验证通过，欢迎加入！").await;
        send_welcome(&bot, &state, group_id, &query.from).await;
        return Ok(());
    }

    let attempts = verification.failed_attempts.unwrap_or(0) + 1;
    if attempts >= MAX_ATTEMPTS {
        repo::set_verification_status(&state.pool, &token, "kicked").await?;
        bot.restrict_chat_member(ChatId(group_id), user_id, ChatPermissions::empty())
            .await
            .context("permanent restrict")?;
        let _ = bot
            .answer_callback_query(query.id)
            .text("❌ 已连续答错 3 次，已永久禁言。请退出群组后重新加入验证。")
            .await;
        return Ok(());
    }

    repo::set_verification_status(&state.pool, &token, "expired").await?;
    let fresh = new_challenge(&state, group_id, i64::try_from(user_id.0).unwrap_or(0), attempts).await?;
    if send_challenge(&bot, &state, user_id, fresh.token.as_deref().unwrap_or_default()).await.is_ok() {
        let remaining = MAX_ATTEMPTS - attempts;
        let _ = bot
            .answer_callback_query(query.id)
            .text(format!("❌ 验证码错误，已更换新验证码。还可尝试 {remaining} 次。"))
            .await;
    } else {
        let _ = bot
            .answer_callback_query(query.id)
            .text("❌ 验证码错误，但新验证码发送失败，请私聊机器人 /start 重新获取。")
            .await;
    }
    Ok(())
}
