use bevy::prelude::*;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum GameMode {
    #[default]
    Menu,
    Settings,
    Network,
    Playing,
    Restarting,
    Results,
}

#[derive(Component)]
pub struct MenuEntity;

#[derive(Component)]
pub struct GameEntity;

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlayerSlot(pub u8);

#[derive(Component)]
pub struct Skater {
    pub cruise_speed: f32,
    pub boost_speed: f32,
    pub brake_speed: f32,
    pub acceleration: f32,
    pub lane_speed: f32,
    pub jump_impulse: f32,
    pub jump_buffer: f32,
    pub coyote_time: f32,
    pub near_miss_cooldown: f32,
}

#[derive(Component)]
pub struct WheelVisual;

#[derive(Component)]
pub struct Apple;

#[derive(Component)]
pub struct GoldenApple;

#[derive(Component)]
pub struct Hazard;

#[derive(Component)]
pub struct PauseOverlay;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PowerUpKind {
    Shield,
    Magnet,
    Boost,
}

#[derive(Component)]
pub struct PowerUp(pub PowerUpKind);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChallengeKind {
    CollectApples,
    TravelDistance,
    CollectPowerUps,
}

#[derive(Component)]
pub struct WindmillRotor;

#[derive(Component)]
pub struct HudText;

#[derive(Component)]
pub struct ControlsHint;

#[derive(Component)]
pub struct MenuFloat {
    pub base_height: f32,
    pub phase: f32,
    pub speed: f32,
}

#[derive(Component)]
pub struct CourseChunk {
    pub index: i64,
}

#[derive(Component)]
pub struct GrannyVisualRoot;

/// Links a visual child to the skater entity that owns its animation state.
#[derive(Component, Clone, Copy)]
pub struct VisualOwner(pub Entity);

#[derive(Component)]
pub struct SkatingLimb {
    pub phase: f32,
    pub amplitude: f32,
    pub base_rotation: Quat,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Language {
    #[default]
    English,
    Russian,
}

impl Language {
    pub fn from_code(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "ru" | "russian" | "русский" => Self::Russian,
            _ => Self::English,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Russian => "ru",
        }
    }
}

#[derive(Clone, Copy)]
pub enum SettingsOption {
    Quality,
    Shadows,
    Camera,
    Controls,
    AntiAliasing,
    Language,
    Fullscreen,
    Resolution,
    Volume,
}

#[derive(Component)]
pub struct SettingsValueLabel(pub SettingsOption);

#[derive(Resource, Default)]
pub struct CourseRuntime {
    pub next_chunk_index: i64,
    pub world_offset: f32,
    pub world_chunk_offset: i64,
}

#[derive(Resource)]
pub struct GameSettings {
    pub language: Language,
    pub quality_preset: u8,
    pub high_quality_shadows: bool,
    pub smooth_camera: bool,
    pub show_controls: bool,
    pub anti_aliasing: bool,
    pub fullscreen: bool,
    pub resolution_index: u8,
    pub master_volume: f32,
}

impl Default for GameSettings {
    fn default() -> Self {
        let saved = fs::read_to_string(settings_path()).unwrap_or_default();
        let quality_preset = read_u8(&saved, "quality", 1).min(2);
        Self {
            language: Language::from_code(&read_string(&saved, "language", "ru")),
            quality_preset,
            high_quality_shadows: read_setting(&saved, "shadows", quality_preset >= 1),
            smooth_camera: read_setting(&saved, "smooth_camera", true),
            show_controls: read_setting(&saved, "show_controls_overlay", false),
            anti_aliasing: read_setting(&saved, "anti_aliasing", quality_preset >= 2),
            fullscreen: read_setting(&saved, "fullscreen", false),
            resolution_index: read_u8(&saved, "resolution", 0).min(2),
            master_volume: read_f32(&saved, "master_volume", 0.75).clamp(0.0, 1.0),
        }
    }
}

impl GameSettings {
    pub fn save(&self) {
        let contents = format!(
            "language={}\nquality={}\nshadows={}\nsmooth_camera={}\nshow_controls_overlay={}\nanti_aliasing={}\nfullscreen={}\nresolution={}\nmaster_volume={:.2}\n",
            self.language.code(),
            self.quality_preset,
            self.high_quality_shadows,
            self.smooth_camera,
            self.show_controls,
            self.anti_aliasing,
            self.fullscreen,
            self.resolution_index,
            self.master_volume,
        );
        if let Err(error) = fs::write(settings_path(), contents) {
            warn!("Could not save Granny Green settings: {error}");
        }
    }
}

fn settings_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|directory| directory.join("granny-green-settings.ini")))
        .unwrap_or_else(|| PathBuf::from("granny-green-settings.ini"))
}

fn read_setting(contents: &str, key: &str, default: bool) -> bool {
    contents
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once('=')?;
            if name.trim() != key {
                return None;
            }
            match value.trim().to_ascii_lowercase().as_str() {
                "true" | "1" | "on" => Some(true),
                "false" | "0" | "off" => Some(false),
                _ => None,
            }
        })
        .unwrap_or(default)
}

