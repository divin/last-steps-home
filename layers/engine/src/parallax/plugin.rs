use super::observers::on_camera_moved;
use bevy::prelude::*;

/// Plugin to handle parallax layers using observer/event pattern
pub struct ParallaxPlugin;

impl Plugin for ParallaxPlugin {
    fn build(&self, app: &mut App) {
        debug!("🔧 Adding ParallaxPlugin");

        // Register observer that listens for CameraMovedEvent
        debug!("📡 Registering observer for CameraMovedEvent");
        app.add_observer(on_camera_moved);
    }
}
