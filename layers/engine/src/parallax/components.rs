use bevy::prelude::*;

/// Component for the main camera to track its position for parallax calculations
#[derive(Component)]
pub struct CameraTracker {
    pub origin: Vec3,
}

/// Component for entities that should have a parallax effect based on camera movement
#[derive(Component)]
pub struct Parallax {
    /// World position at spawn time (used as anchor point)
    pub initial_position: Vec3,
    /// Depth factor for parallax effect
    /// depth = 1.0 stays fixed relative to camera (player plane)
    /// depth < 1.0 moves slower than camera (background layers)
    /// depth > 1.0 moves faster than camera (foreground layers)
    pub depth: f32,
}
