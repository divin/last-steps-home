use bevy::log::{Level, LogPlugin};
use bevy::prelude::*;

// Default log level and filter settings
const DEFAULT_LOG_LEVEL: Level = Level::DEBUG;
const DEFAULT_LOG_FILTER: &str = "warn";

pub struct LogOptions {
    pub level: Level,
    pub filter: String,
}

impl Default for LogOptions {
    fn default() -> Self {
        Self {
            level: DEFAULT_LOG_LEVEL,
            filter: DEFAULT_LOG_FILTER.to_string(),
        }
    }
}

pub fn get_log_plugin(options: LogOptions) -> LogPlugin {
    debug!(
        "🔧 Setting up log plugin with level: {:?}, filter: {:?}",
        options.level, options.filter
    );
    LogPlugin {
        level: options.level,
        filter: options.filter,
        ..default()
    }
}
