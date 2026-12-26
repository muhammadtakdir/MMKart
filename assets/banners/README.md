# Track Sponsor Banners (`assets/banners/`)

MMKart automatically places **10 trackside 3D billboards** plus the **Start/Finish Gantry banner** on every circuit. Banner textures are kept cleanly separated from optional CC-BY-SA character models so commercial sponsor branding works cleanly under **Apache-2.0**.

## 3 Ways Banners Load Automatically

1. **Local Folder (`assets/banners/`)**:
   Drop any `512x128` (4:1 landscape) `.png`, `.jpg`, or `.webp` images into `assets/banners/`. MMKart loads up to 8 images automatically at startup (or when clicking `Reload Banners` in the LAN Lobby).
2. **HTTP Network Server (Company / Event Server)**:
   Copy `config.example.json` to `config.json` and set `server_url` (or set env var `MMKART_BANNER_URL`), e.g.:
   ```bash
   python tools/banner_server.py --dir assets/banners --port 8080 --campaign "AcmeCorp"
   MMKART_BANNER_URL=http://192.168.1.10:8080/banners.json cargo run --release
   ```
3. **Automatic LAN Sync (Host -> Clients)**:
   When hosting a LAN room, the Host automatically transfers its active banners (local or fetched from HTTP) to every joining Client over UDP (`BannerChunk`), so all PC and Android players see the exact same company banners on the track.
