use crate::{GameState, screen_root};
use bevy::{audio::Volume, prelude::*};
use engine::camera::CameraConfig;

#[derive(Component)]
struct AnimationIndices {
    first: usize,
    last: usize,
}

#[derive(Resource)]
struct SceneAudio(Entity);

#[derive(Component, Deref, DerefMut)]
struct AnimationTimer(Timer);

pub fn add_scene(app: &mut App) {
    app.add_systems(OnEnter(GameState::Splash), scene_setup);
    app.add_systems(
        Update,
        (animate_sprite, audio_timeout, skip_scene).run_if(in_state(GameState::Splash)),
    );
}

fn scene_setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    camera_config: Res<CameraConfig>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    // Crate the texture atlas for the splash animation
    let sprite = asset_server.load("splash/splash.png");
    let layout = TextureAtlasLayout::from_grid(UVec2::new(320, 180), 4, 1, None, None);
    let animation_indices = AnimationIndices { first: 0, last: 3 };

    // Spawn the splash screen root entity
    let root = commands
        .spawn(screen_root(GameState::Splash, &camera_config))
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

    // Play the splash audio
    let entity = commands
        .spawn((
            DespawnOnExit(GameState::Splash),
            AudioPlayer::new(asset_server.load("splash/splash.wav")),
            PlaybackSettings::DESPAWN.with_volume(Volume::Decibels(-10.0)),
        ))
        .id();

    // Store the audio entity in a resource so we can check when it finishes
    commands.insert_resource(SceneAudio(entity));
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

fn audio_timeout(
    mut commands: Commands,
    audio: Option<Res<SceneAudio>>,
    entities: Query<Entity, With<AudioPlayer>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Some(audio) = audio else {
        return;
    };

    if !entities.contains(audio.0) {
        commands.remove_resource::<SceneAudio>();
        next_state.set(GameState::MainMenu);
    }
}

fn skip_scene(
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameState>>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        commands.remove_resource::<SceneAudio>();
        next_state.set(GameState::MainMenu);
    }
}
