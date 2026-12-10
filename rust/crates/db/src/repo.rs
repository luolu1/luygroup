//! Core data-access helpers shared by the bot and web layers.

use anyhow::{Context, Result};
use rand::Rng;
use rand::seq::SliceRandom;
use sqlx::PgPool;

use crate::models::{
    Auctions, Groups, Members, RedPacketClaims, RedPackets, RequiredChannels, ShopItems, Verifications,
};

pub async fn get_group(pool: &PgPool, group_id: i64) -> Result<Option<Groups>> {
    sqlx::query_as::<_, Groups>("SELECT * FROM groups WHERE id = $1")
        .bind(group_id)
        .fetch_optional(pool)
        .await
        .context("get_group")
}

pub async fn ensure_group(
    pool: &PgPool,
    group_id: i64,
    title: &str,
    username: &str,
    chat_type: &str,
) -> Result<Groups> {
    if group_id >= 0 {
        anyhow::bail!("only negative Telegram chat ids can be groups");
    }
    sqlx::query(
        "INSERT INTO groups (id, title, username, chat_type, is_active) \
         VALUES ($1, $2, $3, $4, TRUE) \
         ON CONFLICT (id) DO UPDATE SET \
           title = EXCLUDED.title, \
           username = EXCLUDED.username, \
           chat_type = EXCLUDED.chat_type",
    )
    .bind(group_id)
    .bind(title)
    .bind(username)
    .bind(chat_type)
    .execute(pool)
    .await
    .context("ensure_group insert")?;
    get_group(pool, group_id)
        .await?
        .context("ensure_group vanished after upsert")
}

pub async fn get_member(
    pool: &PgPool,
    group_id: i64,
    user_id: i64,
) -> Result<Option<Members>> {
    sqlx::query_as::<_, Members>(
        "SELECT * FROM members WHERE group_id = $1 AND user_id = $2",
    )
    .bind(group_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .context("get_member")
}

pub async fn ensure_member(
    pool: &PgPool,
    group_id: i64,
    user_id: i64,
    username: &str,
    first_name: &str,
) -> Result<Members> {
    sqlx::query(
        "INSERT INTO members (group_id, user_id, username, first_name, is_member) \
         VALUES ($1, $2, $3, $4, TRUE) \
         ON CONFLICT (group_id, user_id) DO UPDATE SET \
           username = CASE WHEN EXCLUDED.username <> '' THEN EXCLUDED.username ELSE members.username END, \
           first_name = CASE WHEN EXCLUDED.first_name <> '' THEN EXCLUDED.first_name ELSE members.first_name END",
    )
    .bind(group_id)
    .bind(user_id)
    .bind(username)
    .bind(first_name)
    .execute(pool)
    .await
    .context("ensure_member insert")?;
    get_member(pool, group_id, user_id)
        .await?
        .context("ensure_member vanished after upsert")
}

pub async fn verification_by_token(
    pool: &PgPool,
    token: &str,
) -> Result<Option<Verifications>> {
    sqlx::query_as::<_, Verifications>("SELECT * FROM verifications WHERE token = $1")
        .bind(token)
        .fetch_optional(pool)
        .await
        .context("verification_by_token")
}

pub async fn channels_for_group(
    pool: &PgPool,
    group_id: i64,
) -> Result<Vec<RequiredChannels>> {
    sqlx::query_as::<_, RequiredChannels>(
        "SELECT * FROM required_channels WHERE group_id = $1 ORDER BY id ASC",
    )
    .bind(group_id)
    .fetch_all(pool)
    .await
    .context("channels_for_group")
}

pub async fn add_log(
    pool: &PgPool,
    group_id: i64,
    admin_id: Option<i64>,
    action: &str,
    target_id: Option<i64>,
    detail: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO admin_logs (group_id, admin_id, action, target_id, detail, created_at) \
         VALUES ($1, $2, $3, $4, $5, NOW())",
    )
    .bind(group_id)
    .bind(admin_id)
    .bind(action)
    .bind(target_id)
    .bind(detail)
    .execute(pool)
    .await
    .context("add_log")?;
    Ok(())
}

