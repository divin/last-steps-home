use bevy::prelude::*;

/// Event triggered when the camera moves
#[derive(Event, Clone, Copy, Debug)]
pub struct CameraMovedEvent {
    pub delta: Vec3,
    pub current_position: Vec3,
}
