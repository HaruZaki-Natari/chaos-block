# v1.0.3

**Classic UI restored (ported from the original v0.7 `src/ui.rs`):** HP/STAMINA status bars, five-point wanted stars, the `$ info` line with tap-to-toggle FPS, the touch-anywhere-left dynamic joystick, and context ATTACK/ACT/EXIT buttons — all at the original positions, sizes and colors (scale = min(w,h)/720). The long key-hint line moved below the info bar; gates untouched.

## History

# v1.0.2

**Mobile playability + world rendering fixes:** rebuilt the touch controls (virtual joystick + ACT + MAP buttons using the original `assets/ui` icons — they were missing from the build entirely), fixed the district-zone overlay shader which was fully opaque (cream/green blocks covering the ground), chroma-keyed leftover magenta backgrounds off slum props/trees/building pieces, restored all traffic & parked cars (paths pointed at a folder that didn't exist), and rotated the horizontal-road asphalt tile so lane lines run along the road. Bump: v1.0.2.

# v1.0.1

**Hotfix — จอเปล่า/จอครีม (blank screen):** the v1.0 build rendered a nearly uniform cream screen: the fullscreen post-FX overlay was fully opaque (`alpha = 1.0` everywhere), covering the entire game world *and* the HUD. The vignette now renders with a transparent center (soft warm edges + film grain only), UI layers sit above the post-FX, and CI gained an **emulator render-smoke gate** that screenshots the running game and fails on any near-uniform screen — this class of bug cannot ship again. Re-download `chaos-block.apk`.

## History

### v1.0

First full **Godot 4** release — the build you can actually install and play on Android.

- **Traffic & carjacking**: cars cruise both lanes of the main road with district-matched models; pull one over with SPACE, the fleeing driver panics, and you take the wheel (arrows steer speed and lanes, SPACE exits)
- **Wanted system**: witnessed crimes raise up to ★★★ — police chase faster per star, draw pistols at ★★, and strike when they catch you; stars decay if you lie low
- **Living atmosphere**: drifting leaves and dust follow you through every district, and bird flocks cross the sky overhead
- **Four new walkers** pass the CI stride gate: a girl, an elderly man, a tall stranger, and the armed officer (pistol welded in-frame in all 16 cells)
- **Godot Android APK** is built automatically by CI and attached to this release as `chaos-block.apk` (arm64, ~100 MB); the legacy Rust build ships separately as `chaos-block-legacy-rust.apk`

**Install:** download `chaos-block.apk` on your Android phone, open it and allow installation from this source.


### v0.7

- Weapons held by the body itself: bat, blade and gun walk/idle/aim frames are generated images (one consistent character per gender, anchored sheets), replacing floating procedural arms for good
- Female body proportions improved (feminine figure), all female sheets chained from a single master for cross-direction consistency
- Feet-together standing pose in every direction — no more freezing in a mid-stride stance when you stop walking
- Muzzle flash still fires at the baked hand position of the gun frames
- Texture loading reworked: images load from the packaged assets folder at startup instead of being embedded into every ABI binary — APK shrinks from ~58MB back to ~17MB

**Install:** download `chaos-block.apk` on your Android phone, open it and allow installation from this source.

This build is signed with a one-off key unless signing secrets are configured. Uninstall an older build before installing a newer one (this removes saves).

### v0.6

- Whole-body combat frames for every melee weapon: punches, blade slashes and bat swings animate the entire body in all directions (no more procedural arm overlay during swings)
- Character bigger in-game (1.4 tiles, nearest-crisp); creator, menu and dialogue portraits sized to the largest panel-fitting scale with no cropped head
- Tile detail pass: wall contact shadows, window sills, door steps, sidewalk bevels, manholes, denser grass

### v0.5

Characters, weapons and interiors rebuilt.

- Characters re-cut from the reference sheets: whole bodies, working walk cycles, big portraits in the menu and creator
- Vehicles and trees re-cut without the blue backdrop
- Each weapon family moves its own way (fists, swing, heavy, stab, pistol, long gun, launcher, thrown, flame); bats use the hand-drawn 6-frame swing
- Four-room houses and shops with furniture, walls with height, hats on police, guards and gangs

**Install:** this build is signed with a one-off key. Uninstall the older build first (this removes saves).

### v0.4

District-style pixel-art release: every surface has a home.

- District tileset: walls, windows, doors, floors and ground are generated pixel-by-pixel with a distinct style per district (log cabin, brick pavilion, military concrete, cream stucco, glass tower, wood siding, corrugated metal, patched plywood, container ribs) — `tools/make_tiles.py`
- Real punch animation: fists get a dedicated 4-phase jab in four directions; they no longer reuse the bat-swing frames
- Audio rework: music plays only on front-end screens at low volume; gameplay audio is a district ambient loop (nature / city / industrial); SFX volume tamed
- Menu portrait fits the panel without cropping; nearest-neighbour filtering keeps every sprite crisp
- Version label v0.4 (menu and credits)

**Install:** download `chaos-block.apk` on your Android phone, open it and allow installation from this source.

This build is signed with a one-off key unless signing secrets are configured. Uninstall an older build before installing a newer one (this removes saves).

### v0.3

Sprite-art release: the city comes alive.

- Characters come from the reference sheets: frame-by-frame walk in 8 directions, attack swings, pickup/carry poses, idle breathing and a downed pose — male and female bases with colourable shirts (the creator's shirt colours drive the tint)
- All seven vehicle types drawn from the reference vehicle sheet, top-down and rotating with heading; wrecked cars darken, hit cars flash
- Trees (oak, palm, pine, street tree) and street props (dumpster, bin, fire hydrant, traffic cone) use reference art with procedural fallbacks
- Downed actors lie down with a rotated sprite; storefronts get flickering neon signs at night
- The README front screenshot is captured live by the smoke test on every release (it opens the creator so the character art is visible)
- Asset pipelines: `tools/make_characters.py` and `tools/make_vehicles.py` regenerate the atlases from `reference/`

**Install:** download `chaos-block.apk` on your Android phone, open it and allow installation from this source.

This build is signed with a one-off key unless signing secrets are configured. Uninstall an older build before installing a newer one (this removes saves).

### v0.2

Big sandbox upgrade.

- One-time hints teach aiming, combat, jobs, vehicles and weapon mods
- Weapon mods: scope and extended magazine (loot, shops, permanent install)
- Door kicks, fence vaulting, police response to gunfire at live events
- Armored van wreck drops a cash box; district discovery pays $25
- Trophy list on the stats screen alongside perks
- Feel: reload pose, shells, footstep dust, rim light, flash/EMP screen flash, gang badges
- Adaptive quality with an FPS readout (tap the info line)
- Saves accept future versions and partial records; hot-save on menu and creator actions
- CI: Rust build cache on every job, debug APK for branch and PR builds, release path unchanged

**Install:** download `chaos-block.apk` on your Android phone, open it and allow installation from this source.

This build is signed with a one-off key unless signing secrets are configured. Uninstall an older build before installing a newer one (this removes saves).
