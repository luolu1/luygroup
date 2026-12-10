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

#[tokio::test]
async fn settle_payment_order_credits_once() -> anyhow::Result<()> {
    let Some(url) = database_url() else {
        return Ok(());
    };
    let pool = lg_db::connect(&url).await?;
    migrate(&pool).await?;

    let order_no = "rust-test-order-1";
    let tg_id: i64 = -990_001;
    sqlx::query("DELETE FROM account_ledger_entries WHERE user_id IN (SELECT id FROM console_users WHERE telegram_id=$1)")
        .bind(tg_id)
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM payment_orders WHERE order_no=$1")
        .bind(order_no)
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM console_users WHERE telegram_id=$1")
        .bind(tg_id)
        .execute(&pool)
        .await?;

    let user: (i32,) = sqlx::query_as(
        "INSERT INTO console_users (telegram_id, token_hash, is_active, balance_cents) \
         VALUES ($1, 'test-hash', TRUE, 0) RETURNING id",
    )
    .bind(tg_id)
    .fetch_one(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO payment_orders (order_no, user_id, amount_cents, status, fee_cents, charge_cents) \
         VALUES ($1, $2, 800, 'pending', 0, 0)",
    )
    .bind(order_no)
    .bind(user.0)
    .execute(&pool)
    .await?;

    assert!(repo::settle_payment_order(&pool, order_no, 800, "T1").await?);
    assert!(!repo::settle_payment_order(&pool, order_no, 800, "T2").await?);
    assert!(!repo::settle_payment_order(&pool, "missing-order", 800, "T3").await?);

    let balance: (i32,) =
        sqlx::query_as("SELECT balance_cents FROM console_users WHERE id=$1")
            .bind(user.0)
            .fetch_one(&pool)
            .await?;
    assert_eq!(balance.0, 800);

    sqlx::query("DELETE FROM account_ledger_entries WHERE user_id=$1")
        .bind(user.0)
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM payment_orders WHERE order_no=$1")
        .bind(order_no)
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM console_users WHERE id=$1")
        .bind(user.0)
        .execute(&pool)
        .await?;
    Ok(())
}

#[tokio::test]
async fn red_packet_create_and_claim() -> anyhow::Result<()> {
    let Some(url) = database_url() else {
        return Ok(());
    };
    let pool = lg_db::connect(&url).await?;
    migrate(&pool).await?;

    let gid: i64 = -900_000_020;
    let sender: i64 = 500_001;
    let cleanup = "DELETE FROM red_packet_claims WHERE red_packet_id IN \
                   (SELECT id FROM red_packets WHERE group_id=$1)";
    sqlx::query(cleanup).bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM red_packets WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM points_transactions WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM members WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM groups WHERE id=$1").bind(gid).execute(&pool).await?;

    repo::ensure_group(&pool, gid, "红包群", "rp", "supergroup").await?;
    sqlx::query("INSERT INTO members (group_id, user_id, points) VALUES ($1, $2, 100)")
        .bind(gid)
        .bind(sender)
        .execute(&pool)
        .await?;

    let packet_id = match repo::create_red_packet(&pool, gid, sender, 50, 2, "test").await? {
        Ok(id) => id,
        Err(error) => anyhow::bail!("create_red_packet failed: {error}"),
    };
    assert_eq!(repo::member_points(&pool, gid, sender).await?, 50);

    let first = repo::claim_red_packet(&pool, packet_id, 600_001).await?;
    assert!(matches!(first, repo::ClaimOutcome::Claimed { amount } if amount > 0));
    let repeat = repo::claim_red_packet(&pool, packet_id, 600_001).await?;
    assert!(matches!(repeat, repo::ClaimOutcome::AlreadyClaimed { .. }));
    let second = repo::claim_red_packet(&pool, packet_id, 600_002).await?;
    assert!(matches!(second, repo::ClaimOutcome::Claimed { amount } if amount > 0));
    let exhausted = repo::claim_red_packet(&pool, packet_id, 600_003).await?;
    assert_eq!(exhausted, repo::ClaimOutcome::Finished);

    sqlx::query(cleanup).bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM red_packets WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM points_transactions WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM members WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM groups WHERE id=$1").bind(gid).execute(&pool).await?;
    Ok(())
}

