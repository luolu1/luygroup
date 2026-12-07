"""Image CAPTCHA generation for join verification.

The code is derived from the verification token with an HMAC, so it survives
restarts without storing the plaintext answer in the database or in callback
data.  Only one of the inline keyboard options matches the image.
"""
from __future__ import annotations

import hashlib
import hmac
import random
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from ..config import get_config

CHARSET = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"
CODE_LENGTH = 5
OPTION_COUNT = 6

_FONT_CANDIDATES = (
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    "/usr/share/fonts/truetype/freefont/FreeSansBold.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
)


def _digest(token: str, label: str) -> bytes:
    secret = (get_config().web.secret_key or "groupguard").encode("utf-8")
    message = f"{label}:{token}".encode()
    return hmac.new(secret, message, hashlib.sha256).digest()


def _code_from_bytes(data: bytes) -> str:
    return "".join(CHARSET[value % len(CHARSET)] for value in data[:CODE_LENGTH])


def captcha_code(token: str) -> str:
    """Return the correct code for a verification token."""
    return _code_from_bytes(_digest(token, "captcha-code"))


def captcha_options(token: str) -> list[str]:
    """Return the correct code plus deterministic distractors, shuffled."""
    correct = captcha_code(token)
    options = {correct}
    index = 0
    while len(options) < OPTION_COUNT:
        candidate = _code_from_bytes(_digest(token, f"captcha-option:{index}"))
        options.add(candidate)
        index += 1
    result = list(options)
    seed = int.from_bytes(_digest(token, "captcha-order")[:8], "big")
    random.Random(seed).shuffle(result)
    return result


def webapp_challenge(token: str, user_id: int, group_id: int) -> str:
    """一次性挑战码，供 Telegram 小程序滑块验证提交时与服务端比对。

    小程序前端需先向控制台接口请求该码，用户完成滑块后把签名通过
    ``web_app_data`` 回传；机器人收到后比对是否与本地预期一致，从而
    确认验证来自该小程序页面而非伪造的消息。
    """
    secret = (get_config().web.secret_key or "groupguard").encode("utf-8")
    message = f"webapp:{token}:{user_id}:{group_id}".encode()
    return hmac.new(secret, message, hashlib.sha256).hexdigest()


def _load_font(size: int) -> ImageFont.ImageFont | ImageFont.FreeTypeFont:
    for raw in _FONT_CANDIDATES:
        path = Path(raw)
        if not path.exists():
            continue
        try:
            return ImageFont.truetype(str(path), size)
        except OSError:
            continue
    try:
        return ImageFont.load_default(size=size)
    except TypeError:  # Pillow < 10.1
        return ImageFont.load_default()


def render_captcha(code: str) -> bytes:
    """Render a noisy PNG image containing *code* and return its bytes."""
    width, height = 380, 150
    rng = random.Random()
    background = (rng.randint(238, 255), rng.randint(238, 255), rng.randint(238, 255))
    image = Image.new("RGB", (width, height), background)
    draw = ImageDraw.Draw(image)

    for _ in range(12):
        color = (rng.randint(150, 215), rng.randint(150, 215), rng.randint(150, 215))
        draw.line(
            [
                (rng.randint(0, width), rng.randint(0, height)),
                (rng.randint(0, width), rng.randint(0, height)),
            ],
            fill=color,
            width=rng.randint(1, 2),
        )
    for _ in range(260):
        color = (rng.randint(140, 220), rng.randint(140, 220), rng.randint(140, 220))
        x, y = rng.randint(0, width - 1), rng.randint(0, height - 1)
        draw.point((x, y), fill=color)

    step = (width - 40) // max(1, len(code))
    font_size = max(36, min(74, int(step * 1.05)))
    font = _load_font(font_size)

    for index, char in enumerate(code):
        color = (rng.randint(0, 90), rng.randint(0, 90), rng.randint(0, 90))
        bbox = draw.textbbox((0, 0), char, font=font)
        char_width = bbox[2] - bbox[0]
        char_height = bbox[3] - bbox[1]
        char_image = Image.new(
            "RGBA", (char_width + 54, char_height + 54), (0, 0, 0, 0)
        )
        char_draw = ImageDraw.Draw(char_image)
        char_draw.text(
            (27 - bbox[0], 27 - bbox[1]),
            char,
            font=font,
            fill=(*color, 255),
        )
        char_image = char_image.rotate(
            rng.uniform(-26, 26), resample=Image.BICUBIC, expand=1
        )
        x = 18 + index * step + rng.randint(-4, 4)
        y = (height - char_image.height) // 2 + rng.randint(-9, 9)
        image.paste(char_image, (x, y), char_image)

    for _ in range(7):
        color = (rng.randint(60, 150), rng.randint(60, 150), rng.randint(60, 150))
        draw.line(
            [
                (rng.randint(0, width), rng.randint(0, height)),
                (rng.randint(0, width), rng.randint(0, height)),
            ],
            fill=color,
            width=rng.randint(1, 2),
        )
    for _ in range(160):
        color = (rng.randint(100, 190), rng.randint(100, 190), rng.randint(100, 190))
        x, y = rng.randint(0, width - 1), rng.randint(0, height - 1)
        draw.ellipse((x, y, x + 1, y + 1), fill=color)

    draw.rectangle((1, 1, width - 2, height - 2), outline=(160, 160, 160), width=2)
    output = BytesIO()
    image.save(output, format="PNG", optimize=True)
    return output.getvalue()


