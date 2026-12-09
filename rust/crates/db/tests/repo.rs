//! Integration tests against a live PostgreSQL database.
//!
//! Runs only when `DATABASE_URL` is set; otherwise each test returns early.

use lg_db::{migrate, repo};

fn database_url() -> Option<String> {
    std::env::var("DATABASE_URL").ok().filter(|v| !v.trim().is_empty())
}

#[tokio::test]
async fn group_member_verification_flow() -> anyhow::Result<()> {
    let Some(url) = database_url() else {
        return Ok(());
    };
    let pool = lg_db::connect(&url).await?;
    migrate(&pool).await?;

    let gid: i64 = -900_000_001;
    sqlx::query("DELETE FROM verifications WHERE group_id = $1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM members WHERE group_id = $1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM required_channels WHERE group_id = $1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM group_daily_stats WHERE group_id = $1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM groups WHERE id = $1").bind(gid).execute(&pool).await?;

    let group = repo::ensure_group(&pool, gid, "Rust 测试群", "rust_test", "supergroup").await?;
    assert_eq!(group.id, gid);
    assert_eq!(group.title.as_deref(), Some("Rust 测试群"));

    let member = repo::ensure_member(&pool, gid, 42, "rustuser", "Rust").await?;
    assert_eq!(member.user_id, Some(42));

    let verification =
        repo::create_verification(&pool, gid, 42, "token-rust-1", 0, Some(123)).await?;
    assert_eq!(verification.status.as_deref(), Some("pending"));
    assert!(repo::set_verification_status(&pool, "token-rust-1", "passed").await?);
    let loaded = repo::verification_by_token(&pool, "token-rust-1").await?;
    assert_eq!(loaded.and_then(|v| v.status), Some("passed".to_owned()));

    repo::upsert_channel(&pool, gid, -100_500, "公告", "notice", "https://t.me/notice").await?;
    let channels = repo::channels_for_group(&pool, gid).await?;
    assert_eq!(channels.len(), 1);
    assert_eq!(channels[0].channel_id, Some(-100_500));
    assert!(repo::delete_channel(&pool, gid, -100_500).await?);

    repo::bump_stat(&pool, gid, "joins").await?;
    repo::bump_stat(&pool, gid, "joins").await?;
    let joins: Option<i32> =
        sqlx::query_scalar("SELECT joins FROM group_daily_stats WHERE group_id = $1")
            .bind(gid)
            .fetch_one(&pool)
            .await?;
    assert_eq!(joins, Some(2));

    sqlx::query("DELETE FROM verifications WHERE group_id = $1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM members WHERE group_id = $1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM group_daily_stats WHERE group_id = $1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM groups WHERE id = $1").bind(gid).execute(&pool).await?;
    Ok(())
}
