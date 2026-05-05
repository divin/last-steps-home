use crate::camera::events::*;
use crate::camera::resources::*;
use bevy::prelude::*;

pub fn on_follow_camera_request(
    event: On<FollowCameraRequest>,
    mut follow_target: ResMut<CameraFollowTarget>,
) {
    let entity = event.entity;
    if follow_target.entity != Some(entity) {
        follow_target.entity = Some(entity);
    }
}

pub fn on_change_camera_mode_request(
    event: On<ChangeCameraModeRequest>,
    mut config: ResMut<CameraConfig>,
) {
    let new_mode = event.mode;
    if config.mode != new_mode {
        config.mode = new_mode;
    }
}