def render_slider_puzzle(token: str) -> tuple[bytes, int]:
    """生成图片滑块谜题：背景图 + 缺口，返回 (PNG bytes, 缺口中心 X)。

    谜题由 token 决定的伪随机生成，前端只收到一张背景图与可拖拽的滑块，
    缺口位置不可见于前端，完成滑块后提交的偏移量与 gap_x 比对。
    """
    width, height = 340, 170
    seed = int.from_bytes(hashlib.sha256(token.encode()).digest()[:8], "big")
    bg_rng = random.Random(seed)
    rng = random.Random(seed ^ 0x9E3779B97F4A7C15)
    background = (bg_rng.randint(230, 245), bg_rng.randint(230, 245), bg_rng.randint(230, 245))
    image = Image.new("RGB", (width, height), background)
    draw = ImageDraw.Draw(image)

    for _ in range(14):
        color = (bg_rng.randint(150, 220), bg_rng.randint(150, 220), bg_rng.randint(150, 220))
        draw.line(
            [
                (bg_rng.randint(0, width), bg_rng.randint(0, height)),
                (bg_rng.randint(0, width), bg_rng.randint(0, height)),
            ],
            fill=color,
            width=bg_rng.randint(1, 2),
        )
    for _ in range(300):
        color = (bg_rng.randint(140, 220), bg_rng.randint(140, 220), bg_rng.randint(140, 220))
        draw.point(
            (bg_rng.randint(0, width - 1), bg_rng.randint(0, height - 1)), fill=color
        )

    for _ in range(6):
        x0 = bg_rng.randint(0, width)
        y0 = bg_rng.randint(0, height)
        points = []
        for t in range(0, width, 8):
            x = t
            y = y0 + int(20 * __import__("math").sin(t / 40 + x0 / 10)) + bg_rng.randint(-4, 4)
            if 0 <= y < height:
                points.append((x, y))
        if len(points) > 1:
            draw.line(points, fill=(180, 180, 190), width=bg_rng.randint(1, 3))

    gap_x = rng.randint(90, width - 90)
    gap_y = height // 2
    gap_radius = 42

    mask = Image.new("L", (width, height), 0)
    mask_draw = ImageDraw.Draw(mask)
    mask_draw.ellipse(
        (gap_x - gap_radius, gap_y - gap_radius, gap_x + gap_radius, gap_y + gap_radius),
        fill=255,
    )
    blurred_mask = mask.filter(__import__("PIL.ImageFilter", fromlist=["GaussianBlur"]).GaussianBlur(6))

    hole_color = (200, 205, 210)
    hole = Image.new("RGB", (width, height), hole_color)
    composite = Image.composite(hole, image, blurred_mask)

    overlay = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    overlay_draw = ImageDraw.Draw(overlay)
    overlay_draw.ellipse(
        (gap_x - gap_radius - 3, gap_y - gap_radius - 3, gap_x + gap_radius + 3, gap_y + gap_radius + 3),
        outline=(70, 130, 200, 120),
        width=3,
    )
    composite = Image.alpha_composite(composite.convert("RGBA"), overlay).convert("RGB")

    draw = ImageDraw.Draw(composite)
    draw.rectangle((1, 1, width - 2, height - 2), outline=(160, 160, 160), width=2)

    output = BytesIO()
    composite.save(output, format="PNG", optimize=True)
    return output.getvalue(), gap_x
