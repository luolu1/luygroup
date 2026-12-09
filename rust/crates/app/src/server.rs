//! Axum router for the health/status surface of the Rust rewrite.

use std::time::Duration;

use axum::{
    Json, Router, extract::State, http, http::StatusCode, response::IntoResponse, routing::get,
};
use lg_db::PgPool;
use serde::Serialize;
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};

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

async fn health(State(pool): State<PgPool>) -> impl IntoResponse {
    let ok = sqlx::query("SELECT 1").fetch_one(&pool).await.is_ok();
    let status = if ok { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE };
    (status, Json(HealthResponse { ok, database: if ok { "ok" } else { "error" } }))
}

async fn status() -> impl IntoResponse {
    Json(StatusResponse {
        service: "luygroup-rust",
        phase: "p0-skeleton",
        database: "postgresql",
    })
}

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/healthz", get(health))
        .route("/api/rust/status", get(status))
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::with_status_code(
            http::StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(10),
        ))
        .with_state(pool)
}
