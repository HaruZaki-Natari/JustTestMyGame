# Chaos District

An original top-down open-world action sandbox built with **Godot 4.3** and the Compatibility renderer. Chaos District v0.1.0 is a mobile-first prototype with a procedural district, modular character appearance, combat, destructible props, vehicles, loot, crafting, random events, progression, and JSON saves.

## Run locally

1. Install Godot **4.3** (the project uses Godot 4.x GDScript).
2. Open `project.godot` in the Godot editor.
3. Press **F5** to run `scenes/Main.tscn`.

The project starts at the main menu. Choose **New Game** to customize a character or **Continue** to load the autosave.

## Controls

| Action | Keyboard / mouse | Touch HUD |
| --- | --- | --- |
| Move | WASD or arrow keys | Virtual joystick |
| Aim | Mouse | Character faces movement direction |
| Attack | Left mouse button or Space | ATTACK |
| Throw selected/fallback throwable | Q | THROW |
| Collect loot / talk / enter or exit vehicle | E | USE |
| Enter or exit nearest vehicle | V | VEHICLE |
| Inventory and crafting | I | BAG |
| Pause | Escape | PAUSE |
| Force a random event (prototype debug action) | F | EVENT |

Open **BAG** to equip weapons, use consumables/ammo, and craft recipes. Open **Character & Perks** from the pause menu to spend skill and perk points. Saves use slot 0 for autosave and slots 1–3 for manual saves.

## Android debug build

The included `export_presets.cfg` defines an arm64 Android debug preset. With Godot 4.3, its Android export templates, and an Android SDK installed:

```sh
godot --headless --path . --editor --quit
godot --headless --path . --export-debug Android build/android/ChaosDistrict-v0.1-debug.apk
```

The GitHub Actions workflow in `.github/workflows/build-android.yml` imports the project, runs a headless gameplay smoke test, exports the debug APK, and uploads it as `ChaosDistrict-v0.1-Android-debug`. The APK is a debug build, not a signed production release.

## Validation status

- All GDScript files pass `gdtoolkit` parsing and the Godot 4 `gdscript-analyzer` static diagnostics locally.
- `tests/smoke_test.gd` checks scene startup, new-game flow, combat/event execution, and save/load round-tripping in CI.
- No Android APK has been produced in this workspace yet; Android export, installation, and device performance remain unverified until the CI build completes.
