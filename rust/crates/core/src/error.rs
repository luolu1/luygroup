//! Unified domain error type for the Rust rewrite.
//!
//! Infrastructure crates (`db`, `bot`, `web`) convert their concrete errors
//! into these variants at their boundaries.

use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("not found: {0}")]
    NotFound(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("telegram error: {0}")]
    Telegram(String),

    #[error("configuration error: {0}")]
    Config(String),

    #[error("unexpected error: {0}")]
    Other(String),
}
