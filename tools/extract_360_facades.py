#!/usr/bin/env python3
"""
Build real-street tracks and exact left/right house & shopfront building facades
for MM Kart from 360-degree equirectangular photos (Insta360, Ricoh Theta,
GoPro MAX, Street View Studio exports, etc.).

Supports 3 workflows:
1. Simple extraction (places *_left.jpg / *_right.jpg into assets/buildings/):
     python tools/extract_360_facades.py foto360.jpg

2. Attach a folder of 360 photos cleanly to an existing OSM track JSON
   (maps left/right photos in order along the track buildings):
     python tools/extract_360_facades.py folder_360/ --track assets/tracks/sinjai.json

3. Create a brand-new real-street track directly from GPS-tagged 360 photos
   (builds track spline from EXIF GPS + places left/right building facades at
    their exact capture locations):
     python tools/extract_360_facades.py folder_360/ --create-track "Jalan Ahmad Yani"

Requirements:
  pip install pillow
  (optional for fast 4K/6K projection: pip install numpy)
"""

import argparse
import json
import math
import re
from pathlib import Path
from typing import Dict, List, Optional, Tuple
from PIL import ExifTags, Image


def _rational_to_float(val) -> float:
    try:
        if hasattr(val, "numerator") and hasattr(val, "denominator"):
            return float(val.numerator) / float(val.denominator or 1)
        if isinstance(val, tuple) and len(val) == 2:
            return float(val[0]) / float(val[1] or 1)
        return float(val)
    except Exception:
        return 0.0


def _dms_to_deg(dms, ref: str) -> Optional[float]:
    if not dms or len(dms) < 3:
        return None
    deg = _rational_to_float(dms[0]) + _rational_to_float(dms[1]) / 60.0 + _rational_to_float(dms[2]) / 3600.0
    if isinstance(ref, bytes):
        ref = ref.decode("ascii", errors="ignore")
    if ref in ("S", "W"):
        deg = -deg
    return deg


def read_exif_gps_and_time(img: Image.Image) -> Tuple[Optional[float], Optional[float], float, str]:
    lat: Optional[float] = None
    lon: Optional[float] = None
    alt: float = 0.0
    dt_str: str = ""

    try:
        exif = img.getexif()
        if exif:
            dt_str = str(exif.get(36867) or exif.get(306) or "")
            gps_ifd = None
            try:
                gps_ifd = exif.get_ifd(ExifTags.IFD.GPSInfo)
            except Exception:
                raw_gps = exif.get(34853)
                if isinstance(raw_gps, dict):
                    gps_ifd = raw_gps
            if gps_ifd:
                lat = _dms_to_deg(gps_ifd.get(2), gps_ifd.get(1, "N"))
                lon = _dms_to_deg(gps_ifd.get(4), gps_ifd.get(3, "E"))
                if 6 in gps_ifd:
                    alt = _rational_to_float(gps_ifd[6])
    except Exception:
        pass

    return lat, lon, alt, dt_str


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


def slugify(name: str) -> str:
    s = re.sub(r"[^a-zA-Z0-9]+", "_", name.strip().lower()).strip("_")
    return s or "street_360"


def project_latlon_to_meters(points_gps: List[Tuple[float, float, float]]) -> List[List[float]]:
    lat0 = sum(p[0] for p in points_gps) / len(points_gps)
    lon0 = sum(p[1] for p in points_gps) / len(points_gps)
    ele0 = points_gps[0][2]
    cos_lat = math.cos(math.radians(lat0))
    earth_r = 6_371_000.0
    out = []
    for lat, lon, alt in points_gps:
        x = math.radians(lon - lon0) * earth_r * cos_lat
        z = -math.radians(lat - lat0) * earth_r
        y = max(-4.0, min(20.0, alt - ele0))
        out.append([round(x, 3), round(y, 3), round(z, 3)])
    return out


def next_track_id(tracks_dir: Path) -> int:
    max_id = 0
    if tracks_dir.is_dir():
        for p in tracks_dir.glob("*.json"):
            try:
                data = json.loads(p.read_text(encoding="utf-8"))
                max_id = max(max_id, int(data.get("id", 0)))
            except Exception:
                pass
    return max_id + 1


