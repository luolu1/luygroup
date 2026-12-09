//! Image CAPTCHA generation for join verification.
//!
//! The code is derived from the verification token with an HMAC so it survives
//! restarts without storing the plaintext answer. Digits are rendered with a
//! built-in 5x7 bitmap font, so no external font files are required.

use std::io::Cursor;

use hmac::{Hmac, Mac};
use image::{ImageFormat, Rgb, RgbImage};
use rand::Rng;
use sha2::Sha256;

const CODE_LEN: usize = 5;
const OPTION_COUNT: usize = 6;

const DIGIT_FONT: [[u8; 7]; 10] = [
    [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
    [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
    [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
    [0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110],
    [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
    [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
    [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
    [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
    [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
    [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
];

fn hmac_sha256(secret: &str, message: &str) -> [u8; 32] {
    let mut mac = match <Hmac<Sha256> as Mac>::new_from_slice(secret.as_bytes()) {
        Ok(mac) => mac,
        Err(_) => return [0_u8; 32],
    };
    mac.update(message.as_bytes());
    let bytes = mac.finalize().into_bytes();
    let mut out = [0_u8; 32];
    out.copy_from_slice(&bytes);
    out
}

fn code_from_bytes(data: &[u8]) -> String {
    data.iter()
        .take(CODE_LEN)
        .map(|value| char::from(b'0' + (value % 10)))
        .collect()
}

/// Correct code for a verification token.
#[must_use]
pub fn captcha_code(secret: &str, token: &str) -> String {
    code_from_bytes(&hmac_sha256(secret, &format!("captcha-code:{token}")))
}

/// Correct code plus deterministic distractors, shuffled.
#[must_use]
pub fn captcha_options(secret: &str, token: &str) -> Vec<String> {
    let correct = captcha_code(secret, token);
    let mut options: Vec<String> = vec![correct.clone()];
    let mut index = 0;
    while options.len() < OPTION_COUNT {
        let candidate = code_from_bytes(&hmac_sha256(
            secret,
            &format!("captcha-option:{index}:{token}"),
        ));
        if !options.contains(&candidate) {
            options.push(candidate);
        }
        index += 1;
    }
    let order = hmac_sha256(secret, &format!("captcha-order:{token}"));
    options.sort_by_key(|option| {
        let mut seed = 0_u64;
        for (offset, byte) in order.iter().take(8).enumerate() {
            seed |= u64::from(*byte) << (offset * 8);
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        std::hash::Hash::hash(option, &mut hasher);
        (seed, std::hash::Hasher::finish(&hasher))
    });
    options
}

fn draw_digit(image: &mut RgbImage, digit: u8, origin_x: i32, origin_y: i32, scale: u32, color: Rgb<u8>) {
    let rows = DIGIT_FONT[usize::from(digit) % 10];
    for (row_index, bits) in rows.iter().enumerate() {
        for col in 0..5_u32 {
            let mask = 1 << (4 - col);
            if bits & mask != 0 {
                for dy in 0..scale {
                    for dx in 0..scale {
                        let x = origin_x + i32::try_from(col * scale + dx).unwrap_or(0);
                        let y = origin_y + i32::try_from(row_index as u32 * scale + dy).unwrap_or(0);
                        if x >= 0 && y >= 0 && (x as u32) < image.width() && (y as u32) < image.height() {
                            image.put_pixel(x as u32, y as u32, color);
                        }
                    }
                }
            }
        }
    }
}

/// Render a noisy PNG containing `code`.
#[must_use]
pub fn render_captcha(code: &str) -> Vec<u8> {
    let width = 380_u32;
    let height = 150_u32;
    let mut rng = rand::thread_rng();
    let mut image = RgbImage::new(width, height);
    let background = Rgb([rng.gen_range(238..=255), rng.gen_range(238..=255), rng.gen_range(238..=255)]);
    for pixel in image.pixels_mut() {
        *pixel = background;
    }

    let step = (width - 40) / u32::try_from(code.len().max(1)).unwrap_or(1);
    let scale = (step / 5).clamp(6, 14);

    for (index, ch) in code.chars().enumerate() {
        if let Some(digit) = ch.to_digit(10) {
            let color = Rgb([rng.gen_range(0..90), rng.gen_range(0..90), rng.gen_range(0..90)]);
            let origin_x = 18 + i32::try_from(index).unwrap_or(0) * i32::try_from(step).unwrap_or(0);
            let origin_y = 20 + rng.gen_range(0..20);
            draw_digit(&mut image, digit as u8, origin_x, origin_y, scale, color);
        }
    }

    for _ in 0..260 {
        let x = rng.gen_range(0..width);
        let y = rng.gen_range(0..height);
        let color = Rgb([rng.gen_range(120..=210), rng.gen_range(120..=210), rng.gen_range(120..=210)]);
        image.put_pixel(x, y, color);
    }

    let mut png = Vec::new();
    let mut cursor = Cursor::new(&mut png);
    if image.write_to(&mut cursor, ImageFormat::Png).is_err() {
        return Vec::new();
    }
    png
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_deterministic_and_five_digits() {
        let a = captcha_code("secret", "tok");
        let b = captcha_code("secret", "tok");
        assert_eq!(a, b);
        assert_eq!(a.len(), CODE_LEN);
        assert!(a.chars().all(|c| c.is_ascii_digit()));
        assert_ne!(a, captcha_code("other-secret", "tok"));
    }

    #[test]
    fn options_contain_correct_and_are_unique() {
        let token = "tok";
        let correct = captcha_code("secret", token);
        let options = captcha_options("secret", token);
        assert_eq!(options.len(), OPTION_COUNT);
        assert!(options.contains(&correct));
        let mut dedup = options.clone();
        dedup.sort();
        dedup.dedup();
        assert_eq!(dedup.len(), OPTION_COUNT);
    }

    #[test]
    fn render_produces_png_signature() {
        let png = render_captcha("12345");
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
        assert!(png.len() > 100);
    }
}
