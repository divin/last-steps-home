use avian2d::prelude::*;
use bevy::prelude::*;

use crate::components::TriggerZone;
use crate::resources::TriggerZoneConfig;

pub fn spawn_trigger(commands: &mut Commands, config: TriggerZoneConfig) -> Entity {
    commands
        .spawn((
            TriggerZone { name: config.name },
            RigidBody::Static,
            config.shape.to_collider(),
            Sensor,
            CollisionEventsEnabled,
            Transform {
                translation: config.position.extend(0.0),
                rotation: Quat::from_rotation_z(config.rotation),
                ..default()
            },
        ))
        .id()
}
