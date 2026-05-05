use bevy::prelude::*;

#[derive(Event)]
pub struct TriggerEntered {
    pub zone: Entity,
    pub other: Entity,
}
