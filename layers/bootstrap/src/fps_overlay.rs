use bevy::dev_tools::fps_overlay::{FpsOverlayConfig, FpsOverlayPlugin, FrameTimeGraphConfig};
use bevy::prelude::*;
use bevy::text::FontSmoothing;
use std::time::Duration;

// Constants for default FPS overlay configuration
const DEFAULT_FPS_FONT_SIZE: f32 = 16.0;
const DEFAULT_FPS_GRAPH_ENABLED: bool = false;
const DEFAULT_FPS_TEXT_COLOR: Color = Color::srgb(0.0, 1.0, 0.0);
const DEFAULT_FPS_REFRESH_INTERVAL: Duration = Duration::from_millis(100);

pub struct FpsOverlayOptions {
    pub font_size: f32,
    pub text_color: Color,
    pub graph_enabled: bool,
    pub refresh_interval: Duration,
}

impl Default for FpsOverlayOptions {
    fn default() -> Self {
        Self {
            font_size: DEFAULT_FPS_FONT_SIZE,
            text_color: DEFAULT_FPS_TEXT_COLOR,
            graph_enabled: DEFAULT_FPS_GRAPH_ENABLED,
            refresh_interval: DEFAULT_FPS_REFRESH_INTERVAL,
        }
    }
}

pub fn get_fps_overlay_plugin(enabled: bool, options: FpsOverlayOptions) -> FpsOverlayPlugin {
    debug!(
        "🔧 Setting up FPS overlay with options: font_size={:?}, text_color={:?}, graph_enabled={:?}, refresh_interval={:?}",
        options.font_size, options.text_color, options.graph_enabled, options.refresh_interval
    );

    // Define the text configuration for the FPS overlay
    let text_config = TextFont {
        font_size: options.font_size,
        font: default(),
        font_smoothing: FontSmoothing::default(),
        ..default()
    };

    // Define the frame time graph configuration for the FPS overlay
    let frame_time_graph_config = FrameTimeGraphConfig {
        enabled: options.graph_enabled,
        min_fps: 30.0,     // TODO: Make this configurable if we enable the graph
        target_fps: 144.0, // TODO: Make this configurable if we enable the graph
    };

    FpsOverlayPlugin {
        config: FpsOverlayConfig {
            text_config,
            text_color: options.text_color,
            refresh_interval: options.refresh_interval,
            enabled,
            frame_time_graph_config,
        },
    }
}
