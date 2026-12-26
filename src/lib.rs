pub mod character;
pub mod config;
pub mod kart;
pub mod network;
pub mod state;
pub mod track;
pub mod ui;

use bevy::prelude::*;

use crate::character::CharacterPlugin;
use crate::config::load_profile;
use crate::kart::KartPlugin;
use crate::network::NetworkPlugin;
use crate::state::{AppState, RaceResults, RaceSettings};
use crate::track::TrackPlugin;
use crate::ui::UiPlugin;

#[cfg(target_os = "android")]
#[bevy::prelude::bevy_main]
fn main() {
    run_app();
}

pub fn run_app() {
    let profile = load_profile();
    let settings = RaceSettings {
        player_name: profile.player_name,
        selected_track: profile.selected_track,
        selected_character: profile.selected_character,
        touch_controls: profile.touch_controls,
        ..default()
    };

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.45, 0.68, 0.88)))
        .insert_resource(settings)
        .insert_resource(profile.custom_human)
        .init_resource::<RaceResults>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "MMKart".into(),
                resolution: (1280.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }))
        .init_state::<AppState>()
        .add_plugins((
            TrackPlugin,
            CharacterPlugin,
            KartPlugin,
            NetworkPlugin,
            UiPlugin,
        ))
        .run();
}
