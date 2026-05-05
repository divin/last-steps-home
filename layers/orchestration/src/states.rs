use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    Splash,
    Intro,
    MainMenu,
    InGame,
    Paused,
    GameOver,
    #[default]
    Outro,
    Credits,
}

#[derive(SubStates, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[source(GameState = GameState::Intro)]
pub enum IntroState {
    #[default]
    Intro1,
    Intro2,
    Intro3,
}

#[derive(SubStates, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
#[source(GameState = GameState::InGame)]
pub enum PauseState {
    #[default]
    Running,
    Paused,
}
