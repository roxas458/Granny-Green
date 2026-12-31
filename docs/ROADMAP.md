# Granny Green — Roadmap

## 0.1.0 — Windows First Playable

- [x] Rust + Bevy application skeleton.
- [x] Avian3D physics integration.
- [x] Side-on 3D course and follow camera.
- [x] Automatic forward rolling, braking, boost and jumping.
- [x] Apple pickups and HUD counter.
- [x] First Windows x64 build.

## 0.2.0 — Visual Refresh

- [x] Designed main menu with a 3D orchard diorama.
- [x] Original Granny Green character built from detailed stylized meshes.
- [x] Layered countryside environment, trees, fences, bushes, flowers and props.
- [x] Filmic tonemapping, ambient lighting, fog and directional shadows.
- [x] Improved in-game HUD and clear control hints.
- [x] Remove unused Bevy 2D and audio feature profiles.

## 0.3.0 — Endless Orchard & Gameplay Polish

- [x] Chunk-based endless course generation ahead of the player.
- [x] Despawn distant chunks behind the player to bound scene growth.
- [x] Procedural scenery variations, repeating orchard dressing, collectible trails and rare barn/windmill landmarks.
- [x] Lane-changing movement and obstacles that can be avoided.
- [x] Jump buffering and coyote time for more reliable jumps.
- [x] Character detail pass and procedural skating animation.
- [x] Settings screen for shadows, camera follow and HUD hints.
- [x] Live distance and apple counter.
- [ ] Verify the new Windows build and tune performance from hands-on playtesting.

## 0.4.0 — First Complete Solo Campaign

- [ ] Authored challenge sections and course-piece variety.
- [ ] Themed environments beyond the orchard.
- [ ] Stunts, score multipliers, finish goals and medals.
- [ ] Breakable props, springboards and handrails.
- [ ] Sound effects, music, settings persistence and save data.
- [ ] Progression and unlockable cosmetics.

## 0.5.0 — Cooperative Multiplayer

- [ ] Two-player session flow and invite code.
- [ ] Host-authoritative gameplay state.
- [ ] Networked player movement and jump state.
- [ ] Shared objectives and revive/rejoin rules.
- [ ] Cooperative obstacles and synchronized switches.
- [ ] Latency smoothing and reconnect handling.

## 0.6.0 — Android Port

- [ ] Android ARM64 build configuration.
- [ ] Touch controls and landscape layout.
- [ ] Graphics quality presets and mobile performance pass.
- [ ] Cross-platform session compatibility with Windows.
- [ ] APK packaging and device testing.

## Project principles

- Windows is the first development and validation target.
- Keep gameplay, input, rendering and networking modular for Android.
- Prefer original code, characters, levels, audio and art.
- Do not copy Granny Smith assets or proprietary level designs.
- GitHub Actions builds remain manually triggered.
