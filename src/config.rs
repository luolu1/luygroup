use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub bot: BotConfig,
    pub web: WebConfig,
    pub database: DatabaseConfig,
    #[serde(default)]
    pub defaults: DefaultsConfig,
    #[serde(default)]
    pub ai: AiConfig,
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
    #[serde(default)]
    pub secret_key: String,
    #[serde(default = "default_base_url")]
    pub base_url: String,
    #[serde(default = "default_session_age")]
    pub session_max_age: i64,
}

fn default_host() -> String { "0.0.0.0".into() }
fn default_port() -> u16 { 8090 }
fn default_base_url() -> String { "http://127.0.0.1:8090".into() }
fn default_session_age() -> i64 { 86400 }

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    #[serde(default = "default_db_url")]
    pub url: String,
}

fn default_db_url() -> String { "sqlite://./data/groupguard.db".into() }

#[derive(Debug, Clone, Deserialize)]
pub struct DefaultsConfig {
    #[serde(default = "default_warn_limit")]
    pub warn_limit: i32,
    #[serde(default = "default_warn_action")]
    pub warn_action: String,
    #[serde(default = "default_mute_minutes")]
    pub mute_minutes: i32,
    #[serde(default = "default_flood_limit")]
    pub flood_limit: i32,
    #[serde(default = "default_flood_window")]
    pub flood_window: i32,
    #[serde(default = "default_flood_action")]
    pub flood_action: String,
    #[serde(default = "default_ai_quota")]
    pub ai_daily_quota: i32,
    #[serde(default = "default_sample_quota")]
    pub sample_daily_quota: i32,
    #[serde(default = "default_points_per_msg")]
    pub points_per_message: i32,
    #[serde(default = "default_points_cooldown")]
    pub points_cooldown: i32,
    #[serde(default = "default_daily_bonus")]
    pub daily_bonus: i32,
    #[serde(default = "default_verification_mode")]
    pub verification_mode: String,
    #[serde(default)]
    pub verification_webapp_url: String,
}

fn default_warn_limit() -> i32 { 3 }
fn default_warn_action() -> String { "mute".into() }
fn default_mute_minutes() -> i32 { 60 }
fn default_flood_limit() -> i32 { 8 }
fn default_flood_window() -> i32 { 10 }
fn default_flood_action() -> String { "mute".into() }
fn default_ai_quota() -> i32 { 200 }
fn default_sample_quota() -> i32 { 500 }
fn default_points_per_msg() -> i32 { 1 }
fn default_points_cooldown() -> i32 { 60 }
fn default_daily_bonus() -> i32 { 5 }
fn default_verification_mode() -> String { "image".into() }

impl Default for DefaultsConfig {
    fn default() -> Self {
        serde_json::from_str("{}").unwrap()
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct AiConfig {
    #[serde(default = "default_ai_timeout")]
    pub timeout: u64,
    #[serde(default = "default_ai_context")]
    pub max_context_messages: i32,
    #[serde(default)]
    pub learning_dir: String,
    #[serde(default)]
    pub providers: Vec<serde_json::Value>,
}

fn default_ai_timeout() -> u64 { 60 }
fn default_ai_context() -> i32 { 8 }

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let path = Self::config_path()?;
        let raw = std::fs::read_to_string(&path)
            .map_err(|e| anyhow::anyhow!("读取配置文件失败 {}: {}", path.display(), e))?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn config_path() -> anyhow::Result<PathBuf> {
        let raw = std::env::var("GROUPGUARD_CONFIG").unwrap_or_else(|_| "config.json".into());
        let mut path = PathBuf::from(&raw);
        if !path.is_absolute() {
            let cwd_candidate = std::env::current_dir()?.join(&raw);
            if cwd_candidate.exists() {
                path = cwd_candidate;
            } else {
                let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent()
                    .map(|p| p.join(&raw))
                    .unwrap_or(cwd_candidate);
                if root.exists() {
                    path = root;
                }
            }
        }
        Ok(path.canonicalize().unwrap_or(path))
    }

    pub fn resolve_db_url(&self) -> String {
        let prefix = "sqlite://";
        if !self.database.url.starts_with(prefix) {
            return self.database.url.clone();
        }
        let raw = &self.database.url[prefix.len()..];
        if raw == ":memory:" || raw.starts_with('/') || raw.starts_with('?') {
            return self.database.url.clone();
        }
        let base = Self::config_path().map(|p| p.parent().map(Path::to_path_buf).unwrap_or_default())
            .unwrap_or_default();
        let full = base.join(raw);
        if let Some(parent) = full.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        format!("{}{}", prefix, full.display())
    }
}
