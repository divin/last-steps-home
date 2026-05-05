use bevy::prelude::*;

/// The decay line that moves left to right across the game world
#[derive(Component, Clone, Copy)]
pub struct DecayLine {
    /// The current X position of the line in world space
    pub x_position: f32,
    /// The speed at which the line moves (units per second)
    pub speed: f32,
}

/// Marks an entity as decayable
#[derive(Component, Default, Clone, Copy)]
pub struct Decayable;
