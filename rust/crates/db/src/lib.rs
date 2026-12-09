//! PostgreSQL access layer: connection pool, migrations and row models.
#![deny(unsafe_code)]

pub mod models;
pub mod repo;

use anyhow::{Context, Result};
use sqlx::postgres::PgPoolOptions;
pub use sqlx::postgres::PgPool;

/// Open a PostgreSQL connection pool.
pub async fn connect(database_url: &str) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(database_url)
        .await
        .context("connect to PostgreSQL")?;
    Ok(pool)
}

/// Apply embedded SQL migrations (idempotent).
pub async fn migrate(pool: &PgPool) -> Result<()> {
    sqlx::migrate!("../../migrations")
        .run(pool)
        .await
        .context("run PostgreSQL migrations")?;
    Ok(())
}
