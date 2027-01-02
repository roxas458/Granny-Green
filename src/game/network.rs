use std::{
    net::{SocketAddr, UdpSocket},
    time::{SystemTime, UNIX_EPOCH},
};

use bevy::{audio::{AudioPlayer, PlaybackSettings}, prelude::*, time::Real};
use bevy_renet::{
    netcode::{
        ClientAuthentication, NetcodeClientPlugin, NetcodeClientTransport, NetcodeServerPlugin,
        NetcodeServerTransport, ServerAuthentication, ServerConfig,
    },
    renet::{ConnectionConfig, DefaultChannel},
    RenetClient, RenetClientPlugin, RenetServer, RenetServerPlugin,
};
use serde::{Deserialize, Serialize};

use super::components::{ChallengeKind, GameMode, GameProgress, GameSettings, GoldenApple, PlayerSlot};
use super::localization::{translate, SessionStatusText};

pub const COOP_PORT: u16 = 47821;
const PROTOCOL_ID: u64 = 0x4752_4545_4E00_0008;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SessionRole {
    #[default]
    Solo,
    Host,
    Client,
}

#[derive(Resource, Clone, Debug)]
pub struct CoopSession {
    pub role: SessionRole,
    pub address: Option<SocketAddr>,
    pub status: String,
}

impl CoopSession {
    pub fn from_args() -> Result<Self, String> {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if let Some(index) = args.iter().position(|arg| arg == "--host") {
            let host_ip = args.get(index + 1).ok_or_else(|| {
                format!("Missing host IP after --host. Example: --host 26.12.34.56")
            })?;
            let address = format!("{host_ip}:{COOP_PORT}")
                .parse::<SocketAddr>()
                .map_err(|_| format!("Invalid host IP: {host_ip}. Enter an IPv4 address."))?;
            return Ok(Self {
                role: SessionRole::Host,
                address: Some(address),
                status: format!("HOST • {address}"),
            });
        }

        if let Some(index) = args.iter().position(|arg| arg == "--join") {
            let value = args
                .get(index + 1)
                .ok_or_else(|| "Missing address after --join. Example: --join 26.12.34.56:47821".to_owned())?;
            let address = value
                .parse::<SocketAddr>()
                .map_err(|_| format!("Invalid host address: {value}. Use IPv4:PORT."))?;
            return Ok(Self {
                role: SessionRole::Client,
                address: Some(address),
                status: format!("CONNECTING • {address}"),
            });
        }

        Ok(Self {
            role: SessionRole::Solo,
            address: None,
            status: "SOLO RUN".to_owned(),
        })
    }
}

pub fn install_network(app: &mut App, session: &CoopSession) -> Result<(), Box<dyn std::error::Error>> {
    match session.role {
        SessionRole::Solo => {}
        SessionRole::Host => {
            let bind_addr: SocketAddr = format!("0.0.0.0:{COOP_PORT}").parse()?;
            let socket = UdpSocket::bind(bind_addr)?;
            let current_time = SystemTime::now().duration_since(UNIX_EPOCH)?;
            let server_config = ServerConfig {
                current_time,
                max_clients: 1,
                protocol_id: PROTOCOL_ID,
                public_addresses: vec![session.address.ok_or("Missing advertised host IP")?],
                authentication: ServerAuthentication::Unsecure,
            };
            let transport = NetcodeServerTransport::new(server_config, socket)?;
            app.add_plugins((RenetServerPlugin, NetcodeServerPlugin));
            app.insert_resource(RenetServer::new(ConnectionConfig::default()));
            app.insert_resource(transport);
            info!("Granny Green co-op host listening on UDP {COOP_PORT}");
        }
        SessionRole::Client => {
            let address = session.address.ok_or("Missing host address")?;
            let socket = UdpSocket::bind("0.0.0.0:0")?;
            let current_time = SystemTime::now().duration_since(UNIX_EPOCH)?;
            let authentication = ClientAuthentication::Unsecure {
                protocol_id: PROTOCOL_ID,
                client_id: current_time.as_millis() as u64,
                server_addr: address,
                user_data: None,
            };
            let transport = NetcodeClientTransport::new(current_time, authentication, socket)?;
            app.add_plugins((RenetClientPlugin, NetcodeClientPlugin));
            app.insert_resource(RenetClient::new(ConnectionConfig::default()));
            app.insert_resource(transport);
            info!("Connecting to Granny Green co-op host at {address}");
        }
    }
    Ok(())
}

#[derive(Resource, Default)]
pub struct ConnectionWatchdog { pub elapsed: f32 }

