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

## 0.3.0 — Endless Orchard & Gameplay Polish

- [x] Chunk-based endless course generation and cleanup behind the player.
- [x] Procedural scenery variations, collectible trails and rare landmarks.
- [x] Lane-changing movement, obstacles, jump buffering and coyote time.
- [x] Detailed original character and skating animation.
- [x] Settings screen and live distance/apple counter.

## 0.4.0 — Endless Arcade & Visual Stabilization

- [x] Stable orthographic 2.5D gameplay camera.
- [x] 4× MSAA, deband dithering and tuned cascaded shadows.
- [x] Remove coplanar chunk overlaps and rebase local coordinates on long runs.
- [x] Varied lane and jump obstacle patterns.
- [x] Three-life run loop, hit feedback and end-of-run results.
- [x] Score, gradual speed progression and saved best score.
- [x] Persist graphics and control settings beside the executable.
- [x] Seasonal orchard biomes and animated windmill landmarks.

## 0.5.0 — Arcade Systems & Run Variety

- [x] Pause overlay with resume, restart and return-to-menu actions.
- [x] Freeze virtual time while paused without tearing down the active run.
- [x] Shield power-up that absorbs one obstacle hit.
- [x] Apple Magnet power-up with timed pickup-radius boost.
- [x] Speed Burst power-up with temporary acceleration.
- [x] Animated and color-coded power-up pickups.
- [x] Three rotating run challenges with progress tracking.
- [x] Challenge completion bonus and results-screen summary.
- [x] HUD indicators for objectives, shields and active effect timers.
- [ ] Verify the Windows build and tune power-up timing / challenge balance through playtesting.

## 0.6.0 — Content & Presentation

- [ ] More distinct orchard seasons and themed regions.
- [ ] Sound effects, music and audio settings.
- [ ] Better character rig and full-body animation.
- [ ] Breakable props, ramps, rails and trick scoring.
- [ ] Authored challenge stages and optional objectives.
- [ ] Cosmetic unlocks and progression.

## 0.7.0 — Cooperative Multiplayer

- [ ] Two-player session flow and invite code.
- [ ] Host-authoritative gameplay state.
- [ ] Networked player movement and jump state.
- [ ] Shared objectives and revive/rejoin rules.
- [ ] Latency smoothing and reconnect handling.

## 0.8.0 — Android Port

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
