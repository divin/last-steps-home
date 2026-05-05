pub mod app;
pub use app::get_app;

pub mod states;
pub use states::GameState;

pub mod utils;
pub use utils::screen_root;

pub mod button;
pub use button::*;

pub mod constants;
pub use constants::*;

pub mod scenes {
    pub mod credits;
    pub mod game_over;
    pub mod in_game;
    pub mod main_menu;
    pub mod outro;
    pub mod paused;
    pub mod splash;

    pub mod intro {
        pub mod intro_1;
        pub mod intro_2;
        pub mod intro_3;

        pub use intro_1::add_scene as add_intro_1_scene;
        pub use intro_2::add_scene as add_intro_2_scene;
        pub use intro_3::add_scene as add_intro_3_scene;
    }

    pub use credits::add_scene as add_credits_scene;
    pub use game_over::add_scene as add_game_over_scene;
    pub use in_game::add_scene as add_in_game_scene;
    pub use intro::add_intro_1_scene;
    pub use intro::add_intro_2_scene;
    pub use intro::add_intro_3_scene;
    pub use main_menu::add_scene as add_main_menu_scene;
    pub use outro::add_scene as add_outro_scene;
    pub use paused::add_paused_scene;
    pub use splash::add_scene as add_splash_scene;
}
