# Granny Green

**Granny Green** is an original 3D roller-skating arcade adventure built with **Rust + Bevy + Avian3D**. Race through a changing countryside orchard, switch lanes, jump over crates, collect apples and power-ups, and chase a shared high score with a friend.

The **0.9.0 Orchard World Rework** removes the oversized gameplay hint panel, adds an F1 toggle for compact controls, guarantees stale pause overlays are cleaned up, and rebuilds the orchard with continuous fences, branched fruit trees, detailed flower beds, grass clusters, a pitched-roof barn, a richer windmill and roadside signs. It retains the Cyrillic font and Golden Harvest mechanics. Windows x64 is the first supported co-op target.

> Granny Green is an independent project. It does not use Granny Smith's characters, levels, artwork, audio, or other proprietary assets.

## 0.9.0 — Orchard World Rework

- Replaced the oversized bottom-left controls banner with a small optional hint card in the lower-right corner. It is hidden on first launch, can be toggled with F1, and remains available in Settings.
- Added defensive pause-overlay cleanup when entering or leaving a run so a stale pause panel cannot remain above gameplay.
- Extended fences across complete 48 m course chunks rather than isolated short sections.
- Added tree root flares, bark bands, branching limbs, denser canopy clusters and fruit with stems and leaves.
- Added detailed flower heads, roadside grass tufts and orchard wayfinding signs.
- Reworked the barn roof with two pitched planes, added front windows and door trim, and detailed the windmill tower with masonry bands and a cap.
- Reused shared meshes and materials and respected quality presets for added scenery.

## 0.8.0 — Golden Harvest Update

- Bundled Roboto UI font with Cyrillic glyphs, so Russian menus, HUD and results render correctly instead of missing-glyph squares.
- Apple combo chains: keep collecting within the combo window to build up to a x10 streak and earn increasing bonus points.
- Rare glowing golden apples: each is worth five apples and a large bonus; they are replicated correctly in co-op.
- Perfect-dodge tricks: jumping close over a crate awards stunt points, with a cooldown preventing repeated farming.
- Richer orchard scenery: fruit clusters in tree crowns, roadside stones and mushroom patches, plus clearer three-lane road markings.
- More detailed Granny model with extra hair curls, expressive eyebrows and boot buckles.
- Updated co-op protocol so 0.7.x clients cannot join 0.8.0 sessions.

## 0.7.0 — Orchard Rework

- Faster skating, stronger boost and more responsive acceleration.
- Denser orchard scenery and more frequent landmark structures along the endless route.
- Updated network protocol identifier to prevent accidental joins between incompatible builds.

The main menu now includes a **Play with a Friend** lobby. Enter an IPv4 address, then choose Host or Join; the game relaunches directly into that network role, so players no longer need to type commands in a console. Russian/English localization, expanded settings, adapter selection, connection feedback, scalable quality presets and gameplay audio are now included.

## 0.6.1 — Co-op Stability Update

- **Two-player network sessions:** one player hosts, one player joins over UDP.
- **Host-authoritative simulation:** the host controls the shared course, collisions, pickups, score, lives, challenges and run state.
- **Two playable skaters:** Player 1 is green-marked; Player 2 is cyan-marked.
- **Independent character animation:** each skater's body, limbs and wheels follow that player's own movement.
- **Dedicated controls:** host and client use separate keyboard layouts.
- **Shared orchard run:** both skaters collect the same apples and power-ups, share three team lives and contribute to the same objective and score.
- **Team camera and streaming:** the camera follows the pair; the course streams far enough ahead of the leading player, while team distance follows the slower player.
- **State snapshots:** the host sends player positions, velocities and shared progress at 20 Hz; the client smooths received movement.
- **Disconnect input reset:** stale Player 2 controls are cleared when the host no longer has a connected client.
- **ECS query safety:** player animation and client snapshot queries use explicit disjoint filters to prevent Bevy B0001 runtime panics.
- **Adapter-aware setup:** host launcher lists IPv4 addresses with adapter names; select the Radmin VPN adapter for remote friends or the LAN adapter for computers on the same router.
- **One-click launch scripts:** the Windows artifact includes separate host and join batch launchers.
- **Solo mode remains available:** launch the executable normally without arguments.

The co-op preview is an early networking implementation. Secure invitations, reconnect/rejoin, late joining, relay/NAT traversal, dedicated servers and broader internet matchmaking are not implemented yet.

## Start a co-op session

Both players need the **same version** of the game. The preview supports two players and is intended for the same LAN or a private VPN such as Radmin VPN. From the main menu choose **PLAY WITH A FRIEND**. Press **AUTO-DETECT MY IP** to populate the host address from available adapters, or type the IPv4 address with number keys and the period key. Backspace removes the last character; **CLEAR ADDRESS** resets the field. The game relaunches automatically into Host or Join mode. The game relaunches into the selected role automatically. The existing BAT launchers remain available as a fallback.

### 1. Host

1. Start Radmin VPN and join the same private network as your friend, or use the same local network.
2. Launch **Run Granny Green.bat**.
3. Choose **PLAY WITH A FRIEND** and press **AUTO-DETECT MY IP**. The list prefers Radmin VPN adapters; use **NEXT ADAPTER** to select a different LAN/VPN address.
4. For a remote friend, choose the Radmin VPN IPv4 (often 26.x.x.x). For a computer on the same router, choose the LAN IPv4 (often 192.168.x.x). Do not share a private LAN address with a remote Radmin friend.
5. Share the selected address, then press **HOST CO-OP SESSION**. Allow UDP port **47821** through Windows Firewall on a private network if prompted.
6. Wait for Player 2 to connect. The host then presses **START ROLLING**.