def extract_all(files: List[Path], out_dir: Path, yaw_offset: float, pitch: float, fov: float, size: int) -> List[Dict]:
    out_dir.mkdir(parents=True, exist_ok=True)
    records = []
    for idx, fpath in enumerate(files):
        img = Image.open(fpath)
        lat, lon, alt, dt_str = read_exif_gps_and_time(img)
        stem = f"{idx:03d}_{slugify(fpath.stem)}"
        left_path = out_dir / f"{stem}_left.jpg"
        right_path = out_dir / f"{stem}_right.jpg"

        equirect_to_rectilinear(img, yaw_offset - 90.0, pitch, fov, size).save(left_path, quality=90)
        equirect_to_rectilinear(img, yaw_offset + 90.0, pitch, fov, size).save(right_path, quality=90)
        records.append({
            "source": str(fpath),
            "dt": dt_str,
            "lat": lat,
            "lon": lon,
            "alt": alt,
            "left": left_path.as_posix(),
            "right": right_path.as_posix(),
        })
        print(f"[{idx + 1}/{len(files)}] Extracted {left_path.as_posix()} and {right_path.as_posix()}")

    # Sort by EXIF capture time if present across all records
    if records and all(r["dt"] for r in records):
        records.sort(key=lambda r: (r["dt"], r["source"]))
    return records


def attach_to_existing_track(track_path: Path, records: List[Dict], facade_dir: Path) -> None:
    data = json.loads(track_path.read_text(encoding="utf-8"))
    pts = data.get("points", [])
    buildings = data.get("buildings", [])
    if not buildings or not records:
        raise SystemExit("Track JSON needs non-empty 'buildings' and at least 1 extracted 360 photo.")

    # Project track center polyline to assign normalized s [0..1] along loop to every building
    n_pts = len(pts)
    cum = [0.0] * max(1, n_pts)
    for i in range(1, n_pts):
        dx = pts[i]["pos"][0] - pts[i - 1]["pos"][0]
        dz = pts[i]["pos"][2] - pts[i - 1]["pos"][2]
        cum[i] = cum[i - 1] + math.hypot(dx, dz)
    total_len = cum[-1] if cum[-1] > 1.0 else 1.0

    for b in buildings:
        bx, bz = b["pos"][0], b["pos"][2]
        best_i = 0
        best_d2 = float("inf")
        for i, pt in enumerate(pts):
            dx = bx - pt["pos"][0]
            dz = bz - pt["pos"][2]
            d2 = dx * dx + dz * dz
            if d2 < best_d2:
                best_d2 = d2
                best_i = i
        frac = cum[best_i] / total_len
        rec = records[min(len(records) - 1, int(round(frac * (len(records) - 1))))]

        # Determine left/right side using existing field or cross product with forward tangent
        side = float(b.get("side", 0.0))
        if abs(side) < 0.1 and n_pts >= 2:
            p0 = pts[best_i]["pos"]
            p1 = pts[(best_i + 1) % n_pts]["pos"]
            fx, fz = p1[0] - p0[0], p1[2] - p0[2]
            # Right vector = (-fz, fx) in XZ plane? Wait: forward x UP(0,1,0) = (-fz, 0, fx)
            rx, rz = -fz, fx
            dot = (bx - p0[0]) * rx + (bz - p0[2]) * rz
            side = -1.0 if dot < 0.0 else 1.0
            b["side"] = side

        b["facade_image"] = rec["left"] if side < 0.0 else rec["right"]

    data["facade_dir"] = facade_dir.as_posix()
    track_path.write_text(json.dumps(data, indent=2), encoding="utf-8")
    print(f"Updated {len(buildings)} buildings in {track_path} with matched _left/_right facades.")


