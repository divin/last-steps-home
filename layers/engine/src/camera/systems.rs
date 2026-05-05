use crate::camera::components::*;
use crate::camera::resources::*;
use bevy::camera::ClearColorConfig;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::window::WindowResized;

pub fn setup_camera(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    config: Res<CameraConfig>,
) {
    // Define the size of the low-resolution canvas based on the configuration.
    let canvas_size = Extent3d {
        width: config.resolution_width,
        height: config.resolution_height,
        ..default()
    };

    // Create the low-resolution canvas as a texture that the "in-game" camera will render to.
    let mut canvas = Image {
        texture_descriptor: TextureDescriptor {
            label: None,
            size: canvas_size,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        },
        ..default()
    };

    // Fill image.data with zeroes
    canvas.resize(canvas_size);

    // Add the canvas to the asset server and get a handle to it.
    let image_handle = images.add(canvas);

    // This camera renders whatever is on pixel perfect layers to the low-resolution canvas.
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(config.clear_color),
            ..default()
        },
        RenderTarget::Image(image_handle.clone().into()),
        Msaa::Off,
        InGameCamera,
        config.pixel_perfect_layers.clone(),
    ));

    // Spawn the canvas
    commands.spawn((
        Sprite::from_image(image_handle),
        Canvas,
        config.high_res_layers.clone(),
    ));

    // The "outer" camera renders whatever is on high-res layers to the screen, including the canvas.
    commands.spawn((
        Camera2d,
        Msaa::Off,
        OuterCamera,
        config.high_res_layers.clone(),
    ));
}

pub fn update_camera_position(
    mut follow_target: ResMut<CameraFollowTarget>,
    target_query: Query<&Transform, Without<InGameCamera>>,
    config: Res<CameraConfig>,
    time: Res<Time>,
    mut camera_transform: Single<&mut Transform, With<InGameCamera>>,
) {
    let Some(target_entity) = follow_target.entity else {
        debug!("🎥 No camera follow target set. Skipping camera follow.");
        return;
    };

    match target_query.get(target_entity) {
        Ok(target_transform) => {
            match config.mode {
                CameraMode::Sticky => {
                    // Instant position copy
                    camera_transform.translation.x =
                        target_transform.translation.x + config.offset.x;
                    camera_transform.translation.y =
                        target_transform.translation.y + config.offset.y;
                }
                CameraMode::Smooth => {
                    // Smooth interpolation with configurable decay
                    let decay_rate = config.smooth_decay_rate;
                    let delta_time = time.delta_secs();
                    camera_transform.translation.smooth_nudge(
                        &target_transform.translation,
                        decay_rate,
                        delta_time,
                    );
                }
            }
        }
        Err(_) => {
            debug!(
                "🎥 Camera follow target entity {:?} not found. Stopping camera follow.",
                target_entity
            );
            follow_target.entity = None;
        }
    }
}

pub fn fit_canvas(
    mut resize_events: MessageReader<WindowResized>,
    mut projection: Single<&mut Projection, With<OuterCamera>>,
    config: Res<CameraConfig>,
) {
    let Projection::Orthographic(projection) = &mut **projection else {
        return;
    };

    for event in resize_events.read() {
        let h_scale = event.width / config.resolution_width as f32;
        let v_scale = event.height / config.resolution_height as f32;
        projection.scale = 1.0 / h_scale.min(v_scale).round().max(1.0);
    }
}
