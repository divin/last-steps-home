use crate::resources::DecayConfig;
#[cfg(debug_assertions)]
use crate::systems::debug_draw_decay_line;
use crate::systems::{spawn_decay_line, update_decay_line};
use bevy::prelude::*;
use bevy::state::prelude::in_state;

pub struct DecayPlugin<S: States + Clone> {
    pub config: DecayConfig,
    pub state: S,
}

impl<S: States + Clone> DecayPlugin<S> {
    pub fn new(initial_x_position: f32, speed: f32, state: S) -> Self {
        Self {
            config: DecayConfig {
                initial_x_position,
                speed,
            },
            state,
        }
    }
}

impl<S: States + Clone> Plugin for DecayPlugin<S> {
    fn build(&self, app: &mut App) {
        // Insert the decay configuration resource so systems can access it
        app.insert_resource(self.config.clone());

        // Spawn the decay line on Startup
        app.add_systems(
            Startup,
            spawn_decay_line.run_if(in_state(self.state.clone())),
        );

        // Update decay line position and emit events when entities cross it
        app.add_systems(
            Update,
            update_decay_line.run_if(in_state(self.state.clone())),
        );

        // Add debug visualization (the line itself)
        #[cfg(debug_assertions)]
        {
            app.add_systems(
                Update,
                debug_draw_decay_line.run_if(in_state(self.state.clone())),
            );
        }
    }
}
