use image::{ImageBuffer, Rgb, RgbImage};
use rand::Rng;
use sha2::{Digest, Sha256};

const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const CODE_LENGTH: usize = 5;
const OPTION_COUNT: usize = 6;

fn digest(token: &str, label: &str) -> Vec<u8> {
    // 与 Python 版对齐：HMAC(secret, "label:token")；secret 在运行时传入。
    Sha256::digest(format!("{}:{}", label, token).as_bytes()).to_vec()
}

pub fn captcha_code(token: &str, secret: &str) -> String {
    let msg = format!("captcha-code:{}", token);
    let key = hmac_sha256(secret.as_bytes(), msg.as_bytes());
    let d = hmac_sha256_digest(&key, msg.as_bytes());
    d.iter().take(CODE_LENGTH).map(|b| CHARSET[(*b as usize) % CHARSET.len()] as char).collect()
}

pub fn captcha_options(token: &str, secret: &str) -> Vec<String> {
    let correct = captcha_code(token, secret);
    let mut options = vec![correct.clone()];
    let mut idx = 0;
    while options.len() < OPTION_COUNT {
        let msg = format!("captcha-option:{}:{}", idx, token);
        let key = hmac_sha256(secret.as_bytes(), msg.as_bytes());
        let d = hmac_sha256_digest(&key, msg.as_bytes());
        let cand: String = d.iter().take(CODE_LENGTH).map(|b| CHARSET[(*b as usize) % CHARSET.len()] as char).collect();
        if !options.contains(&cand) {
            options.push(cand);
        }
        idx += 1;
    }
    // 用 captcha-order 洗牌
    let seed_msg = format!("captcha-order:{}", token);
    let key = hmac_sha256(secret.as_bytes(), seed_msg.as_bytes());
    let d = hmac_sha256_digest(&key, seed_msg.as_bytes());
    let seed = u64::from_be_bytes(d[..8].try_into().unwrap_or([0; 8]));
    shuffle_with_seed(&mut options, seed);
    options
}

fn shuffle_with_seed<T>(v: &mut [T], seed: u64) {
    let mut rng = rand_chacha_like(seed);
    let n = v.len();
    for i in (1..n).rev() {
        let j = rng.gen_range(0..=i);
        v.swap(i, j);
    }
}

fn rand_chacha_like(seed: u64) -> rand::rngs::StdRng {
    use rand::SeedableRng;
    <rand::rngs::StdRng as rand::SeedableRng>::seed_from_u64(seed)
}

fn rng_from_seed_removed(seed: u64) -> impl Rng {
    rand_chacha_like(seed)
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> Vec<u8> {
    use sha2::Digest;
    // HMAC = H(K ^ opad || H(K ^ ipad || msg))
    let block = 64;
    let mut k = key.to_vec();
    if k.len() > block {
        k = Sha256::digest(&k).to_vec();
    }
    k.resize(block, 0);
    let ipad: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
    let opad: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
    let mut inner = Sha256::new();
    inner.update(&ipad);
    inner.update(msg);
    let inner_hash = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(&opad);
    outer.update(inner_hash);
    outer.finalize().to_vec()
}

fn hmac_sha256_digest(key: &[u8], msg: &[u8]) -> Vec<u8> {
    hmac_sha256(key, msg)
}

pub fn render_captcha(code: &str) -> Vec<u8> {
    let (w, h) = (380u32, 150u32);
    let mut img: RgbImage = ImageBuffer::from_pixel(w, h, Rgb([240, 240, 240]));
    let mut rng = rand::thread_rng();
    // 噪点
    for _ in 0..300 {
        let (x, y) = (rng.gen_range(0..w), rng.gen_range(0..h));
        img.put_pixel(x, y, Rgb([rng.gen_range(140..220), rng.gen_range(140..220), rng.gen_range(140..220)]));
    }
    // 干扰线
    for _ in 0..12 {
        let (x0, y0) = (rng.gen_range(0..w), rng.gen_range(0..h));
        let (x1, y1) = (rng.gen_range(0..w), rng.gen_range(0..h));
        draw_line(&mut img, x0, y0, x1, y1, Rgb([rng.gen_range(150..215); 3]));
    }
    // 字符
    let step = (w - 40) / code.len() as u32;
    for (i, ch) in code.chars().enumerate() {
        let cx = 18 + (i as u32) * step + rng.gen_range(0..8);
        let cy = h / 2 + rng.gen_range(0..20) - 10;
        draw_char(&mut img, ch, cx, cy, Rgb([rng.gen_range(0..90), rng.gen_range(0..90), rng.gen_range(0..90)]));
    }
    // 边框
    for x in 0..w {
        img.put_pixel(x, 0, Rgb([160, 160, 160]));
        img.put_pixel(x, h - 1, Rgb([160, 160, 160]));
    }
    for y in 0..h {
        img.put_pixel(0, y, Rgb([160, 160, 160]));
        img.put_pixel(w - 1, y, Rgb([160, 160, 160]));
    }
    let mut buf = Vec::new();
    image::DynamicImage::ImageRgb8(img).write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png).unwrap();
    buf
}

