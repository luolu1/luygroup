//! Auto-generated row structs mapping the 42 PostgreSQL tables.
//! Regenerate from `app/models.py`; keep `sqlx::FromRow` field names in sync with columns.
#![allow(clippy::struct_field_names)]

use serde::{Deserialize, Serialize};

/// `account_ledger_entries`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AccountLedgerEntries {
    pub id: i32,
    pub user_id: i32,
    pub order_id: Option<i32>,
    pub kind: Option<String>,
    pub amount_cents: i32,
    pub balance_after_cents: i32,
    pub description: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `admin_logs`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AdminLogs {
    pub id: i32,
    pub group_id: Option<i64>,
    pub admin_id: Option<i64>,
    pub action: Option<String>,
    pub target_id: Option<i64>,
    pub detail: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `admins`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Admins {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub role: Option<String>,
    pub permissions: Option<String>,
    pub added_by: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `ai_events`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AiEvents {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub kind: Option<String>,
    pub provider: Option<String>,
    pub prompt: Option<String>,
    pub result: Option<String>,
    pub hit: Option<bool>,
    pub latency_ms: Option<i32>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `ai_providers`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AiProviders {
    pub id: i32,
    pub owner_user_id: Option<i32>,
    pub name: Option<String>,
    pub label: Option<String>,
    pub base_url: Option<String>,
    pub api_key: Option<String>,
    pub model: Option<String>,
    pub vision_model: Option<String>,
    pub api_mode: Option<String>,
    pub vision_api_mode: Option<String>,
    pub priority: Option<i32>,
    pub enabled: Option<bool>,
    pub builtin: Option<bool>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `ai_usage`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AiUsage {
    pub id: i32,
    pub group_id: Option<i64>,
    pub day: Option<String>,
    pub requests: Option<i32>,
    pub text_requests: Option<i32>,
    pub image_requests: Option<i32>,
    pub samples: Option<i32>,
    pub hits: Option<i32>,
}

/// `auction_bids`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AuctionBids {
    pub id: i32,
    pub auction_id: Option<i32>,
    pub user_id: Option<i64>,
    pub amount: Option<i32>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `auction_reminders`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AuctionReminders {
    pub id: i32,
    pub auction_id: i32,
    pub ends_at: chrono::NaiveDateTime,
    pub window: i32,
    pub status: String,
    pub claimed_at: chrono::NaiveDateTime,
    pub sent_at: Option<chrono::NaiveDateTime>,
    pub message_id: Option<i64>,
    pub last_error: String,
}

/// `auctions`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Auctions {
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
    pub ends_at: Option<chrono::NaiveDateTime>,
    pub created_at: chrono::NaiveDateTime,
}

/// `console_group_access`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ConsoleGroupAccess {
    pub id: i32,
    pub user_id: Option<i32>,
    pub group_id: Option<i64>,
    pub role: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `console_users`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ConsoleUsers {
    pub id: i32,
    pub telegram_id: Option<i64>,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub token_hash: String,
    pub token_value: Option<String>,
    pub token_expires_at: Option<chrono::NaiveDateTime>,
    pub role: Option<String>,
    pub is_active: Option<bool>,
    pub balance_cents: i32,
    pub ai_text_daily_quota: Option<i32>,
    pub ai_image_daily_quota: Option<i32>,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub last_login_at: Option<chrono::NaiveDateTime>,
}

/// `cross_links`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CrossLinks {
    pub id: i32,
    pub group_id: Option<i64>,
    pub linked_group_id: Option<i64>,
    pub created_by: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `daily_checkins`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DailyCheckins {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub day: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `global_blacklist`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct GlobalBlacklist {
    pub id: i32,
    pub user_id: Option<i64>,
    pub owner_user_id: Option<i32>,
    pub reason: Option<String>,
    pub added_by: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `group_daily_stats`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct GroupDailyStats {
    pub id: i32,
    pub group_id: Option<i64>,
    pub day: Option<String>,
    pub messages: Option<i32>,
    pub joins: Option<i32>,
    pub leaves: Option<i32>,
    pub warns: Option<i32>,
    pub bans: Option<i32>,
    pub deletes: Option<i32>,
    pub ai_requests: Option<i32>,
    pub ai_hits: Option<i32>,
}

/// `groups`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Groups {
    pub id: i64,
    pub title: Option<String>,
    pub username: Option<String>,
    pub chat_type: Option<String>,
    pub is_active: Option<bool>,
    pub owner_id: Option<i64>,
    pub member_count: Option<i32>,
    pub message_count: Option<i32>,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub updated_at: Option<chrono::NaiveDateTime>,
    pub anti_ad_enabled: Option<bool>,
    pub anti_spam_enabled: Option<bool>,
    pub block_forwarded: Option<bool>,
    pub max_message_length: Option<i32>,
    pub allowed_domains: Option<String>,
    pub ad_keywords: Option<String>,
    pub warn_limit: Option<i32>,
    pub warn_action: Option<String>,
    pub mute_minutes: Option<i32>,
    pub flood_limit: Option<i32>,
    pub flood_window: Option<i32>,
    pub flood_action: Option<String>,
    pub ai_ad_enabled: Option<bool>,
    pub ai_assistant_enabled: Option<bool>,
    pub ai_chat_enabled: Option<bool>,
    pub ai_daily_quota: Option<i32>,
    pub sample_daily_quota: Option<i32>,
    pub ai_provider_id: Option<i32>,
    pub verify_enabled: Option<bool>,
    pub verify_timeout: Option<i32>,
    pub require_username: Option<bool>,
    pub bio_block_keywords: Option<String>,
    pub invite_redemption: Option<bool>,
    pub verification_mode: Option<String>,
    pub verification_webapp_url: Option<String>,
    pub welcome_enabled: Option<bool>,
    pub welcome_text: Option<String>,
    pub rules_text: Option<String>,
    pub log_channel_id: Option<i64>,
    pub delete_command_messages: Option<bool>,
    pub auto_delete_messages: Option<bool>,
    pub crossban_enabled: Option<bool>,
    pub crossban_mode: Option<String>,
    pub report_enabled: Option<bool>,
    pub report_receive: Option<bool>,
    pub report_chat_id: Option<i64>,
    pub points_enabled: Option<bool>,
    pub points_per_message: Option<i32>,
    pub points_cooldown: Option<i32>,
    pub daily_bonus: Option<i32>,
    pub points_name: Option<String>,
}

/// `invite_codes`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct InviteCodes {
    pub id: i32,
    pub group_id: Option<i64>,
    pub code: Option<String>,
    pub link: Option<String>,
    pub created_by: Option<i64>,
    pub uses: Option<i32>,
    pub max_uses: Option<i32>,
    pub expires_at: Option<chrono::NaiveDateTime>,
    pub active: Option<bool>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `keyword_hits`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct KeywordHits {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub keyword: Option<String>,
    pub content: Option<String>,
    pub action: Option<String>,
    pub source: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `keywords`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Keywords {
    pub id: i32,
    pub group_id: Option<i64>,
    pub pattern: Option<String>,
    pub is_regex: Option<bool>,
    pub action: Option<String>,
    pub reply_text: Option<String>,
    pub note: Option<String>,
    pub enabled: Option<bool>,
    pub created_by: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `lotteries`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Lotteries {
    pub id: i32,
    pub group_id: Option<i64>,
    pub creator_id: Option<i64>,
    pub title: Option<String>,
    pub prize: Option<String>,
    pub entry_fee: Option<i32>,
    pub winners_count: Option<i32>,
    pub participation_type: Option<String>,
    pub participation_value: Option<String>,
    pub draw_type: Option<String>,
    pub draw_participant_count: Option<i32>,
    pub claim_contact: Option<String>,
    pub status: Option<String>,
    pub message_id: Option<i64>,
    pub ends_at: Option<chrono::NaiveDateTime>,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub hidden_at: Option<chrono::NaiveDateTime>,
}

/// `lottery_entries`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LotteryEntries {
    pub id: i32,
    pub lottery_id: Option<i32>,
    pub user_id: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `lottery_qualifications`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LotteryQualifications {
    pub id: i32,
    pub lottery_id: Option<i32>,
    pub user_id: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `lottery_winners`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LotteryWinners {
    pub id: i32,
    pub lottery_id: Option<i32>,
    pub user_id: Option<i64>,
    pub drawn_at: Option<chrono::NaiveDateTime>,
}

/// `member_daily_stats`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct MemberDailyStats {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub day: Option<String>,
    pub messages: Option<i32>,
}

/// `members`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Members {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub username: Option<String>,
    pub first_name: Option<String>,
    pub is_member: Option<bool>,
    pub is_verified: Option<bool>,
    pub is_banned: Option<bool>,
    pub is_muted: Option<bool>,
    pub muted_until: Option<chrono::NaiveDateTime>,
    pub mute_on_rejoin: Option<bool>,
    pub verification_restricted: Option<bool>,
    pub message_count: Option<i32>,
    pub points: Option<i32>,
    pub last_points_at: Option<chrono::NaiveDateTime>,
    pub joined_at: Option<chrono::NaiveDateTime>,
    pub last_seen: Option<chrono::NaiveDateTime>,
}

/// `payment_channels`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PaymentChannels {
    pub id: i32,
    pub name: Option<String>,
    pub icon: Option<String>,
    pub channel_type: Option<String>,
    pub pay_type: Option<String>,
    pub interact_type: Option<String>,
    pub sort_weight: Option<i32>,
    pub fee_percent: Option<i32>,
    pub fee_fixed_cents: Option<i32>,
    pub enabled: Option<bool>,
    pub version: Option<String>,
    pub gateway: Option<String>,
    pub merchant_id: Option<String>,
    pub merchant_key: Option<String>,
    pub notify_url: Option<String>,
    pub return_url: Option<String>,
    pub currency: Option<String>,
    pub rate_base: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub updated_at: Option<chrono::NaiveDateTime>,
}

/// `payment_orders`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PaymentOrders {
    pub id: i32,
    pub order_no: String,
    pub user_id: i32,
    pub provider: Option<String>,
    pub purpose: Option<String>,
    pub amount_cents: i32,
    pub currency: Option<String>,
    pub status: Option<String>,
    pub trade_no: Option<String>,
    pub pay_url: Option<String>,
    pub pay_type: Option<String>,
    pub last_error: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub updated_at: Option<chrono::NaiveDateTime>,
    pub paid_at: Option<chrono::NaiveDateTime>,
    pub expires_at: Option<chrono::NaiveDateTime>,
    pub fee_cents: i32,
    pub channel_id: Option<i32>,
    pub charge_cents: i32,
    pub charge_currency: Option<String>,
}

/// `pending_actions`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PendingActions {
    pub id: i32,
    pub action_type: String,
    pub group_id: i64,
    pub user_id: Option<i64>,
    pub target_id: Option<i32>,
    pub payload: Option<String>,
    pub attempts: i32,
    pub last_attempt_at: Option<chrono::NaiveDateTime>,
    pub last_error: Option<String>,
    pub created_at: chrono::NaiveDateTime,
}

/// `points_transactions`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PointsTransactions {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub amount: Option<i32>,
    pub balance_after: Option<i32>,
    pub reason: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `red_packet_claims`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct RedPacketClaims {
    pub id: i32,
    pub red_packet_id: Option<i32>,
    pub user_id: Option<i64>,
    pub amount: Option<i32>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `red_packets`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct RedPackets {
    pub id: i32,
    pub group_id: Option<i64>,
    pub sender_id: Option<i64>,
    pub total: Option<i32>,
    pub count: Option<i32>,
    pub remaining_amount: Option<i32>,
    pub remaining_count: Option<i32>,
    pub note: Option<String>,
    pub status: Option<String>,
    pub message_id: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub expires_at: Option<chrono::NaiveDateTime>,
}

/// `report_links`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ReportLinks {
    pub id: i32,
    pub group_id: Option<i64>,
    pub subscriber_id: Option<i64>,
    pub created_by: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `reports`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Reports {
    pub id: i32,
    pub group_id: Option<i64>,
    pub reporter_id: Option<i64>,
    pub target_user_id: Option<i64>,
    pub reason: Option<String>,
    pub excerpt: Option<String>,
    pub review_status: Option<String>,
    pub reviewed_by: Option<i64>,
    pub reviewed_at: Option<chrono::NaiveDateTime>,
    pub review_note: Option<String>,
    pub message_id: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `required_channels`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct RequiredChannels {
    pub id: i32,
    pub group_id: Option<i64>,
    pub channel_id: Option<i64>,
    pub title: Option<String>,
    pub username: Option<String>,
    pub invite_link: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `shop_items`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ShopItems {
    pub id: i32,
    pub group_id: Option<i64>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub cost: Option<i32>,
    pub stock: Option<i32>,
    pub reward_type: Option<String>,
    pub reward_text: Option<String>,
    pub enabled: Option<bool>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `shop_orders`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ShopOrders {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub item_id: Option<i32>,
    pub cost: Option<i32>,
    pub status: Option<String>,
    pub detail: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `subscription_plans`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SubscriptionPlans {
    pub id: i32,
    pub name: Option<String>,
    pub label: Option<String>,
    pub features: Option<String>,
    pub group_limit: Option<i32>,
    pub ai_daily_quota: Option<i32>,
    pub sample_daily_quota: Option<i32>,
    pub enabled: Option<bool>,
}

/// `subscriptions`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Subscriptions {
    pub id: i32,
    pub user_id: Option<i32>,
    pub plan_id: Option<i32>,
    pub status: Option<String>,
    pub starts_at: Option<chrono::NaiveDateTime>,
    pub expires_at: Option<chrono::NaiveDateTime>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `user_notification_preferences`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserNotificationPreferences {
    pub id: i32,
    pub telegram_id: i64,
    pub lottery_enabled: Option<bool>,
    pub auction_enabled: Option<bool>,
    pub updated_at: Option<chrono::NaiveDateTime>,
}

/// `verifications`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Verifications {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub token: Option<String>,
    pub status: Option<String>,
    pub message_id: Option<i64>,
    pub message_chat_id: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub passed_at: Option<chrono::NaiveDateTime>,
    pub failed_attempts: Option<i32>,
    pub webapp_expected_hash: Option<String>,
    pub webapp_data: Option<String>,
    pub webapp_gap_x: Option<i32>,
}

/// `warnings`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Warnings {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub admin_id: Option<i64>,
    pub code: Option<String>,
    pub reason: Option<String>,
    pub content: Option<String>,
    pub source: Option<String>,
    pub action: Option<String>,
    pub review_status: Option<String>,
    pub review_note: Option<String>,
    pub reviewed_by: Option<i64>,
    pub reviewed_at: Option<chrono::NaiveDateTime>,
    pub active: Option<bool>,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub expires_at: Option<chrono::NaiveDateTime>,
}

/// `whitelist`
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Whitelist {
    pub id: i32,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub note: Option<String>,
    pub added_by: Option<i64>,
    pub created_at: Option<chrono::NaiveDateTime>,
}
