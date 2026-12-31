use bevy::prelude::*;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum GameMode {
    #[default]
    Menu,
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
    pub jump_impulse: f32,
}

#[derive(Component)]
pub struct WheelVisual;

#[derive(Component)]
pub struct Apple;

#[derive(Component)]
pub struct HudText;

#[derive(Component)]
pub struct MenuFloat {
    pub base_height: f32,
    pub phase: f32,
    pub speed: f32,
}

#[derive(Resource, Default)]
pub struct GameProgress {
    pub apples: u32,
    pub total_apples: u32,
}