pub async fn create_verification(
    pool: &PgPool,
    group_id: i64,
    user_id: i64,
    token: &str,
    failed_attempts: i32,
    webapp_gap_x: Option<i32>,
) -> Result<Verifications> {
    sqlx::query_as::<_, Verifications>(
        "INSERT INTO verifications \
           (group_id, user_id, token, status, created_at, failed_attempts, webapp_gap_x) \
         VALUES ($1, $2, $3, 'pending', NOW(), $4, $5) RETURNING *",
    )
    .bind(group_id)
    .bind(user_id)
    .bind(token)
    .bind(failed_attempts)
    .bind(webapp_gap_x)
    .fetch_one(pool)
    .await
    .context("create_verification")
}

pub async fn set_verification_status(
    pool: &PgPool,
    token: &str,
    status: &str,
) -> Result<bool> {
    let result = sqlx::query(
        "UPDATE verifications SET status = $2, \
           passed_at = CASE WHEN $2 = 'passed' THEN NOW() ELSE passed_at END \
         WHERE token = $1",
    )
    .bind(token)
    .bind(status)
    .execute(pool)
    .await
    .context("set_verification_status")?;
    Ok(result.rows_affected() > 0)
}

pub async fn upsert_channel(
    pool: &PgPool,
    group_id: i64,
    channel_id: i64,
    title: &str,
    username: &str,
    invite_link: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO required_channels \
           (group_id, channel_id, title, username, invite_link) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (group_id, channel_id) DO UPDATE SET \
           title = CASE WHEN EXCLUDED.title <> '' THEN EXCLUDED.title ELSE required_channels.title END, \
           username = CASE WHEN EXCLUDED.username <> '' THEN EXCLUDED.username ELSE required_channels.username END, \
           invite_link = CASE WHEN EXCLUDED.invite_link <> '' THEN EXCLUDED.invite_link ELSE required_channels.invite_link END",
    )
    .bind(group_id)
    .bind(channel_id)
    .bind(title)
    .bind(username)
    .bind(invite_link)
    .execute(pool)
    .await
    .context("upsert_channel")?;
    Ok(())
}

pub async fn delete_channel(pool: &PgPool, group_id: i64, channel_id: i64) -> Result<bool> {
    let result = sqlx::query(
        "DELETE FROM required_channels WHERE group_id = $1 AND channel_id = $2",
    )
    .bind(group_id)
    .bind(channel_id)
    .execute(pool)
    .await
    .context("delete_channel")?;
    Ok(result.rows_affected() > 0)
}

pub async fn bump_stat(pool: &PgPool, group_id: i64, column: &str) -> Result<()> {
    let allowed = matches!(column, "joins" | "messages" | "bans" | "leaves");
    if !allowed {
        anyhow::bail!("bump_stat: invalid column {column}");
    }
    let sql = format!(
        "INSERT INTO group_daily_stats (group_id, day, {column}) VALUES ($1, $2, 1) \
         ON CONFLICT (group_id, day) DO UPDATE SET {column} = group_daily_stats.{column} + 1"
    );
    sqlx::query(&sql)
        .bind(group_id)
        .bind(lg_core::day_key())
        .execute(pool)
        .await
        .context("bump_stat")?;
    Ok(())
}

