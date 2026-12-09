//! Compact HMAC-signed session tokens for the web panel.
//!
//! Format: `{admin_id}:{exp_unix}:{hmac_hex}` where the MAC covers
//! `{admin_id}:{exp_unix}` with the web secret key. This mirrors the Python
//! panel's lightweight session marker without pulling in a cookie crate.

use hmac::{Hmac, Mac};
use sha2::Sha256;

fn mac(secret: &str, message: &str) -> [u8; 32] {
    let mut hasher = match <Hmac<Sha256> as Mac>::new_from_slice(secret.as_bytes()) {
        Ok(hasher) => hasher,
        Err(_) => return [0_u8; 32],
    };
    hasher.update(message.as_bytes());
    let bytes = hasher.finalize().into_bytes();
    let mut out = [0_u8; 32];
    out.copy_from_slice(&bytes);
    out
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn constant_time_eq(left: &str, right: &str) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (a, b) in left.bytes().zip(right.bytes()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn now_unix() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Sign an `admin_id` into a session token valid for `ttl_secs`.
#[must_use]
pub fn sign(secret: &str, admin_id: i64, ttl_secs: i64) -> String {
    let exp = now_unix() + ttl_secs;
    let payload = format!("{admin_id}:{exp}");
    let signature = hex(&mac(secret, &payload));
    format!("{payload}:{signature}")
}

/// Verify a session token and return the embedded `admin_id` when valid.
#[must_use]
pub fn verify(secret: &str, token: &str) -> Option<i64> {
    let mut parts = token.rsplitn(3, ':');
    let signature = parts.next()?;
    let exp = parts.next()?;
    let admin_id = parts.next()?;
    let payload = format!("{admin_id}:{exp}");
    let expected = hex(&mac(secret, &payload));
    if !constant_time_eq(signature, &expected) {
        return None;
    }
    let expires_at: i64 = exp.parse().ok()?;
    if expires_at < now_unix() {
        return None;
    }
    admin_id.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_valid_token() {
        let token = sign("secret", 42, 3600);
        assert_eq!(verify("secret", &token), Some(42));
    }

    #[test]
    fn rejects_wrong_secret() {
        let token = sign("secret", 42, 3600);
        assert_eq!(verify("other", &token), None);
    }

    #[test]
    fn rejects_tampered_id() {
        let token = sign("secret", 42, 3600);
        let tampered = token.replacen("42:", "43:", 1);
        assert_eq!(verify("secret", &tampered), None);
    }

    #[test]
    fn rejects_expired() {
        let token = sign("secret", 42, -10_000);
        assert_eq!(verify("secret", &token), None);
    }
}
