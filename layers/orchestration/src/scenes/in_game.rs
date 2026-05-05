use crate::GameState;
use avian2d::{math::Vector, prelude::*};
use bevy::{audio::Volume, prelude::*};
use bevy_ecs_ldtk::prelude::*;
use bevy_ecs_tilemap::tiles::{TilePos, TileStorage};
use engine::camera::{CameraConfig, FollowCameraRequest, InGameCamera};
use engine::parallax::Parallax;
use game_static_runner::{
    CharacterCollisions, CharacterController, CharacterMovementSettings, GroundDetection,
};

#[derive(Component)]
struct PlayerAnimation {
    walk_start: usize,
    walk_end: usize,
    timer: Timer,
}

#[derive(Bundle)]
struct PlayerBundle {
    despawn_on_exit: DespawnOnExit<GameState>,
    player: Player,
    player_spawned: PlayerSpawned,
    decayable: Decayable,
    spawn_protection: SpawnProtection,
    character_controller: CharacterController,
    collider: Collider,
    rigid_body: RigidBody,
    locked_axes: LockedAxes,
    movement_settings: CharacterMovementSettings,
    ground_detection: GroundDetection,
    collisions: CharacterCollisions,
    transform: Transform,
    global_transform: GlobalTransform,
    transform_interpolation: TransformInterpolation,
}

const GRID_SIZE: f32 = 32.0;
const PLAYER_MOVE_SPEED: f32 = 152.0;
const DECAY_SPEED: f32 = 128.0;
const SMOKE_LIFETIME: f32 = 0.35;
const MAX_DECAY_ROWS: u32 = 256;
const DECAY_START_X_POSITION: f32 = 288.0;

// Number of frames where spawn collisions are ignored.
const PLAYER_SPAWN_PROTECTION_FRAMES: u32 = 6;

#[derive(Component, Default)]
struct Decayable;

#[derive(Component, Default)]
struct PlayerSpawn;

#[derive(Bundle, Default, LdtkEntity)]
struct PlayerSpawnBundle {
    marker: PlayerSpawn,
}

#[derive(Component, Default)]
struct Goal;

#[derive(Bundle, Default, LdtkEntity)]
struct GoalBundle {
    marker: Goal,
}

#[derive(Component, Default)]
struct Ground;

#[derive(Bundle, Default, LdtkIntCell)]
struct GroundBundle {
    ground: Ground,
    decayable: Decayable,
}

#[derive(Component, Default)]
struct DeadZone;

#[derive(Bundle, Default, LdtkIntCell)]
struct DeadZoneBundle {
    dead_zone: DeadZone,
}

#[derive(Component)]
struct GoalZone;

#[derive(Component)]
struct KillZone;

#[derive(Copy, Clone, Eq, PartialEq, Debug, Default, Component)]
pub struct Player;

#[derive(Component)]
struct PlayerSpawned;

#[derive(Component)]
struct SpawnProtection {
    frames_left: u32,
}

#[derive(Resource)]
struct DecayLine {
    world_x: f32,
    next_column_to_decay: i32,
    speed: f32,
    active: bool,
}

#[derive(Component)]
struct DecayLineVisual;

#[derive(Component)]
struct SmokeEffect {
    timer: Timer,
}

pub fn add_scene(app: &mut App) {
    app.register_ldtk_entity_for_layer::<PlayerSpawnBundle>("Entities", "PlayerSpawn");
    app.register_ldtk_entity_for_layer::<GoalBundle>("Entities", "Goal");
    app.register_ldtk_int_cell_for_layer::<GroundBundle>("Obsticles", 1);
    app.register_ldtk_int_cell_for_layer::<DeadZoneBundle>("Obsticles", 2);

    app.add_systems(OnEnter(GameState::InGame), (spawn_world, reset_decay_line));

    app.add_observer(on_collision_start);

    app.add_systems(
        Update,
        (
            // scene_input,
            setup_ldtk_layers,
            apply_parallax,
            add_ground_physics,
            add_deadzone_physics,
            handle_goal_markers,
            spawn_player_at_ldtk_spawn,
            tick_spawn_protection,
            init_decay_line_once,
            move_decay_line,
            apply_decay_columns,
            update_decay_line_visual,
            update_smoke_effects,
            animate_player,
        )
            .run_if(in_state(GameState::InGame)),
    );
}

