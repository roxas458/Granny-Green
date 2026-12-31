# Granny Green

**Granny Green** is an original 3D roller-skating arcade game. Race through an endless countryside orchard, change lanes, jump over crates, collect apples and beat your personal best.

Built with **Rust + Bevy + Avian3D**. The first release target is **Windows x64**. Cooperative play and Android remain future development goals.

> Granny Green is an independent project. It does not use Granny Smith's characters, levels, artwork, audio, or other proprietary assets.

## Current milestone — 0.4.0 Endless Arcade & Visual Stabilization

- **Endless course streaming:** the road is generated in connected 48-metre chunks ahead of the skater. Old chunks are removed behind the player.
- **Long-run precision:** the local world origin is periodically rebased, preserving cumulative distance while preventing very large floating-point coordinates from causing camera and geometry jitter.
- **No coplanar chunk overlap:** ground and road meshes meet edge-to-edge instead of overlapping, removing a source of z-fighting and flickering at segment seams.
- **Visual stability:** 2.5D orthographic gameplay camera, 4× MSAA, deband dithering, tuned cascade shadow distances and shadow bias.
- **Living orchard:** changing tree layouts, rolling hills, fence lines, flower beds, clouds, apple trails, barn and windmill landmarks. Green, autumn and sunlit biome palettes change as the run progresses; windmill rotors animate.
- **Obstacle patterns:** safe stretches, central crates, side-lane crates and alternating obstacles. Obstacles can be avoided by lane changes or jumped over.
- **Skating controls:** automatic forward movement, acceleration, braking, boost, lane movement and jumping.
- **More forgiving movement:** jump buffering, coyote time, gradual speed progression and short invulnerability after a hit.
- **Complete endless-run loop:** three lives, obstacle hits, apple collection, score, results screen, retry and return-to-menu flow.
- **Persistent records:** the best score is stored in granny-green-record.txt beside the executable.
- **Persistent settings:** shadows, camera follow, control hints and anti-aliasing are saved in granny-green-settings.ini.
- **Character animation:** detailed original Granny Green with silver curls, spectacles, expressive face, scarf, coat trim, apron, boots and roller wheels, plus skating motion and hit feedback.
- **In-run HUD:** live distance, score, apples and remaining lives.

This is now a self-contained playable endless-arcade prototype with a start-to-results game loop. It is not yet a full commercial release: sound/music, authored campaign levels, breakable props, full skeletal animation, online co-op and Android are still planned.

## Controls

| Key | Action |
|---|---|
| Space | Jump |
| W / S or Up / Down | Change lane |
| D / Right Arrow | Accelerate |
| A / Left Arrow | Brake |
| Shift | Boost |
| Esc | End the current run and return to menu |

The skater rolls forward automatically. Switch lanes to avoid crates and collect apple trails. You have three lives per run.

## Settings

Open **Settings** from the main menu:

- **Shadows:** High or Low. Low disables directional-light shadow maps and reduces shadow-map resolution.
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

When the run succeeds, download the **Granny-Green-0.4.0-Windows-x64** artifact and extract it once. Run **Run Granny Green.bat** to keep startup output visible. The record and settings files are created beside the EXE when the game writes them.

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
