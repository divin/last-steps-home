use crate::BACKGROUND_COLOR;
use bevy::prelude::*;
use engine::camera::CameraConfig;

pub fn screen_root<S: States>(state: S, camera_config: &Res<CameraConfig>) -> impl Bundle {
    (
        DespawnOnExit(state),
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(BACKGROUND_COLOR),
        camera_config.pixel_perfect_layers.clone(),
    )
}
