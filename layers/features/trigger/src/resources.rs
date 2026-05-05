use crate::components::TriggerShape;
use bevy::prelude::*;

#[derive(Resource, Clone, Debug)]
pub struct TriggerZoneConfig {
    pub name: String,
    pub shape: TriggerShape,
    pub position: Vec2,
    pub rotation: f32,
}
