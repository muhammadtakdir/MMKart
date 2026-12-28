# MMKart

**MMKart** is a cross-platform 3D arcade kart racing game built from scratch in **Rust + Bevy** (`0.16`), inspired by **SuperTuxKart**, with first-person cockpit driving, a custom cartoon human editor with uploadable face photos, optional open-source SuperTuxKart character asset import, real-street 360° & OpenStreetMap tracks, and UDP LAN multiplayer.

> **[Buku Panduan Lengkap MMKart (Bahasa Indonesia)](docs/PANDUAN_MMKART.md)** — Panduan lengkap penggunaan, kustomisasi pemain & foto wajah, pembuatan lintasan dari OpenStreetMap & foto 360°, foto fasad gedung & dinding samping, pengelolaan iklan/banner sponsor, hingga multiplayer LAN.

## Download / Unduh MMKart

- **[Download Latest Release (Portable & Installer)](https://github.com/muhammadtakdir/MMKart/releases/latest)** | **[All Releases](https://github.com/muhammadtakdir/MMKart/releases)** | **[Latest CI Builds / Artifacts (GitHub Actions)](https://github.com/muhammadtakdir/MMKart/actions)**

| Platform | Portable Version | Installer / Package |
| :--- | :--- | :--- |
| **Windows (x64)** | `MMKart-windows-x86_64-portable.zip` *(extract & run `mmkart.exe`)* | `MMKart-windows-x86_64-setup.exe` |
| **Linux (Ubuntu x64)** | `MMKart-linux-x86_64-portable.tar.gz` | `MMKart-linux-x86_64.deb` (`sudo apt install ./MMKart-linux-x86_64.deb`) |
| **macOS (Apple Silicon)** | `MMKart-macos-arm64-portable.tar.gz` | — |
| **Android (`arm64-v8a`)** | — | `MMKart-android-arm64.apk` |

> **Cara mengunduh cepat:** Klik **[Latest Release](https://github.com/muhammadtakdir/MMKart/releases/latest)** di atas (atau bagian **Releases** di sidebar kanan). Jika ingin build pengembangan terbaru (*termasuk `MMKart-Android-APK`*), buka **[Actions](https://github.com/muhammadtakdir/MMKart/actions)** → pilih run yang centang hijau → scroll ke bagian **Artifacts** di paling bawah halaman **Summary**.

## Features

- **Cross-Platform**: Targets **Windows, Linux (Ubuntu), macOS, and Android** from one Rust codebase.
- **Dual Camera Modes (Toggle live with `V` / `C` or HUD button)**:
  - **Chase View (Third-Person)**: Smooth spring-damped camera with dynamic boost FOV and rear-view mirror (`B` / `Tab`).
  - **Cockpit View (First-Person)**: Driver eye-level camera inside the kart showing the turning steering wheel, driver hands, dashboard LEDs, and kart nose ahead (local driver head is automatically hidden to prevent clipping).
- **Characters**:
  - Built-in Apache-2.0 procedural 3D **Tux, Wilber, Gnu, Konqi**.
  - Optional **STK Open-Source Importer** (`tools/import_stk_assets.py`) to convert `.spm` or `.blend` character models from `stk-assets` / `stk-media` into `assets/characters/<slug>/model.glb` with CC-BY-SA attribution.
  - **Custom Cartoon Human**: Choose hair style, hair color, skin tone, racing suit color, accessory, and kart color, **plus upload or drag-and-drop a face photo (PNG/JPG/WebP)** with zoom, vertical offset, cartoon filter, and oval alpha-feathered 3D face mapping.
- **LAN Multiplayer**:
  - UDP broadcast room discovery on port `37421` + direct IP connect fallback on port `37420`.
  - Automatic chunked transfer of custom face photos over LAN so every player sees each other's custom faces in the race.
- **2 Procedural 3D Circuits + OpenStreetMap / GPX & 360° Real-Street Track Import**:
  - **Meadow Circuit** & **Canyon Loop** with track minimap preview, random weather (`Clear`, `Rain` with puddles & streetlamps, `Snow`), crossing chickens, animated `>>>` boost pads, ribboned gift item boxes (`Turbo`, `Shield`, `Cake`, yellow `Banana` peel), brake/reverse kart lights, procedural BGM/engine audio, and AI difficulties (`Beginner`, `Intermediate`, `Expert`).
  - Import any real-world street loop (`.gpx` / `.geojson` exported from OpenStreetMap via `brouter.de` or `geojson.io`) directly in-game via **Racer & Track → `+ Import OSM / GPX`** (see [assets/tracks/README.md](assets/tracks/README.md)).
  - Extract left/right shop & house building facades or generate GPS-tagged real-street tracks directly from 360° equirectangular photos via `tools/extract_360_facades.py`, and customize building fronts/side-wall ads under `assets/buildings/`.
- **Graphical Sponsor Banner Manager & Automatic LAN/HTTP Sync**:
  - Manage billboards directly inside the game (**Main Menu → `Sponsor Banners (Host)`** or **LAN Multiplayer → `Manage Banners`**): upload multiple PNG/JPG/WebP images, drag-and-drop, preview, remove, set rotation speed, and auto-sync to all LAN clients.
  - Also supports optional HTTP manifest sync (`MMKART_BANNER_URL` / `assets/banners/config.json`).

## Automatic Network Sponsor Banners

Open **`Manage Banners`** inside the LAN Multiplayer Host screen (or `Sponsor Banners (Host)` on the Main Menu) to upload company/sponsor images graphically—no Python required. When hosting a LAN room, connected clients automatically receive the Host's active banners over UDP.

*(Optional)* For centralized HTTP serving across multiple rooms, you can also run `python tools/banner_server.py --dir assets/banners --port 8080` and set `MMKART_BANNER_URL` (see [assets/banners/README.md](assets/banners/README.md)).

## License & Commercial Use

- **Engine & Original Code (`src/`)**: Licensed under **[Apache-2.0](LICENSE)** — allows commercial use, monetization (such as in-track company/sponsor banners synced over LAN or network), and commercial events, with patent protection and trademark separation.
- **Third-Party Open-Source Assets**: Optional SuperTuxKart character imports follow **CC-BY-SA 3.0 / 4.0** (commercial use permitted with attribution; see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).

## Quick Start (Desktop)

### Windows
Open a Visual Studio Developer Command Prompt (or ensure MSVC `link.exe` is in `PATH`) and run:
```bash
cargo run --release
```
*(MMKart defaults to DirectX 12 (`DX12`) on Windows to avoid dual-GPU Vulkan enumeration hangs. You can override the GPU or backend with `WGPU_POWER_PREF=low`—for example to prefer Intel UHD integrated graphics—or `WGPU_BACKEND=vulkan`.)*

### Linux / Ubuntu
Install Bevy system dependencies first:
```bash
sudo apt-get install -y g++ pkg-config libx11-dev libasound2-dev libudev-dev libxkbcommon-x11-dev libwayland-dev
cargo run --release
```

### macOS
```bash
cargo run --release
```

### Android
See [android/README.md](android/README.md), [android/build_android.ps1](android/build_android.ps1), or download the prebuilt `MMKart-Android-APK` artifact from the **Build Android APK** GitHub Actions workflow.

## Publishing Releases (Portable & Installer)

Both **Portable** archives (`MMKart-windows-x86_64-portable.zip`, `MMKart-linux-x86_64-portable.tar.gz`, `MMKart-macos-arm64-portable.tar.gz`) and **Installers** (`MMKart-windows-x86_64-setup.exe` via [packaging/windows/mmkart.iss](packaging/windows/mmkart.iss), `MMKart-linux-x86_64.deb`, and `MMKart-android-arm64.apk`) are built automatically by [.github/workflows/release-builds.yml](.github/workflows/release-builds.yml):

- **Manual test build**: Run **Actions → Build Release Packages (Portable & Installer) → Run workflow** and download the artifacts.
- **Public GitHub Release**: Push a version tag (e.g. `git tag v0.1.0 && git push origin v0.1.0`) to build and publish all Portable + Installer assets on the repository **Releases** page.

## Controls & Gamepad

MMKart supports **Keyboard**, **Xbox/PlayStation/Generic Gamepads**, and **Touch Controls** (including an interactive rotating steering wheel that can be placed on the left or right side of the screen). Open **Controls & Gamepad** from the Main Menu or **Racer & Track** screen to switch presets (`Standard RT/LT` or `Classic A/B`), adjust stick deadzone/sensitivity/invert, or rebind any key or controller button.

| Action | Desktop Key | Gamepad (Standard) | Touch / Mobile |
| :--- | :--- | :--- | :--- |
| Accelerate / Brake | `W` / `S` or `Up` / `Down` | `RT` / `LT` (or `A` / `B` in Classic) | `GAS` / `BRAKE` |
| Steer Left / Right | `A` / `D` or `Left` / `Right` | `Left Stick` / `D-Pad` | Interactive Steering Wheel |
| Drift (hold in turn, release for Mini-Turbo) | `Shift` or `Space` | `RB` / `R1` | `DRIFT` |
| Use Item | `E` or `F` | `X` / `Square` | `ITEM` |
| Toggle First-Person Cockpit / Chase View | `V` or `C` | `Y` / `Triangle` | `View [V]` button |
| Look Behind | `B` or `Tab` | `L3` | — |
| Return to Menu | `Esc` | — | `Menu` button |

## Importing Official Open-Source SuperTuxKart Characters

```bash
python tools/import_stk_assets.py --list-recommended
python tools/import_stk_assets.py --stk-karts /path/to/stk-assets/karts
```

See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for CC-BY-SA attribution rules.