fn draw_line(img: &mut RgbImage, x0: u32, y0: u32, x1: u32, y1: u32, c: Rgb<u8>) {
    let (dx, dy) = (x1.abs_diff(x0), y1.abs_diff(y0));
    let steps = dx.max(dy).max(1);
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let x = (x0 as f32 + (x1 as f32 - x0 as f32) * t) as u32;
        let y = (y0 as f32 + (y1 as f32 - y0 as f32) * t) as u32;
        if x < img.width() && y < img.height() {
            img.put_pixel(x, y, c);
        }
    }
}

fn draw_char(img: &mut RgbImage, ch: char, cx: u32, cy: u32, c: Rgb<u8>) {
    // 简单的 5x7 点阵字符
    let font = font_for(ch);
    for (row, bits) in font.iter().enumerate() {
        for (col, bit) in bits.iter().enumerate() {
            if *bit {
                let x = cx + (col as u32) * 8;
                let y = cy.saturating_sub(20) + (row as u32) * 8;
                if x < img.width() && y < img.height() {
                    for dy in 0..7 {
                        for dx in 0..7 {
                            let (px, py) = (x + dx, y + dy);
                            if px < img.width() && py < img.height() {
                                img.put_pixel(px, py, c);
                            }
                        }
                    }
                }
            }
        }
    }
}