pub async fn latest_pending_verification(
    pool: &PgPool,
    group_id: i64,
    user_id: i64,
) -> Result<Option<Verifications>> {
    sqlx::query_as::<_, Verifications>(
        "SELECT * FROM verifications \
         WHERE group_id = $1 AND user_id = $2 AND status = 'pending' \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(group_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .context("latest_pending_verification")
}

pub async fn add_warning(
    pool: &PgPool,
    group_id: i64,
    user_id: i64,
    admin_id: Option<i64>,
    reason: &str,
) -> Result<i32> {
    let id: (i32,) = sqlx::query_as(
        "INSERT INTO warnings (group_id, user_id, admin_id, reason, source, action, active, created_at) \
         VALUES ($1, $2, $3, $4, 'manual', 'warn', TRUE, NOW()) RETURNING id",
    )
    .bind(group_id)
    .bind(user_id)
    .bind(admin_id)
    .bind(reason)
    .fetch_one(pool)
    .await
    .context("add_warning")?;
    Ok(id.0)
}

pub async fn add_points(
    pool: &PgPool,
    group_id: i64,
    user_id: i64,
    delta: i32,
    reason: &str,
) -> Result<i32> {
    ensure_member(pool, group_id, user_id, "", "").await?;
    sqlx::query("UPDATE members SET points = points + $3 WHERE group_id = $1 AND user_id = $2")
        .bind(group_id)
        .bind(user_id)
        .bind(delta)
        .execute(pool)
        .await
        .context("add_points update")?;
    let balance: (Option<i32>,) = sqlx::query_as(
        "SELECT points FROM members WHERE group_id = $1 AND user_id = $2",
    )
    .bind(group_id)
    .bind(user_id)
    .fetch_one(pool)
    .await
    .context("add_points balance")?;
    let balance_after = balance.0.unwrap_or(0);
    sqlx::query(
        "INSERT INTO points_transactions (group_id, user_id, amount, balance_after, reason, created_at) \
         VALUES ($1, $2, $3, $4, $5, NOW())",
    )
    .bind(group_id)
    .bind(user_id)
    .bind(delta)
    .bind(balance_after)
    .bind(reason)
    .execute(pool)
    .await
    .context("add_points tx log")?;
    Ok(balance_after)
}

pub struct CheckinResult {
    pub awarded: bool,
    pub balance: i32,
    pub bonus: i32,
}

pub async fn daily_checkin(
    pool: &PgPool,
    group_id: i64,
    user_id: i64,
    bonus: i32,
) -> Result<CheckinResult> {
    let day = lg_core::day_key();
    let inserted = sqlx::query(
        "INSERT INTO daily_checkins (group_id, user_id, day, created_at) \
         VALUES ($1, $2, $3, NOW()) \
         ON CONFLICT (group_id, user_id, day) DO NOTHING",
    )
    .bind(group_id)
    .bind(user_id)
    .bind(&day)
    .execute(pool)
    .await
    .context("daily_checkin insert")?;
    if inserted.rows_affected() == 0 {
        let balance: (Option<i32>,) =
            sqlx::query_as("SELECT points FROM members WHERE group_id = $1 AND user_id = $2")
                .bind(group_id)
                .bind(user_id)
                .fetch_one(pool)
                .await
                .context("daily_checkin balance")?;
        return Ok(CheckinResult { awarded: false, balance: balance.0.unwrap_or(0), bonus: 0 });
    }
    let balance = add_points(pool, group_id, user_id, bonus, "每日签到").await?;
    Ok(CheckinResult { awarded: true, balance, bonus })
}

pub async fn shop_list(pool: &PgPool, group_id: i64) -> Result<Vec<ShopItems>> {
    sqlx::query_as::<_, ShopItems>(
        "SELECT * FROM shop_items WHERE group_id = $1 AND enabled = TRUE ORDER BY id ASC",
    )
    .bind(group_id)
    .fetch_all(pool)
    .await
    .context("shop_list")
}

pub async fn shop_buy(
    pool: &PgPool,
    group_id: i64,
    user_id: i64,
    item_id: i32,
) -> Result<Result<i32, &'static str>> {
    let Some(item) = sqlx::query_as::<_, ShopItems>(
        "SELECT * FROM shop_items WHERE id = $1 AND group_id = $2 AND enabled = TRUE",
    )
    .bind(item_id)
    .bind(group_id)
    .fetch_optional(pool)
    .await
    .context("shop_buy item")?
    else {
        return Ok(Err("商品不存在或已下架"));
    };
    if item.stock.unwrap_or(0) <= 0 {
        return Ok(Err("库存不足"));
    }
    let cost = item.cost.unwrap_or(0);
    let balance_row: Option<(Option<i32>,)> =
        sqlx::query_as("SELECT points FROM members WHERE group_id = $1 AND user_id = $2")
            .bind(group_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await
            .context("shop_buy balance")?;
    let Some((balance_opt,)) = balance_row else {
        return Ok(Err("请先发言获得积分"));
    };
    let balance = balance_opt.unwrap_or(0);
    if balance < cost {
        return Ok(Err("积分不足"));
    }
    let updated = sqlx::query(
        "UPDATE shop_items SET stock = stock - 1 WHERE id = $1 AND stock > 0",
    )
    .bind(item_id)
    .execute(pool)
    .await
    .context("shop_buy stock")?;
    if updated.rows_affected() == 0 {
        return Ok(Err("库存不足"));
    }
    let new_balance = add_points(pool, group_id, user_id, -cost, "商城购买").await?;
    sqlx::query(
        "INSERT INTO shop_orders (group_id, user_id, item_id, cost, status, detail, created_at) \
         VALUES ($1, $2, $3, $4, 'pending', $5, NOW())",
    )
    .bind(group_id)
    .bind(user_id)
    .bind(item_id)
    .bind(cost)
    .bind(item.reward_text.clone().unwrap_or_default())
    .execute(pool)
    .await
    .context("shop_buy order")?;
    Ok(Ok(new_balance))
}

pub async fn member_points(pool: &PgPool, group_id: i64, user_id: i64) -> Result<i32> {
    let row: Option<(Option<i32>,)> =
        sqlx::query_as("SELECT points FROM members WHERE group_id = $1 AND user_id = $2")
            .bind(group_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await
            .context("member_points")?;
    Ok(row.and_then(|r| r.0).unwrap_or(0))
}

/// Settle a pending recharge order: mark paid, credit the console user's
/// balance and write a ledger row. Idempotent on order status and verifies the
/// amount matches the order record.
pub async fn settle_payment_order(
    pool: &PgPool,
    order_no: &str,
    amount_cents: i64,
    trade_no: &str,
) -> Result<bool> {
    let row: Option<(i32, i32, i32, Option<String>)> = sqlx::query_as(
        "SELECT id, user_id, amount_cents, status FROM payment_orders WHERE order_no = $1",
    )
    .bind(order_no)
    .fetch_optional(pool)
    .await
    .context("settle_payment_order lookup")?;
    let Some((order_id, user_id, expected_cents, status)) = row else {
        return Ok(false);
    };
    if status.as_deref() != Some("pending") || i64::from(expected_cents) != amount_cents {
        return Ok(false);
    }
    let updated = sqlx::query(
        "UPDATE payment_orders SET status = 'paid', trade_no = $2, paid_at = NOW(), updated_at = NOW() \
         WHERE id = $1 AND status = 'pending'",
    )
    .bind(order_id)
    .bind(trade_no)
    .execute(pool)
    .await
    .context("settle_payment_order mark paid")?;
    if updated.rows_affected() == 0 {
        return Ok(false);
    }
    sqlx::query("UPDATE console_users SET balance_cents = balance_cents + $2 WHERE id = $1")
        .bind(user_id)
        .bind(i32::try_from(amount_cents).unwrap_or(0))
        .execute(pool)
        .await
        .context("settle_payment_order credit")?;
    let balance: (i32,) =
        sqlx::query_as("SELECT balance_cents FROM console_users WHERE id = $1")
            .bind(user_id)
            .fetch_one(pool)
            .await
            .context("settle_payment_order balance")?;
    sqlx::query(
        "INSERT INTO account_ledger_entries \
           (user_id, order_id, kind, amount_cents, balance_after_cents, description, created_at) \
         VALUES ($1, $2, 'recharge', $3, $4, $5, NOW())",
    )
    .bind(user_id)
    .bind(order_id)
    .bind(i32::try_from(amount_cents).unwrap_or(0))
    .bind(balance.0)
    .bind(format!("支付订单 {order_no}"))
    .execute(pool)
    .await
    .context("settle_payment_order ledger")?;
    Ok(true)
}

pub async fn create_red_packet(
    pool: &PgPool,
    group_id: i64,
    sender_id: i64,
    total: i32,
    count: i32,
    note: &str,
) -> Result<Result<i32, &'static str>> {
    if total <= 0 || count <= 0 || count > 100 || total < count {
        return Ok(Err("红包参数无效（总积分需不少于个数）"));
    }
    let balance = member_points(pool, group_id, sender_id).await?;
    if balance < total {
        return Ok(Err("积分不足"));
    }
    add_points(pool, group_id, sender_id, -total, "发红包").await?;
    let row: (i32,) = sqlx::query_as(
        "INSERT INTO red_packets \
           (group_id, sender_id, total, count, remaining_amount, remaining_count, note, status, created_at, expires_at) \
         VALUES ($1,$2,$3,$4,$3,$4,$5,'open',NOW(),NOW() + INTERVAL '24 hours') RETURNING id",
    )
    .bind(group_id)
    .bind(sender_id)
    .bind(total)
    .bind(count)
    .bind(note)
    .fetch_one(pool)
    .await
    .context("create_red_packet")?;
    Ok(Ok(row.0))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimOutcome {
    Claimed { amount: i32 },
    AlreadyClaimed { amount: i32 },
    Finished,
    NotFound,
}

pub async fn claim_red_packet(
    pool: &PgPool,
    packet_id: i32,
    user_id: i64,
) -> Result<ClaimOutcome> {
    let mut tx = pool.begin().await.context("claim_red_packet begin")?;
    let packet: Option<RedPackets> = sqlx::query_as(
        "SELECT * FROM red_packets WHERE id = $1 FOR UPDATE",
    )
    .bind(packet_id)
    .fetch_optional(&mut *tx)
    .await
    .context("claim_red_packet lock")?;
    let Some(packet) = packet else {
        tx.rollback().await.ok();
        return Ok(ClaimOutcome::NotFound);
    };
    if packet.status.as_deref() != Some("open") {
        tx.rollback().await.ok();
        return Ok(ClaimOutcome::Finished);
    }
    let existing: Option<(Option<i32>,)> = sqlx::query_as(
        "SELECT amount FROM red_packet_claims WHERE red_packet_id = $1 AND user_id = $2",
    )
    .bind(packet_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await
    .context("claim_red_packet existing")?;
    if let Some((amount,)) = existing {
        tx.rollback().await.ok();
        return Ok(ClaimOutcome::AlreadyClaimed { amount: amount.unwrap_or(0) });
    }
    let remaining_count = packet.remaining_count.unwrap_or(0);
    let remaining_amount = packet.remaining_amount.unwrap_or(0);
    if remaining_count <= 0 || remaining_amount <= 0 {
        tx.rollback().await.ok();
        return Ok(ClaimOutcome::Finished);
    }
    let amount = if remaining_count == 1 {
        remaining_amount
    } else {
        let safe_max = (remaining_amount - (remaining_count - 1)).max(1);
        let average = (remaining_amount / remaining_count).max(1);
        let hi = (average * 2).max(1);
        rand::thread_rng().gen_range(1..=hi).min(safe_max).max(1)
    };
    sqlx::query(
        "INSERT INTO red_packet_claims (red_packet_id, user_id, amount, created_at) \
         VALUES ($1, $2, $3, NOW())",
    )
    .bind(packet_id)
    .bind(user_id)
    .bind(amount)
    .execute(&mut *tx)
    .await
    .context("claim_red_packet insert")?;
    let new_count = remaining_count - 1;
    let new_amount = remaining_amount - amount;
    let status = if new_count <= 0 || new_amount <= 0 { "finished" } else { "open" };
    sqlx::query(
        "UPDATE red_packets SET remaining_count = $2, remaining_amount = $3, status = $4 WHERE id = $1",
    )
    .bind(packet_id)
    .bind(new_count)
    .bind(new_amount)
    .bind(status)
    .execute(&mut *tx)
    .await
    .context("claim_red_packet update")?;
    sqlx::query("UPDATE members SET points = points + $3 WHERE group_id = $1 AND user_id = $2")
        .bind(packet.group_id.unwrap_or(0))
        .bind(user_id)
        .bind(amount)
        .execute(&mut *tx)
        .await
        .context("claim_red_packet credit")?;
    tx.commit().await.context("claim_red_packet commit")?;
    Ok(ClaimOutcome::Claimed { amount })
}

pub async fn red_packet(pool: &PgPool, packet_id: i32) -> Result<Option<RedPackets>> {
    sqlx::query_as::<_, RedPackets>("SELECT * FROM red_packets WHERE id = $1")
        .bind(packet_id)
        .fetch_optional(pool)
        .await
        .context("red_packet")
}

pub async fn red_packet_claim(
    pool: &PgPool,
    packet_id: i32,
    user_id: i64,
) -> Result<Option<RedPacketClaims>> {
    sqlx::query_as::<_, RedPacketClaims>(
        "SELECT * FROM red_packet_claims WHERE red_packet_id = $1 AND user_id = $2",
    )
    .bind(packet_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .context("red_packet_claim")
}

pub async fn create_lottery(
    pool: &PgPool,
    group_id: i64,
    creator_id: i64,
    title: &str,
    prize: &str,
    winners_count: i32,
    claim_contact: &str,
) -> Result<i32> {
    let row: (i32,) = sqlx::query_as(
        "INSERT INTO lotteries \
           (group_id, creator_id, title, prize, winners_count, claim_contact, status, created_at) \
         VALUES ($1,$2,$3,$4,$5,$6,'open',NOW()) RETURNING id",
    )
    .bind(group_id)
    .bind(creator_id)
    .bind(title)
    .bind(prize)
    .bind(winners_count.clamp(1, 1000))
    .bind(claim_contact)
    .fetch_one(pool)
    .await
    .context("create_lottery")?;
    Ok(row.0)
}

pub async fn lottery(pool: &PgPool, lottery_id: i32) -> Result<Option<crate::models::Lotteries>> {
    sqlx::query_as::<_, crate::models::Lotteries>("SELECT * FROM lotteries WHERE id = $1")
        .bind(lottery_id)
        .fetch_optional(pool)
        .await
        .context("lottery")
}

pub async fn enter_lottery(pool: &PgPool, lottery_id: i32, user_id: i64) -> Result<bool> {
    let status: Option<(Option<String>,)> =
        sqlx::query_as("SELECT status FROM lotteries WHERE id = $1")
            .bind(lottery_id)
            .fetch_optional(pool)
            .await
            .context("enter_lottery status")?;
    match status {
        Some((Some(state),)) if state == "open" => {}
        _ => return Ok(false),
    }
    let inserted = sqlx::query(
        "INSERT INTO lottery_entries (lottery_id, user_id, created_at) VALUES ($1,$2,NOW()) \
         ON CONFLICT (lottery_id, user_id) DO NOTHING",
    )
    .bind(lottery_id)
    .bind(user_id)
    .execute(pool)
    .await
    .context("enter_lottery insert")?;
    Ok(inserted.rows_affected() > 0)
}

pub async fn draw_lottery(pool: &PgPool, lottery_id: i32) -> Result<Vec<i64>> {
    let mut tx = pool.begin().await.context("draw_lottery begin")?;
    let lottery: Option<(Option<String>, Option<i32>)> = sqlx::query_as(
        "SELECT status, winners_count FROM lotteries WHERE id = $1 FOR UPDATE",
    )
    .bind(lottery_id)
    .fetch_optional(&mut *tx)
    .await
    .context("draw_lottery lock")?;
    let Some((status, winners_count)) = lottery else {
        tx.rollback().await.ok();
        return Ok(Vec::new());
    };
    if status.as_deref() != Some("open") {
        tx.rollback().await.ok();
        return Ok(Vec::new());
    }
    let count = usize::try_from(winners_count.unwrap_or(1).max(1)).unwrap_or(1);
    let entries: Vec<(i64,)> =
        sqlx::query_as("SELECT user_id FROM lottery_entries WHERE lottery_id = $1")
            .bind(lottery_id)
            .fetch_all(&mut *tx)
            .await
            .context("draw_lottery entries")?;
    let mut ids: Vec<i64> = entries.into_iter().map(|(user_id,)| user_id).collect();
    ids.shuffle(&mut rand::thread_rng());
    let winners: Vec<i64> = ids.into_iter().take(count).collect();
    for winner in &winners {
        sqlx::query(
            "INSERT INTO lottery_winners (lottery_id, user_id, drawn_at) VALUES ($1,$2,NOW()) \
             ON CONFLICT (lottery_id, user_id) DO NOTHING",
        )
        .bind(lottery_id)
        .bind(winner)
        .execute(&mut *tx)
        .await
        .context("draw_lottery winner")?;
    }
    sqlx::query("UPDATE lotteries SET status = 'drawn' WHERE id = $1")
        .bind(lottery_id)
        .execute(&mut *tx)
        .await
        .context("draw_lottery status")?;
    tx.commit().await.context("draw_lottery commit")?;
    Ok(winners)
}

#[allow(clippy::too_many_arguments)]
pub async fn create_auction(
    pool: &PgPool,
    group_id: i64,
    creator_id: i64,
    item: &str,
    description: &str,
    start_price: i32,
    step: i32,
    minutes: i32,
) -> Result<i32> {
    let row: (i32,) = sqlx::query_as(
        "INSERT INTO auctions \
           (group_id, creator_id, item, description, auction_type, entry_fee, start_price, step, \
            extend_minutes, hammer_interval, current_price, status, created_at, ends_at) \
         VALUES ($1,$2,$3,$4,'points',0,$5,$6,1,1,$5,'open',NOW(), NOW() + ($7 * INTERVAL '1 minute')) \
         RETURNING id",
    )
    .bind(group_id)
    .bind(creator_id)
    .bind(item)
    .bind(description)
    .bind(start_price.max(0))
    .bind(step.max(1))
    .bind(minutes.max(1))
    .fetch_one(pool)
    .await
    .context("create_auction")?;
    Ok(row.0)
}

pub async fn auction(pool: &PgPool, auction_id: i32) -> Result<Option<Auctions>> {
    sqlx::query_as::<_, Auctions>("SELECT * FROM auctions WHERE id = $1")
        .bind(auction_id)
        .fetch_optional(pool)
        .await
        .context("auction")
}

/// Place a points bid. Freezes the bidder's points, refunds the previous
/// leader and updates the auction atomically.
pub async fn place_bid(
    pool: &PgPool,
    auction_id: i32,
    bidder: i64,
    amount: i32,
) -> Result<Result<i32, String>> {
    let mut tx = pool.begin().await.context("place_bid begin")?;
    let found: Option<Auctions> =
        sqlx::query_as("SELECT * FROM auctions WHERE id = $1 FOR UPDATE")
            .bind(auction_id)
            .fetch_optional(&mut *tx)
            .await
            .context("place_bid lock")?;
    let Some(auction) = found else {
        tx.rollback().await.ok();
        return Ok(Err("竞拍不存在".to_owned()));
    };
    if auction.status != "open" {
        tx.rollback().await.ok();
        return Ok(Err("竞拍已结束".to_owned()));
    }
    let minimum = if auction.current_bidder.is_some() {
        auction.current_price + auction.step
    } else {
        auction.start_price.max(auction.current_price)
    };
    if amount < minimum {
        tx.rollback().await.ok();
        return Ok(Err(format!("出价需不低于 {minimum}")));
    }
    let balance: Option<(Option<i32>,)> =
        sqlx::query_as("SELECT points FROM members WHERE group_id = $1 AND user_id = $2")
            .bind(auction.group_id)
            .bind(bidder)
            .fetch_optional(&mut *tx)
            .await
            .context("place_bid balance")?;
    let balance = balance.and_then(|row| row.0).unwrap_or(0);
    if balance < amount {
        tx.rollback().await.ok();
        return Ok(Err("积分不足".to_owned()));
    }
    if let Some(previous) = auction.current_bidder {
        if previous != bidder {
            sqlx::query("UPDATE members SET points = points + $3 WHERE group_id = $1 AND user_id = $2")
                .bind(auction.group_id)
                .bind(previous)
                .bind(auction.current_price)
                .execute(&mut *tx)
                .await
                .context("place_bid refund")?;
            sqlx::query(
                "INSERT INTO points_transactions (group_id,user_id,amount,balance_after,reason,created_at) \
                 VALUES ($1,$2,$3,0,'竞拍被超过退款',NOW())",
            )
            .bind(auction.group_id)
            .bind(previous)
            .bind(auction.current_price)
            .execute(&mut *tx)
            .await
            .context("place_bid refund log")?;
        }
    }
    sqlx::query("UPDATE members SET points = points - $3 WHERE group_id = $1 AND user_id = $2")
        .bind(auction.group_id)
        .bind(bidder)
        .bind(amount)
        .execute(&mut *tx)
        .await
        .context("place_bid deduct")?;
    sqlx::query("INSERT INTO auction_bids (auction_id, user_id, amount, created_at) VALUES ($1,$2,$3,NOW())")
        .bind(auction_id)
        .bind(bidder)
        .bind(amount)
        .execute(&mut *tx)
        .await
        .context("place_bid insert")?;
    sqlx::query("UPDATE auctions SET current_price = $2, current_bidder = $3 WHERE id = $1")
        .bind(auction_id)
        .bind(amount)
        .bind(bidder)
        .execute(&mut *tx)
        .await
        .context("place_bid update")?;
    tx.commit().await.context("place_bid commit")?;
    Ok(Ok(amount))
}

pub async fn finish_auction(pool: &PgPool, auction_id: i32) -> Result<Option<i64>> {
    let mut tx = pool.begin().await.context("finish_auction begin")?;
    let found: Option<(String, Option<i64>)> =
        sqlx::query_as("SELECT status, current_bidder FROM auctions WHERE id = $1 FOR UPDATE")
            .bind(auction_id)
            .fetch_optional(&mut *tx)
            .await
            .context("finish_auction lock")?;
    let Some((status, bidder)) = found else {
        tx.rollback().await.ok();
        return Ok(None);
    };
    if status != "open" {
        tx.rollback().await.ok();
        return Ok(None);
    }
    sqlx::query("UPDATE auctions SET status = 'finished' WHERE id = $1")
        .bind(auction_id)
        .execute(&mut *tx)
        .await
        .context("finish_auction status")?;
    tx.commit().await.context("finish_auction commit")?;
    Ok(bidder)
}

pub async fn console_user_by_telegram(
    pool: &PgPool,
    telegram_id: i64,
) -> Result<Option<crate::models::ConsoleUsers>> {
    sqlx::query_as::<_, crate::models::ConsoleUsers>(
        "SELECT * FROM console_users WHERE telegram_id = $1",
    )
    .bind(telegram_id)
    .fetch_optional(pool)
    .await
    .context("console_user_by_telegram")
}

pub async fn ensure_console_user(
    pool: &PgPool,
    telegram_id: i64,
    username: &str,
    display_name: &str,
    role: &str,
) -> Result<crate::models::ConsoleUsers> {
    if let Some(existing) = console_user_by_telegram(pool, telegram_id).await? {
        sqlx::query(
            "UPDATE console_users SET username = $2, display_name = $3 WHERE id = $1",
        )
        .bind(existing.id)
        .bind(username)
        .bind(display_name)
        .execute(pool)
        .await
        .context("ensure_console_user update")?;
        return console_user_by_telegram(pool, telegram_id)
            .await?
            .context("ensure_console_user vanished");
    }
    let row: (i32,) = sqlx::query_as(
        "INSERT INTO console_users (telegram_id, username, display_name, token_hash, role, is_active, balance_cents) \
         VALUES ($1,$2,$3,'',$4,TRUE,0) RETURNING id",
    )
    .bind(telegram_id)
    .bind(username)
    .bind(display_name)
    .bind(role)
    .fetch_one(pool)
    .await
    .context("ensure_console_user insert")?;
    sqlx::query_as::<_, crate::models::ConsoleUsers>("SELECT * FROM console_users WHERE id = $1")
        .bind(row.0)
        .fetch_one(pool)
        .await
        .context("ensure_console_user fetch")
}

pub async fn set_console_token(
    pool: &PgPool,
    console_user_id: i32,
    token_hash: &str,
    minutes: i32,
) -> Result<()> {
    sqlx::query(
        "UPDATE console_users SET token_hash = $2, token_value = NULL, \
           token_expires_at = NOW() + ($3 * INTERVAL '1 minute') WHERE id = $1",
    )
    .bind(console_user_id)
    .bind(token_hash)
    .bind(minutes.max(1))
    .execute(pool)
    .await
    .context("set_console_token")?;
    Ok(())
}
