pub mod parallax {
    pub mod components;
    pub mod events;
    pub mod observers;
    pub mod plugin;

    pub use components::*;
    pub use events::*;
    pub use observers::*;
    pub use plugin::*;
}

pub mod camera {
    pub mod components;
    pub mod events;
    pub mod observers;
    pub mod plugin;
    pub mod resources;
    pub mod systems;

    pub use components::*;
    pub use events::*;
    pub use observers::*;
    pub use plugin::*;
    pub use resources::*;
    pub use systems::*;
}
