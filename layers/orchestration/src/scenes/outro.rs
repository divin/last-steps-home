use crate::{GameState, screen_root};
use bevy::prelude::*;
use engine::camera::CameraConfig;

const GRID_SIZE: f32 = 32.0;
const FRAME_WIDTH: f32 = 320.0;
const FRAME_HEIGHT: f32 = 180.0;
const SMOKE_LIFETIME: f32 = 1.5;
const POST_SMOKE_FRAME_TIME: f32 = 0.1;
const POST_SMOKE_TOTAL_TIME: f32 = 2.0;

#[derive(Component)]
struct AnimatedSprite;

#[derive(Component)]
struct OutroImage;

#[derive(Component)]
struct SmokeTile {
    timer: Timer,
    velocity: Vec2,
}

#[derive(Component, Deref, DerefMut)]
struct AnimationTimer(Timer);

#[derive(Resource, PartialEq, Eq, Clone, Copy)]
enum OutroPhase {
    IntroAnimation,
    SmokeDissolve,
    OutroAnimation,
}

#[derive(Resource)]
struct OutroState {
    phase: OutroPhase,
    post_smoke_started: bool,
}

#[derive(Resource)]
struct OutroFrameLayout {
    texture: Handle<Image>,
}

#[derive(Resource)]
struct PostSmokePlayback {
    total_timer: Timer,
}

pub fn add_scene(app: &mut App) {
    app.add_systems(OnEnter(GameState::Outro), scene_setup);
    app.add_systems(
        Update,
        (
            animate_intro_sprite,
            trigger_smoke_on_frame_3,
            update_smoke_tiles,
            start_post_smoke_animation,
            animate_post_smoke_sprite,
            finish_outro_after_delay,
            skip_scene,
        )
            .run_if(in_state(GameState::Outro)),
    );
}

fn scene_setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    camera_config: Res<CameraConfig>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let sprite = asset_server.load("outro.png");
    let layout = TextureAtlasLayout::from_grid(
        UVec2::new(FRAME_WIDTH as u32, FRAME_HEIGHT as u32),
        8,
        1,
        None,
        None,
    );

    let root = commands
        .spawn(screen_root(GameState::Outro, &camera_config))
        .id();

    commands.entity(root).with_children(|parent| {
        parent.spawn((
            ImageNode::from_atlas_image(
                sprite.clone(),
                TextureAtlas {
                    layout: texture_atlas_layouts.add(layout),
                    index: 0,
                },
            ),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            AnimatedSprite,
            OutroImage,
            AnimationTimer(Timer::from_seconds(0.25, TimerMode::Repeating)),
        ));
    });

    commands.insert_resource(OutroFrameLayout { texture: sprite });
    commands.insert_resource(OutroState {
        phase: OutroPhase::IntroAnimation,
        post_smoke_started: false,
    });
}

fn animate_intro_sprite(
    time: Res<Time>,
    outro_state: Res<OutroState>,
    mut query: Query<(&mut AnimationTimer, &mut ImageNode), With<AnimatedSprite>>,
) {
    if outro_state.phase != OutroPhase::IntroAnimation {
        return;
    }

    for (mut timer, mut image) in &mut query {
        timer.tick(time.delta());

        if timer.just_finished() {
            if let Some(atlas) = &mut image.texture_atlas {
                if atlas.index < 3 {
                    atlas.index += 1;
                }
            }
        }
    }
}

fn trigger_smoke_on_frame_3(
    mut commands: Commands,
    mut outro_state: ResMut<OutroState>,
    layout: Res<OutroFrameLayout>,
    query: Query<(Entity, &ImageNode), With<OutroImage>>,
) {
    if outro_state.phase != OutroPhase::IntroAnimation {
        return;
    }

    let Ok((entity, image)) = query.single() else {
        return;
    };

    let Some(atlas) = &image.texture_atlas else {
        return;
    };

    if atlas.index != 3 {
        return;
    }

    commands.entity(entity).insert(Visibility::Hidden);

    spawn_smoke_grid_from_image(&mut commands, layout.texture.clone(), atlas.index);

    outro_state.phase = OutroPhase::SmokeDissolve;
}

