use avian2d::prelude::*;
use bevy::prelude::*;

#[derive(Component)]
pub struct TriggerZone {
    pub name: String,
}

#[derive(Clone, Debug)]
pub enum TriggerShape {
    Rectangle {
        width: f32,
        height: f32,
    },
    Circle {
        radius: f32,
    },
    Capsule {
        radius: f32,
        length: f32,
    },
    RoundRect {
        width: f32,
        height: f32,
        border_radius: f32,
    },
}

impl TriggerShape {
    pub fn to_collider(&self) -> Collider {
        match *self {
            TriggerShape::Rectangle { width, height } => Collider::rectangle(width, height),
            TriggerShape::Circle { radius } => Collider::circle(radius),
            TriggerShape::Capsule { radius, length } => Collider::capsule(radius, length),
            TriggerShape::RoundRect {
                width,
                height,
                border_radius,
            } => Collider::round_rectangle(width, height, border_radius),
        }
    }
}