fn reset_decay_line(decay_line: Option<ResMut<DecayLine>>) {
    if let Some(mut decay_line) = decay_line {
        decay_line.world_x = DECAY_START_X_POSITION;
        decay_line.next_column_to_decay = 0;
        decay_line.speed = DECAY_SPEED;
        decay_line.active = true;
    }
}

fn spawn_world(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        LdtkWorldBundle {
            ldtk_handle: asset_server.load("last-steps-home.ldtk").into(),
            ..default()
        },
        DespawnOnExit(GameState::InGame),
    ));

    // Add the audio
    commands.spawn((
        DespawnOnExit(GameState::InGame),
        AudioPlayer::new(asset_server.load("game-loop.wav")),
        PlaybackSettings::LOOP.with_volume(Volume::Decibels(-10.0)),
    ));

    // Add the audio
    commands.spawn((
        DespawnOnExit(GameState::InGame),
        AudioPlayer::new(asset_server.load("run-bitch.wav")),
        PlaybackSettings::DESPAWN.with_volume(Volume::Decibels(-5.0)),
    ));
}

fn spawn_player_at_ldtk_spawn(
    mut commands: Commands,
    spawn_query: Query<&GlobalTransform, With<PlayerSpawn>>,
    existing_player: Query<Entity, With<Player>>,
    ground_ready: Query<(), (With<Ground>, With<Collider>)>,
    camera_config: Res<CameraConfig>,
    asset_server: Res<AssetServer>,
    mut atlases: ResMut<Assets<TextureAtlasLayout>>,
) {
    if !existing_player.is_empty() {
        return;
    }

    // Don't spawn the player until ground colliders are actually present.
    if ground_ready.is_empty() {
        return;
    }

    let Ok(transform) = spawn_query.single() else {
        return;
    };

    let texture = asset_server.load("player.png");
    let layout = TextureAtlasLayout::from_grid(UVec2::new(16, 32), 6, 1, None, None);
    let layout_handle = atlases.add(layout);

    let pos = transform.translation();

    let size = Vector::new(16.0, 32.0);
    let collider = Collider::capsule(size.x * 0.5, size.y * 0.5);
    let mut ground_cast_shape = collider.clone();
    ground_cast_shape.set_scale(Vector::ONE * 0.99, 10);

    let entity = commands
        .spawn((
            PlayerBundle {
                despawn_on_exit: DespawnOnExit(GameState::InGame),
                player: Player,
                player_spawned: PlayerSpawned,
                decayable: Decayable,
                spawn_protection: SpawnProtection {
                    frames_left: PLAYER_SPAWN_PROTECTION_FRAMES,
                },
                character_controller: CharacterController,
                collider,
                rigid_body: RigidBody::Dynamic,
                locked_axes: LockedAxes::ROTATION_LOCKED,
                movement_settings: CharacterMovementSettings {
                    acceleration: 1950.0,
                    forward_speed: PLAYER_MOVE_SPEED,
                    damping: 15.0,
                    jump_impulse: 500.0,
                    gravity: Vector::new(0.0, -1000.0),
                    terminal_velocity: 1000.0,
                },
                ground_detection: GroundDetection {
                    cast_shape: Some(ground_cast_shape),
                    max_angle: std::f32::consts::PI / 6.0,
                    max_distance: 10.0,
                },
                collisions: CharacterCollisions::default(),
                transform: Transform::from_xyz(pos.x + 8.0, pos.y + 8.0, 10.0),
                global_transform: GlobalTransform::default(),
                transform_interpolation: TransformInterpolation,
            },
            Sprite::from_atlas_image(
                texture,
                TextureAtlas {
                    layout: layout_handle,
                    index: 0,
                },
            ),
            PlayerAnimation {
                walk_start: 0,
                walk_end: 5,
                timer: Timer::from_seconds(1.0 / 12.0, TimerMode::Repeating),
            },
            camera_config.pixel_perfect_layers.clone(),
        ))
        .id();

    commands.trigger(FollowCameraRequest { entity });
}

fn animate_player(
    time: Res<Time>,
    mut query: Query<(&mut Sprite, &mut PlayerAnimation, &CharacterController)>,
) {
    for (mut sprite, mut anim, _controller) in &mut query {
        anim.timer.tick(time.delta());

        if anim.timer.just_finished() {
            if let Some(atlas) = &mut sprite.texture_atlas {
                let start = anim.walk_start;
                let end = anim.walk_end;

                if atlas.index < start || atlas.index > end {
                    atlas.index = start;
                } else {
                    atlas.index += 1;
                    if atlas.index > end {
                        atlas.index = start;
                    }
                }
            }
        }
    }
}