#[tokio::test]
async fn lottery_create_enter_draw() -> anyhow::Result<()> {
    let Some(url) = database_url() else {
        return Ok(());
    };
    let pool = lg_db::connect(&url).await?;
    migrate(&pool).await?;

    let gid: i64 = -900_000_021;
    sqlx::query("DELETE FROM lottery_entries WHERE lottery_id IN (SELECT id FROM lotteries WHERE group_id=$1)").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM lottery_winners WHERE lottery_id IN (SELECT id FROM lotteries WHERE group_id=$1)").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM lotteries WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM groups WHERE id=$1").bind(gid).execute(&pool).await?;

    repo::ensure_group(&pool, gid, "抽奖群", "lot", "supergroup").await?;
    let lottery_id = repo::create_lottery(&pool, gid, 700_001, "测试抽奖", "一个月会员", 2, "管理员").await?;

    assert!(repo::enter_lottery(&pool, lottery_id, 700_101).await?);
    assert!(!repo::enter_lottery(&pool, lottery_id, 700_101).await?);
    assert!(repo::enter_lottery(&pool, lottery_id, 700_102).await?);
    assert!(repo::enter_lottery(&pool, lottery_id, 700_103).await?);

    let winners = repo::draw_lottery(&pool, lottery_id).await?;
    assert_eq!(winners.len(), 2);
    let again = repo::draw_lottery(&pool, lottery_id).await?;
    assert!(again.is_empty());
    let status: (Option<String>,) = sqlx::query_as("SELECT status FROM lotteries WHERE id=$1")
        .bind(lottery_id)
        .fetch_one(&pool)
        .await?;
    assert_eq!(status.0.as_deref(), Some("drawn"));
    assert!(!repo::enter_lottery(&pool, lottery_id, 700_104).await?);

    sqlx::query("DELETE FROM lottery_entries WHERE lottery_id IN (SELECT id FROM lotteries WHERE group_id=$1)").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM lottery_winners WHERE lottery_id IN (SELECT id FROM lotteries WHERE group_id=$1)").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM lotteries WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM groups WHERE id=$1").bind(gid).execute(&pool).await?;
    Ok(())
}

#[tokio::test]
async fn auction_bid_refund_and_finish() -> anyhow::Result<()> {
    let Some(url) = database_url() else {
        return Ok(());
    };
    let pool = lg_db::connect(&url).await?;
    migrate(&pool).await?;

    let gid: i64 = -900_000_030;
    sqlx::query("DELETE FROM auction_bids WHERE auction_id IN (SELECT id FROM auctions WHERE group_id=$1)").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM auctions WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM points_transactions WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM members WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM groups WHERE id=$1").bind(gid).execute(&pool).await?;

    repo::ensure_group(&pool, gid, "竞拍群", "auc", "supergroup").await?;
    for uid in [800_001_i64, 800_002] {
        sqlx::query("INSERT INTO members (group_id, user_id, points) VALUES ($1,$2,100)")
            .bind(gid)
            .bind(uid)
            .execute(&pool)
            .await?;
    }
    let auction_id = repo::create_auction(&pool, gid, 800_000, "稀有框", "稀有框", 10, 5, 10).await?;

    assert_eq!(repo::place_bid(&pool, auction_id, 800_001, 10).await?, Ok(10));
    assert_eq!(repo::member_points(&pool, gid, 800_001).await?, 90);
    assert!(repo::place_bid(&pool, auction_id, 800_001, 12).await?.is_err());
    assert_eq!(repo::place_bid(&pool, auction_id, 800_002, 15).await?, Ok(15));
    assert_eq!(repo::member_points(&pool, gid, 800_001).await?, 100);
    assert_eq!(repo::member_points(&pool, gid, 800_002).await?, 85);

    assert_eq!(repo::finish_auction(&pool, auction_id).await?, Some(800_002));
    assert_eq!(repo::finish_auction(&pool, auction_id).await?, None);

    sqlx::query("DELETE FROM auction_bids WHERE auction_id IN (SELECT id FROM auctions WHERE group_id=$1)").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM auctions WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM points_transactions WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM members WHERE group_id=$1").bind(gid).execute(&pool).await?;
    sqlx::query("DELETE FROM groups WHERE id=$1").bind(gid).execute(&pool).await?;
    Ok(())
}
