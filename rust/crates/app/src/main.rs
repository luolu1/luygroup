//! luygroup Rust entrypoint: configuration, PostgreSQL pool, migrations and a
//! health/status surface. The Telegram bot and web panel are mounted here as
//! their phases land.

mod server;

use anyhow::{Context, Result};
use lg_core::AppConfig;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();
    let config = AppConfig::load().context("load configuration")?;
    let pool = lg_db::connect(config.database_url()).await?;
    lg_db::migrate(&pool).await?;
    tracing::info!(database = %redact(config.database_url()), "PostgreSQL ready");

    let bind_address = config.bind_address();
    let app = server::router(pool.clone(), config.clone());
    let listener = tokio::net::TcpListener::bind(&bind_address)
        .await
        .with_context(|| format!("bind {bind_address}"))?;
    tracing::info!(%bind_address, "luygroup rust listening");

    // Bot polling is opt-in so the Rust build can run beside the Python bot
    // without both polling the same token. Set RUN_BOT=1 only after the
    // Python bot is stopped.
    if std::env::var("RUN_BOT").is_ok_and(|value| value == "1") {
        let token = config.bot.token.clone();
        let bot_pool = pool.clone();
        let secret = config.web.secret_key.clone();
        let admin_ids = config.bot.admin_ids.clone();
        let base_url = config.web.base_url.clone();
        tokio::spawn(async move {
            if let Err(error) = lg_bot::run(token, bot_pool, secret, admin_ids, base_url).await {
                tracing::error!(%error, "telegram bot stopped");
            }
        });
        tracing::info!("telegram bot polling enabled");
    }

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("serve")?;
    Ok(())
}

fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info,sqlx=warn".into());
    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .init();
}

/// Hide the password component of a database URL before logging.
fn redact(url: &str) -> String {
    match url.split_once("://") {
        Some((scheme, rest)) => match rest.split_once('@') {
            Some((_creds, host)) => format!("{scheme}://***@{host}"),
            None => url.to_owned(),
        },
        None => "<unparsed>".to_owned(),
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "failed to install Ctrl-C handler");
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => tracing::error!(%error, "failed to install SIGTERM handler"),
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}