def create_track_from_gps_photos(track_name: str, records: List[Dict], facade_dir: Path, tracks_dir: Path) -> None:
    gps_records = [r for r in records if r["lat"] is not None and r["lon"] is not None]
    if len(gps_records) < 4:
        raise SystemExit(
            f"Need at least 4 GPS-tagged 360 photos to create a track geometry (found {len(gps_records)}). "
            "Or use '--track assets/tracks/<existing>.json' with an OSM/GPX track."
        )

    xyz = project_latlon_to_meters([(r["lat"], r["lon"], r["alt"]) for r in gps_records])

    # Filter duplicate points < 12m apart so control polyline stays smooth
    filtered_pts = []
    filtered_recs = []
    for pos, rec in zip(xyz, gps_records):
        if not filtered_pts or math.hypot(pos[0] - filtered_pts[-1][0], pos[2] - filtered_pts[-1][2]) >= 12.0:
            filtered_pts.append(pos)
            filtered_recs.append(rec)

    if len(filtered_pts) < 4:
        raise SystemExit("GPS points are too close together (< 12m spread); capture photos further apart along the street.")

    control_points = [
        {"pos": p, "bank_rad": 0.0, "road_width": 14.0}
        for p in filtered_pts
    ]

    buildings = []
    n = len(filtered_pts)
    for i in range(n):
        p0 = filtered_pts[i]
        p1 = filtered_pts[(i + 1) % n]
        dx = p1[0] - p0[0]
        dz = p1[2] - p0[2]
        seg_len = max(1.0, math.hypot(dx, dz))
        fx, fz = dx / seg_len, dz / seg_len
        rx, rz = -fz, fx
        yaw = math.atan2(-fx, -fz)
        rec = filtered_recs[i]

        for side in (-1.0, 1.0):
            dist_out = 16.5
            bx = p0[0] + rx * side * dist_out
            bz = p0[2] + rz * side * dist_out
            h = 9.0 + (i % 4) * 2.5
            buildings.append({
                "pos": [round(bx, 2), round(p0[1] + h * 0.5 - 0.5, 2), round(bz, 2)],
                "size": [9.0, round(h, 2), 11.0],
                "yaw": round(yaw, 4),
                "side": side,
                "facade_image": rec["left"] if side < 0.0 else rec["right"],
                "side_image": None,
            })

    slug = slugify(track_name)
    tracks_dir.mkdir(parents=True, exist_ok=True)
    tid = next_track_id(tracks_dir)
    out_track = tracks_dir / f"{slug}.json"
    track_def = {
        "id": tid,
        "name": track_name,
        "subtitle": f"Real-street 360 circuit ({len(filtered_pts)} photo stops)",
        "theme": "CityAsphalt",
        "attribution": "Custom 360 Street Photos",
        "facade_dir": facade_dir.as_posix(),
        "points": control_points,
        "buildings": buildings,
    }
    out_track.write_text(json.dumps(track_def, indent=2), encoding="utf-8")
    print(f"Created real-street 360 track '{track_name}' at {out_track} ({len(buildings)} buildings).")


def main() -> None:
    parser = argparse.ArgumentParser(description="Extract left/right facades and build real-street tracks from 360 photos.")
    parser.add_argument("input", help="Path to a 360 photo or folder of 360 photos")
    parser.add_argument("--out", default=None, help="Output folder for facade images (default: assets/buildings[/<track>])")
    parser.add_argument("--track", default=None, help="Existing track JSON in assets/tracks/ to map left/right facades onto")
    parser.add_argument("--create-track", default=None, help="Create a new track JSON in assets/tracks/ from GPS-tagged 360 photos")
    parser.add_argument("--yaw-offset", type=float, default=0.0, help="Forward heading offset in degrees")
    parser.add_argument("--pitch", type=float, default=5.0, help="Upward pitch in degrees (default: 5)")
    parser.add_argument("--fov", type=float, default=85.0, help="Field of view in degrees (default: 85)")
    parser.add_argument("--size", type=int, default=512, help="Output square pixel size (default: 512)")
    args = parser.parse_args()

    inp = Path(args.input)
    exts = {".jpg", ".jpeg", ".png", ".webp"}
    files = [inp] if inp.is_file() else sorted(p for p in inp.iterdir() if p.suffix.lower() in exts)
    if not files:
        raise SystemExit(f"No 360 images found in {inp}")

    if args.out:
        out_dir = Path(args.out)
    elif args.create_track:
        out_dir = Path("assets/buildings") / slugify(args.create_track)
    elif args.track:
        out_dir = Path("assets/buildings") / slugify(Path(args.track).stem)
    else:
        out_dir = Path("assets/buildings")

    records = extract_all(files, out_dir, args.yaw_offset, args.pitch, args.fov, args.size)

    if args.create_track:
        create_track_from_gps_photos(args.create_track, records, out_dir, Path("assets/tracks"))
    elif args.track:
        attach_to_existing_track(Path(args.track), records, out_dir)


if __name__ == "__main__":
    main()
