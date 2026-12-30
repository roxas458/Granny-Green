# Granny Green

**Granny Green** is an original 3D roller-skating platformer with the quick pace, slapstick physics, rooftop routes, collectibles, and playful obstacle courses of classic arcade platformers. It is being designed for two-player cooperative play.

The project is built in **Rust + Bevy**. Development starts on **Windows x64**; Android is a planned follow-up target using the same game code.

> Granny Green is an independent project. It does not use Granny Smith's characters, levels, artwork, audio, or other proprietary assets.

## Current status — 0.1.0 First Playable Foundation

The first source milestone establishes the Windows game foundation:

- 3D side-on test course with a follow camera.
- An original green-clad granny placeholder character on roller skates.
- Automatic forward movement with speed-up and braking controls.
- Jumping using Avian3D physics.
- Static course collision, ramps, and low obstacles.
- Collectible apples and an on-screen counter.
- Procedurally generated placeholder geometry; no external assets required.

This is an early prototype, not a finished game. Online co-op, destructible environments, animation, full level progression, and Android support are not implemented yet.

## Controls

| Key | Action |
|---|---|
| Space | Jump |
| D / Right Arrow | Accelerate |
| A / Left Arrow | Brake |
| Shift | Boost |

The character rolls forward automatically. Try jumping over the course obstacles and collecting the apples.

## Build on Windows

Requirements:

- Rust stable toolchain (rustup)
- Visual Studio Build Tools with the C++ workload and Windows SDK
- A graphics driver supporting the graphics APIs used by wgpu

Run from the repository root:

    cargo run

For an optimized build:

    cargo run --release

Useful checks:

    cargo fmt --check
    cargo check

## Build with GitHub Actions

The Windows x64 release package is built manually. Open the repository's **Actions** tab, select **Windows x64 Build**, click **Run workflow**, and start the workflow on `main`.

When the run succeeds, open that run and download the `Granny-Green-0.1.0-Windows-x64` artifact. The ZIP contains the executable, README, MIT license, and quick-start instructions.

The workflow runs only on `workflow_dispatch`; pushes and pull requests do not start builds automatically.

## Technology

- **Bevy 0.20.1** — rendering, ECS, input, audio, and application framework.
- **Avian3D 0.8.0** — 3D rigid-body physics and collision detection.
- **Rust 2024 edition**.

## Development roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md) for the staged plan.

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE).
