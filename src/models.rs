use chrono::NaiveDateTime;
use sqlx::FromRow;

pub type DbResult<T> = Result<T, sqlx::Error>;

#[derive(Debug, Clone, FromRow)]
pub struct Group {
    pub id: i64,
    pub title: String,
    pub username: String,
    pub chat_type: String,
    pub is_active: bool,
    pub owner_id: Option<i64>,
    pub member_count: i32,
    pub message_count: i32,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub anti_ad_enabled: bool,
    pub anti_spam_enabled: bool,
    pub block_forwarded: bool,
    pub max_message_length: i32,
    pub allowed_domains: String,
    pub ad_keywords: String,
    pub warn_limit: i32,
    pub warn_action: String,
    pub mute_minutes: i32,
    pub flood_limit: i32,
    pub flood_window: i32,
    pub flood_action: String,
    pub ai_ad_enabled: bool,
    pub ai_assistant_enabled: bool,
    pub ai_chat_enabled: bool,
    pub ai_daily_quota: i32,
    pub sample_daily_quota: i32,
    pub ai_provider_id: Option<i32>,
    pub verify_enabled: bool,
    pub verify_timeout: i32,
    pub require_username: bool,
    pub bio_block_keywords: String,
    pub invite_redemption: bool,
    pub verification_mode: String,
    pub verification_webapp_url: String,
    pub welcome_enabled: bool,
    pub welcome_text: String,
    pub rules_text: String,
    pub log_channel_id: Option<i64>,
    pub delete_command_messages: bool,
    pub auto_delete_messages: bool,
    pub crossban_enabled: bool,
    pub crossban_mode: String,
    pub report_enabled: bool,
    pub report_receive: bool,
    pub report_chat_id: Option<i64>,
    pub points_enabled: bool,
    pub points_per_message: i32,
    pub points_cooldown: i32,
    pub daily_bonus: i32,
    pub points_name: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct ConsoleUser {
    pub id: i32,
    pub telegram_id: Option<i64>,
    pub username: String,
    pub display_name: String,
    pub token_hash: String,
    pub token_value: Option<String>,
    pub token_expires_at: Option<NaiveDateTime>,
    pub role: String,
    pub is_active: bool,
    pub balance_cents: i32,
    pub ai_text_daily_quota: Option<i32>,
    pub ai_image_daily_quota: Option<i32>,
    pub created_at: Option<NaiveDateTime>,
    pub last_login_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Verification {
    pub id: i32,
    pub group_id: i64,
    pub user_id: i64,
    pub token: String,
    pub status: String,
    pub message_id: Option<i64>,
    pub message_chat_id: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
    pub passed_at: Option<NaiveDateTime>,
    pub failed_attempts: Option<i32>,
    pub webapp_expected_hash: Option<String>,
    pub webapp_data: Option<String>,
    pub webapp_gap_x: Option<i32>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Member {
    pub id: i32,
    pub group_id: i64,
    pub user_id: i64,
    pub username: String,
    pub first_name: String,
    pub is_member: bool,
    pub is_verified: bool,
    pub is_banned: bool,
    pub is_muted: bool,
    pub muted_until: Option<NaiveDateTime>,
    pub mute_on_rejoin: bool,
    pub verification_restricted: bool,
    pub message_count: i32,
    pub points: i32,
    pub last_points_at: Option<NaiveDateTime>,
    pub joined_at: Option<NaiveDateTime>,
    pub last_seen: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct RequiredChannel {
    pub id: i32,
    pub group_id: i64,
    pub channel_id: i64,
    pub title: String,
    pub username: String,
    pub invite_link: String,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Warning {
    pub id: i32,
    pub group_id: i64,
    pub user_id: i64,
    pub admin_id: Option<i64>,
    pub code: String,
    pub reason: String,
    pub content: String,
    pub source: String,
    pub action: String,
    pub review_status: String,
    pub review_note: String,
    pub reviewed_by: Option<i64>,
    pub reviewed_at: Option<NaiveDateTime>,
    pub active: bool,
    pub created_at: Option<NaiveDateTime>,
    pub expires_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Whitelist {
    pub id: i32,
    pub group_id: i64,
    pub user_id: i64,
    pub note: String,
    pub added_by: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct GlobalBlacklist {
    pub id: i32,
    pub user_id: i64,
    pub owner_user_id: Option<i32>,
    pub reason: String,
    pub added_by: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Keyword {
    pub id: i32,
    pub group_id: i64,
    pub pattern: String,
    pub is_regex: bool,
    pub action: String,
    pub reply_text: String,
    pub note: String,
    pub enabled: bool,
    pub created_by: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct AdminLog {
    pub id: i32,
    pub group_id: i64,
    pub admin_id: Option<i64>,
    pub action: String,
    pub target_id: Option<i64>,
    pub detail: String,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Admin {
    pub id: i32,
    pub group_id: i64,
    pub user_id: i64,
    pub role: String,
    pub permissions: String,
    pub added_by: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct AIProvider {
    pub id: i32,
    pub owner_user_id: Option<i32>,
    pub name: String,
    pub label: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub vision_model: String,
    pub api_mode: String,
    pub vision_api_mode: String,
    pub priority: i32,
    pub enabled: bool,
    pub builtin: bool,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct AIUsage {
    pub id: i32,
    pub group_id: i64,
    pub day: String,
    pub requests: Option<i32>,
    pub text_requests: Option<i32>,
    pub image_requests: Option<i32>,
    pub samples: Option<i32>,
    pub hits: Option<i32>,
}

#[derive(Debug, Clone, FromRow)]
pub struct AIEvent {
    pub id: i32,
    pub group_id: i64,
    pub user_id: Option<i64>,
    pub kind: String,
    pub provider: String,
    pub prompt: String,
    pub result: String,
    pub hit: bool,
    pub latency_ms: i32,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct PointsTransaction {
    pub id: i32,
    pub group_id: i64,
    pub user_id: i64,
    pub amount: i32,
    pub balance_after: Option<i32>,
    pub reason: String,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ShopItem {
    pub id: i32,
    pub group_id: Option<i64>,
    pub name: String,
    pub description: String,
    pub cost: i32,
    pub stock: i32,
    pub reward_type: String,
    pub reward_text: String,
    pub enabled: bool,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ShopOrder {
    pub id: i32,
    pub group_id: i64,
    pub user_id: i64,
    pub item_id: i32,
    pub cost: i32,
    pub status: String,
    pub detail: String,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct RedPacket {
    pub id: i32,
    pub group_id: i64,
    pub sender_id: i64,
    pub total: i32,
    pub count: i32,
    pub remaining_amount: i32,
    pub remaining_count: i32,
    pub note: String,
    pub status: String,
    pub message_id: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
    pub expires_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct RedPacketClaim {
    pub id: i32,
    pub red_packet_id: i32,
    pub user_id: i64,
    pub amount: i32,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Lottery {
    pub id: i32,
    pub group_id: i64,
    pub creator_id: i64,
    pub title: String,
    pub prize: String,
    pub entry_fee: i32,
    pub winners_count: i32,
    pub participation_type: String,
    pub participation_value: String,
    pub draw_type: String,
    pub draw_participant_count: Option<i32>,
    pub claim_contact: String,
    pub status: String,
    pub message_id: Option<i64>,
    pub ends_at: Option<NaiveDateTime>,
    pub created_at: Option<NaiveDateTime>,
    pub hidden_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct LotteryEntry {
    pub id: i32,
    pub lottery_id: i32,
    pub user_id: i64,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct LotteryWinner {
    pub id: i32,
    pub lottery_id: i32,
    pub user_id: i64,
    pub drawn_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Auction {
    pub id: i32,
    pub code: Option<String>,
    pub group_id: i64,
    pub creator_id: i64,
    pub item: String,
    pub description: String,
    pub auction_type: String,
    pub entry_fee: i32,
    pub start_price: i32,
    pub step: i32,
    pub extend_minutes: i32,
    pub hammer_interval: i32,
    pub current_price: i32,
    pub current_bidder: Option<i64>,
    pub status: String,
    pub message_id: Option<i64>,
    pub ends_at: Option<NaiveDateTime>,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct AuctionBid {
    pub id: i32,
    pub auction_id: i32,
    pub user_id: i64,
    pub amount: i32,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct AuctionReminder {
    pub id: i32,
    pub auction_id: i32,
    pub ends_at: NaiveDateTime,
    pub window: i32,
    pub status: String,
    pub claimed_at: NaiveDateTime,
    pub sent_at: Option<NaiveDateTime>,
    pub message_id: Option<i64>,
    pub last_error: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct GroupDailyStat {
    pub id: i32,
    pub group_id: i64,
    pub day: String,
    pub messages: i32,
    pub joins: i32,
    pub leaves: i32,
    pub warns: i32,
    pub bans: i32,
    pub deletes: i32,
    pub ai_requests: i32,
    pub ai_hits: i32,
}

#[derive(Debug, Clone, FromRow)]
pub struct InviteCode {
    pub id: i32,
    pub group_id: i64,
    pub code: String,
    pub link: String,
    pub created_by: Option<i64>,
    pub uses: i32,
    pub max_uses: i32,
    pub expires_at: Option<NaiveDateTime>,
    pub active: bool,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ConsoleGroupAccess {
    pub id: i32,
    pub user_id: i32,
    pub group_id: i64,
    pub role: String,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Subscription {
    pub id: i32,
    pub user_id: i32,
    pub plan_id: i32,
    pub status: String,
    pub starts_at: Option<NaiveDateTime>,
    pub expires_at: Option<NaiveDateTime>,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct SubscriptionPlan {
    pub id: i32,
    pub name: String,
    pub label: String,
    pub features: String,
    pub group_limit: i32,
    pub ai_daily_quota: i32,
    pub sample_daily_quota: i32,
    pub enabled: bool,
}

#[derive(Debug, Clone, FromRow)]
pub struct PaymentOrder {
    pub id: i32,
    pub order_no: String,
    pub user_id: i32,
    pub provider: String,
    pub purpose: String,
    pub amount_cents: i32,
    pub currency: String,
    pub status: String,
    pub trade_no: String,
    pub pay_url: String,
    pub pay_type: String,
    pub last_error: String,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub paid_at: Option<NaiveDateTime>,
    pub expires_at: Option<NaiveDateTime>,
    pub fee_cents: i32,
    pub channel_id: Option<i32>,
    pub charge_cents: i32,
    pub charge_currency: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct CrossLink {
    pub id: i32,
    pub group_id: i64,
    pub linked_group_id: i64,
    pub created_by: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ReportLink {
    pub id: i32,
    pub group_id: i64,
    pub subscriber_id: i64,
    pub created_by: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Report {
    pub id: i32,
    pub group_id: i64,
    pub reporter_id: i64,
    pub target_user_id: Option<i64>,
    pub reason: String,
    pub excerpt: String,
    pub review_status: String,
    pub reviewed_by: Option<i64>,
    pub reviewed_at: Option<NaiveDateTime>,
    pub review_note: String,
    pub message_id: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
}

// ---- repo 辅助函数 ----

impl Group {
    pub async fn by_id(pool: &crate::db::DbPool, id: i64) -> DbResult<Option<Self>> {
        sqlx::query_as::<_, Self>("SELECT * FROM groups WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await
    }

    pub async fn upsert_basic(
        pool: &crate::db::DbPool,
        id: i64,
        title: &str,
        username: &str,
        chat_type: &str,
    ) -> DbResult<Self> {
        let existing = Self::by_id(pool, id).await?;
        match existing {
            Some(mut g) => {
                sqlx::query("UPDATE groups SET title = ?, username = ?, updated_at = ? WHERE id = ?")
                    .bind(title)
                    .bind(username)
                    .bind(crate::db::utcnow_naive())
                    .bind(id)
                    .execute(pool)
                    .await?;
                g.title = title.to_string();
                g.username = username.to_string();
                Ok(g)
            }
            None => {
                sqlx::query(
                    "INSERT INTO groups (id, title, username, chat_type, is_active, member_count, message_count, \
                     anti_ad_enabled, anti_spam_enabled, ai_assistant_enabled, welcome_enabled, points_enabled, \
                     warn_limit, warn_action, mute_minutes, flood_limit, flood_window, flood_action, \
                     ai_daily_quota, sample_daily_quota, verification_mode, points_name, crossban_mode) \
                     VALUES (?, ?, ?, ?, 1, 0, 0, 1, 1, 1, 1, 1, 3, 'mute', 60, 8, 10, 'mute', 200, 500, 'image', '积分', 'shared')",
                )
                .bind(id)
                .bind(title)
                .bind(username)
                .bind(chat_type)
                .execute(pool)
                .await?;
                Self::by_id(pool, id).await?.map(|g| g).ok_or(sqlx::Error::RowNotFound)
            }
        }
    }
}

impl Member {
    pub async fn by_group_user(pool: &crate::db::DbPool, group_id: i64, user_id: i64) -> DbResult<Option<Self>> {
        sqlx::query_as::<_, Self>("SELECT * FROM members WHERE group_id = ? AND user_id = ?")
            .bind(group_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await
    }

    pub async fn ensure(pool: &crate::db::DbPool, group_id: i64, user_id: i64, username: &str, first_name: &str) -> DbResult<Self> {
        let now = crate::db::utcnow_naive();
        sqlx::query(
            "INSERT OR IGNORE INTO members (group_id, user_id, username, first_name, is_member, joined_at, last_seen) \
             VALUES (?, ?, ?, ?, 1, ?, ?)",
        )
        .bind(group_id)
        .bind(user_id)
        .bind(username)
        .bind(first_name)
        .bind(now)
        .bind(now)
        .execute(pool)
        .await?;
        Self::by_group_user(pool, group_id, user_id).await?.ok_or(sqlx::Error::RowNotFound)
    }
}

impl Verification {
    pub async fn by_token(pool: &crate::db::DbPool, token: &str) -> DbResult<Option<Self>> {
        sqlx::query_as::<_, Self>("SELECT * FROM verifications WHERE token = ?")
            .bind(token)
            .fetch_optional(pool)
            .await
    }
}

pub async fn add_log(pool: &crate::db::DbPool, group_id: i64, admin_id: Option<i64>, action: &str, target_id: Option<i64>, detail: &str) -> DbResult<i64> {
    let res = sqlx::query(
        "INSERT INTO admin_logs (group_id, admin_id, action, target_id, detail, created_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(group_id)
    .bind(admin_id)
    .bind(action)
    .bind(target_id)
    .bind(detail)
    .bind(crate::db::utcnow_naive())
    .execute(pool)
    .await?;
    Ok(res.last_insert_rowid())
}

pub async fn bump_stat(pool: &crate::db::DbPool, group_id: i64, field: &str) -> DbResult<()> {
    let day = crate::db::day_key();
    sqlx::query("INSERT INTO group_daily_stats (group_id, day) VALUES (?, ?) ON CONFLICT DO NOTHING")
        .bind(group_id)
        .bind(&day)
        .execute(pool)
        .await?;
    let sql = format!("UPDATE group_daily_stats SET {} = {} + 1 WHERE group_id = ? AND day = ?", field, field);
    sqlx::query(&sql).bind(group_id).bind(&day).execute(pool).await?;
    Ok(())
}
