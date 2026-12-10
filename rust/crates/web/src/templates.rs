//! minijinja engine rendering the original Jinja2 templates.

use std::path::{Path, PathBuf};

use anyhow::Result;
use minijinja::{Environment, Value};

pub struct Renderer {
    env: Environment<'static>,
}

impl Renderer {
    pub fn load() -> Result<Self> {
        let dir = templates_dir();
        let mut env = Environment::new();
        env.set_undefined_behavior(minijinja::UndefinedBehavior::Chainable);
        env.set_loader(minijinja::path_loader(dir.clone()));
        env.add_filter("dt", filter_dt);
        env.add_filter("date", filter_date);
        env.add_filter("money", filter_money);
        env.add_filter("short", filter_short);
        env.add_filter("get", filter_get);
        env.add_filter("startswith", filter_startswith);
        env.add_filter("items", filter_items);
        env.add_filter("length", filter_length);
        Ok(Self { env })
    }

    pub fn render(&self, name: &str, ctx: Value) -> Result<String> {
        let template = self.env.get_template(name)?;
        Ok(template.render(ctx)?)
    }
}

/// Resolve the templates directory: env override, then paths relative to the
/// running executable (target/release/../../crates/web/templates), then `./templates`.
#[must_use]
pub fn templates_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("GROUPGUARD_TEMPLATES") {
        return PathBuf::from(dir);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            let candidate = dir.join("crates/web/templates");
            if candidate.is_dir() {
                return candidate;
            }
        }
    }
    Path::new("crates/web/templates").to_path_buf()
}

fn as_text(value: &Value) -> String {
    if value.is_undefined() || value.is_none() {
        return String::new();
    }
    value.to_string()
}

fn filter_dt(value: Value) -> String {
    let text = as_text(&value);
    if text.is_empty() {
        return "—".to_owned();
    }
    let normalized = text.replace('T', " ");
    normalized.chars().take(16).collect()
}

fn filter_date(value: Value) -> String {
    let text = as_text(&value);
    if text.is_empty() {
        return "—".to_owned();
    }
    text.chars().take(10).collect()
}

fn filter_money(value: Value) -> String {
    let cents = value.as_i64().unwrap_or(0);
    format!("¥{}.{:02}", cents / 100, (cents % 100).abs())
}

fn filter_short(value: Value, limit: Option<i64>) -> String {
    let text = as_text(&value).replace('\n', " ");
    let limit = usize::try_from(limit.unwrap_or(80)).unwrap_or(80);
    if text.chars().count() <= limit {
        text
    } else {
        let mut out: String = text.chars().take(limit.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn filter_get(map: Value, key: Value, default: Option<Value>) -> Value {
    let key_str = key.to_string();
    match map.get_attr(&key_str) {
        Ok(value) if !value.is_undefined() => value,
        _ => default.unwrap_or(Value::UNDEFINED),
    }
}

fn filter_length(value: Value) -> i64 {
    if value.is_undefined() || value.is_none() {
        return 0;
    }
    value.len().map_or(0, |len| i64::try_from(len).unwrap_or(0))
}

fn filter_items(value: Value) -> Value {
    let mut pairs: Vec<(String, Value)> = Vec::new();
    if let Ok(iter) = value.try_iter() {
        for key in iter {
            let key_str = key.to_string();
            if let Ok(item) = value.get_item(&key) {
                pairs.push((key_str, item));
            }
        }
    }
    Value::from_serialize(pairs)
}

fn filter_startswith(value: Value, prefix: String) -> bool {
    value.as_str().is_some_and(|text| text.starts_with(&prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dt_truncates_and_normalizes() {
        assert_eq!(filter_dt(Value::from("2026-12-10T01:48:00")), "2026-12-10 01:48");
        assert_eq!(filter_dt(Value::from("")), "—");
    }

    #[test]
    fn money_formats_cents() {
        assert_eq!(filter_money(Value::from(800)), "¥8.00");
        assert_eq!(filter_money(Value::from(1234)), "¥12.34");
    }

    #[test]
    fn short_truncates() {
        assert_eq!(filter_short(Value::from("abcdef"), Some(4)), "abc…");
        assert_eq!(filter_short(Value::from("ab"), Some(4)), "ab");
    }
}