fn tick_spawn_protection(
    mut commands: Commands,
    mut query: Query<(Entity, &mut SpawnProtection), With<Player>>,
) {
    for (entity, mut protection) in &mut query {
        if protection.frames_left > 0 {
            protection.frames_left -= 1;
        }

        if protection.frames_left == 0 {
            commands.entity(entity).remove::<SpawnProtection>();
        }
    }
}

fn add_ground_physics(mut commands: Commands, query: Query<Entity, Added<Ground>>) {
    for entity in &query {
        commands.entity(entity).insert((
            Collider::rectangle(GRID_SIZE, GRID_SIZE),
            RigidBody::Static,
            Friction::new(0.8),
        ));
    }
}

fn add_deadzone_physics(mut commands: Commands, query: Query<Entity, Added<DeadZone>>) {
    for entity in &query {
        commands.entity(entity).insert((
            KillZone,
            Collider::rectangle(GRID_SIZE, GRID_SIZE),
            Sensor,
            CollisionEventsEnabled,
        ));
    }
}

fn handle_goal_markers(mut commands: Commands, query: Query<Entity, Added<Goal>>) {
    for entity in &query {
        commands.entity(entity).insert((
            GoalZone,
            Collider::rectangle(GRID_SIZE, GRID_SIZE),
            Sensor,
            CollisionEventsEnabled,
        ));
    }
}

fn setup_ldtk_layers(
    mut commands: Commands,
    query: Query<(Entity, &Transform, &LayerMetadata), Added<LayerMetadata>>,
    camera_config: Res<CameraConfig>,
) {
    for (entity, _transform, _meta) in &query {
        commands
            .entity(entity)
            .insert(camera_config.pixel_perfect_layers.clone());
    }
}

fn apply_parallax(
    camera_query: Query<&GlobalTransform, (With<InGameCamera>, Without<Parallax>)>,
    mut layer_query: Query<(&Parallax, &mut Transform)>,
) {
    let Ok(camera_transform) = camera_query.single() else {
        return;
    };

    let camera_pos = camera_transform.translation();

    for (parallax, mut transform) in &mut layer_query {
        transform.translation.x = parallax.initial_position.x - camera_pos.x * parallax.depth;
    }
}

fn init_decay_line_once(
    mut commands: Commands,
    decay_line: Option<Res<DecayLine>>,
    player_spawn_query: Query<&GlobalTransform, With<PlayerSpawn>>,
    camera_config: Res<CameraConfig>,
) {
    if decay_line.is_some() {
        return;
    }

    let Ok(spawn_transform) = player_spawn_query.single() else {
        return;
    };

    let start_x = spawn_transform.translation().x - GRID_SIZE * 6.0;
    let start_column = (start_x / GRID_SIZE).floor() as i32;

    commands.insert_resource(DecayLine {
        world_x: DECAY_START_X_POSITION,
        next_column_to_decay: start_column,
        speed: DECAY_SPEED,
        active: true,
    });

    commands.spawn((
        DespawnOnExit(GameState::InGame),
        DecayLineVisual,
        Sprite {
            color: Color::srgba(0.9, 0.85, 0.65, 0.35),
            custom_size: Some(Vec2::new(6.0, 4000.0)),
            ..default()
        },
        Transform::from_xyz(DECAY_START_X_POSITION, 0.0, 999.0),
        GlobalTransform::default(),
        camera_config.pixel_perfect_layers.clone(),
    ));
}

fn move_decay_line(time: Res<Time>, decay_line: Option<ResMut<DecayLine>>) {
    let Some(mut decay_line) = decay_line else {
        return;
    };

    if !decay_line.active {
        return;
    }

    decay_line.world_x += decay_line.speed * time.delta_secs();
}

fn update_decay_line_visual(
    decay_line: Option<Res<DecayLine>>,
    mut query: Query<&mut Transform, With<DecayLineVisual>>,
) {
    let Some(decay_line) = decay_line else {
        return;
    };

    for mut transform in &mut query {
        transform.translation.x = decay_line.world_x;
    }
}

