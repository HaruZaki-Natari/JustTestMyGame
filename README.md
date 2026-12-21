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

The GitHub Actions workflow in `.github/workflows/build-android.yml` imports the project, runs a headless gameplay smoke test, exports a signed debug APK, verifies its signature with Android `apksigner`, and only then uploads it as `ChaosDistrict-v0.1-Android-debug`. CI uses the standard debug-only keystore supplied by the Godot CI image, pinned by digest so the debug signing identity remains stable across runs; no keystore or production signing credentials are committed. This is a debug build, not a signed production release. Automatic tag-triggered production publishing remains disabled. A manually dispatched debug release (`v0.1.0-debug`) can publish the verified debug APK to GitHub Releases only; it is not a Play Store production release.

## Validation status

- All 19 GDScript files pass `gdtoolkit` parsing and the Godot 4 `gdscript-analyzer` static diagnostics locally with zero diagnostics.
- Godot 4.3 CI run [50877077011](https://github.com/HaruZaki-Natari/JustTestMyGame/actions/runs/50877077011) passed project import, per-script `--check-only` checks, the explicit gameplay smoke test (`SMOKE_TEST_OK`), signed Android debug export, `apksigner verify`, and artifact upload.
- The smoke test covers scene startup, new-game flow, combat/event execution, and save/load round-tripping in a temporary slot.
- Artifact `17471600205` (`ChaosDistrict-v0.1-Android-debug`) contains `ChaosDistrict-v0.1-debug.apk`. It is a signed debug build, not a signed production release.
- APK installation and device performance remain unverified on a physical Android device; download the artifact from the linked Actions run for device testing.
