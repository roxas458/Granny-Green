# Granny Green

**Granny Green** is an original 3D roller-skating platformer inspired by the speed, slapstick movement, playful obstacles, and collectible-focused courses of classic arcade platformers. Cooperative play is part of the design goal.

Built with **Rust + Bevy + Avian3D**. Development starts on **Windows x64**, with Android planned as a later port using the same game code.

> Granny Green is an independent project. It does not use Granny Smith's characters, levels, artwork, audio, or other proprietary assets.

## Current milestone — 0.2.1 Compatibility & Diagnostics

- Polished title screen with a 3D orchard diorama and original Granny Green character.
- Start Game and Quit buttons, with a dedicated controls panel.
- Reworked Granny model: hair curls and bun, spectacles, expressive face, dress, apron, scarf, gloves, boots, and roller wheels.
- Richer orchard course with rolling hills, fruit trees, picket fences, flower patches, wooden crates, and an improved track palette.
- Directional sunlight, shadow maps, ambient light, distance fog, and filmic tonemapping.
- Improved gameplay HUD and apple counter.
- Reduced Bevy feature selection: 3D + UI only, without unused Bevy 2D and audio profiles.
- Compatibility pass: 1280×720 startup window, no forced 4× MSAA, and no point-light shadow map in the title scene.
- Windows diagnostic console enabled; Rust panic details are also written to `granny-green-crash.log` beside the executable.
- The downloadable Actions artifact contains the game files directly and needs only one extraction.

This remains an early visual/gameplay prototype. Character skeletal animation, breakable props, rope/grab mechanics, full campaign progression, online co-op, and Android are still planned.

## Controls

| Key | Action |
|---|---|
| Space | Jump |
| D / Right Arrow | Accelerate |
| A / Left Arrow | Brake |
| Shift | Boost |
| Esc | Return to main menu |

The skater rolls forward automatically.

## Build on Windows

Requirements:

- Rust stable toolchain (rustup)
- Visual Studio Build Tools with the C++ workload and Windows SDK
- A graphics driver compatible with the wgpu renderer

Run with Cargo using the command: cargo run

For an optimized build, use: cargo run --release

## Manual Windows build

Open the repository's **Actions** tab, select **Windows x64 Build**, click **Run workflow**, and start it on main.

When the run succeeds, download the **Granny-Green-0.2.1-Windows-x64** artifact and extract it once. Run `Run Granny Green.bat` to keep startup output visible. If the game closes, send `granny-green-crash.log` and the console error.

The workflow runs only on workflow_dispatch; pushes do not start builds automatically.

## Technology

- **Bevy 0.20.1** — rendering, ECS, UI, input, and application framework.
- **Avian3D 0.8.0** — 3D rigid-body physics and collision detection.
- **Rust 2024 edition**.

## Roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md).

## License

MIT. See [LICENSE](LICENSE).
