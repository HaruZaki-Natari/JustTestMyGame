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
| Move | WASD or arrow keys | Left virtual joystick |
| Aim | Mouse | Hold and drag the right joystick |
| Fire / throw / swing | Left mouse button or Space | Release the right joystick beyond its deadzone |
| Cancel aim without spending ammo | — | Release inside the right joystick deadzone |
| Attack / throw | Left mouse / Q | ATTACK / THROW |
| Reload / switch weapon | R / X | RELOAD / SWITCH |
| Collect loot, loot trash, talk, or rob | E or Enter | Contextual Interact / Loot |
| Enter or steal a vehicle | V | Enter / Steal Vehicle context button |
| Pick up a prop | E | Pickup Prop context button |
| Enter / leave a decorated building | E at its door | Enter / Exit Building context button |
| Dodge | Shift | DODGE |
| Drive | WASD or arrow keys | Left joystick: throttle/brake and steering |
| Drift / ram | Hold Shift while driving | Hold DRIFT / RAM; fast impacts damage walls and slow/damage the vehicle |
| Exit / repair vehicle | V or E / repair action | EXIT / REPAIR KIT |
| Inventory and crafting | I | BAG or Craft / Mod context button |
| Pause | Escape | PAUSE |
| Force a random event (prototype debug action) | F | EVENT |

Context actions use one interaction radius with priority **vehicle/steal → item/trash/robbery → NPC/talk**. They start hidden and appear only when a valid target is nearby. Building interiors contain furniture, rugs, wall art, plants, and other decorations; every intact building has an entrance and exit.

Open **BAG** to equip weapons, use consumables/ammo, and craft recipes. Open **Character & Perks** from the pause menu to spend skill and perk points. The creator includes ten selectable animation poses with Thai labels. Saves use slot 0 for autosave and slots 1–3 for manual saves.

## Android debug build

The included `export_presets.cfg` defines an arm64 Android debug preset. With Godot 4.3, its Android export templates, and an Android SDK installed:

```sh
godot --headless --path . --editor --quit
godot --headless --path . --export-debug Android build/android/ChaosDistrict-v0.1-debug.apk
```

The GitHub Actions workflow in `.github/workflows/build-android.yml` imports the project, runs a headless gameplay smoke test, exports a signed debug APK, verifies its signature with Android `apksigner`, and only then uploads it as `ChaosDistrict-v0.1-Android-debug`. CI uses the standard debug-only keystore supplied by the Godot CI image, pinned by digest so the debug signing identity remains stable across runs; no keystore or production signing credentials are committed. This is a debug build, not a signed production release. Automatic tag-triggered production publishing remains disabled. A manually dispatched debug release (`v0.1.0-debug`) can publish the verified debug APK to GitHub Releases only; it is not a Play Store production release.

## Validation status

- All 22 GDScript files pass `gdtoolkit` parsing and the Godot 4 `gdscript-analyzer` static diagnostics locally with zero diagnostics.
- The Godot 4.3 Android workflow imports the project, checks every GDScript file, runs the explicit headless gameplay smoke test (`SMOKE_TEST_OK`), exports a signed debug APK, verifies its signature with `apksigner`, and uploads the artifact. Push builds do not publish a release automatically; the separate `publish-debug` job is available through a manual workflow dispatch.
- The smoke test covers scene startup, the live creator preview and appearance options, city generation limits, new-game flow, right-stick cancellation/firing through the actual joystick signal path, civilian equipment, building entry/exit and interior restoration, vehicle damage, the `ram_th` collision/damage behavior, events, and save/load round-tripping in a temporary slot.
- The [GitHub debug release](https://github.com/HaruZaki-Natari/JustTestMyGame/releases/tag/v0.1.0-debug) is a debug-only publication, not a signed production release or a Play Store publication. Use the artifact from the latest successful workflow for the current commit when validating a newer build.
- APK installation, visual appearance, touch input, and performance remain unverified on a physical Android device. The headless CI smoke test is not a substitute for device testing; install the current APK on a device and test both thumbs, aiming/cancellation, building entry, driving, and ramming before calling the overhaul device-validated.