#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct RemoteInput {
    pub lane_up: bool,
    pub lane_down: bool,
    pub accelerate: bool,
    pub brake: bool,
    pub boost: bool,
    pub jump: bool,
    age: f32,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct WorldEvent {
    pub kind: u8,
    pub position: [f32; 3],
}

#[derive(Resource, Default)]
pub struct PendingWorldEvents(pub Vec<WorldEvent>);

#[derive(Serialize, Deserialize)]
struct ClientInputPacket {
    lane_up: bool,
    lane_down: bool,
    accelerate: bool,
    brake: bool,
    boost: bool,
    jump: bool,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
struct PlayerSnapshot {
    position: [f32; 3],
    velocity: [f32; 3],
}

#[derive(Clone, Serialize, Deserialize)]
struct ProgressSnapshot {
    apples: u32,
    distance: f32,
    score: u32,
    best_score: u32,
    lives: u8,
    invulnerable_timer: f32,
    new_record: bool,
    paused: bool,
    shield_charges: u8,
    magnet_timer: f32,
    boost_timer: f32,
    runs_played: u32,
    challenge_kind: u8,
    challenge_progress: u32,
    challenge_target: u32,
    challenge_completed: bool,
    challenge_bonus: u32,
    powerup_bonus: u32,
    combo: u8,
    combo_timer: f32,
    combo_bonus: u32,
    golden_apples: u32,
    golden_bonus: u32,
    near_misses: u32,
    stunt_bonus: u32,
}

impl From<&GameProgress> for ProgressSnapshot {
    fn from(progress: &GameProgress) -> Self {
        Self {
            apples: progress.apples,
            distance: progress.distance,
            score: progress.score,
            best_score: progress.best_score,
            lives: progress.lives,
            invulnerable_timer: progress.invulnerable_timer,
            new_record: progress.new_record,
            paused: progress.paused,
            shield_charges: progress.shield_charges,
            magnet_timer: progress.magnet_timer,
            boost_timer: progress.boost_timer,
            runs_played: progress.runs_played,
            challenge_kind: match progress.challenge_kind {
                ChallengeKind::CollectApples => 0,
                ChallengeKind::TravelDistance => 1,
                ChallengeKind::CollectPowerUps => 2,
            },
            challenge_progress: progress.challenge_progress,
            challenge_target: progress.challenge_target,
            challenge_completed: progress.challenge_completed,
            challenge_bonus: progress.challenge_bonus,
            powerup_bonus: progress.powerup_bonus,
            combo: progress.combo,
            combo_timer: progress.combo_timer,
            combo_bonus: progress.combo_bonus,
            golden_apples: progress.golden_apples,
            golden_bonus: progress.golden_bonus,
            near_misses: progress.near_misses,
            stunt_bonus: progress.stunt_bonus,
        }
    }
}

impl ProgressSnapshot {
    fn apply(&self, progress: &mut GameProgress) {
        progress.apples = self.apples;
        progress.distance = self.distance;
        progress.score = self.score;
        progress.best_score = self.best_score;
        progress.lives = self.lives;
        progress.invulnerable_timer = self.invulnerable_timer;
        progress.new_record = self.new_record;
        progress.paused = self.paused;
        progress.shield_charges = self.shield_charges;
        progress.magnet_timer = self.magnet_timer;
        progress.boost_timer = self.boost_timer;
        progress.runs_played = self.runs_played;
        progress.challenge_kind = match self.challenge_kind {
            1 => ChallengeKind::TravelDistance,
            2 => ChallengeKind::CollectPowerUps,
            _ => ChallengeKind::CollectApples,
        };
        progress.challenge_progress = self.challenge_progress;
        progress.challenge_target = self.challenge_target;
        progress.challenge_completed = self.challenge_completed;
        progress.challenge_bonus = self.challenge_bonus;
        progress.powerup_bonus = self.powerup_bonus;
        progress.combo = self.combo;
        progress.combo_timer = self.combo_timer;
        progress.combo_bonus = self.combo_bonus;
        progress.golden_apples = self.golden_apples;
        progress.golden_bonus = self.golden_bonus;
        progress.near_misses = self.near_misses;
        progress.stunt_bonus = self.stunt_bonus;
    }
}

#[derive(Serialize, Deserialize)]
struct ServerSnapshot {
    phase: u8,
    players: [PlayerSnapshot; 2],
    progress: ProgressSnapshot,
    removed_objects: Vec<WorldEvent>,
}

#[derive(Resource)]
pub struct SnapshotClock(pub Timer);

impl Default for SnapshotClock {
    fn default() -> Self {
        Self(Timer::from_seconds(0.05, TimerMode::Repeating))
    }
}

pub fn is_authoritative(session: Res<CoopSession>) -> bool {
    session.role != SessionRole::Client
}

pub fn receive_remote_input(
    time: Res<Time<Real>>,
    mut server: Option<ResMut<RenetServer>>,
    mut remote_input: ResMut<RemoteInput>,
) {
    let Some(server) = server.as_mut() else {
        return;
    };

    remote_input.age += time.delta_secs();
    let clients = server.clients_id();
    if clients.is_empty() {
        *remote_input = RemoteInput::default();
        return;
    }
    for client_id in clients {
        while let Some(message) = server.receive_message(client_id, DefaultChannel::Unreliable) {
            if let Ok(packet) = bincode::deserialize::<ClientInputPacket>(&message) {
                remote_input.lane_up = packet.lane_up;
                remote_input.lane_down = packet.lane_down;
                remote_input.accelerate = packet.accelerate;
                remote_input.brake = packet.brake;
                remote_input.boost = packet.boost;
                remote_input.jump = packet.jump;
                remote_input.age = 0.0;
            }
        }
    }

    // Never keep a remote key held indefinitely after packet loss or a frozen client.
    if remote_input.age > 0.30 {
        *remote_input = RemoteInput::default();
    }
}

pub fn send_client_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameMode>>,
    mut client: Option<ResMut<RenetClient>>,
) {
    let Some(client) = client.as_mut() else {
        return;
    };
    if !client.is_connected() {
        return;
    }

    let playing = *state.get() == GameMode::Playing;
    let packet = ClientInputPacket {
        lane_up: playing && keyboard.pressed(KeyCode::ArrowUp),
        lane_down: playing && keyboard.pressed(KeyCode::ArrowDown),
        accelerate: playing && keyboard.pressed(KeyCode::ArrowRight),
        brake: playing && keyboard.pressed(KeyCode::ArrowLeft),
        boost: playing && keyboard.pressed(KeyCode::ShiftRight),
        jump: playing && keyboard.just_pressed(KeyCode::Enter),
    };
    if let Ok(bytes) = bincode::serialize(&packet) {
        client.send_message(DefaultChannel::Unreliable, bytes);
    }
}

