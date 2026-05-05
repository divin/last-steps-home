use bevy::prelude::*;

/// Marker component for the low-resolution canvas
#[derive(Component)]
pub struct Canvas;

/// Marker component for the camera that renders to the low-resolution canvas (only active during gameplay)
#[derive(Component)]
pub struct InGameCamera;

/// Marker component for the camera that renders the canvas to the screen
#[derive(Component)]
pub struct OuterCamera;

/// Component that makes the camera smoothly follow a target entity
#[derive(Component, Clone, Copy, Debug)]
pub struct SmoothFollowBehavior {
    pub target_entity: Entity,
    pub decay_rate: f32,
}

/// Component that makes the camera snap to a target entity's position
#[derive(Component, Clone, Copy, Debug)]
pub struct SnapFollowBehavior {
    pub target_entity: Entity,
    pub offset: Vec3,
}