fn spawn_smoke_grid_from_image(
    commands: &mut Commands,
    texture: Handle<Image>,
    atlas_index: usize,
) {
    // 1. Always use the ACTUAL source frame size for grid math
    const SRC_W: f32 = 320.0;
    const SRC_H: f32 = 180.0;

    let cols = (SRC_W / GRID_SIZE).ceil() as i32;
    let rows = (SRC_H / GRID_SIZE).ceil() as i32;
    let frame_x = atlas_index as f32 * SRC_W;

    for y in 0..rows {
        for x in 0..cols {
            let local_x = x as f32 * GRID_SIZE;
            let local_y = y as f32 * GRID_SIZE;

            let tile_w = (SRC_W - local_x).min(GRID_SIZE).max(0.0);
            let tile_h = (SRC_H - local_y).min(GRID_SIZE).max(0.0);

            // 2. Position tiles absolutely relative to the screen.
            // Since the parent fills 100% of the screen,
            // scaling the visual appearance is handled by the Node.
            commands.spawn((
                DespawnOnExit(GameState::Outro),
                SmokeTile {
                    timer: Timer::from_seconds(SMOKE_LIFETIME, TimerMode::Once),
                    velocity: Vec2::new((x as f32 * 1.7).sin() * 10.0, 16.0),
                },
                ImageNode::new(texture.clone()).with_rect(Rect {
                    min: Vec2::new(frame_x + local_x, local_y),
                    max: Vec2::new(frame_x + local_x + tile_w, local_y + tile_h),
                }),
                Node {
                    position_type: PositionType::Absolute,
                    // Use percentage-based positioning so tiles scale with the window
                    left: Val::Percent((local_x / SRC_W) * 100.0),
                    top: Val::Percent((local_y / SRC_H) * 100.0),
                    width: Val::Percent((tile_w / SRC_W) * 100.0),
                    height: Val::Percent((tile_h / SRC_H) * 100.0),
                    ..default()
                },
            ));
        }
    }
}

fn update_smoke_tiles(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut SmokeTile, &mut ImageNode, &mut Node)>,
) {
    for (entity, mut smoke, mut image, mut node) in &mut query {
        smoke.timer.tick(time.delta());

        let t = (smoke.timer.elapsed_secs() / SMOKE_LIFETIME).clamp(0.0, 1.0);
        let remain = 1.0 - t;

        image.color = image.color.with_alpha(remain);

        if let Val::Px(left) = node.left {
            node.left = px(left + smoke.velocity.x * time.delta_secs());
        }

        if let Val::Px(top) = node.top {
            node.top = px(top - smoke.velocity.y * time.delta_secs());
        }

        if let Val::Px(width) = node.width {
            node.width = px(width + time.delta_secs() * 6.0);
        }

        if let Val::Px(height) = node.height {
            node.height = px(height + time.delta_secs() * 6.0);
        }

        if smoke.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

fn start_post_smoke_animation(
    mut commands: Commands,
    mut outro_state: ResMut<OutroState>,
    smoke_tiles: Query<Entity, With<SmokeTile>>,
    mut image_query: Query<
        (&mut Visibility, &mut ImageNode, &mut AnimationTimer),
        With<OutroImage>,
    >,
) {
    if outro_state.phase != OutroPhase::SmokeDissolve || outro_state.post_smoke_started {
        return;
    }

    if !smoke_tiles.is_empty() {
        return;
    }

    let Ok((mut visibility, mut image, mut timer)) = image_query.single_mut() else {
        return;
    };

    *visibility = Visibility::Visible;

    if let Some(atlas) = &mut image.texture_atlas {
        atlas.index = 4;
    }

    timer.set_duration(std::time::Duration::from_secs_f32(POST_SMOKE_FRAME_TIME));
    timer.reset();

    commands.insert_resource(PostSmokePlayback {
        total_timer: Timer::from_seconds(POST_SMOKE_TOTAL_TIME, TimerMode::Once),
    });

    outro_state.phase = OutroPhase::OutroAnimation;
    outro_state.post_smoke_started = true;
}

fn animate_post_smoke_sprite(
    time: Res<Time>,
    outro_state: Res<OutroState>,
    mut query: Query<(&mut AnimationTimer, &mut ImageNode), With<OutroImage>>,
    playback: Option<ResMut<PostSmokePlayback>>,
) {
    if outro_state.phase != OutroPhase::OutroAnimation {
        return;
    }

    let Some(mut playback) = playback else {
        return;
    };

    playback.total_timer.tick(time.delta());

    for (mut timer, mut image) in &mut query {
        timer.tick(time.delta());

        if timer.just_finished() {
            if let Some(atlas) = &mut image.texture_atlas {
                atlas.index = if atlas.index < 4 || atlas.index > 7 {
                    4
                } else if atlas.index == 7 {
                    4
                } else {
                    atlas.index + 1
                };
            }
        }
    }
}

fn finish_outro_after_delay(
    playback: Option<Res<PostSmokePlayback>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Some(playback) = playback else {
        return;
    };

    if playback.total_timer.is_finished() {
        next_state.set(GameState::MainMenu);
    }
}

fn skip_scene(mut next_state: ResMut<NextState<GameState>>, keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::Space) {
        next_state.set(GameState::MainMenu);
    }
}
