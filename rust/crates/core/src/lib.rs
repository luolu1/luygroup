//! Shared configuration, errors and time helpers.
#![deny(unsafe_code)]

pub mod captcha;
pub mod config;
pub mod detect;
pub mod error;
pub mod hash;
pub mod payment;
pub mod session;
pub mod time;

pub use config::{
    AppConfig, BotConfig, DatabaseConfig, DefaultsConfig, EpayConfig, PaymentsConfig, WebConfig,
};
pub use error::{AppError, AppResult};
pub use time::{day_key, now};
