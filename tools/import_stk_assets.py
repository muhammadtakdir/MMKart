#!/usr/bin/env python3
"""
MMKart Open-Source SuperTuxKart Asset Importer
----------------------------------------------
Imports open-source kart models (Tux, Wilber, Gnu, Konqi, etc.) from an
official SuperTuxKart `stk-assets` or `stk-media` checkout into glTF 2.0
binary (`.glb`) files under `assets/characters/<slug>/model.glb`, and
updates `THIRD_PARTY_LICENSES.md` with the required CC-BY-SA attribution.

Usage examples:
  python tools/import_stk_assets.py --list-recommended
  python tools/import_stk_assets.py --stk-karts /path/to/stk-assets/karts
  python tools/import_stk_assets.py --blender-karts /path/to/stk-media/karts
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import struct
import subprocess
import sys
from pathlib import Path
from typing import Dict, List, Optional, Tuple


RECOMMENDED_KARTS = ["tux", "wilber", "gnu", "konqi"]

SUPPORTED_INFO = """
Official Open-Source SuperTuxKart Asset Repositories:
  1. stk-assets (ready-to-export .spm + textures + licenses.txt):
     https://github.com/supertuxkart/stk-assets
     (or SVN: https://svn.code.sf.net/p/supertuxkart/code/stk-assets)
  2. stk-media (original Blender .blend sources + CC-BY-SA attribution):
     https://svn.code.sf.net/p/supertuxkart/code/media/trunk

License Requirements:
  - SuperTuxKart assets are mostly licensed under CC-BY-SA 3.0 / CC-BY-SA 4.0
    (some individual assets are CC0 or GPL-compatible).
  - You MUST preserve `licenses.txt` attribution when distributing converted
    `.glb` models and share derivative asset modifications under CC-BY-SA.
  - MMKart's Rust code (`src/`) is Apache-2.0 licensed and contains zero GPL
    C++ code from `stk-code`.
"""


def parse_half_float(h: int) -> float:
    return struct.unpack("<e", struct.pack("<H", h))[0]


def parse_spm_file(spm_path: Path) -> Tuple[List[Tuple[float, float, float]], List[Tuple[float, float]], List[int]]:
    """
    Minimal Space-Partitioned Mesh (.spm) binary reader for static/rest-pose
    meshes from SuperTuxKart `stk-assets`.
    Returns (positions, uvs, indices).
    """
    data = spm_path.read_bytes()
    if len(data) < 16 or data[:2] != b"SP":
        raise ValueError(f"Not a valid STK .spm binary file: {spm_path}")

    offset = 2
    header_byte = data[offset]
    offset += 1
    version = header_byte >> 3
    if version < 1:
        raise ValueError(f"Unsupported .spm version {version} in {spm_path}")

    flags = data[offset]
    offset += 1
    has_normal = bool(flags & 0x01)
    has_vcolor = bool(flags & 0x02)
    has_tangent = bool(flags & 0x04)

    # Bounding box (6 floats: min xyz, max xyz)
    offset += 24

    mat_count = struct.unpack_from("<H", data, offset)[0]
    offset += 2
    for _ in range(mat_count):
        if offset >= len(data):
            break
        tex1_len = data[offset]
        offset += 1 + tex1_len
        if offset >= len(data):
            break
        tex2_len = data[offset]
        offset += 1 + tex2_len

    if offset + 2 > len(data):
        raise ValueError(f"Truncated .spm mesh table in {spm_path}")

    # Read vertex & index counts of meshes (sector count + mesh count)
    sector_count = struct.unpack_from("<H", data, offset)[0]
    offset += 2

    all_positions: List[Tuple[float, float, float]] = []
    all_uvs: List[Tuple[float, float]] = []
    all_indices: List[int] = []

    for _ in range(max(1, sector_count)):
        if offset + 2 > len(data):
            break
        mesh_count = struct.unpack_from("<H", data, offset)[0]
        offset += 2
        for _ in range(mesh_count):
            if offset + 8 > len(data):
                break
            vtx_count, idx_count, _mat_id = struct.unpack_from("<IIH", data, offset)
            offset += 10
            if vtx_count == 0 or idx_count == 0 or vtx_count > 500_000:
                break

            base_vertex = len(all_positions)
            for _v in range(vtx_count):
                if offset + 12 > len(data):
                    break
                px, py, pz = struct.unpack_from("<fff", data, offset)
                offset += 12
                # Flip Z from STK forward (+Z) to glTF/Bevy (-Z forward)
                all_positions.append((px, py, -pz))

                if has_normal and offset + 4 <= len(data):
                    offset += 4  # packed 10-10-10-2 normal
                if has_vcolor and offset + 4 <= len(data):
                    offset += 4  # RGBA8 color

                # UV0 (2 half-floats)
                if offset + 4 <= len(data):
                    u_h, v_h = struct.unpack_from("<HH", data, offset)
                    offset += 4
                    all_uvs.append((parse_half_float(u_h), parse_half_float(v_h)))
                else:
                    all_uvs.append((0.0, 0.0))

                if has_tangent and offset + 4 <= len(data):
                    offset += 4

            idx_fmt = "<H" if vtx_count < 65536 else "<I"
            idx_size = 2 if vtx_count < 65536 else 4
            for _i in range(idx_count):
                if offset + idx_size > len(data):
                    break
                idx_val = struct.unpack_from(idx_fmt, data, offset)[0]
                offset += idx_size
                all_indices.append(base_vertex + idx_val)

    if not all_positions or not all_indices:
        raise ValueError(f"Could not extract geometry from {spm_path}")

    return all_positions, all_uvs, all_indices


def write_glb(
    out_glb: Path,
    positions: List[Tuple[float, float, float]],
    uvs: List[Tuple[float, float]],
    indices: List[int],
    texture_png: Optional[Path] = None,
) -> None:
    pos_bytes = b"".join(struct.pack("<fff", *p) for p in positions)
    uv_bytes = b"".join(struct.pack("<ff", *uv) for uv in uvs)
    idx_bytes = b"".join(struct.pack("<I", i) for i in indices)

    tex_bytes = b""
    if texture_png and texture_png.exists():
        tex_bytes = texture_png.read_bytes()

    def pad4(b: bytes) -> bytes:
        rem = len(b) % 4
        return b + (b"\x00" * ((4 - rem) % 4))

    pos_off = 0
    pos_len = len(pos_bytes)
    bin_chunks = [pad4(pos_bytes)]

    uv_off = sum(len(c) for c in bin_chunks)
    uv_len = len(uv_bytes)
    bin_chunks.append(pad4(uv_bytes))

    idx_off = sum(len(c) for c in bin_chunks)
    idx_len = len(idx_bytes)
    bin_chunks.append(pad4(idx_bytes))

    buffer_views = [
        {"buffer": 0, "byteOffset": pos_off, "byteLength": pos_len, "target": 34962},
        {"buffer": 0, "byteOffset": uv_off, "byteLength": uv_len, "target": 34962},
        {"buffer": 0, "byteOffset": idx_off, "byteLength": idx_len, "target": 34963},
    ]

    min_p = [min(p[i] for p in positions) for i in range(3)]
    max_p = [max(p[i] for p in positions) for i in range(3)]

    gltf: Dict = {
        "asset": {"version": "2.0", "generator": "MMKart STK Asset Importer"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0, "name": out_glb.parent.name}],
        "meshes": [
            {
                "primitives": [
                    {
                        "attributes": {"POSITION": 0, "TEXCOORD_0": 1},
                        "indices": 2,
                        "material": 0,
                    }
                ]
            }
        ],
        "accessors": [
            {
                "bufferView": 0,
                "componentType": 5126,
                "count": len(positions),
                "type": "VEC3",
                "min": min_p,
                "max": max_p,
            },
            {
                "bufferView": 1,
                "componentType": 5126,
                "count": len(uvs),
                "type": "VEC2",
            },
            {
                "bufferView": 2,
                "componentType": 5125,
                "count": len(indices),
                "type": "SCALAR",
            },
        ],
        "materials": [
            {
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "metallicFactor": 0.1,
                    "roughnessFactor": 0.7,
                }
            }
        ],
        "bufferViews": buffer_views,
    }

    if tex_bytes:
        tex_off = sum(len(c) for c in bin_chunks)
        bin_chunks.append(pad4(tex_bytes))
        buffer_views.append(
            {"buffer": 0, "byteOffset": tex_off, "byteLength": len(tex_bytes)}
        )
        gltf["images"] = [{"bufferView": 3, "mimeType": "image/png"}]
        gltf["textures"] = [{"source": 0}]
        gltf["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = {"index": 0}

    bin_blob = b"".join(bin_chunks)
    gltf["buffers"] = [{"byteLength": len(bin_blob)}]

    json_bytes = json.dumps(gltf, separators=(",", ":")).encode("utf-8")
    while len(json_bytes) % 4 != 0:
        json_bytes += b" "

    total_len = 12 + 8 + len(json_bytes) + 8 + len(bin_blob)
    header = struct.pack("<III", 0x46546C67, 2, total_len)
    json_chunk = struct.pack("<II", len(json_bytes), 0x4E4F534A) + json_bytes
    bin_chunk = struct.pack("<II", len(bin_blob), 0x004E4942) + bin_blob

    out_glb.parent.mkdir(parents=True, exist_ok=True)
    out_glb.write_bytes(header + json_chunk + bin_chunk)


def record_license(kart_dir: Path, slug: str, repo_root: Path) -> None:
    lic_file = kart_dir / "licenses.txt"
    attribution = "CC-BY-SA (see upstream STK licenses.txt)"
    if lic_file.exists():
        text = lic_file.read_text(encoding="utf-8", errors="ignore").strip()
        first_line = " | ".join(line.strip() for line in text.splitlines()[:4] if line.strip())
        if first_line:
            attribution = first_line[:180]

    third_party = repo_root / "THIRD_PARTY_LICENSES.md"
    entry = f"- **{slug}** (`assets/characters/{slug}/model.glb`): {attribution}\n"
    if third_party.exists():
        existing = third_party.read_text(encoding="utf-8")
        if f"**{slug}** (`assets/characters/{slug}/model.glb`)" not in existing:
            third_party.write_text(existing.rstrip() + "\n" + entry, encoding="utf-8")


def import_stk_karts(stk_karts_dir: Path, repo_root: Path, slugs: List[str]) -> int:
    converted = 0
    for slug in slugs:
        kdir = stk_karts_dir / slug
        if not kdir.exists():
            print(f"[skip] {slug}: folder not found at {kdir}")
            continue

        spm_files = sorted(kdir.glob("*.spm"))
        if not spm_files:
            print(f"[skip] {slug}: no .spm mesh found in {kdir}")
            continue

        # Prefer character model or main kart .spm
        preferred = next(
            (p for p in spm_files if slug in p.stem.lower() or "kart" in p.stem.lower()),
            spm_files[0],
        )
        png_files = sorted(kdir.glob("*.png"))
        tex = png_files[0] if png_files else None

        out_glb = repo_root / "assets" / "characters" / slug / "model.glb"
        try:
            positions, uvs, indices = parse_spm_file(preferred)
            write_glb(out_glb, positions, uvs, indices, tex)
            record_license(kdir, slug, repo_root)
            print(f"[ok] Converted {preferred.name} -> {out_glb} ({len(positions)} verts)")
            converted += 1
        except Exception as exc:
            print(f"[warn] {slug}: direct .spm parse failed ({exc}). Try --blender-karts mode.")
    return converted


def import_blender_karts(blender_karts_dir: Path, repo_root: Path, slugs: List[str]) -> int:
    blender = shutil.which("blender")
    if not blender:
        print("Error: `blender` executable not found on PATH for --blender-karts mode.")
        return 1

    converted = 0
    for slug in slugs:
        kdir = blender_karts_dir / slug
        blends = sorted(kdir.glob("*.blend")) if kdir.exists() else []
        if not blends:
            print(f"[skip] {slug}: no .blend found in {kdir}")
            continue
        out_glb = repo_root / "assets" / "characters" / slug / "model.glb"
        out_glb.parent.mkdir(parents=True, exist_ok=True)
        py_expr = (
            "import bpy; "
            f"bpy.ops.export_scene.gltf(filepath=r'{out_glb}', export_format='GLB')"
        )
        res = subprocess.run(
            [blender, "-b", str(blends[0]), "--python-expr", py_expr],
            capture_output=True,
            text=True,
        )
        if res.returncode == 0 and out_glb.exists():
            record_license(kdir, slug, repo_root)
            print(f"[ok] Blender exported {blends[0].name} -> {out_glb}")
            converted += 1
        else:
            print(f"[warn] Blender export failed for {slug}: {res.stderr[:240]}")
    return 0 if converted > 0 else 1


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Import open-source SuperTuxKart karts (.spm or .blend) into MMKart .glb models."
    )
    parser.add_argument(
        "--stk-karts",
        type=Path,
        help="Path to stk-assets/karts directory containing tux/, wilber/, gnu/, konqi/",
    )
    parser.add_argument(
        "--blender-karts",
        type=Path,
        help="Path to stk-media/karts directory containing .blend files (requires Blender)",
    )
    parser.add_argument(
        "--karts",
        nargs="+",
        default=RECOMMENDED_KARTS,
        help="Kart slugs to import (default: tux wilber gnu konqi)",
    )
    parser.add_argument(
        "--list-recommended",
        action="store_true",
        help="Show official STK asset repositories and license requirements",
    )
    args = parser.parse_args()

    if args.list_recommended:
        print(SUPPORTED_INFO.strip())
        return 0

    repo_root = Path(__file__).resolve().parent.parent
    if args.stk_karts:
        count = import_stk_karts(args.stk_karts, repo_root, args.karts)
        return 0 if count > 0 else 1
    if args.blender_karts:
        return import_blender_karts(args.blender_karts, repo_root, args.karts)

    parser.print_help()
    return 0


if __name__ == "__main__":
    sys.exit(main())