pub fn send_host_snapshot(
    time: Res<Time<Real>>,
    mut clock: ResMut<SnapshotClock>,
    state: Res<State<GameMode>>,
    progress: Res<GameProgress>,
    players: Query<(&PlayerSlot, &Transform, &avian3d::prelude::LinearVelocity)>,
    mut events: ResMut<PendingWorldEvents>,
    mut server: Option<ResMut<RenetServer>>,
) {
    let Some(server) = server.as_mut() else {
        return;
    };
    if server.clients_id().is_empty() || !clock.0.tick(time.delta()).just_finished() {
        return;
    }

    let mut player_states = [PlayerSnapshot::default(); 2];
    for (slot, transform, velocity) in &players {
        let index = (slot.0.saturating_sub(1) as usize).min(1);
        player_states[index] = PlayerSnapshot {
            position: transform.translation.to_array(),
            velocity: velocity.0.to_array(),
        };
    }

    let phase = match state.get() {
        GameMode::Playing | GameMode::Restarting => 1,
        GameMode::Results => 2,
        GameMode::Menu | GameMode::Settings | GameMode::Network => 0,
    };

    let packet = ServerSnapshot {
        phase,
        players: player_states,
        progress: ProgressSnapshot::from(&*progress),
        removed_objects: std::mem::take(&mut events.0),
    };
    if let Ok(bytes) = bincode::serialize(&packet) {
        server.broadcast_message(DefaultChannel::ReliableOrdered, bytes);
    }
}