fn font_for(ch: char) -> Vec<Vec<bool>> {
    // 返回 5x7 点阵
    let c = ch.to_ascii_uppercase();
    match c {
        'A' => vec![vec![true,false,true,false,true],vec![false,true,false,true,false],vec![true,false,true,false,true],vec![false,true,false,true,false],vec![true,false,true,false,true],vec![false,true,false,true,false],vec![true,false,true,false,true]],
        'B' => vec![vec![true,true,false,true,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,false,true,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,false,true,true]],
        'C' => vec![vec![true,true,true,true,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![true,true,true,true,false]],
        'D' => vec![vec![true,true,false,false,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,false,false,true]],
        'E' => vec![vec![true,true,true,true,true],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![true,true,true,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![true,true,true,true,true]],
        'F' => vec![vec![true,true,true,true,true],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![true,true,true,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false]],
        'G' => vec![vec![true,true,true,true,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![false,true,false,true,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,true,true,false]],
        'H' => vec![vec![false,true,false,true,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,true,true,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![false,true,false,true,false]],
        'J' => vec![vec![true,true,true,true,true],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![false,true,false,true,false],vec![true,true,true,false,false]],
        'K' => vec![vec![false,true,false,true,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,false,true,false],vec![false,true,true,true,false],vec![false,true,false,true,false],vec![false,true,false,true,false]],
        'L' => vec![vec![false,true,false,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![true,true,true,true,true]],
        'M' => vec![vec![true,false,false,false,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,false,true,false,true],vec![true,false,false,false,true],vec![true,false,false,false,true],vec![true,false,false,false,true]],
        'N' => vec![vec![false,true,false,false,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,false,true,false,false],vec![true,false,true,false,false],vec![true,false,false,true,false],vec![true,false,false,false,true]],
        'P' => vec![vec![true,true,true,false,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,true,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false]],
        'Q' => vec![vec![true,true,true,false,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,true,false,false],vec![false,false,false,true,false],vec![false,false,true,false,false],vec![false,true,false,false,false]],
        'R' => vec![vec![true,true,true,false,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,true,false,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![false,true,false,true,false]],
        'S' => vec![vec![true,true,true,true,false],vec![false,true,false,false,false],vec![false,true,false,false,false],vec![true,true,true,false,false],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![false,true,true,true,true]],
        'T' => vec![vec![true,true,true,true,true],vec![false,false,true,false,false],vec![false,false,true,false,false],vec![false,false,true,false,false],vec![false,false,true,false,false],vec![false,false,true,false,false],vec![false,false,true,false,false]],
        'U' => vec![vec![true,false,false,false,true],vec![true,false,false,false,true],vec![true,false,false,false,true],vec![true,false,false,false,true],vec![true,false,false,false,true],vec![true,false,false,false,true],vec![false,true,true,true,false]],
        'V' => vec![vec![true,false,false,false,true],vec![true,false,false,false,true],vec![true,false,false,false,true],vec![true,false,false,false,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![false,false,true,false,false]],
        'W' => vec![vec![true,false,false,false,true],vec![true,false,false,false,true],vec![true,false,false,false,true],vec![true,false,true,false,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,false,false,false,true]],
        'X' => vec![vec![true,false,false,false,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![false,false,true,false,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,false,false,false,true]],
        'Y' => vec![vec![true,false,false,false,true],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![false,false,true,false,false],vec![false,false,true,false,false],vec![false,false,true,false,false],vec![false,false,true,false,false]],
        'Z' => vec![vec![true,true,true,true,true],vec![false,false,false,true,false],vec![false,false,true,false,false],vec![false,false,true,false,false],vec![false,true,false,false,false],vec![true,false,false,false,false],vec![true,true,true,true,true]],
        '2' => vec![vec![true,true,true,false,false],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![true,true,true,false,false],vec![true,false,false,false,false],vec![true,false,false,false,false],vec![true,true,true,true,true]],
        '3' => vec![vec![true,true,true,false,false],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![true,true,true,false,false],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![true,true,true,false,false]],
        '4' => vec![vec![true,false,false,true,false],vec![true,false,false,true,false],vec![true,false,false,true,false],vec![true,true,true,true,true],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![false,false,false,true,false]],
        '5' => vec![vec![true,true,true,true,true],vec![true,false,false,false,false],vec![true,false,false,false,false],vec![true,true,true,false,false],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![true,true,true,false,false]],
        '6' => vec![vec![true,true,true,true,true],vec![true,false,false,false,false],vec![true,false,false,false,false],vec![true,true,true,false,false],vec![true,false,false,true,false],vec![true,false,false,true,false],vec![true,true,true,false,false]],
        '7' => vec![vec![true,true,true,true,true],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![false,false,true,false,false],vec![false,false,true,false,false],vec![false,true,false,false,false],vec![false,true,false,false,false]],
        '8' => vec![vec![true,true,true,false,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,true,false,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,true,false,false]],
        '9' => vec![vec![true,true,true,false,false],vec![false,true,false,true,false],vec![false,true,false,true,false],vec![true,true,true,true,false],vec![false,false,false,true,false],vec![false,false,false,true,false],vec![true,true,true,false,false]],
        _ => vec![vec![true,true,true,true,true];7],
    }
}

/// 生成滑块谜题图（与 Python 版逻辑一致的简化版：缺口椭圆 + 噪纹）
pub fn render_slider_puzzle(token: &str) -> (Vec<u8>, i32) {
    let (w, h) = (340u32, 170u32);
    let seed_msg = format!("slider:{}", token);
    let key = hmac_sha256(b"groupguard", seed_msg.as_bytes());
    let d = hmac_sha256_digest(&key, seed_msg.as_bytes());
    let seed = u64::from_be_bytes(d[..8].try_into().unwrap_or([0; 8]));
    let mut rng = rand_chacha_like(seed);

    let bg: [u8; 3] = [
        rng.gen_range(230..245),
        rng.gen_range(230..245),
        rng.gen_range(230..245),
    ];
    let mut img: RgbImage = ImageBuffer::from_pixel(w, h, Rgb(bg));

    // 噪点与线条
    for _ in 0..300 {
        let (x, y) = (rng.gen_range(0..w), rng.gen_range(0..h));
        img.put_pixel(x, y, Rgb([rng.gen_range(140..220), rng.gen_range(140..220), rng.gen_range(140..220)]));
    }
    for _ in 0..14 {
        let (x0, y0) = (rng.gen_range(0..w), rng.gen_range(0..h));
        let (x1, y1) = (rng.gen_range(0..w), rng.gen_range(0..h));
        draw_line(&mut img, x0, y0, x1, y1, Rgb([rng.gen_range(150..220); 3]));
    }

    let gap_x = rng.gen_range(90..(w as i32 - 90)) as i32;
    let gap_y = h as i32 / 2;
    let r = 42i32;

    // 缺口（空心椭圆）
    let hole_color = Rgb([200, 205, 210]);
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy <= r * r {
                let (x, y) = (gap_x + dx, gap_y + dy);
                if x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h {
                    img.put_pixel(x as u32, y as u32, hole_color);
                }
            }
        }
    }
    // 缺口边框
    for dy in -r..=r {
        for dx in -r..=r {
            let d2 = dx * dx + dy * dy;
            if d2 > (r - 2) * (r - 2) && d2 <= r * r {
                let (x, y) = (gap_x + dx, gap_y + dy);
                if x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h {
                    img.put_pixel(x as u32, y as u32, Rgb([70, 130, 200]));
                }
            }
        }
    }
    let mut buf = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .unwrap();
    (buf, gap_x)
}
