# Chaos Block

A top-down pixel-art action sandbox for Android, written in Rust with [macroquad](https://macroquad.rs).

![Gameplay](docs/screenshots/play.png)

| Menu (v0.7 build) | Character creator |
|---|---|
| ![Menu v0.6](docs/screenshots/v07.png) | ![Creator](docs/screenshots/creator.png) |

## Play on Android

1. Open the **Releases** page and download `chaos-block.apk`.
2. Open the file and allow installation from this source.

## Controls

| Input | Action |
|---|---|
| Left stick | Move / steer |
| Right stick | Drag to aim, release to attack. Release inside the dead zone to cancel |
| Buttons around the right stick | Melee, reload, throw, dodge, swap weapon |
| Context button | Appears only near cars, items, bins, gym gear, safes, shops and people |
| In a vehicle | Gas, brake, drift, exit, repair |
| Minimap | Tap for the city map |
| Info line (cash/LV/clock) | Tap to show or hide the FPS readout |

Desktop testing: WASD, `E` to interact, arrows and space to drive, mouse for touch.

## What is in v0.7

- Every weapon is now **held by the character itself** — walk, idle and aim frames are AI-generated sheets anchored to one consistent character (Roblox/Minecraft-style weld, no floating arms anywhere); guns point where the body faces
- Female sheets regenerated with a feminine figure, chained from one master for consistency across all directions
- Standing still shows a proper feet-together pose in every direction instead of freezing mid-stride
- Textures load from the packaged assets folder at startup instead of being embedded into every ABI binary — APK back to ~17MB instead of ~58MB
- v0.6: full-body punch/blade/bat swings, maximum-size previews, tile detail pass

## What is in v0.6

- **Every melee animates the whole body:** fists play the 4-phase punch, blades a 4-phase slash and blunt weapons the 6-frame bat swing — all as full-body sprite frames, so the floating procedural arm no longer replaces the character during a swing; guns, launchers and thrown items keep their 360° aim arms
- **Bigger, always-crisp character:** in-game scale raised to ~1.4 tiles against the map, nearest-neighbour everywhere
- **Previews at maximum size:** the creator (both the front portrait and the full-body turn angles), the menu portrait and the dialogue portrait all fit their panels with no cropped head
- **Tileset detail pass:** wall contact shadows and cornices, window sills, door steps, sidewalk bevels, road manholes, denser grass tufts

## What is in v0.5

- Characters re-cut from the reference sheets with whole bodies and working walk cycles
- Per-weapon attack animations (`src/weapon_art.rs`)
- Furnished multi-room houses and walls with height (`src/furniture.rs`)

## What is in v0.4

- **District tileset:** every wall, window, door and ground tile is a generated pixel-art sprite styled per district — log cabins in the Wilds, brick in the Park, concrete in Military, glass towers Downtown, corrugated metal at the Industrial belt, container ribs at the Docks and so on (`tools/make_tiles.py`)
- **Real punch animation:** unarmed attacks now play a dedicated 4-phase jab (windup, jab, impact, recover) in four directions instead of the bat swing; armed weapons keep their own per-weapon swings
- **Audio rework:** music only on the front-end screens at low volume; in the world an ambient loop follows the district (nature, city or industrial), and sound-effect volume is tamed
- **Menu polish:** the menu portrait fits its panel (no cropped head) and all sprites render with nearest-neighbour filtering for crisp pixels; version label reads v0.4

## What is in v0.3

- **Art:** characters, vehicles, trees and street props are now frame-by-frame sprites generated from the reference sheets (8-direction walk, attack, carry, idle, death) — see `tools/make_characters.py` and `tools/make_vehicles.py`
- **Onboarding:** one-time contextual hints for aiming, combat, jobs, vehicles and weapon mods
- **Character:** 17 cosmetic layers, colour swatches, outfit effects on NPC reactions
- **Progression:** nine uncapped stats, perks, gym training, books, food, district discovery bonuses
- **Combat:** combos, criticals, more than 50 weapons with rarity and source, weapon mods (scope, extended magazine), door kicks, police response to gunfire at live events
- **World:** nine districts, destructible walls, windows, doors, fences, trees and props, day/night, rain, fence vaulting
- **Vehicles:** seven types, carjacking, ramming, damage, repair and engine upgrade, armored van cash drops
- **Systems:** wanted level, gang reputation, shops, robbery, dialogue, side jobs, crafting, weight limit, achievements with a trophy list
- **Events:** turf war, armored van, riot, maniac, street race, food truck spill, air drop, fire, bounty hunters, underground party
- **Feel:** reload pose, muzzle shells, footstep dust, rim light, flash/EMP screen flash, gang badges
- **Performance:** adaptive quality, particle budgets, optional FPS readout (tap the info line)

## Known limitations

This is an early prototype.

- The map is 150 x 150 tiles, far smaller than a full open world.
- Tiles, furniture, weapons and most props are drawn by code; characters, vehicles, trees and street props use reference-based sprites (see `docs/ART_BIBLE.md`).
- NPC AI is basic and has no path finding.
- Frame-by-frame animation covers walking, attacking, carrying, idling and downed actors; vaulting, door kicks and reloads still use lightweight motion.
- Flashbang, EMP and stun effects are simplified.
- World damage, dropped items and vehicles are not saved, only the character.
- Frame rate is auto-tuned; measure it on a physical phone with the FPS readout.

## Project layout

| Path | Contents |
|---|---|
| `src/data.rs` | Weapons, items, recipes, shops, cosmetics |
| `src/model.rs` | Stats, inventory, save format |
| `src/world.rs` | City generation and destructible tiles |
| `src/game.rs` | Combat, AI, vehicles, law, interactions |
| `src/events.rs` | Random events and performance budgets |
| `src/render.rs` | World rendering, effects, procedural fallback |
| `src/sprites.rs` | Sprite layer: characters, vehicles, trees, props (atlas in `assets/*.png`) |
| `src/ui.rs`, `src/screens.rs` | Touch controls, HUD, menus |
| `src/tutorial.rs` | One-time contextual hints |
| `src/audio.rs` | Synthesised sound and music |
| `reference/`, `docs/` | Reference art (characters, world, props), art bible, workflow rules |
| `assets/ui` | Transparent button PNGs generated by `tools/make_buttons.py` |

## Build

Every push runs the tests in GitHub Actions, and branch or pull-request pushes upload a debug APK for testing. Pushes to `main` and `v*` tags build, sign and publish a release for the version in `Cargo.toml` if it does not exist yet.

```sh
pip install pillow && python3 tools/make_buttons.py
cargo test
cargo run --release
```

### Stable signing key (recommended before a second release)

Create a keystore with alias `chaosblock`, then add the repository secrets `ANDROID_KEYSTORE_B64` (base64 of the file) and `ANDROID_KEYSTORE_PASS`.
