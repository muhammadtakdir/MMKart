pub mod custom;
pub mod face_texture;
pub mod models;
pub mod preview;

use bevy::prelude::*;
use bevy::window::FileDragAndDrop;

use crate::character::custom::CustomHumanConfig;
use crate::character::face_texture::FaceTextureStore;
use crate::character::preview::{
    cleanup_preview_stage, rotate_preview_turntable, sync_preview_kart, PreviewDirty,
    setup_preview_stage,
};
use crate::controls::ControlSettings;
use crate::state::{AppState, CharacterId, RaceSettings};

pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PreviewDirty>()
            .init_resource::<FaceTextureStore>()
            .add_systems(Startup, init_face_store)
            .add_systems(OnEnter(AppState::MainMenu), setup_preview_stage)
            .add_systems(OnEnter(AppState::CharacterSelect), setup_preview_stage)
            .add_systems(OnEnter(AppState::Customizer), setup_preview_stage)
            .add_systems(OnEnter(AppState::ControlsSettings), setup_preview_stage)
            .add_systems(OnEnter(AppState::BannerManager), setup_preview_stage)
            .add_systems(OnEnter(AppState::LanLobby), setup_preview_stage)
            .add_systems(OnEnter(AppState::LoadingTrack), cleanup_preview_stage)
            .add_systems(OnEnter(AppState::Racing), cleanup_preview_stage)
            .add_systems(
                Update,
                (
                    sync_preview_kart,
                    rotate_preview_turntable,
                    handle_face_drag_and_drop,
                )
                    .run_if(not(in_state(AppState::Racing)).and(not(in_state(AppState::LoadingTrack)))),
            );
    }
}

fn init_face_store(
    mut store: ResMut<FaceTextureStore>,
    mut images: ResMut<Assets<Image>>,
    mut custom: ResMut<CustomHumanConfig>,
) {
    store.set_default_face(&mut images, custom.skin_tone);

    if let Some(path) = custom.face_image_path.clone() {
        if let Ok(bytes) = std::fs::read(&path) {
            if store
                .apply_photo_bytes(
                    &mut images,
                    bytes,
                    custom.face_zoom,
                    custom.face_offset_y,
                    custom.cartoonize_face,
                    custom.skin_tone,
                )
                .is_err()
            {
                custom.face_image_path = None;
            }
        }
    }
}

fn handle_face_drag_and_drop(
    mut events: EventReader<FileDragAndDrop>,
    mut custom: ResMut<CustomHumanConfig>,
    mut settings: ResMut<RaceSettings>,
    controls: Res<ControlSettings>,
    mut face_store: ResMut<FaceTextureStore>,
    mut images: ResMut<Assets<Image>>,
    state: Res<State<AppState>>,
) {
    if !matches!(
        state.get(),
        AppState::Customizer | AppState::CharacterSelect | AppState::MainMenu
    ) {
        return;
    }

    for ev in events.read() {
        if let FileDragAndDrop::DroppedFile { path_buf, .. } = ev {
            if let Ok(bytes) = std::fs::read(path_buf) {
                match face_store.apply_photo_bytes(
                    &mut images,
                    bytes,
                    custom.face_zoom,
                    custom.face_offset_y,
                    custom.cartoonize_face,
                    custom.skin_tone,
                ) {
                    Ok(()) => {
                        custom.face_image_path = Some(path_buf.to_string_lossy().to_string());
                        settings.selected_character = CharacterId::CustomHuman;
                        crate::config::save_profile(&settings, &custom, &controls);
                    }
                    Err(err) => {
                        face_store.last_error = Some(err);
                    }
                }
            }
        }
    }
}
