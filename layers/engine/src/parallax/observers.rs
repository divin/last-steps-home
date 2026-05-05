use super::components::{CameraTracker, Parallax};
use super::events::CameraMovedEvent;
use bevy::prelude::*;

/// Observer that listens for CameraMovedEvent and updates all parallax layers
/// This observer is triggered whenever CameraMovedEvent is triggered
pub fn on_camera_moved(
    _event: On<CameraMovedEvent>,
    camera_query: Single<(&Transform, &CameraTracker), With<CameraTracker>>,
    mut parallax_query: Query<(&mut Transform, &Parallax), Without<CameraTracker>>,
) {
    // Get the camera's current transform and its tracking data
    let (camera_transform, tracker) = camera_query.into_inner();

    // Calculate how much the camera has moved since the last update
    let camera_delta = camera_transform.translation - tracker.origin;

    for (mut transform, parallax) in parallax_query.iter_mut() {
        // Calculate the parallax effect based on the camera's movement and the layer's depth
        let factor = 1.0 - parallax.depth;

        // The initial position of the layer is used as the anchor point for the parallax effect
        let initial = parallax.initial_position;

        // Parallax only affects x and y, not z
        let effect = camera_delta * factor * Vec3::new(1.0, 1.0, 0.0);

        // Update the layer's position based on the camera's movement and the parallax factor
        transform.translation = initial + effect;
    }
}
