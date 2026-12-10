//! Epay (易支付) signing and callback verification, ported from the Python
//! `app/services/payments/epay.py`.

use std::collections::BTreeMap;

use md5::{Digest, Md5};

/// Compute the Epay MD5 signature over sorted non-empty fields (excluding
/// `sign`/`sign_type`), appending the merchant key before hashing.
#[must_use]
pub fn sign_fields(fields: &BTreeMap<String, String>, key: &str) -> String {
    let joined = fields
        .iter()
        .filter(|(name, value)| {
            name.as_str() != "sign" && name.as_str() != "sign_type" && !value.trim().is_empty()
        })
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join("&");
    let mut hasher = Md5::new();
    hasher.update(format!("{joined}{key}").as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Parse a decimal amount string into integer cents, rejecting more than two
/// decimal places or non-numeric input.
#[must_use]
pub fn amount_to_cents(raw: &str) -> Option<i64> {
    let text = raw.trim();
    let (whole, frac) = match text.split_once('.') {
        Some((whole, frac)) => (whole, frac),
        None => (text, ""),
    };
    if whole.is_empty() && frac.is_empty() {
        return None;
    }
    if frac.len() > 2 || !frac.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if !whole.chars().all(|c| c.is_ascii_digit()) && !(whole.is_empty()) {
        return None;
    }
    let whole_cents = whole.parse::<i64>().ok()?.checked_mul(100)?;
    let frac_value = if frac.is_empty() {
        0
    } else if frac.len() == 1 {
        frac.parse::<i64>().ok()?.checked_mul(10)?
    } else {
        frac.parse::<i64>().ok()?
    };
    whole_cents.checked_add(frac_value)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedCallback {
    pub order_no: String,
    pub trade_no: String,
    pub amount_cents: i64,
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallbackError {
    MerchantMismatch,
    UnsupportedSignType,
    SignatureInvalid,
    NotPaid,
    InvalidAmount,
    MissingOrderNo,
}

impl std::fmt::Display for CallbackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Self::MerchantMismatch => "Epay 商户号不匹配",
            Self::UnsupportedSignType => "不支持的 Epay 签名类型",
            Self::SignatureInvalid => "Epay 签名校验失败",
            Self::NotPaid => "Epay 订单尚未支付成功",
            Self::InvalidAmount => "Epay 金额无效",
            Self::MissingOrderNo => "Epay 订单号缺失",
        };
        f.write_str(text)
    }
}

/// Verify an Epay notify payload against the configured merchant id and key.
pub fn verify_callback(
    params: &BTreeMap<String, String>,
    expected_pid: &str,
    key: &str,
) -> Result<VerifiedCallback, CallbackError> {
    if params.get("pid").map(String::as_str) != Some(expected_pid) {
        return Err(CallbackError::MerchantMismatch);
    }
    if params
        .get("sign_type")
        .map_or("MD5", String::as_str)
        .to_uppercase()
        != "MD5"
    {
        return Err(CallbackError::UnsupportedSignType);
    }
    let received = params.get("sign").map_or("", String::as_str).to_lowercase();
    let expected = sign_fields(params, key);
    if !constant_time_eq(&received, &expected) {
        return Err(CallbackError::SignatureInvalid);
    }
    if params.get("trade_status").map(String::as_str) != Some("TRADE_SUCCESS") {
        return Err(CallbackError::NotPaid);
    }
    let amount_cents = params
        .get("money")
        .and_then(|value| amount_to_cents(value))
        .ok_or(CallbackError::InvalidAmount)?;
    let order_no = params
        .get("out_trade_no")
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .ok_or(CallbackError::MissingOrderNo)?;
    Ok(VerifiedCallback {
        order_no,
        trade_no: params.get("trade_no").cloned().unwrap_or_default(),
        amount_cents,
        currency: params.get("currency").cloned().unwrap_or_else(|| "CNY".to_owned()),
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn sign_is_order_independent_and_skips_sign() {
        let a = sign_fields(&fields(&[("pid", "1001"), ("money", "1.00"), ("sign", "x")]), "KEY");
        let b = sign_fields(&fields(&[("money", "1.00"), ("pid", "1001")]), "KEY");
        assert_eq!(a, b);
        assert_eq!(a.len(), 32);
    }

    #[test]
    fn amount_parsing() {
        assert_eq!(amount_to_cents("1.00"), Some(100));
        assert_eq!(amount_to_cents("12.3"), Some(1230));
        assert_eq!(amount_to_cents("8"), Some(800));
        assert_eq!(amount_to_cents("1.234"), None);
        assert_eq!(amount_to_cents("abc"), None);
    }

    #[test]
    fn callback_accepts_valid_payload() {
        let mut params = fields(&[
            ("pid", "1001"),
            ("trade_status", "TRADE_SUCCESS"),
            ("money", "8.00"),
            ("out_trade_no", "ORDER123"),
            ("trade_no", "T999"),
            ("sign_type", "MD5"),
        ]);
        let sign = sign_fields(&params, "KEY");
        params.insert("sign".into(), sign);
        let verified = verify_callback(&params, "1001", "KEY").expect("valid");
        assert_eq!(verified.order_no, "ORDER123");
        assert_eq!(verified.amount_cents, 800);
        assert_eq!(verified.trade_no, "T999");
    }

    #[test]
    fn callback_rejects_bad_signature_and_unpaid() {
        let mut params = fields(&[
            ("pid", "1001"),
            ("trade_status", "TRADE_SUCCESS"),
            ("money", "8.00"),
            ("out_trade_no", "ORDER123"),
        ]);
        params.insert("sign".into(), "deadbeef".into());
        assert_eq!(verify_callback(&params, "1001", "KEY"), Err(CallbackError::SignatureInvalid));

        let mut good = fields(&[
            ("pid", "1001"),
            ("trade_status", "WAIT_BUYER_PAY"),
            ("money", "8.00"),
            ("out_trade_no", "ORDER123"),
        ]);
        let sign = sign_fields(&good, "KEY");
        good.insert("sign".into(), sign);
        assert_eq!(verify_callback(&good, "1001", "KEY"), Err(CallbackError::NotPaid));
        assert_eq!(verify_callback(&good, "2002", "KEY"), Err(CallbackError::MerchantMismatch));
    }
}
