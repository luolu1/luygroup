//! Core data-access helpers shared by the bot and web layers.

use anyhow::{Context, Result};
use sqlx::PgPool;

use crate::models::{Groups, Members, RequiredChannels, Verifications};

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
