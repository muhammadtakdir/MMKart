pub mod audio;
pub mod character;
pub mod config;
pub mod controls;
pub mod i18n;
pub mod kart;
pub mod network;
pub mod state;
pub mod track;
pub mod ui;

use bevy::prelude::*;
#[cfg(target_os = "windows")]
use bevy::render::settings::Backends;
#[cfg(target_os = "android")]
use bevy::render::settings::WgpuSettingsPriority;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::render::RenderPlugin;
#[cfg(target_os = "android")]
use bevy::window::{MonitorSelection, PresentMode, WindowMode};

use crate::audio::GameAudioPlugin;
use crate::character::CharacterPlugin;
use crate::config::load_profile;
use crate::kart::KartPlugin;
use crate::network::NetworkPlugin;
use crate::state::{
    AppState, BannerReturnState, ControlsReturnState, RaceResults, RaceSettings,
};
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
        touch_steer_right: profile.touch_steer_right,
        difficulty: profile.difficulty,
        graphics_quality: profile.graphics_quality,
        language: profile.language,
        audio_enabled: profile.audio_enabled,
        show_minimap: profile.show_minimap,
        ..default()
    };

    #[allow(unused_mut)]
    let mut wgpu_settings = WgpuSettings::default();
    #[cfg(target_os = "windows")]
    if std::env::var_os("WGPU_BACKEND").is_none() {
        // Avoid Windows dual-GPU Vulkan loader hang (terminator_EnumeratePhysicalDevices loop)
        wgpu_settings.backends = Some(Backends::DX12);
    }

    #[cfg(target_os = "android")]
    {
        // Favor compatibility/stability on low-end mobile GPUs (Adreno/Mali/PowerVR)
        wgpu_settings.priority = WgpuSettingsPriority::Compatibility;
    }

    let quick_race_cli = std::env::args().any(|a| a == "--quick-race");

    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.45, 0.68, 0.88)))
        .insert_resource(settings)
        .insert_resource(profile.custom_human)
        .insert_resource(profile.controls)
        .init_resource::<ControlsReturnState>()
        .init_resource::<BannerReturnState>()
        .init_resource::<RaceResults>()
        .add_plugins(
            DefaultPlugins
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(wgpu_settings),
                    synchronous_pipeline_compilation: cfg!(target_os = "android"),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some({
                        #[allow(unused_mut)]
                        let mut win = Window {
                            title: "MMKart".into(),
                            resolution: (1280.0, 720.0).into(),
                            ..default()
                        };
                        #[cfg(target_os = "android")]
                        {
                            // Keep swapchain strictly synced to SurfaceFlinger, avoid resize flicker,
                            // and give low-end GPUs 3 queued frames to eliminate frame-drop flashes.
                            win.present_mode = PresentMode::Fifo;
                            win.desired_maximum_frame_latency = std::num::NonZero::new(3);
                            win.resizable = false;
                            win.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
                        }
                        win
                    }),
                    ..default()
                }),
        )
        .init_state::<AppState>()
        .add_plugins((
            GameAudioPlugin,
            TrackPlugin,
            CharacterPlugin,
            KartPlugin,
            NetworkPlugin,
            UiPlugin,
        ));

    if quick_race_cli {
        app.insert_resource(NextState::Pending(AppState::LoadingTrack));
    }

    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::app::AppExit;
    use bevy::input::InputPlugin;
    use bevy::state::app::StatesPlugin;
    use bevy::window::FileDragAndDrop;

    use crate::character::custom::CustomHumanConfig;
    use crate::controls::ControlSettings;

    #[test]
    fn headless_app_boots_all_states_without_panic() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            StatesPlugin,
            InputPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .init_asset::<Scene>()
        .add_event::<FileDragAndDrop>()
        .add_event::<AppExit>()
        .insert_resource(RaceSettings::default())
        .insert_resource(CustomHumanConfig::default())
        .insert_resource(ControlSettings::default())
        .init_resource::<ControlsReturnState>()
        .init_resource::<BannerReturnState>()
        .init_resource::<RaceResults>()
        .init_state::<AppState>()
        .add_plugins((
            GameAudioPlugin,
            TrackPlugin,
            CharacterPlugin,
            KartPlugin,
            NetworkPlugin,
            UiPlugin,
        ));

        app.update();
        app.update();

        for next in [
            AppState::CharacterSelect,
            AppState::Customizer,
            AppState::ControlsSettings,
            AppState::BannerManager,
            AppState::LanLobby,
            AppState::LoadingTrack,
        ] {
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(next);
            app.update();
            app.update();
        }

        // Advance staged track loading through shader/grid warmup into Racing
        for _ in 0..20 {
            app.update();
        }
        assert_eq!(*app.world().resource::<State<AppState>>().get(), AppState::Racing);

        for next in [AppState::RaceFinished, AppState::MainMenu] {
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(next);
            app.update();
            app.update();
        }
    }
}
