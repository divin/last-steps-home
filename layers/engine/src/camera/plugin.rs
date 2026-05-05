use crate::camera::observers::*;
use crate::camera::resources::*;
use crate::camera::systems::*;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

pub struct CameraPlugin {
    pub config: CameraConfig,
}

impl CameraPlugin {
    pub fn new(
        mode: CameraMode,
        resolution_width: u32,
        resolution_height: u32,
        pixel_perfect_layers: RenderLayers,
        high_res_layers: RenderLayers,
        smooth_decay_rate: f32,
        offset: Vec3,
        clear_color: Color,
    ) -> Self {
        Self {
            config: CameraConfig {
                mode,
                resolution_width,
                resolution_height,
                pixel_perfect_layers,
                high_res_layers,
                smooth_decay_rate,
                offset,
                clear_color,
            },
        }
    }
}

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraFollowTarget>();
        app.insert_resource(self.config.clone());
        app.add_systems(Startup, setup_camera);
        app.add_systems(Update, (update_camera_position, fit_canvas));
        app.add_observer(on_follow_camera_request);
    }
}
