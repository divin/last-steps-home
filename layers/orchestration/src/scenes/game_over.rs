use crate::{GameState, screen_root};
use bevy::audio::Volume;
use bevy::prelude::*;
use engine::camera::CameraConfig;

#[derive(Component)]
struct AnimationIndices {
    first: usize,
    last: usize,
}

#[derive(Component)]
struct AnimatedButton;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum ButtonType {
    Retry,
    Menu,
}

#[derive(Component, Deref, DerefMut)]
struct AnimationTimer(Timer);

#[derive(Component)]
struct ButtonSheets {
    normal_image: Handle<Image>,
    hover_image: Handle<Image>,
    frame_range: std::ops::RangeInclusive<usize>,
    timer: Timer,
    frame: usize,
}

pub fn add_scene(app: &mut App) {
    app.add_systems(OnEnter(GameState::GameOver), scene_setup);
    app.add_systems(
        Update,
        (interaction_system, animate_button_system, animate_sprite)
            .run_if(in_state(GameState::GameOver)),
    );
}

fn spawn_retry_button(
    commands: &mut Commands,
    root: &Entity,
    asset_server: &Res<AssetServer>,
    layouts: &mut ResMut<Assets<TextureAtlasLayout>>,
) {
    let normal_image = asset_server.load("game-over/retry-normal.png");
    let hover_image = asset_server.load("game-over/retry-hover.png");
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::new(130, 60),
        4,
        1,
        None,
        None,
    ));

    commands.entity(*root).with_children(|parent| {
        parent.spawn((
            Button,
            ButtonType::Retry,
            AnimatedButton,
            Node {
                width: Val::Px(130.0),
                height: Val::Px(60.0),
                ..default()
            },
            ImageNode::from_atlas_image(
                normal_image.clone(),
                TextureAtlas {
                    layout: layout.clone(),
                    index: 0,
                },
            ),
            ButtonSheets {
                normal_image,
                hover_image,
                frame_range: 0..=3,
                timer: Timer::from_seconds(0.1, TimerMode::Repeating),
                frame: 0,
            },
        ));
    });
}

fn spawn_menu_button(
    commands: &mut Commands,
    root: &Entity,
    asset_server: &Res<AssetServer>,
    layouts: &mut ResMut<Assets<TextureAtlasLayout>>,
) {
    let normal_image = asset_server.load("game-over/menu-normal.png");
    let hover_image = asset_server.load("game-over/menu-hover.png");
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::new(130, 60),
        4,
        1,
        None,
        None,
    ));

    commands.entity(*root).with_children(|parent| {
        parent.spawn((
            Button,
            ButtonType::Menu,
            AnimatedButton,
            Node {
                width: Val::Px(130.0),
                height: Val::Px(60.0),
                ..default()
            },
            ImageNode::from_atlas_image(
                normal_image.clone(),
                TextureAtlas {
                    layout: layout.clone(),
                    index: 0,
                },
            ),
            ButtonSheets {
                normal_image,
                hover_image,
                frame_range: 0..=3,
                timer: Timer::from_seconds(0.1, TimerMode::Repeating),
                frame: 0,
            },
        ));
    });
}

fn scene_setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    camera_config: Res<CameraConfig>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let root = commands
        .spawn(screen_root(GameState::GameOver, &camera_config))
        .id();

    // Crate the texture atlas for the splash animation
    let sprite = asset_server.load("game-over/game-over.png");
    let layout = TextureAtlasLayout::from_grid(UVec2::new(320, 90), 4, 1, None, None);
    let animation_indices = AnimationIndices { first: 0, last: 3 };

    // Add header
    commands.entity(root).with_children(|parent| {
        parent.spawn((
            ImageNode::from_atlas_image(
                sprite,
                TextureAtlas {
                    layout: layouts.add(layout),
                    index: animation_indices.first,
                },
            ),
            Node {
                width: Val::Px(320.0),
                height: Val::Px(90.0),
                ..default()
            },
            animation_indices,
            AnimationTimer(Timer::from_seconds(0.1, TimerMode::Repeating)),
        ));
    });

    // Add the buttons
    spawn_retry_button(&mut commands, &root, &asset_server, &mut layouts);
    spawn_menu_button(&mut commands, &root, &asset_server, &mut layouts);

    // Add the audio
    commands.spawn((
        DespawnOnExit(GameState::GameOver),
        AudioPlayer::new(asset_server.load("jingle.wav")),
        PlaybackSettings::LOOP.with_volume(Volume::Decibels(-10.0)),
    ));
}

fn interaction_system(
    mut query: Query<
        (&ButtonType, &Interaction, &ButtonSheets, &mut ImageNode),
        (Changed<Interaction>, With<AnimatedButton>),
    >,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for (button_type, interaction, sheets, mut image) in &mut query {
        match *interaction {
            Interaction::None => {
                image.image = sheets.normal_image.clone();
            }
            Interaction::Hovered => {
                image.image = sheets.hover_image.clone();
            }
            Interaction::Pressed => {
                image.image = sheets.hover_image.clone();

                match button_type {
                    ButtonType::Retry => next_state.set(GameState::InGame),
                    ButtonType::Menu => {
                        next_state.set(GameState::MainMenu);
                    }
                }
            }
        }
    }
}

fn animate_button_system(
    time: Res<Time>,
    mut query: Query<(&mut ButtonSheets, &mut ImageNode), With<AnimatedButton>>,
) {
    for (mut sheets, mut image) in &mut query {
        sheets.timer.tick(time.delta());

        if sheets.timer.just_finished() {
            let start = *sheets.frame_range.start();
            let end = *sheets.frame_range.end();

            sheets.frame = if sheets.frame >= end {
                start
            } else {
                sheets.frame + 1
            };

            if let Some(atlas) = &mut image.texture_atlas {
                atlas.index = sheets.frame;
            }
        }
    }
}

fn animate_sprite(
    time: Res<Time>,
    mut query: Query<(&AnimationIndices, &mut AnimationTimer, &mut ImageNode)>,
) {
    for (indices, mut timer, mut image) in &mut query {
        timer.tick(time.delta());

        if timer.just_finished()
            && let Some(atlas) = &mut image.texture_atlas
        {
            atlas.index = if atlas.index == indices.last {
                indices.first
            } else {
                atlas.index + 1
            };
        }
    }
}
