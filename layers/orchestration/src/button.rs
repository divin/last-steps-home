use bevy::prelude::*;

#[derive(Resource)]
pub struct UiSounds {
    click: Handle<AudioSource>,
}

pub fn button_setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(UiSounds {
        click: asset_server.load("shared/button-click.wav"),
    });
}

pub fn button_sound_system(
    mut commands: Commands,
    sounds: Res<UiSounds>,
    query: Query<&Interaction, Changed<Interaction>>,
) {
    for interaction in &query {
        if *interaction == Interaction::Pressed {
            commands.spawn((
                AudioPlayer::new(sounds.click.clone()),
                PlaybackSettings::DESPAWN,
            ));
        }
    }
}
