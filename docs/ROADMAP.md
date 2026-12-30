# Granny Green — Roadmap

## 0.1.0 — Windows First Playable Foundation

- [x] Rust + Bevy application skeleton.
- [x] Avian3D physics integration.
- [x] Side-on 3D test course and follow camera.
- [x] Placeholder granny character and roller wheels.
- [x] Automatic forward rolling with brake and boost.
- [x] Jumping and basic course collision.
- [x] Apple pickups and HUD counter.
- [ ] Windows x64 build verification on GitHub Actions or a Windows machine.
- [ ] Tune collision dimensions, ramp contact, and jump timing from hands-on testing.

## 0.2.0 — Character Feel and Arcade Physics

- [ ] Dedicated skating controller with coyote time and jump buffering.
- [ ] Sliding, landing recovery, ragdoll-like stumbles, and trick scoring.
- [ ] Proper granny character model and skeletal animation.
- [ ] Breakable crates, fences, glass, and lightweight props.
- [ ] Springboards, handrails, ropes, and grab points.
- [ ] Level finish gate, timer, medals, and restart flow.

## 0.3.0 — First Complete Solo Course

- [ ] Authored level data and reusable course pieces.
- [ ] Multiple themed environments.
- [ ] Chaser/target character and chase pacing.
- [ ] Sound effects, music hooks, and settings.
- [ ] Save data and level progression.

## 0.4.0 — Cooperative Multiplayer

- [ ] Two-player session flow and invite code.
- [ ] Host-authoritative gameplay state.
- [ ] Networked player movement and jump state.
- [ ] Shared objectives and revive/rejoin rules.
- [ ] Cooperative obstacles and synchronized switches.
- [ ] Latency smoothing and reconnect handling.

## 0.5.0 — Android Port

- [ ] Android ARM64 build configuration.
- [ ] Touch controls and landscape layout.
- [ ] Graphics quality presets and mobile performance pass.
- [ ] Cross-platform session compatibility with Windows.
- [ ] APK packaging and device testing.

## Project principles

- Windows is the first development and validation target.
- Keep gameplay, input, rendering, and networking modular for the Android port.
- Prefer original code, characters, levels, audio, and art.
- Do not copy Granny Smith assets or proprietary level designs.
- No automatic CI workflow is enabled by this initial source commit.
