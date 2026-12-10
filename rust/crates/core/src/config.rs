//! Configuration loaded from `config.json` or environment.
//!
//! The file path can be overridden with `GROUPGUARD_CONFIG`. The PostgreSQL
//! connection string can be overridden with `DATABASE_URL`, which takes
//! precedence over `database.url` in the file.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub bot: BotConfig,
    #[serde(default)]
    pub web: WebConfig,
    #[serde(default)]
    pub database: DatabaseConfig,
    #[serde(default)]
    pub defaults: DefaultsConfig,
    #[serde(default)]
    pub payments: PaymentsConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BotConfig {
    pub token: String,
    #[serde(default)]
    pub admin_ids: Vec<i64>,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub proxy: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WebConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_secret")]
    pub secret_key: String,
    #[serde(default = "default_base_url")]
    pub base_url: String,
    #[serde(default = "default_session_max_age")]
    pub session_max_age: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DefaultsConfig {
    #[serde(default = "d3")]
    pub warn_limit: i32,
    #[serde(default = "s_mute")]
    pub warn_action: String,
    #[serde(default = "d60")]
    pub mute_minutes: i32,
    #[serde(default = "d8")]
    pub flood_limit: i32,
    #[serde(default = "d10")]
    pub flood_window: i32,
    #[serde(default = "s_mute")]
    pub flood_action: String,
    #[serde(default = "d200")]
    pub ai_daily_quota: i32,
    #[serde(default = "d500")]
    pub sample_daily_quota: i32,
    #[serde(default = "d1")]
    pub points_per_message: i32,
    #[serde(default = "d60")]
    pub points_cooldown: i32,
    #[serde(default = "d5")]
    pub daily_bonus: i32,
}

fn default_host() -> String {
    "0.0.0.0".to_owned()
}
fn default_port() -> u16 {
    8090
}
fn default_secret() -> String {
    "change-me".to_owned()
}
fn default_base_url() -> String {
    "http://127.0.0.1:8090".to_owned()
}
fn default_session_max_age() -> i64 {
    86_400
}
fn d1() -> i32 {
    1
}
fn d3() -> i32 {
    3
}
fn d5() -> i32 {
    5
}
fn d8() -> i32 {
    8
}
fn d10() -> i32 {
    10
}
fn d60() -> i32 {
    60
}
fn d200() -> i32 {
    200
}
fn d500() -> i32 {
    500
}
fn s_mute() -> String {
    "mute".to_owned()
}

impl Default for WebConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
            secret_key: default_secret(),
            base_url: default_base_url(),
            session_max_age: default_session_max_age(),
        }
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self { url: String::new() }
    }
}

impl Default for DefaultsConfig {
    fn default() -> Self {
        Self {
            warn_limit: d3(),
            warn_action: s_mute(),
            mute_minutes: d60(),
            flood_limit: d8(),
            flood_window: d10(),
            flood_action: s_mute(),
            ai_daily_quota: d200(),
            sample_daily_quota: d500(),
            points_per_message: d1(),
            points_cooldown: d60(),
            daily_bonus: d5(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct PaymentsConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub epay: EpayConfig,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct EpayConfig {
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub pid: String,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub r#type: String,
    #[serde(default)]
    pub method: String,
    #[serde(default = "default_timeout")]
    pub timeout: u64,
}

fn default_timeout() -> u64 {
    15
}

impl AppConfig {
    /// Load configuration from `GROUPGUARD_CONFIG` (default `../config.json`).
    pub fn load() -> Result<Self> {
        let path = config_path();
        let contents = fs::read_to_string(&path)
            .with_context(|| format!("read configuration file {}", path.display()))?;
        let mut config: Self = serde_json::from_str(&contents)
            .with_context(|| format!("parse configuration file {}", path.display()))?;
        if config.bot.token.trim().is_empty() {
            bail!("bot.token must not be empty");
        }
        if let Ok(database_url) = env::var("DATABASE_URL") {
            if !database_url.trim().is_empty() {
                config.database.url = database_url;
            }
        }
        if let Ok(value) = env::var("WEB_PORT") {
            if let Ok(port) = value.trim().parse::<u16>() {
                config.web.port = port;
            }
        }
        if let Ok(value) = env::var("WEB_HOST") {
            if !value.trim().is_empty() {
                config.web.host = value.trim().to_owned();
            }
        }
        if config.database.url.trim().is_empty() {
            bail!("database.url is empty and DATABASE_URL is not set");
        }
        Ok(config)
    }

    #[must_use]
    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.web.host, self.web.port)
    }

    #[must_use]
    pub fn database_url(&self) -> &str {
        self.database.url.trim()
    }
}

fn config_path() -> PathBuf {
    env::var_os("GROUPGUARD_CONFIG").map_or_else(
        || Path::new("../config.json").to_owned(),
        PathBuf::from,
    )
}