### 2. Player 2

1. Join the same Radmin VPN network or LAN as the host.
2. Launch **Run Granny Green.bat**, then choose **PLAY WITH A FRIEND**.
3. Type the host's IPv4 address with number keys and the period key; use Backspace to correct a digit.
4. Press **JOIN CO-OP SESSION** and wait for the connection status. The host starts the shared run.

### Security note

This preview uses Renet's **unsecure** handshake to keep private LAN/VPN setup simple. It does not provide a secure invitation or encrypted public matchmaking layer. Use it only with people you trust on a private LAN or VPN. Do not expose UDP port 47821 directly to the public internet.

If Windows Firewall blocks the session, allow **Granny Green** on the private network or create an inbound UDP rule for port **47821** on the host. Both players must use the same connection type: the same Radmin VPN network or the same local LAN. A private 192.168.x.x address is not reachable by a friend outside your home network.

## Co-op controls

| Action | Player 1 — Host | Player 2 — Client |
|---|---|---|
| Jump | Space | Enter |
| Change lane | W / S | Up / Down |
| Brake | A | Left |
| Accelerate | D | Right |
| Boost | Left Shift | Right Shift |

Both players skate on the same road. The team shares apples, power-ups, the score, challenge progress and three lives. If one player is ahead, the course keeps generating ahead of that player, while the team's distance is measured by the skater who is farther behind.

## Solo controls

| Key | Action |
|---|---|
| Space | Jump |
| W / S or Up / Down | Change lane |
| D / Right Arrow | Accelerate |
| A / Left Arrow | Brake |
| Shift | Boost |
| Esc | Pause / resume |

Run granny-green.exe normally for a solo game. For co-op, choose **PLAY WITH A FRIEND** from the main menu. The host/join batch files remain available as fallback launchers.

## Settings, localization and performance

- **Languages:** English and Russian; Russian is selected on first launch. The choice is saved in `granny-green-settings.ini`.
- **Quality presets:** Low, Medium and High (Medium and 1280×720 are the first-launch defaults). Lower presets reduce trees/bushes, retained course chunks and draw distance. Shadows and MSAA can also be adjusted independently.
- **Display:** 1280×720, 1600×900 or 1920×1080 windowed modes, plus borderless fullscreen.
- **Camera and HUD:** optional smooth camera follow and control hints.
- **Audio:** persistent master volume for original apple pickup, power-up and collision effects.
- **Camera framing:** wider orthographic view and longer fog distance at higher quality settings.

## Arcade gameplay

- **Endless orchard:** the road is generated in connected 48-metre chunks. Old chunks are removed behind the team.
- **Long-run precision:** the local world origin is periodically rebased while cumulative distance and chunk identity remain continuous.
- **Seasonal regions:** green, autumn and sunlit palettes, varied trees, rolling hills, fences, flowers, barns, clouds and animated windmills.
- **Obstacle patterns:** central crates, side-lane crates, alternating obstacles and clear stretches.
- **Three power-ups:**
  - **Shield (blue):** absorbs one crate hit. Up to three charges can be held.
  - **Apple Magnet (violet):** expands pickup range for 12 seconds.
  - **Speed Burst (gold):** boosts forward speed for 6 seconds.
- **Rotating run challenges:** collect 10 apples, travel 500 metres or collect 3 power-ups. Completing a challenge awards 500 bonus points.
- **Run loop:** three shared lives, temporary invulnerability, score, results screen, retry and return-to-menu flow.
- **Persistent local records and settings:** the best score is stored in granny-green-record.txt; graphics and control settings are stored in granny-green-settings.ini.
- **Original character:** Granny Green is built from original stylized meshes with silver curls, spectacles, scarf, coat, apron, boots and roller wheels.

## Build on Windows

Requirements:

- Rust stable toolchain (rustup)
- Visual Studio Build Tools with the C++ workload and Windows SDK
- A graphics driver compatible with the wgpu renderer

Run with Cargo:

    cargo run

Optimized solo build:

    cargo run --release

Co-op host and client can also be launched from a terminal:

    granny-green.exe --host 26.12.34.56
    granny-green.exe --join 26.12.34.56:47821

Replace the example address with the actual LAN or Radmin VPN IPv4 address. The host binds to UDP 47821 on all local interfaces and advertises the selected adapter address to its client.

## Manual Windows build

Open the repository's **Actions** tab, select **Windows x64 Build**, click **Run workflow**, and start it on main.

When the run succeeds, download the **Granny-Green-0.9.0-Windows-x64** artifact and extract it once. It contains the executable, scripts, documentation and `assets/audio` sound effects:

- granny-green.exe
- Run Granny Green.bat
- Host Co-op Session.bat
- Join Co-op Session.bat
- HOW_TO_RUN.txt
- README.md
- LICENSE
- assets/audio/apple.wav, boost.wav and impact.wav

The workflow runs only on workflow_dispatch; pushes do not start builds automatically.

If the game closes, send granny-green-crash.log and the console error. For network issues, include the host and client console messages and confirm both computers are on the same LAN/VPN.

## Technology

- **Bevy 0.20.1** — rendering, ECS, UI, input and application framework.
- **Avian3D 0.8.0** — 3D rigid-body physics and collision detection.
- **bevy_renet 6.0.0 / Renet 2.x** — UDP networking and transport.
- **Serde + bincode** — compact session messages and state snapshots.
- **Rust 2024 edition**.

## Roadmap

See docs/ROADMAP.md.

## License

MIT. See LICENSE.
