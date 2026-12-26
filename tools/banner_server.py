#!/usr/bin/env python3
"""
MMKart Sponsor Banner HTTP Server
---------------------------------
Serves `/banners.json` and banner images (PNG/JPG/WebP) from a local directory
over your LAN or HTTP network so every MMKart client or LAN host automatically
displays company/sponsor billboards on the 3D track.

Usage:
  python tools/banner_server.py --dir assets/banners --port 8080
  MMKART_BANNER_URL=http://<YOUR_LAN_IP>:8080/banners.json cargo run --release
"""

from __future__ import annotations

import argparse
import functools
import http.server
import json
import socket
import socketserver
import sys
from pathlib import Path
from typing import List


IMAGE_EXTS = {".png", ".jpg", ".jpeg", ".webp"}


def detect_lan_ip() -> str:
    try:
        sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        sock.connect(("8.8.8.8", 80))
        ip = sock.getsockname()[0]
        sock.close()
        return ip
    except OSError:
        return "127.0.0.1"


def scan_banner_files(banner_dir: Path) -> List[Path]:
    if not banner_dir.exists():
        return []
    return sorted(
        p for p in banner_dir.iterdir()
        if p.is_file() and p.suffix.lower() in IMAGE_EXTS
    )


class BannerHandler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *args, directory: str, campaign: str, rotate_seconds: float, **kwargs):
        self.campaign = campaign
        self.rotate_seconds = rotate_seconds
        super().__init__(*args, directory=directory, **kwargs)

    def do_GET(self) -> None:
        if self.path.split("?", 1)[0] == "/banners.json":
            banner_dir = Path(self.directory)
            files = scan_banner_files(banner_dir)
            payload = {
                "campaign": self.campaign,
                "rotate_seconds": self.rotate_seconds,
                "banners": [
                    {
                        "id": f"banner_{idx}",
                        "title": f.stem.replace("_", " ").replace("-", " "),
                        "image_url": f"/{f.name}",
                    }
                    for idx, f in enumerate(files)
                ],
            }
            body = json.dumps(payload, indent=2).encode("utf-8")
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return

        super().do_GET()


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Serve MMKart trackside sponsor banners (/banners.json + images) over HTTP/LAN."
    )
    parser.add_argument(
        "--dir",
        type=Path,
        default=Path("assets/banners"),
        help="Directory containing sponsor banner images (PNG/JPG/WebP)",
    )
    parser.add_argument(
        "--port",
        type=int,
        default=8080,
        help="HTTP port to listen on (default: 8080)",
    )
    parser.add_argument(
        "--campaign",
        default="Sponsor",
        help="Campaign label displayed in MMKart lobby status",
    )
    parser.add_argument(
        "--rotate",
        type=float,
        default=15.0,
        help="Seconds between billboard rotation steps (default: 15)",
    )
    args = parser.parse_args()

    banner_dir = args.dir.resolve()
    banner_dir.mkdir(parents=True, exist_ok=True)
    files = scan_banner_files(banner_dir)
    lan_ip = detect_lan_ip()

    handler = functools.partial(
        BannerHandler,
        directory=str(banner_dir),
        campaign=args.campaign,
        rotate_seconds=args.rotate,
    )

    with socketserver.ThreadingTCPServer(("0.0.0.0", args.port), handler) as httpd:
        print(f"Serving {len(files)} banner(s) from {banner_dir}")
        print(f"Manifest URL (local): http://127.0.0.1:{args.port}/banners.json")
        print(f"Manifest URL (LAN):   http://{lan_ip}:{args.port}/banners.json")
        print(f"Run MMKart with:      MMKART_BANNER_URL=http://{lan_ip}:{args.port}/banners.json")
        try:
            httpd.serve_forever()
        except KeyboardInterrupt:
            print("\nBanner server stopped.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
