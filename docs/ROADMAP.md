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
- [x] Shield, Apple Magnet and Speed Burst power-ups.
- [x] Three rotating run challenges with progress tracking and rewards.
- [x] HUD indicators for objectives, shields and active effect timers.
- [ ] Verify the Windows build and tune power-up timing / challenge balance through playtesting.

## 0.6.0 — First Network Co-op Preview

- [x] Two-player host/client session model over UDP.
- [x] Radmin VPN / LAN address-based host and join launchers.
- [x] Host-authoritative course, collisions, pickups, score, lives and challenge progress.
- [x] Separate Player 1 and Player 2 keyboard controls.
- [x] Replicated skater transforms and velocities with client-side smoothing.
- [x] Shared team camera and course streaming for both players.
- [x] Shared apples, power-ups, score, lives and run objective.
- [x] Network connection status and co-op control hints in the HUD.
- [x] Manual Windows artifact includes host and join scripts.
- [ ] Build and playtest with two separate Windows computers.
- [ ] Measure real latency and tune snapshot/input rates.
- [ ] Replace unsecure preview authentication before supporting public internet sessions.

## 0.6.1 — Co-op Stability Update

- [x] Fix conflicting mutable/read-only Transform queries that caused Bevy ECS B0001 crashes.
- [x] Link character visuals and wheel animation to each owning player.
- [x] Add disjoint query filters for player animation and replicated client objects.
- [x] Improve host IPv4 adapter selection in the Windows launcher.
- [x] Clarify Radmin VPN versus same-router LAN connection instructions.
- [ ] Verify the Windows build and repeat two-computer host/client playtesting.

## 0.7.0 — Co-op Reliability & Online Services

- [ ] Secure session tokens and friend invitation codes.
- [ ] Reconnect and rejoin after a short network interruption.
- [ ] Late join handling and host migration / session recovery research.
- [ ] Latency graphs, interpolation tuning and packet-loss handling.
- [ ] NAT traversal or relay option for players who cannot use a VPN.
- [ ] Optional dedicated server mode.
- [ ] Clear disconnect, timeout and session-full UI.

## 0.10.0 — Android Port

- [ ] Android ARM64 build configuration.
- [ ] Touch controls and landscape layout.
- [ ] Graphics quality presets and mobile performance pass.
- [ ] Cross-platform session compatibility with Windows.
- [ ] APK packaging and device testing.

## 0.8.0 — Golden Harvest Update

- [x] Bundle the Roboto typeface with Cyrillic glyphs and apply it to UI text.
- [x] Add apple combo chains with a timed x10 cap and score bonuses.
- [x] Add rare golden apples worth five apples plus a bonus, replicated in co-op.
- [x] Reward close, successful jumps over crates with perfect-dodge stunt points.
- [x] Enrich tree crowns, verges and lane markings with lightweight procedural geometry.
- [x] Add facial, hair and skate-boot details to the Granny character model.
- [ ] Playtest combo pacing, golden-apple placement and stunt timing on Windows.

## 0.9.0 — Orchard World Rework

- [x] Hide the large gameplay controls panel by default; expose compact hints through F1 and Settings.
- [x] Clean pause overlays on run entry and exit.
- [x] Extend fence lines across complete course chunks.
- [x] Add tree roots, branches, bark bands, layered canopies and fruit details.
- [x] Add detailed flower beds, roadside grass and wayfinding signs.
- [x] Rework barn roof geometry and add barn/windmill details.
- [ ] Playtest visual density and the HUD safe area at 1280×720 and 1920×1080.
- [ ] Verify keyboard responsiveness and pause/resume under solo and co-op play.

## Project principles

- Windows is the first development and validation target.
- Keep gameplay, input, rendering and networking modular for Android.
- Host owns the authoritative shared run state.
- Prefer original code, characters, levels, audio and art.
- Do not copy Granny Smith assets or proprietary level designs.
- GitHub Actions builds remain manually triggered.


## 0.7.0 — Orchard Rework (in progress)

- [x] Increase the skater's base, acceleration and boost speeds while retaining responsive braking.
- [x] Increase orchard tree and roadside bush density to reduce empty stretches.
- [x] Add more frequent barn and windmill landmarks to the endless route.
- [x] Bump the network protocol identifier so incompatible builds cannot silently join.
- [x] Add an in-game co-op screen with keyboard IPv4 entry, automatic LAN/Radmin adapter discovery, cycling and live connection feedback.
- [x] Add persistent Russian/English language selection and translate the main menu, lobby, settings, HUD, pause and results screens.
- [x] Rework settings with Low/Medium/High presets, independent shadows/AA/camera/hints, window resolutions, borderless fullscreen and master sound volume.
- [x] Add scalable scenery density, course chunk retention and fog-distance presets for Low/Medium/High.
- [x] Improve gameplay camera framing and add original pickup, boost and collision sound effects.
- [x] Discover local IPv4 adapters in the lobby, prefer Radmin VPN addresses, and allow cycling between adapters.
- [x] Add live host/client connection status and a 15-second client timeout hint.
- [ ] Profile actual GPU frame times and memory use on low-end hardware; tune presets from measured results.
- [ ] Verify solo, host/client, reconnect failure paths and long-run streaming in Windows builds.
