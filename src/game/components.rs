use bevy::prelude::*;

/// Gameplay tuning and state for the automatically rolling player.
#[derive(Component)]
pub struct Skater {
    pub cruise_speed: f32,
    pub boost_speed: f32,
    pub brake_speed: f32,
    pub acceleration: f32,
    pub jump_impulse: f32,
}

/// Marks a visual wheel so it can spin with the skater's movement.
#[derive(Component)]
pub struct WheelVisual;

/// Marks an apple pickup.
#[derive(Component)]
pub struct Apple;

/// Marker for the prototype HUD text.
#[derive(Component)]
pub struct HudText;

/// Run-wide collectible progress.
#[derive(Resource, Default)]
pub struct GameProgress {
    pub apples: u32,
}
