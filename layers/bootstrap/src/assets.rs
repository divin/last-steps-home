use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::prelude::*;

// Default file path for assets. This is used if no file path is provided when setting up the asset plugin.
const DEFAULT_ASSETS_FILE_PATH: &str = "assets/";

// Gets the asset plugin for the given file path. This is used to load assets from the given file path.
pub fn get_assets_plugin(file_path: Option<&str>) -> AssetPlugin {
    debug!(
        "🔧 Setting up asset plugin with file path: {:?}",
        file_path.unwrap_or(DEFAULT_ASSETS_FILE_PATH)
    );
    AssetPlugin {
        file_path: file_path.unwrap_or(DEFAULT_ASSETS_FILE_PATH).into(),
        // Wasm builds will check for meta files (that don't exist) if this isn't set.
        // This causes errors and even panics on web build on itch.
        // See https://github.com/bevyengine/bevy_github_ci_template/issues/48.
        meta_check: AssetMetaCheck::Never,
        ..default()
    }
}
