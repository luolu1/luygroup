mod config;
mod db;
mod models;
mod bot;
mod web;
mod services;

use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cfg = Arc::new(config::Config::load()?);
    let pool = db::init_pool(&cfg).await?;
    db::upgrade_schema(&pool).await?;

    let mode = std::env::var("GROUPGUARD_MODE").unwrap_or_else(|_| "all".into());
    match mode.as_str() {
        "bot" => bot::run(cfg, pool).await,
        "web" => web::run(cfg, pool).await,
        _ => {
            let (r1, r2) = tokio::join!(
                tokio::spawn({ let cfg = cfg.clone(); let pool = pool.clone(); async move { bot::run(cfg, pool).await } }),
                tokio::spawn({ let cfg = cfg.clone(); let pool = pool.clone(); async move { web::run(cfg, pool).await } }),
            );
            let _ = (r1?, r2?);
            Ok(())
        }
    }
}
