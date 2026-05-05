use avian2d::prelude::*;
use bevy::prelude::*;

use crate::components::TriggerZone;
use crate::events::TriggerEntered;

pub fn on_collision_start(
    collision: On<CollisionStart>,
    trigger_zones: Query<(), With<TriggerZone>>,
    mut commands: Commands,
) {
    let a = collision.collider1;
    let b = collision.collider2;

    if trigger_zones.contains(a) {
        commands.trigger(TriggerEntered { zone: a, other: b });
    }

    if trigger_zones.contains(b) {
        commands.trigger(TriggerEntered { zone: b, other: a });
    }
}
