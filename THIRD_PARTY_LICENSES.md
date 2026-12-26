# Third-Party Licenses & Commercial Use Policy

MMKart's original Rust source code (`src/`) and built-in procedural 3D meshes are licensed under the **Apache License, Version 2.0** (see [LICENSE](LICENSE)).

## Commercial Use & Monetization (Sponsor Banners / Events)

1. **Apache-2.0 Core Engine & Code (`src/`):**
   - Explicitly permits **commercial use, commercial distribution, monetization, and proprietary extensions/services**.
   - Grants an explicit **patent license** and keeps **trademarks/branding cleanly separated** (Section 6).
   - Compatible with GPLv3 (one-way compatibility) and keeps your game free of copyleft viral obligations on your original code.

2. **Optional SuperTuxKart Open-Source Assets (`stk-assets` / `stk-media`):**
   - Official repositories:
     - `https://github.com/supertuxkart/stk-assets`
     - `https://svn.code.sf.net/p/supertuxkart/code/media/trunk`
   - Most SuperTuxKart karts and textures are licensed under **Creative Commons Attribution-ShareAlike 3.0 / 4.0 (CC-BY-SA)** (some are CC0 or GPL-compatible; always verify `licenses.txt` inside each kart directory).
   - **CC-BY-SA explicitly allows commercial use** (unlike CC-BY-NC), provided that:
     - You preserve artist attribution (`licenses.txt`) in distributions that include those converted `.glb` files.
     - Any modified derivative of a CC-BY-SA `.glb`/texture asset itself remains CC-BY-SA.
   - Note: Never use **CC-BY-NC** assets if you plan to monetize the game, and never copy GPLv3 C++ source code from `stk-code`.

3. **Separating Commercial Sponsor Banners & Company Branding:**
   - Keep optional third-party CC-BY-SA character models isolated under `assets/characters/<slug>/`.
   - Store sponsor/company track banners in a separate folder (e.g., `assets/banners/`) or sync them dynamically over LAN/HTTP at runtime so sponsor logos and commercial ad-serving remain independent works outside CC-BY-SA ShareAlike scope.
   - Note on character trademarks: When running commercial events with sponsor banners, avoid implying endorsement by third-party mascots (e.g., Tux, Wilber, Konqi) or swap to original / `CustomHuman` characters if required by a sponsor.

## Imported Assets Log

*(Automatically updated when you run `python tools/import_stk_assets.py`)*
