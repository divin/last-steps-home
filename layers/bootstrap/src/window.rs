use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin, WindowResolution};

// Constants for default window configuration
const DEFAULT_TITLE: &str = "Bevy Game";
const DEFAULT_WIDTH: u32 = 800;
const DEFAULT_HEIGHT: u32 = 600;
const DEFAULT_RESIZABLE: bool = false;

pub struct WindowOptions {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
}

impl Default for WindowOptions {
    fn default() -> Self {
        Self {
            title: DEFAULT_TITLE.into(),
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            resizable: DEFAULT_RESIZABLE,
        }
    }
}

pub fn get_window_plugin(options: WindowOptions) -> WindowPlugin {
    debug!(
        "🔧 Setting up window plugin with title: {:?}, width: {:?}, height: {:?}, resizable: {:?}",
        options.title, options.width, options.height, options.resizable,
    );

    // Define the window resolution
    let resolution: WindowResolution = WindowResolution::new(options.width, options.height);

    // Define the window configuration
    let window = Window {
        title: options.title,
        resolution,
        resizable: options.resizable,
        ..default()
    };

    // Return the window plugin with the defined window configuration
    WindowPlugin {
        primary_window: Some(window),
        ..default()
    }
}
