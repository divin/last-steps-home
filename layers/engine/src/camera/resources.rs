use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

/// Enum to specify the camera's follow behavior (sticky or smooth)
#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub enum CameraMode {
    /// The camera snaps directly to the target's position (no smoothing).
    #[default]
    Sticky,
    /// The camera smoothly follows the target with a configurable decay rate (see CameraConfig::smooth_decay_rate).
    Smooth,
}

/// Resource that stores which entity the camera is currently following.
#[derive(Resource, Default)]
pub struct CameraFollowTarget {
    pub entity: Option<Entity>,
}

/// Resource that holds the camera configuration settings.
#[derive(Resource, Clone)]
pub struct CameraConfig {
    /// The camera mode (sticky or smooth).
    pub mode: CameraMode,
    /// The width of the low-resolution canvas in pixels.
    pub resolution_width: u32,
    /// The height of the low-resolution canvas in pixels.
    pub resolution_height: u32,
    /// The layers that the "in-game" camera renders to the low-resolution canvas.
    pub pixel_perfect_layers: RenderLayers,
    /// The layers that the "outer" camera renders to the screen (including the canvas).
    pub high_res_layers: RenderLayers,
    /// Decay rate for smooth camera following (higher = snappier, lower = more delayed). Only used in Smooth mode.
    pub smooth_decay_rate: f32,
    /// Positional offset applied to the camera's position relative to the follow target.
    pub offset: Vec3,
    /// The clear color used by the in-game camera when rendering to the low-resolution canvas.
    pub clear_color: Color,
}
