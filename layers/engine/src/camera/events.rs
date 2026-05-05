use crate::camera::resources::*;
use bevy::prelude::*;

/// Event triggered when an entity should be followed by the camera.
#[derive(EntityEvent)]
pub struct FollowCameraRequest {
    pub entity: Entity,
}

/// Event triggered when the camera mode should be changed.
#[derive(Event)]
pub struct ChangeCameraModeRequest {
    pub mode: CameraMode,
}