fn apply_decay_columns(
    mut commands: Commands,
    decay_line: Option<ResMut<DecayLine>>,
    mut tilemaps: Query<(&LayerMetadata, &mut TileStorage)>,
    decayables: Query<
        (
            Entity,
            &GridCoords,
            Option<&Player>,
            Option<&SpawnProtection>,
        ),
        With<Decayable>,
    >,
    camera_config: Res<CameraConfig>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Some(mut decay_line) = decay_line else {
        return;
    };

    if !decay_line.active {
        return;
    }

    let current_column = (decay_line.world_x / GRID_SIZE).floor() as i32;

    while decay_line.next_column_to_decay <= current_column {
        let x = decay_line.next_column_to_decay;
        if x < 0 {
            decay_line.next_column_to_decay += 1;
            continue;
        }

        let x_u32 = x as u32;

        for y in 0..MAX_DECAY_ROWS {
            let tile_pos = TilePos { x: x_u32, y };

            for (meta, mut storage) in &mut tilemaps {
                match meta.identifier.as_str() {
                    "Terrain" | "Skyscrapers" | "Mountain" | "Clouds_2" | "Clouds_1" => {
                        if let Some(tile_entity) = storage.checked_remove(&tile_pos) {
                            let smoke_pos = Vec3::new(
                                x as f32 * GRID_SIZE + GRID_SIZE * 0.5,
                                y as f32 * GRID_SIZE + GRID_SIZE * 0.5,
                                500.0,
                            );
                            spawn_smoke(&mut commands, smoke_pos, &camera_config);
                            commands.entity(tile_entity).despawn();
                        }
                    }
                    _ => {}
                }
            }
        }

        for (entity, coords, player, spawn_protection) in &decayables {
            if coords.x == x {
                let smoke_pos = Vec3::new(
                    coords.x as f32 * GRID_SIZE + GRID_SIZE * 0.5,
                    coords.y as f32 * GRID_SIZE + GRID_SIZE * 0.5,
                    550.0,
                );

                spawn_smoke(&mut commands, smoke_pos, &camera_config);

                if player.is_some() && spawn_protection.is_none() {
                    next_state.set(GameState::GameOver);
                }

                commands.entity(entity).despawn();
            }
        }

        decay_line.next_column_to_decay += 1;
    }
}

fn spawn_smoke(commands: &mut Commands, pos: Vec3, camera_config: &CameraConfig) {
    commands.spawn((
        DespawnOnExit(GameState::InGame),
        SmokeEffect {
            timer: Timer::from_seconds(SMOKE_LIFETIME, TimerMode::Once),
        },
        Sprite {
            color: Color::srgba(0.65, 0.65, 0.65, 0.8),
            custom_size: Some(Vec2::splat(GRID_SIZE * 0.9)),
            ..default()
        },
        Transform::from_translation(pos),
        GlobalTransform::default(),
        camera_config.pixel_perfect_layers.clone(),
    ));
}

fn update_smoke_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut SmokeEffect, &mut Sprite, &mut Transform)>,
) {
    for (entity, mut smoke, mut sprite, mut transform) in &mut query {
        smoke.timer.tick(time.delta());

        let duration = smoke.timer.duration().as_secs_f32();
        let remaining = 1.0 - (smoke.timer.elapsed_secs() / duration).clamp(0.0, 1.0);

        sprite.color = sprite.color.with_alpha(remaining * 0.8);
        transform.translation.y += time.delta_secs() * 10.0;
        transform.scale += Vec3::splat(time.delta_secs() * 0.6);

        if smoke.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

fn scene_input(mut next_state: ResMut<NextState<GameState>>, keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(GameState::MainMenu);
    }
}

fn on_collision_start(
    trigger: On<CollisionStart>,
    player_q: Query<(), With<Player>>,
    protected_player_q: Query<(), (With<Player>, With<SpawnProtection>)>,
    kill_q: Query<(), With<KillZone>>,
    goal_q: Query<(), With<GoalZone>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let a = trigger.collider1;
    let b = trigger.collider2;

    let player_entity = if player_q.contains(a) {
        Some(a)
    } else if player_q.contains(b) {
        Some(b)
    } else {
        None
    };

    let Some(player_entity) = player_entity else {
        return;
    };

    if protected_player_q.contains(player_entity) {
        return;
    }

    let player_hit_kill = (player_q.contains(a) && kill_q.contains(b))
        || (player_q.contains(b) && kill_q.contains(a));

    let player_hit_goal = (player_q.contains(a) && goal_q.contains(b))
        || (player_q.contains(b) && goal_q.contains(a));

    if player_hit_kill {
        next_state.set(GameState::GameOver);
    }

    if player_hit_goal {
        next_state.set(GameState::Outro);
    }
}
