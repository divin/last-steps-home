use crate::components::{DecayLine, Decayable};
use crate::events::DecayTriggered;
use crate::resources::DecayConfig;
use bevy::prelude::*;

/// Spawns the initial decay line at the start of the level
pub fn spawn_decay_line(mut commands: Commands, config: Res<DecayConfig>) {
    commands.spawn(DecayLine {
        x_position: config.initial_x_position,
        speed: config.speed,
    });
}

/// Updates the decay line position and triggers DecayTriggered events for entities it crosses
pub fn update_decay_line(
    mut decay_line: Single<&mut DecayLine>,
    decayable_query: Query<(&Decayable, &Transform, Entity), Without<DecayLine>>,
    mut commands: Commands,
    time: Res<Time>,
) {
    let old_x = decay_line.x_position;
    decay_line.x_position += decay_line.speed * time.delta_secs();
    let new_x = decay_line.x_position;

    // Check all decayable entities to see if they crossed the line this frame
    for (_, transform, entity) in decayable_query.iter() {
        let entity_x = transform.translation.x;

        // Entity crosses the line if it was behind the old position and is now at/past the new position
        if entity_x > old_x && entity_x <= new_x {
            commands.trigger(DecayTriggered { entity });
        }
    }
}

/// Debug visualization for the decay line
#[cfg(debug_assertions)]
pub fn debug_draw_decay_line(decay_line: Single<&DecayLine>, mut gizmos: Gizmos) {
    let line_x = decay_line.x_position;
    let height = 300.0;

    // Draw a vertical line at the decay line's position
    gizmos.line_2d(
        Vec2::new(line_x, -height),
        Vec2::new(line_x, height),
        Color::srgb(1.0, 0.0, 0.0),
    );
}
