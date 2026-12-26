#!/usr/bin/env python3
"""
Optional CLI helper to convert an OpenStreetMap GPX or GeoJSON route
into an MMKart `assets/tracks/track_*.json` circuit file.

Note: You can also import `.gpx` and `.geojson` files directly inside the
MMKart game UI via Select Racer & Track -> `+ Import OSM / GPX`.
"""

from __future__ import annotations

import argparse
import json
import math
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import List, Tuple


def parse_gpx(path: Path) -> List[Tuple[float, float, float]]:
    tree = ET.parse(path)
    root = tree.getroot()
    pts: List[Tuple[float, float, float]] = []
    for elem in root.iter():
        tag = elem.tag.split("}")[-1]
        if tag in ("trkpt", "rtept"):
            lat = float(elem.attrib["lat"])
            lon = float(elem.attrib["lon"])
            ele = 0.0
            for child in elem:
                if child.tag.split("}")[-1] == "ele" and child.text:
                    ele = float(child.text.strip())
            pts.append((lat, lon, ele))
    return pts


def parse_geojson(path: Path) -> List[Tuple[float, float, float]]:
    data = json.loads(path.read_text(encoding="utf-8"))
    coords = []

    def walk(obj):
        nonlocal coords
        if coords or not isinstance(obj, dict):
            return
        t = obj.get("type")
        if t == "FeatureCollection":
            for f in obj.get("features", []):
                walk(f)
        elif t == "Feature":
            walk(obj.get("geometry"))
        elif t == "LineString":
            coords = obj.get("coordinates", [])
        elif t == "MultiLineString":
            for line in obj.get("coordinates", []):
                coords.extend(line)
        elif t == "Polygon":
            rings = obj.get("coordinates", [])
            if rings:
                coords = rings[0]

    walk(data)
    return [(float(c[1]), float(c[0]), float(c[2]) if len(c) > 2 else 0.0) for c in coords]


def build_track_json(pts: List[Tuple[float, float, float]], name: str, track_id: int) -> dict:
    if len(pts) < 4:
        raise ValueError("Route needs at least 4 GPS points")

    n = len(pts)
    mean_lat = sum(p[0] for p in pts) / n
    mean_lon = sum(p[1] for p in pts) / n
    cos_lat = max(0.2, abs(math.cos(math.radians(mean_lat))))
    eles = [p[2] for p in pts]
    min_e, max_e = min(eles), max(eles)
    span_e = max(1.0, max_e - min_e)

    local = []
    for lat, lon, ele in pts:
        x = (lon - mean_lon) * 111320.0 * cos_lat
        z = -(lat - mean_lat) * 111132.0
        y = ((ele - min_e) / span_e) * 10.0 if (max_e - min_e) > 0.5 else 0.0
        if not local or math.dist(local[-1], (x, y, z)) > 2.0:
            local.append((x, y, z))

    if len(local) > 4 and math.dist(local[0], local[-1]) < 10.0:
        local.pop()

    cum = [0.0]
    for i in range(len(local)):
        a = local[i]
        b = local[(i + 1) % len(local)]
        cum.append(cum[-1] + math.dist(a, b))
    total = cum[-1]
    scale = 680.0 / total if total < 620.0 else (920.0 / total if total > 1100.0 else 1.0)

    cps = []
    target_cps = 18
    for i in range(target_cps):
        d = (i / target_cps) * total
        seg = 0
        while seg + 1 < len(local) and cum[seg + 1] < d:
            seg += 1
        span = max(1e-4, cum[seg + 1] - cum[seg])
        t = max(0.0, min(1.0, (d - cum[seg]) / span))
        a = local[seg]
        b = local[(seg + 1) % len(local)]
        p = [
            (a[0] + (b[0] - a[0]) * t) * scale,
            a[1] + (b[1] - a[1]) * t,
            (a[2] + (b[2] - a[2]) * t) * scale,
        ]
        cps.append({"pos": p, "bank_rad": 0.0, "road_width": 15.5})

    return {
        "id": track_id,
        "name": name[:24],
        "subtitle": "OSM Street Circuit - Map data OpenStreetMap",
        "theme": "CityAsphalt",
        "attribution": "Map data (c) OpenStreetMap contributors (ODbL)",
        "points": cps,
        "buildings": [],
    }


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Convert OpenStreetMap GPX/GeoJSON route into MMKart custom track JSON."
    )
    parser.add_argument("input", type=Path, help="Input .gpx or .geojson file")
    parser.add_argument("--name", default=None, help="Track display name")
    parser.add_argument("--id", type=int, default=10, help="Numeric custom track ID")
    args = parser.parse_args()

    pts = parse_gpx(args.input) if args.input.suffix.lower() == ".gpx" else parse_geojson(args.input)
    name = args.name or re.sub(r"[_-]+", " ", args.input.stem).strip() or "OSM Circuit"
    track_def = build_track_json(pts, name, args.id)

    out_dir = Path(__file__).resolve().parent.parent / "assets" / "tracks"
    out_dir.mkdir(parents=True, exist_ok=True)
    slug = re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")
    out_path = out_dir / f"track_{args.id}_{slug}.json"
    out_path.write_text(json.dumps(track_def, indent=2), encoding="utf-8")
    print(f"Wrote {out_path} ({len(track_def['points'])} control points)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
