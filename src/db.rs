use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions, SqliteJournalMode, SqliteSynchronous};
use sqlx::{Pool, Sqlite};
use std::str::FromStr;
use std::time::Duration;

pub type DbPool = Pool<Sqlite>;

pub async fn init_pool(cfg: &crate::config::Config) -> anyhow::Result<DbPool> {
    let url = cfg.resolve_db_url();
    let opts = SqliteConnectOptions::from_str(&url)?
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(Duration::from_millis(5000))
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .acquire_timeout(Duration::from_secs(10))
        .connect_with(opts)
        .await?;
    Ok(pool)
}

/// 与 Python 版 `_upgrade_sqlite_schema` 对齐：只加缺失列，幂等。
pub async fn upgrade_schema(pool: &DbPool) -> anyhow::Result<()> {
    let columns: &[(&str, &[(&str, &str)])] = &[
        ("keywords", &[("reply_text", "TEXT DEFAULT ''")]),
        ("members", &[
            ("is_member", "BOOLEAN DEFAULT 1"),
            ("mute_on_rejoin", "BOOLEAN DEFAULT 0"),
            ("verification_restricted", "BOOLEAN DEFAULT 0"),
        ]),
        ("warnings", &[
            ("action", "TEXT DEFAULT 'warn'"),
            ("code", "TEXT DEFAULT ''"),
            ("content", "TEXT DEFAULT ''"),
            ("source", "TEXT DEFAULT ''"),
            ("review_status", "TEXT DEFAULT ''"),
            ("review_note", "TEXT DEFAULT ''"),
            ("reviewed_by", "BIGINT"),
            ("reviewed_at", "DATETIME"),
        ]),
        ("verifications", &[
            ("failed_attempts", "INTEGER DEFAULT 0"),
            ("message_chat_id", "BIGINT"),
            ("webapp_expected_hash", "VARCHAR(128)"),
            ("webapp_data", "TEXT"),
            ("webapp_gap_x", "INTEGER"),
        ]),
        ("console_users", &[
            ("token_value", "VARCHAR(128)"),
            ("token_expires_at", "DATETIME"),
            ("balance_cents", "INTEGER NOT NULL DEFAULT 0"),
            ("ai_text_daily_quota", "INTEGER"),
            ("ai_image_daily_quota", "INTEGER"),
        ]),
        ("ai_providers", &[
            ("owner_user_id", "INTEGER"),
            ("vision_model", "VARCHAR(128) DEFAULT ''"),
            ("api_mode", "VARCHAR(16) DEFAULT 'chat'"),
            ("vision_api_mode", "VARCHAR(16) DEFAULT 'chat'"),
        ]),
        ("ai_usage", &[
            ("text_requests", "INTEGER DEFAULT 0"),
            ("image_requests", "INTEGER DEFAULT 0"),
        ]),
        ("global_blacklist", &[("owner_user_id", "INTEGER")]),
        ("reports", &[
            ("review_status", "TEXT DEFAULT 'pending'"),
            ("reviewed_by", "BIGINT"),
            ("reviewed_at", "DATETIME"),
            ("review_note", "VARCHAR(512) DEFAULT ''"),
        ]),
        ("groups", &[
            ("auto_delete_messages", "BOOLEAN DEFAULT 1"),
            ("ai_provider_id", "INTEGER"),
            ("verification_mode", "VARCHAR(16) DEFAULT 'image'"),
            ("verification_webapp_url", "VARCHAR(512) DEFAULT ''"),
        ]),
        ("payment_orders", &[
            ("fee_cents", "INTEGER NOT NULL DEFAULT 0"),
            ("channel_id", "INTEGER"),
            ("charge_cents", "INTEGER NOT NULL DEFAULT 0"),
            ("charge_currency", "VARCHAR(8) DEFAULT 'CNY'"),
            ("expires_at", "DATETIME"),
        ]),
        ("auctions", &[
            ("code", "VARCHAR(12)"),
            ("description", "VARCHAR(500) DEFAULT ''"),
            ("auction_type", "VARCHAR(8) DEFAULT 'points'"),
            ("entry_fee", "INTEGER DEFAULT 0"),
            ("extend_minutes", "INTEGER DEFAULT 1"),
        ]),
        ("lotteries", &[
            ("participation_type", "VARCHAR(16) DEFAULT 'none'"),
            ("participation_value", "VARCHAR(255) DEFAULT ''"),
            ("draw_type", "VARCHAR(16) DEFAULT 'time'"),
            ("draw_participant_count", "INTEGER"),
            ("claim_contact", "VARCHAR(255) DEFAULT ''"),
            ("hidden_at", "DATETIME"),
        ]),
    ];

    for (table, additions) in columns {
        let existing: Vec<(String,)> = sqlx::query_as(
            &format!("SELECT name FROM pragma_table_info('{}')", table),
        )
        .fetch_all(pool)
        .await
        .unwrap_or_default();
        let have: std::collections::HashSet<String> =
            existing.into_iter().map(|r| r.0).collect();
        for (name, ddl) in *additions {
            if !have.contains(*name) {
                let sql = format!("ALTER TABLE {} ADD COLUMN {} {}", table, name, ddl);
                if let Err(e) = sqlx::query(&sql).execute(pool).await {
                    let msg = e.to_string().to_lowercase();
                    if !msg.contains("duplicate column") {
                        return Err(e.into());
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn utcnow_naive() -> chrono::NaiveDateTime {
    chrono::Utc::now().naive_utc()
}

pub fn day_key() -> String {
    utcnow_naive().format("%Y-%m-%d").to_string()
}
