# Granny Green

**Granny Green** is an original 3D roller-skating adventure. Race through a countryside orchard, dodge obstacles, switch lanes, jump for apples and see how far the road takes you.

Built with **Rust + Bevy + Avian3D**. The first release target is **Windows x64**. Android and cooperative play remain future development goals.

> Granny Green is an independent project. It does not use Granny Smith's characters, levels, artwork, audio, or other proprietary assets.

## Current milestone — 0.3.0 Endless Orchard & Gameplay Polish

- **Endless course streaming:** the road is generated in connected 48-metre segments ahead of the skater. Segments far behind are removed, so the course does not stop at a fixed end and scene memory stays bounded.
- **Procedural orchard variety:** changing tree layouts, rolling hills, fence lines, flower beds, clouds, apple trails, lane-based crate obstacles and rare barn/windmill landmarks.
- **Expanded skating controls:** move between lanes, accelerate, brake, boost and jump.
- **More forgiving jumping:** jump buffering and a short coyote-time window make edge jumps and quick reactions feel more consistent.
- **Character polish:** a more detailed original Granny Green with silver curls, bun, spectacles, expressive face, earrings, scarf, coat trim, apron, gloves, boots and four roller wheels.
- **Character motion:** skating limb swing, wheel spin, body lean and a small movement bob.
- **Settings screen:** switch shadow quality, smooth/direct camera follow and control-hint visibility. Changes apply while playing.
- **Endless-run HUD:** live distance and collected apple count.
- **Manual Windows packaging:** the ZIP contains the EXE, README, license, launcher and quick-start notes.

This is a more complete endless-run prototype, not yet a finished commercial game. It still needs hands-on playtesting and tuning. Full skeletal animation, sound and music, save data, campaign objectives, breakable props, co-op and Android are not implemented yet.

## Controls

| Key | Action |
|---|---|
| Space | Jump |
| W / S or Up / Down | Change lane |
| D / Right Arrow | Accelerate |
| A / Left Arrow | Brake |
| Shift | Boost |
| Esc | Return to menu |

The skater rolls forward automatically. Use lane movement to avoid crates and line up with apple trails.

## Settings

Open **Settings** from the main menu:

- **Shadows:** High or Low. Low disables directional-light shadow maps.
- **Camera:** Smooth follow or direct follow.
- **Control hints:** show or hide the on-screen control guide.

These options are applied immediately. The current build does not yet include audio settings because sound and music are not integrated.

## Build on Windows

Requirements:

- Rust stable toolchain (rustup)
- Visual Studio Build Tools with the C++ workload and Windows SDK
- A graphics driver compatible with the wgpu renderer

Run with Cargo:

```powershell
cargo run
```

For an optimized build:

```powershell
cargo run --release
```

## Manual Windows build

Open the repository's **Actions** tab, select **Windows x64 Build**, click **Run workflow**, and start it on `main`.

When the run succeeds, download the **Granny-Green-0.3.0-Windows-x64** artifact and extract it once. Run `Run Granny Green.bat` to keep startup output visible. If the game closes, send `granny-green-crash.log` and the console error.

The workflow runs only on `workflow_dispatch`; pushes do not start builds automatically.

## Technology

- **Bevy 0.20.1** — rendering, ECS, UI, input and application framework.
- **Avian3D 0.8.0** — 3D rigid-body physics and collision detection.
- **Rust 2024 edition**.

## Roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md).

## License

MIT. See [LICENSE](LICENSE).