fn read_string(contents: &str, key: &str, default: &str) -> String {
    contents
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once('=')?;
            (name.trim() == key).then(|| value.trim().to_owned())
        })
        .unwrap_or_else(|| default.to_owned())
}

fn read_u8(contents: &str, key: &str, default: u8) -> u8 {
    contents
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once('=')?;
            (name.trim() == key).then(|| value.trim().parse::<u8>().ok()).flatten()
        })
        .unwrap_or(default)
}

fn read_f32(contents: &str, key: &str, default: f32) -> f32 {
    contents
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once('=')?;
            (name.trim() == key).then(|| value.trim().parse::<f32>().ok()).flatten()
        })
        .filter(|value| value.is_finite())
        .unwrap_or(default)
}

#[derive(Resource)]
pub struct GameProgress {
    pub apples: u32,
    pub distance: f32,
    pub score: u32,
    pub best_score: u32,
    pub lives: u8,
    pub invulnerable_timer: f32,
    pub new_record: bool,
    pub paused: bool,
    pub shield_charges: u8,
    pub magnet_timer: f32,
    pub boost_timer: f32,
    pub runs_played: u32,
    pub challenge_kind: ChallengeKind,
    pub challenge_progress: u32,
    pub challenge_target: u32,
    pub challenge_completed: bool,
    pub challenge_bonus: u32,
    pub powerup_bonus: u32,
    pub combo: u8,
    pub combo_timer: f32,
    pub combo_bonus: u32,
    pub golden_apples: u32,
    pub golden_bonus: u32,
    pub near_misses: u32,
    pub stunt_bonus: u32,
}

impl Default for GameProgress {
    fn default() -> Self {
        Self {
            apples: 0,
            distance: 0.0,
            score: 0,
            best_score: load_best_score(),
            lives: 3,
            invulnerable_timer: 0.0,
            new_record: false,
            paused: false,
            shield_charges: 0,
            magnet_timer: 0.0,
            boost_timer: 0.0,
            runs_played: 0,
            challenge_kind: ChallengeKind::CollectApples,
            challenge_progress: 0,
            challenge_target: 8,
            challenge_completed: false,
            challenge_bonus: 0,
            powerup_bonus: 0,
            combo: 0,
            combo_timer: 0.0,
            combo_bonus: 0,
            golden_apples: 0,
            golden_bonus: 0,
            near_misses: 0,
            stunt_bonus: 0,
        }
    }
}

impl GameProgress {
    pub fn recalculate_score(&mut self) {
        self.score = (self.distance.max(0.0) as u32)
            .saturating_mul(10)
            .saturating_add(self.apples.saturating_mul(100))
            .saturating_add(self.challenge_bonus)
            .saturating_add(self.powerup_bonus)
            .saturating_add(self.combo_bonus)
            .saturating_add(self.golden_bonus)
            .saturating_add(self.stunt_bonus);
    }

    pub fn begin_run(&mut self) {
        self.runs_played = self.runs_played.wrapping_add(1);
        self.challenge_kind = match self.runs_played % 3 {
            0 => ChallengeKind::CollectApples,
            1 => ChallengeKind::TravelDistance,
            _ => ChallengeKind::CollectPowerUps,
        };
        self.challenge_target = match self.challenge_kind {
            ChallengeKind::CollectApples => 10,
            ChallengeKind::TravelDistance => 500,
            ChallengeKind::CollectPowerUps => 3,
        };
        self.challenge_progress = 0;
        self.challenge_completed = false;
        self.challenge_bonus = 0;
        self.powerup_bonus = 0;
        self.combo = 0;
        self.combo_timer = 0.0;
        self.combo_bonus = 0;
        self.golden_apples = 0;
        self.golden_bonus = 0;
        self.near_misses = 0;
        self.stunt_bonus = 0;
        self.paused = false;
        self.shield_charges = 0;
        self.magnet_timer = 0.0;
        self.boost_timer = 0.0;
        self.apples = 0;
        self.distance = 0.0;
        self.score = 0;
        self.lives = 3;
        self.invulnerable_timer = 0.0;
        self.new_record = false;
    }

    pub fn advance_challenge(&mut self, kind: ChallengeKind, amount: u32) {
        if self.challenge_kind != kind || self.challenge_completed {
            return;
        }

        self.challenge_progress = self.challenge_progress.saturating_add(amount);
        if self.challenge_progress >= self.challenge_target {
            self.challenge_progress = self.challenge_target;
            self.challenge_completed = true;
            self.challenge_bonus = self.challenge_bonus.saturating_add(500);
            self.score = self.score.saturating_add(500);
        }
    }

    pub fn finish_run(&mut self) {
        if self.score > self.best_score {
            self.new_record = true;
            self.best_score = self.score;
            let _ = fs::write(best_score_path(), self.best_score.to_string());
        }
    }
}

fn best_score_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|directory| directory.join("granny-green-record.txt")))
        .unwrap_or_else(|| PathBuf::from("granny-green-record.txt"))
}

fn load_best_score() -> u32 {
    fs::read_to_string(best_score_path())
        .ok()
        .and_then(|value| value.trim().parse::<u32>().ok())
        .unwrap_or(0)
}
