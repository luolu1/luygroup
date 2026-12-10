//! Axum router for the health/status surface of the Rust rewrite.

use std::time::Duration;

use axum::{
    Json, Router, extract::State, http, http::StatusCode, response::IntoResponse, routing::get,
};
use lg_core::AppConfig;
use lg_db::PgPool;
use serde::Serialize;
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};

#[derive(Clone)]
pub struct WebState {
    pub pool: PgPool,
    pub config: AppConfig,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    ok: bool,
    database: &'static str,
}

#[derive(Debug, Serialize)]
struct StatusResponse {
    service: &'static str,
    phase: &'static str,
    database: &'static str,
}

async fn health(State(state): State<WebState>) -> impl IntoResponse {
    let ok = sqlx::query("SELECT 1").fetch_one(&state.pool).await.is_ok();
    let status = if ok { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE };
    (status, Json(HealthResponse { ok, database: if ok { "ok" } else { "error" } }))
}

async fn status(State(state): State<WebState>) -> impl IntoResponse {
    let _ = &state.config;
    Json(StatusResponse {
        service: "luygroup-rust",
        phase: "p0-skeleton",
        database: "postgresql",
    })
}

pub fn router(pool: PgPool, config: AppConfig) -> Router {
    let web_pool = pool.clone();
    let config_secret = config.web.secret_key.clone();
    let epay_pid = config.payments.epay.pid.clone();
    let epay_key = config.payments.epay.key.clone();
    let state = WebState { pool, config };
    let api = Router::new()
        .route("/healthz", get(health))
        .route("/api/rust/status", get(status))
        .with_state(state);
    api.merge(lg_web::router(web_pool, config_secret, epay_pid, epay_key))
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::with_status_code(
            http::StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(10),
        ))
}
