//! Small shared hashing helpers.

use sha2::{Digest, Sha256};

/// Lowercase hex SHA-256 of the input (matches Python `hash_console_token`).
#[must_use]
pub fn sha256_hex(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}
