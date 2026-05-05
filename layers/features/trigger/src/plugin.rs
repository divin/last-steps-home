use bevy::prelude::*;

use crate::observers::on_collision_start;

pub struct TriggerZonePlugin;

impl Plugin for TriggerZonePlugin {
    fn build(&self, app: &mut App) {
        debug!("🔧 Adding TriggerZonePlugin");

        debug!("📡 Registering observer for CollisionStart");
        app.add_observer(on_collision_start);
    }
}
