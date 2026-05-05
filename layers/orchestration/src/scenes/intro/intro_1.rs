use crate::{screen_root, states::IntroState};
use bevy::{audio::Volume, prelude::*};
use engine::camera::CameraConfig;

#[derive(Component)]
struct AnimatedButton;

#[derive(Component)]
struct ButtonSheets {
    normal_image: Handle<Image>,
    hover_image: Handle<Image>,
}

#[derive(Component)]
struct AnimationIndices {
    first: usize,
    last: usize,
}

#[derive(Component, Deref, DerefMut)]
struct AnimationTimer(Timer);

pub fn add_scene(app: &mut App) {
    app.add_systems(OnEnter(IntroState::Intro1), scene_setup);
    app.add_systems(
        Update,
        (animate_sprite, interaction_system, skip_scene).run_if(in_state(IntroState::Intro1)),
    );
}

fn scene_setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    camera_config: Res<CameraConfig>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    // Crate the texture atlas for the animation
    let sprite = asset_server.load("intro/intro.png");
    let layout = TextureAtlasLayout::from_grid(UVec2::new(320, 180), 12, 1, None, None);
    let animation_indices = AnimationIndices { first: 0, last: 3 };

    // Spawn the splash screen root entity
    let root = commands
        .spawn(screen_root(IntroState::Intro1, &camera_config))
        .id();

    // Spawn the animated sprite as a child of the root entity
    commands.entity(root).with_children(|parent| {
        parent.spawn((
            ImageNode::from_atlas_image(
                sprite,
                TextureAtlas {
                    layout: texture_atlas_layouts.add(layout),
                    index: animation_indices.first,
                },
            ),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            animation_indices,
            AnimationTimer(Timer::from_seconds(0.1, TimerMode::Repeating)),
        ));
    });

    // Add next button
    let normal_image = asset_server.load("intro/next-normal.png");
    let hover_image = asset_server.load("intro/next-hover.png");
    let layout = texture_atlas_layouts.add(TextureAtlasLayout::from_grid(
        UVec2::new(130, 60),
        4,
        1,
        None,
        None,
    ));

    commands
        .spawn((
            DespawnOnExit(IntroState::Intro1),
            Node {
                width: percent(100),
                height: percent(100),
                display: Display::Grid,
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            camera_config.pixel_perfect_layers.clone(),
        ))
        .with_children(|parent| {
            parent.spawn((
                Button,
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
                },
            ));
        });

    // Play the jingle loop
    commands.spawn((
        DespawnOnExit(IntroState::Intro1),
        AudioPlayer::new(asset_server.load("jingle.wav")),
        PlaybackSettings::LOOP.with_volume(Volume::Decibels(-10.0)),
    ));

    // Play the keyboard loop
    commands.spawn((
        DespawnOnExit(IntroState::Intro1),
        AudioPlayer::new(asset_server.load("intro/keyboard.wav")),
        PlaybackSettings::LOOP.with_volume(Volume::Decibels(-10.0)),
    ));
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

fn interaction_system(
    mut query: Query<
        (&Interaction, &ButtonSheets, &mut ImageNode),
        (Changed<Interaction>, With<AnimatedButton>),
    >,
    mut next_state: ResMut<NextState<IntroState>>,
) {
    for (interaction, sheets, mut image) in &mut query {
        match *interaction {
            Interaction::None => {
                image.image = sheets.normal_image.clone();
            }
            Interaction::Hovered => {
                image.image = sheets.hover_image.clone();
            }
            Interaction::Pressed => {
                image.image = sheets.hover_image.clone();
                next_state.set(IntroState::Intro2);
            }
        }
    }
}

fn skip_scene(mut next_state: ResMut<NextState<IntroState>>, keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::Space) {
        next_state.set(IntroState::Intro2);
    }
}
