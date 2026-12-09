//! UTC time helpers matching the Python project's conventions.

use chrono::{DateTime, Utc};

/// Current UTC timestamp (naive, matching the existing DATETIME columns).
#[must_use]
pub fn now() -> DateTime<Utc> {
    Utc::now()
}

/// Day key in `YYYY-MM-DD` used by daily statistics.
#[must_use]
pub fn day_key() -> String {
    now().format("%Y-%m-%d").to_string()
}
