#!/usr/bin/env python3
"""
Convert 360-degree equirectangular street photos (e.g. from Insta360, Ricoh Theta,
GoPro MAX, or Google Street View exports) into rectilinear building facade photos
(left/right houses & shops facing the street, plus optional side-wall ad banners)
for MM Kart (`assets/buildings/`).

Requirements:
  pip install pillow
  (optional, much faster for 4K/6K 360 photos: pip install numpy)

Examples:
  python tools/extract_360_facades.py path/to/street360.jpg
  python tools/extract_360_facades.py path/to/360_folder/ --out assets/buildings --fov 82 --pitch 6
"""

import argparse
import math
from pathlib import Path
from PIL import Image


def equirect_to_rectilinear(img: Image.Image, yaw_deg: float, pitch_deg: float, fov_deg: float, size: int) -> Image.Image:
    src = img.convert("RGB")
    sw, sh = src.size
    yaw = math.radians(yaw_deg)
    pitch = math.radians(pitch_deg)
    f = 0.5 * size / math.tan(math.radians(fov_deg) * 0.5)

    cy, sy = math.cos(yaw), math.sin(yaw)
    cp, sp = math.cos(pitch), math.sin(pitch)

    try:
        import numpy as np  # type: ignore

        src_arr = np.asarray(src)
        xs = np.arange(size, dtype=np.float32) - (size * 0.5 - 0.5)
        ys = np.arange(size, dtype=np.float32) - (size * 0.5 - 0.5)
        gx, gy = np.meshgrid(xs, ys)
        dx = gx
        dy = -gy
        dz = np.full_like(gx, f)

        # Pitch around X then Yaw around Y
        y1 = dy * cp - dz * sp
        z1 = dy * sp + dz * cp
        x2 = dx * cy + z1 * sy
        z2 = -dx * sy + z1 * cy

        norm = np.sqrt(x2 * x2 + y1 * y1 + z2 * z2)
        lon = np.arctan2(x2, z2)
        lat = np.arcsin(np.clip(y1 / norm, -1.0, 1.0))

        px = np.clip(((lon / (2.0 * math.pi)) + 0.5) * (sw - 1), 0, sw - 1).astype(np.int32)
        py = np.clip((0.5 - (lat / math.pi)) * (sh - 1), 0, sh - 1).astype(np.int32)
        return Image.fromarray(src_arr[py, px], mode="RGB")
    except ImportError:
        pixels = src.load()
        out = Image.new("RGB", (size, size))
        out_px = out.load()
        for py in range(size):
            dy = -(py - (size * 0.5 - 0.5))
            for px in range(size):
                dx = px - (size * 0.5 - 0.5)
                dz = f
                y1 = dy * cp - dz * sp
                z1 = dy * sp + dz * cp
                x2 = dx * cy + z1 * sy
                z2 = -dx * sy + z1 * cy
                norm = math.sqrt(x2 * x2 + y1 * y1 + z2 * z2)
                lon = math.atan2(x2, z2)
                lat = math.asin(max(-1.0, min(1.0, y1 / norm)))
                ix = int(max(0, min(sw - 1, ((lon / (2.0 * math.pi)) + 0.5) * (sw - 1))))
                iy = int(max(0, min(sh - 1, (0.5 - (lat / math.pi)) * (sh - 1))))
                out_px[px, py] = pixels[ix, iy]
        return out


def process_photo(path: Path, out_dir: Path, yaw_offset: float, pitch: float, fov: float, size: int) -> None:
    img = Image.open(path)
    stem = path.stem.replace(" ", "_")

    left = equirect_to_rectilinear(img, yaw_offset - 90.0, pitch, fov, size)
    right = equirect_to_rectilinear(img, yaw_offset + 90.0, pitch, fov, size)

    left_path = out_dir / f"{stem}_left.jpg"
    right_path = out_dir / f"{stem}_right.jpg"
    left.save(left_path, quality=90)
    right.save(right_path, quality=90)
    print(f"Saved {left_path} and {right_path}")


def main() -> None:
    parser = argparse.ArgumentParser(description="Extract left/right building facades from 360 equirectangular street photos.")
    parser.add_argument("input", help="Path to a 360 photo or directory of 360 photos")
    parser.add_argument("--out", default="assets/buildings", help="Output folder (default: assets/buildings)")
    parser.add_argument("--yaw-offset", type=float, default=0.0, help="Forward heading offset in degrees")
    parser.add_argument("--pitch", type=float, default=5.0, help="Upward pitch in degrees (default: 5)")
    parser.add_argument("--fov", type=float, default=85.0, help="Field of view in degrees (default: 85)")
    parser.add_argument("--size", type=int, default=512, help="Output square pixel size (default: 512)")
    args = parser.parse_args()

    inp = Path(args.input)
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)

    exts = {".jpg", ".jpeg", ".png", ".webp"}
    files = [inp] if inp.is_file() else sorted(p for p in inp.iterdir() if p.suffix.lower() in exts)
    if not files:
        raise SystemExit(f"No 360 images found in {inp}")

    for fpath in files:
        process_photo(fpath, out_dir, args.yaw_offset, args.pitch, args.fov, args.size)


if __name__ == "__main__":
    main()
