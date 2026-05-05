use bevy::prelude::*;

#[derive(Resource, Clone)]
pub struct DecayConfig {
    /// The initial X position of the decay line when the game starts
    pub initial_x_position: f32,
    /// The speed at which the decay line moves (units per second)
    pub speed: f32,
}
