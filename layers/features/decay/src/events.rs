use bevy::prelude::*;

/// Triggered when the decay line crosses a decayable entity
#[derive(EntityEvent)]
pub struct DecayTriggered {
    pub entity: Entity,
}