pub fn apply_server_snapshots(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut client: Option<ResMut<RenetClient>>,
    mut players: Query<
        (&PlayerSlot, &mut Transform, &mut avian3d::prelude::LinearVelocity),
        (
            With<super::components::Skater>,
            Without<super::components::Apple>,
            Without<super::components::Hazard>,
            Without<super::components::PowerUp>,
        ),
    >,
    mut progress: ResMut<GameProgress>,
    state: Res<State<GameMode>>,
    mut next_state: ResMut<NextState<GameMode>>,
    mut virtual_time: ResMut<Time<Virtual>>,
    apples: Query<
        (Entity, &Transform, Option<&GoldenApple>),
        With<super::components::Apple>,
    >,
    hazards: Query<(Entity, &Transform), With<super::components::Hazard>>,
    powerups: Query<(Entity, &Transform), With<super::components::PowerUp>>,
) {
    let Some(client) = client.as_mut() else {
        return;
    };

    while let Some(message) = client.receive_message(DefaultChannel::ReliableOrdered) {
        let Ok(packet) = bincode::deserialize::<ServerSnapshot>(&message) else {
            continue;
        };

        packet.progress.apply(&mut progress);
        for (slot, mut transform, mut velocity) in &mut players {
            let index = (slot.0.saturating_sub(1) as usize).min(1);
            let target = &packet.players[index];
            let target_position = Vec3::from_array(target.position);
            let target_velocity = Vec3::from_array(target.velocity);
            transform.translation = transform.translation.lerp(target_position, 0.42);
            velocity.0 = velocity.0.lerp(target_velocity, 0.48);
        }

        let target_state = match packet.phase {
            1 => GameMode::Playing,
            2 => GameMode::Results,
            _ => GameMode::Menu,
        };
        if state.get() != &target_state {
            next_state.set(target_state);
        }

        if progress.paused {
            virtual_time.pause();
        } else {
            virtual_time.unpause();
        }

        let mut played_sounds = [false; 4];
        for event in packet.removed_objects {
            let position = Vec3::from_array(event.position);
            match event.kind {
                0 => {
                    if !played_sounds[0] {
                        commands.spawn((AudioPlayer::new(asset_server.load("audio/apple.wav")), PlaybackSettings::DESPAWN));
                        played_sounds[0] = true;
                    }
                    for (entity, transform, golden) in &apples {
                        if golden.is_none()
                            && transform.translation.distance_squared(position) < 0.16
                        {
                            commands.entity(entity).despawn();
                        }
                    }
                }
                1 => {
                    if !played_sounds[1] {
                        commands.spawn((AudioPlayer::new(asset_server.load("audio/impact.wav")), PlaybackSettings::DESPAWN));
                        played_sounds[1] = true;
                    }
                    for (entity, transform) in &hazards {
                        if transform.translation.distance_squared(position) < 0.16 {
                            commands.entity(entity).despawn();
                        }
                    }
                }
                2 => {
                    if !played_sounds[2] {
                        commands.spawn((AudioPlayer::new(asset_server.load("audio/boost.wav")), PlaybackSettings::DESPAWN));
                        played_sounds[2] = true;
                    }
                    for (entity, transform) in &powerups {
                        if transform.translation.distance_squared(position) < 0.16 {
                            commands.entity(entity).despawn();
                        }
                    }
                }
                3 => {
                    if !played_sounds[3] {
                        commands.spawn((AudioPlayer::new(asset_server.load("audio/boost.wav")), PlaybackSettings::DESPAWN));
                        played_sounds[3] = true;
                    }
                    for (entity, transform, golden) in &apples {
                        if golden.is_some()
                            && transform.translation.distance_squared(position) < 0.16
                        {
                            commands.entity(entity).despawn();
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

pub fn update_session_status(
    time: Res<Time<Real>>,
    settings: Res<GameSettings>,
    mut watchdog: ResMut<ConnectionWatchdog>,
    mut session: ResMut<CoopSession>,
    server: Option<Res<RenetServer>>,
    client: Option<Res<RenetClient>>,
    mut status_labels: Query<&mut Text, With<SessionStatusText>>,
) {
    let status = match session.role {
        SessionRole::Solo => {
            watchdog.elapsed = 0.0;
            "SOLO RUN".to_owned()
        }
        SessionRole::Host => {
            watchdog.elapsed = 0.0;
            let connected = server.as_ref().map_or(0, |server| server.connected_clients());
            if connected > 0 {
                "HOST • PLAYER 2 CONNECTED".to_owned()
            } else {
                format!("HOST • WAITING ON UDP {COOP_PORT}")
            }
        }
        SessionRole::Client => {
            let connected = client.as_ref().is_some_and(|client| client.is_connected());
            if connected {
                watchdog.elapsed = 0.0;
                "CONNECTED • PLAYER 2".to_owned()
            } else {
                watchdog.elapsed += time.delta_secs();
                if watchdog.elapsed >= 15.0 {
                    "CONNECTION TIMEOUT • CHECK IP / FIREWALL".to_owned()
                } else {
                    "CONNECTING TO HOST…".to_owned()
                }
            }
        }
    };
    if session.status != status {
        session.status = status;
    }
    let display = translate(settings.language, &session.status);
    for mut text in &mut status_labels {
        if text.0 != display { text.0 = display.clone(); }
    }
}

pub fn push_world_event(
    events: &mut PendingWorldEvents,
    kind: u8,
    position: Vec3,
) {
    events.0.push(WorldEvent {
        kind,
        position: position.to_array(),
    });
}
