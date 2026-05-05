use crate::BACKGROUND_COLOR;
use avian2d::{math::*, prelude::*};
use bevy::{camera::visibility::RenderLayers, prelude::*};
use bevy_ecs_ldtk::prelude::*;
use bootstrap::{
    FpsOverlayOptions, LogOptions, WindowOptions, get_assets_plugin, get_fps_overlay_plugin,
    get_log_plugin, get_window_plugin,
};
use engine::camera::CameraMode;
use engine::camera::CameraPlugin;
use game_static_runner::CharacterControllerPlugin;

use crate::button_setup;
use crate::button_sound_system;
use crate::scenes::add_credits_scene;
use crate::{
    GameState,
    scenes::{
        add_game_over_scene, add_in_game_scene, add_intro_1_scene, add_intro_2_scene,
        add_intro_3_scene, add_main_menu_scene, add_outro_scene, add_paused_scene,
        add_splash_scene,
    },
    states::IntroState,
};

pub fn get_app() -> App {
    let mut app = App::new();

    // Define app
    let title = "Last Steps Home";
    let pixel_layer_width = 320;
    let pixel_layer_height = 180;
    let scale_factor = 2;
    let resizable = false;

    // For WASM builds, use the default "assets/" path.
    // For native builds, use relative path from binary location.
    #[cfg(target_arch = "wasm32")]
    let asset_file_path = "assets/";
    #[cfg(not(target_arch = "wasm32"))]
    let asset_file_path = "assets/";

    let smooth_decay_rate = 8.0;

    // Assets
    let asset_plugin = get_assets_plugin(Some(asset_file_path));

    // FPS Overlay
    // let fps_plugin = get_fps_overlay_plugin(false, FpsOverlayOptions::default());

    // Window
    let window_plugin = get_window_plugin(WindowOptions {
        title: title.to_string(),
        width: pixel_layer_width * scale_factor,
        height: pixel_layer_height * scale_factor,
        resizable,
    });

    // Logging
    let logging_plugin = get_log_plugin(LogOptions {
        level: if cfg!(debug_assertions) {
            bevy::log::Level::DEBUG
        } else {
            bevy::log::Level::WARN
        },
        filter: "last_steps_home=debug,warn".to_string(),
    });

    // Add default plugin and override with custom plugins
    app.add_plugins(
        DefaultPlugins
            .set(window_plugin)
            .set(asset_plugin)
            .set(logging_plugin)
            // Needed for pixel art rendering (nearest neighbor sampling)
            .set(ImagePlugin::default_nearest()),
    );

    // Add physics plugins
    app.add_plugins((
        PhysicsPlugins::default().with_length_unit(15.0),
        // PhysicsDebugPlugin::default(),
    ));

    // Add fps
    // app.add_plugins(fps_plugin);

    // Add camera
    app.add_plugins(CameraPlugin::new(
        CameraMode::Sticky,
        pixel_layer_width,
        pixel_layer_height,
        RenderLayers::layer(0), // pixel perfect
        RenderLayers::layer(1), // high res
        smooth_decay_rate,
        Vec3::ZERO, // no offset
        BACKGROUND_COLOR,
    ));

    // Add LDTK plugin
    app.add_plugins(LdtkPlugin);
    app.insert_resource(LevelSelection::index(0)); // We only have one level, so just select it by default
    app.insert_resource(LdtkSettings {
        level_spawn_behavior: LevelSpawnBehavior::UseZeroTranslation,
        set_clear_color: SetClearColor::No, // We want to control this ourselves to avoid it being overridden when changing levels
        int_grid_rendering: if cfg!(debug_assertions) {
            IntGridRendering::Invisible
        } else {
            IntGridRendering::Invisible
        },
        level_background: LevelBackground::Nonexistent, // We want to control this ourselves to avoid it being overridden when changing levels
        ..Default::default()
    });

    // Add character controller plugin
    app.add_plugins(CharacterControllerPlugin {
        state: GameState::InGame,
    });

    // Add decay plugin
    // app.add_plugins(DecayPlugin {
    //     config: DecayConfig {
    //         initial_x_position: 0.0,
    //         speed: 100.0,
    //     },
    //     state: GameState::InGame,
    // });

    // Add game states
    app.init_state::<GameState>();
    app.add_sub_state::<IntroState>();

    // Setup rendering and input
    app.insert_resource(ClearColor(BACKGROUND_COLOR));
    app.init_resource::<bevy::input_focus::InputFocus>();

    // Set gravity
    app.insert_resource(Gravity(Vector::NEG_Y * 1000.0));

    // Add button sounds
    app.add_systems(Startup, button_setup);
    app.add_systems(Update, button_sound_system);

    // Add scenes
    app.add_plugins((
        add_game_over_scene,
        add_in_game_scene,
        add_intro_1_scene,
        add_intro_2_scene,
        add_intro_3_scene,
        add_main_menu_scene,
        add_outro_scene,
        add_paused_scene,
        add_splash_scene,
        add_credits_scene,
    ));

    app
}
