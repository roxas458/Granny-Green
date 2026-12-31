use bevy::prelude::*;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum GameMode {
    #[default]
    Menu,
    Settings,
    Playing,
}

#[derive(Component)]
pub struct MenuEntity;

#[derive(Component)]
pub struct GameEntity;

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
}

#[derive(Component)]
pub struct WheelVisual;

#[derive(Component)]
pub struct Apple;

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

#[derive(Component)]
pub struct SkatingLimb {
    pub phase: f32,
    pub amplitude: f32,
    pub base_rotation: Quat,
}

#[derive(Clone, Copy)]
pub enum SettingsOption {
    Shadows,
    Camera,
    Controls,
}

#[derive(Component)]
pub struct SettingsValueLabel(pub SettingsOption);

#[derive(Resource, Default)]
pub struct CourseRuntime {
    pub next_chunk_index: i64,
}

#[derive(Resource)]
pub struct GameSettings {
    pub high_quality_shadows: bool,
    pub smooth_camera: bool,
    pub show_controls: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            high_quality_shadows: true,
            smooth_camera: true,
            show_controls: true,
        }
    }
}

#[derive(Resource, Default)]
pub struct GameProgress {
    pub apples: u32,
    pub distance: f32,
}
