# Chaos District

An original top-down open-world action sandbox built with **Godot 4.3** and the Compatibility renderer. Chaos District v0.1.0 is a mobile-first prototype with a procedural district, a live modular character creator with 21 appearance/equipment layers, original pixel-art rendering, combat, destructible props, vehicles, loot, crafting, random events, progression, and JSON saves. District parks, parking lots, varied buildings, street furniture, lighting, and a minimap provide the presentation layer without external photo assets.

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

- All 22 GDScript files pass `gdtoolkit` parsing and the Godot 4 `gdscript-analyzer` static diagnostics locally with zero diagnostics.
- Godot 4.3 CI run [50885422755](https://github.com/HaruZaki-Natari/JustTestMyGame/actions/runs/50885422755) passed project import, per-script `--check-only` checks, the explicit gameplay smoke test (`SMOKE_TEST_OK`), signed Android debug export, `apksigner verify`, artifact upload, and the `publish-debug` job.
- The smoke test covers scene startup, the live creator preview and every appearance option, city generation limits, new-game flow, combat/event execution, and save/load round-tripping in a temporary slot.
- CI artifact `17473987994` (`ChaosDistrict-v0.1-Android-debug`) contains the signed `ChaosDistrict-v0.1-debug.apk`. The [GitHub debug release](https://github.com/HaruZaki-Natari/JustTestMyGame/releases/tag/v0.1.0-debug) has APK asset `917616433` (24,485,134 bytes). This is a debug build, not a signed production release or a Play Store publication.
- APK installation, visual appearance, touch input, and performance remain unverified on a physical Android device. The headless CI smoke test is not a substitute for device testing; download the APK from the release for that validation.
