#!/usr/bin/env python3
"""
Generate Android launcher mipmaps (square + circular), Windows .ico, and
Linux 256x256 PNG icon from `assets/icon/app_icon.png`.

Requirements:
  pip install pillow
"""

from pathlib import Path
from PIL import Image, ImageDraw


ANDROID_MIPMAPS = {
    "mipmap-mdpi": 48,
    "mipmap-hdpi": 72,
    "mipmap-xhdpi": 96,
    "mipmap-xxhdpi": 144,
    "mipmap-xxxhdpi": 192,
}


def make_round_icon(square: Image.Image) -> Image.Image:
    size = square.size[0]
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    draw.ellipse((1, 1, size - 2, size - 2), fill=255)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.paste(square, (0, 0), mask)
    return out


def make_rounded_square_icon(square: Image.Image) -> Image.Image:
    size = square.size[0]
    radius = max(4, int(size * 0.18))
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    draw.rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=255)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.paste(square, (0, 0), mask)
    return out


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    src_path = root / "assets" / "icon" / "app_icon.png"
    if not src_path.exists():
        raise SystemExit(f"Source icon not found: {src_path}")

    base = Image.open(src_path).convert("RGBA")
    side = min(base.size)
    left = (base.width - side) // 2
    top = (base.height - side) // 2
    square = base.crop((left, top, left + side, top + side))

    res_dir = root / "android" / "app" / "src" / "main" / "res"
    for folder, px in ANDROID_MIPMAPS.items():
        out_dir = res_dir / folder
        out_dir.mkdir(parents=True, exist_ok=True)
        resized = square.resize((px, px), Image.Resampling.LANCZOS)
        make_rounded_square_icon(resized).save(out_dir / "ic_launcher.png")
        make_round_icon(resized).save(out_dir / "ic_launcher_round.png")

    icon_dir = root / "assets" / "icon"
    linux_png = make_rounded_square_icon(square.resize((256, 256), Image.Resampling.LANCZOS))
    linux_png.save(icon_dir / "mmkart_256.png")

    ico_src = make_rounded_square_icon(square.resize((256, 256), Image.Resampling.LANCZOS))
    ico_src.save(
        icon_dir / "mmkart.ico",
        format="ICO",
        sizes=[(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (16, 16)],
    )
    print("Generated Android mipmaps, Linux PNG, and Windows ICO icons.")


if __name__ == "__main__":
    main()
