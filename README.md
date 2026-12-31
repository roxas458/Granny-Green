# Granny Green

**Granny Green** is an original 3D roller-skating arcade game. Race through an endless countryside orchard, change lanes, jump over crates, collect apples, grab power-ups and beat your personal best.

Built with **Rust + Bevy + Avian3D**. The first release target is **Windows x64**. Cooperative play and Android remain future development goals.

> Granny Green is an independent project. It does not use Granny Smith's characters, levels, artwork, audio, or other proprietary assets.

## Current milestone — 0.5.0 Arcade Systems & Run Variety

- **Endless course streaming:** the road is generated in connected 48-metre chunks ahead of the skater. Old chunks are removed behind the player.
- **Long-run precision:** the local world origin is periodically rebased, preserving cumulative distance while preventing very large floating-point coordinates from causing camera and geometry jitter.
- **Visual stability:** 2.5D orthographic gameplay camera, 4× MSAA, deband dithering, tuned cascade shadow distances and shadow bias. Segment meshes meet edge-to-edge to avoid coplanar overlap and visible z-fighting.
- **Living orchard:** green, autumn and sunlit region palettes, changing tree layouts, rolling hills, fences, flowers, clouds, apple trails, barns and animated windmills.
- **Obstacle patterns:** central crates, side-lane crates, alternating obstacles and clear stretches. Crates can be avoided by switching lanes or jumped over.
- **Three power-ups:**
  - **Shield (blue):** blocks one crate hit. Up to three charges can be held.
  - **Apple Magnet (violet):** expands the apple pickup radius for 12 seconds.
  - **Speed Burst (gold):** boosts forward speed for 6 seconds.
- **Rotating run challenges:** each new run selects an objective — collect apples, travel a distance or find power-ups. Completing it awards 500 bonus points.
- **Pause and run controls:** Escape pauses or resumes. The pause panel offers Resume, Restart Run and Main Menu.
- **Full endless-run loop:** three lives, obstacle hits, temporary invulnerability, collectible apples, score, results screen, retry and return-to-menu flow.
- **Persistent records and settings:** the best score is stored in granny-green-record.txt; graphics and control settings are saved in granny-green-settings.ini.
- **Character animation:** original Granny Green with silver curls, spectacles, expressive face, scarf, coat trim, apron, boots and roller wheels, plus skating motion and hit feedback.
- **In-run HUD:** live distance, score, apples, lives, current challenge and active power-up timers.

This is a self-contained playable endless-arcade prototype with a start-to-results loop and several run modifiers. It is not yet a full commercial release: sound/music, authored campaign levels, breakable props, full skeletal animation, online co-op and Android are still planned.

## Controls

| Key | Action |
|---|---|
| Space | Jump |
| W / S or Up / Down | Change lane |
| D / Right Arrow | Accelerate |
| A / Left Arrow | Brake |
| Shift | Boost while held |
| Esc | Pause / resume |

The skater rolls forward automatically. Switch lanes to avoid crates and line up with apples and power-ups. You have three lives per run.

## Power-ups

- **Blue shield:** one protected collision. Extra charges stack up to three.
- **Violet magnet:** apples are collected from farther away for 12 seconds.
- **Gold speed burst:** temporary acceleration for 6 seconds.

Power-ups appear on clear sections of the endless road. The HUD shows stored shields and remaining effect time.

## Run challenges

Every run rotates through one of three goals:

- **Collect Apples:** collect 10 apples.
- **Travel Distance:** travel 500 metres.
- **Find Power-ups:** collect 3 power-ups.

A completed challenge awards **500 bonus points** and is shown on the results screen.

## Settings

Open **Settings** from the main menu:

- **Shadows:** High or Low.
- **Camera:** Smooth follow or direct follow.
- **Control hints:** show or hide the on-screen control guide.
- **Anti-aliasing:** 4× MSAA or Off.

Settings are applied immediately and stored in granny-green-settings.ini beside the executable. The best score is stored in granny-green-record.txt.

## Build on Windows

Requirements:

- Rust stable toolchain (rustup)
- Visual Studio Build Tools with the C++ workload and Windows SDK
- A graphics driver compatible with the wgpu renderer

Run with Cargo:

    cargo run

For an optimized build:

    cargo run --release

## Manual Windows build

Open the repository's **Actions** tab, select **Windows x64 Build**, click **Run workflow**, and start it on main.

When the run succeeds, download the **Granny-Green-0.5.0-Windows-x64** artifact and extract it once. Run **Run Granny Green.bat** to keep startup output visible. The record and settings files are created beside the EXE when the game writes them.

If the game closes, send granny-green-crash.log and the console error.

The workflow runs only on workflow_dispatch; pushes do not start builds automatically.

## Technology

- **Bevy 0.20.1** — rendering, ECS, UI, input and application framework.
- **Avian3D 0.8.0** — 3D rigid-body physics and collision detection.
- **Rust 2024 edition**.

## Roadmap

See docs/ROADMAP.md.

## License

MIT. See LICENSE.
