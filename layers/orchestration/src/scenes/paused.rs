use crate::{GameState, screen_root};
use bevy::prelude::*;
use engine::camera::CameraConfig;

const SCENE_NAME: &str = "Paused";

pub fn add_paused_scene(app: &mut App) {
    app.add_systems(OnEnter(GameState::Paused), scene_setup);
    app.add_systems(Update, scene_input.run_if(in_state(GameState::Paused)));
}

fn scene_setup(mut commands: Commands, camera_config: Res<CameraConfig>) {
    commands
        .spawn(screen_root(GameState::Paused, &camera_config))
        .with_children(|parent| {
            parent.spawn((
                Text::new(SCENE_NAME),
                TextFont {
                    font_size: 67.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.9)),
            ));

            for instruct in [
                "Press SPACE to continue...",
                "Press Escape to return to menu...",
            ] {
                parent.spawn((
                    Text::new(instruct),
                    TextFont {
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.6, 0.6, 0.6)),
                ));
            }
        });
}

fn scene_input(mut next_state: ResMut<NextState<GameState>>, keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::Space) {
        next_state.set(GameState::InGame);
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(GameState::MainMenu);
    }
}
