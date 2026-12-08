pub mod detect;

use std::sync::Arc;
use crate::config::Config;
use crate::db::DbPool;

pub async fn run_scheduler(cfg: Arc<Config>, pool: DbPool) -> anyhow::Result<()> {
    let _ = (&cfg, &pool);
    tracing::info!("scheduler stub started");
    Ok(())
}
