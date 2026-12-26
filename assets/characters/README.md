# Character Assets (`assets/characters/`)

By default, MMKart generates clean, original Apache-2.0 licensed procedural 3D models for:
- `tux` (Tux)
- `wilber` (Wilber)
- `gnu` (Gnu)
- `konqi` (Konqi)
- `custom_human` (Custom Cartoon Human with uploadable face photo)

## Using Official Open-Source SuperTuxKart Models

If you want to replace the built-in procedural models for Tux & friends with models from the official open-source SuperTuxKart assets:

```bash
python tools/import_stk_assets.py --stk-karts /path/to/stk-assets/karts
```

This creates:
- `assets/characters/tux/model.glb`
- `assets/characters/wilber/model.glb`
- `assets/characters/gnu/model.glb`
- `assets/characters/konqi/model.glb`

MMKart automatically detects `<slug>/model.glb` at runtime and loads it via Bevy's glTF loader while keeping First-Person Cockpit View head-hiding working properly.
