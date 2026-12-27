pub mod banners;
pub mod mesh;
pub mod osm_import;
pub mod preview;
pub mod spline;

use bevy::prelude::*;

use crate::character::custom::CustomHumanConfig;
use crate::character::face_texture::FaceTextureStore;
use crate::kart::{spawn_race_karts_and_items_for_track, RaceCamera, RaceClock, TouchInputState};
use crate::network::LanSession;
use crate::state::{AppState, RaceEntity, RaceSettings, TrackId};
use crate::track::banners::{
    init_sponsor_banners, poll_network_banners_and_rotate, spawn_track_billboards,
    sync_billboard_materials, SponsorBannerStore,
};
use crate::track::mesh::{
    animate_boost_pads, generate_boost_pad_frames, spawn_scenery_props,
    spawn_track_guardrails_and_pads, spawn_track_road_and_gantry, BoostPadAnim,
};
use crate::track::osm_import::{CustomTrackStore, CustomTrackTheme};
use crate::track::preview::{init_track_previews, TrackPreviewStore};
use crate::track::spline::TrackSpline;

#[derive(Resource, Debug, Clone)]
pub struct ActiveTrack {
    pub id: TrackId,
    pub spline: TrackSpline,
}

#[derive(Resource, Debug, Clone)]
pub struct TrackLoadState {
    pub stage: u8,
    pub progress: f32,
    pub warmup_frames: u8,
    pub stage_label_en: &'static str,
    pub stage_label_id: &'static str,
}

impl Default for TrackLoadState {
    fn default() -> Self {
        Self {
            stage: 0,
            progress: 0.05,
            warmup_frames: 0,
            stage_label_en: "Preparing track geometry...",
            stage_label_id: "Menyiapkan geometri lintasan...",
        }
    }
}

pub struct TrackPlugin;

impl Plugin for TrackPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ActiveTrack {
            id: TrackId::MeadowCircuit,
            spline: TrackSpline::for_track(TrackId::MeadowCircuit),
        })
        .insert_resource(CustomTrackStore::load_from_disk())
        .init_resource::<SponsorBannerStore>()
        .init_resource::<TrackPreviewStore>()
        .init_resource::<BoostPadAnim>()
        .init_resource::<TrackLoadState>()
        .add_systems(
            Startup,
            (init_sponsor_banners, init_track_previews, init_boost_pad_anim).chain(),
        )
        .add_systems(Update, poll_network_banners_and_rotate)
        .add_systems(
            Update,
            step_track_loading.run_if(in_state(AppState::LoadingTrack)),
        )
        .add_systems(
            Update,
            (sync_billboard_materials, animate_boost_pads).run_if(in_state(AppState::Racing)),
        )
        .add_systems(OnEnter(AppState::LoadingTrack), begin_track_loading)
        .add_systems(OnEnter(AppState::Racing), ensure_racing_ready_if_direct)
        .add_systems(OnExit(AppState::RaceFinished), cleanup_race_entities)
        .add_systems(OnEnter(AppState::MainMenu), cleanup_race_entities)
        .add_systems(OnEnter(AppState::LanLobby), cleanup_race_entities);
    }
}

fn init_boost_pad_anim(mut images: ResMut<Assets<Image>>, mut anim: ResMut<BoostPadAnim>) {
    anim.frames = generate_boost_pad_frames(&mut images);
}

fn begin_track_loading(
    mut commands: Commands,
    settings: Res<RaceSettings>,
    custom_tracks: Res<CustomTrackStore>,
    mut active_track: ResMut<ActiveTrack>,
    mut load_state: ResMut<TrackLoadState>,
    mut race_clock: ResMut<RaceClock>,
    mut touch: ResMut<TouchInputState>,
    existing: Query<Entity, With<RaceEntity>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    *load_state = TrackLoadState::default();
    *race_clock = RaceClock::default();
    *touch = TouchInputState::default();

    let spline = custom_tracks.spline_for(settings.selected_track);
    let theme = custom_tracks.theme_for(settings.selected_track);
    active_track.id = settings.selected_track;
    active_track.spline = spline.clone();

    let (sun_color, sun_illuminance, sky_ambient) = match theme {
        CustomTrackTheme::Meadow => (
            Color::srgb(1.0, 0.96, 0.88),
            12_000.0,
            Color::srgb(0.68, 0.80, 0.96),
        ),
        CustomTrackTheme::Canyon => (
            Color::srgb(1.0, 0.90, 0.76),
            14_500.0,
            Color::srgb(0.92, 0.78, 0.64),
        ),
        CustomTrackTheme::CityAsphalt => (
            Color::srgb(1.0, 0.97, 0.92),
            13_000.0,
            Color::srgb(0.74, 0.80, 0.90),
        ),
    };

    commands.insert_resource(AmbientLight {
        color: sky_ambient,
        brightness: 420.0,
        ..default()
    });

    commands.spawn((
        RaceEntity,
        DirectionalLight {
            color: sun_color,
            illuminance: sun_illuminance,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(60.0, 120.0, 40.0).looking_at(Vec3::new(80.0, 0.0, 0.0), Vec3::Y),
    ));

    // Spawn RaceCamera (Msaa::Off avoids DX12 ResolveSubresource #1422 error)
    let start_tf = spline.grid_transform(0);
    let cam_pos = start_tf.transform_point(Vec3::new(0.0, 3.2, 7.4));
    commands.spawn((
        RaceEntity,
        RaceCamera,
        Camera3d::default(),
        Msaa::Off,
        Transform::from_translation(cam_pos).looking_at(start_tf.translation, Vec3::Y),
    ));
}

#[allow(clippy::too_many_arguments)]
fn step_track_loading(
    mut commands: Commands,
    mut load_state: ResMut<TrackLoadState>,
    settings: Res<RaceSettings>,
    custom_tracks: Res<CustomTrackStore>,
    banner_store: Res<SponsorBannerStore>,
    custom: Res<CustomHumanConfig>,
    face_store: Res<FaceTextureStore>,
    lan: Res<LanSession>,
    asset_server: Res<AssetServer>,
    active_track: Res<ActiveTrack>,
    mut anim: ResMut<BoostPadAnim>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut race_clock: ResMut<RaceClock>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let theme = custom_tracks.theme_for(active_track.id);
    let buildings = custom_tracks.buildings_for(active_track.id);

    match load_state.stage {
        0 => {
            spawn_track_road_and_gantry(
                &mut commands,
                &mut meshes,
                &mut materials,
                &active_track.spline,
                theme,
            );
            load_state.stage = 1;
            load_state.progress = 0.28;
            load_state.stage_label_en = "Placing >>> boost pads & sponsor banners...";
            load_state.stage_label_id = "Memasang >>> peningkat kecepatan & banner...";
        }
        1 => {
            spawn_track_guardrails_and_pads(
                &mut commands,
                &mut meshes,
                &mut materials,
                &mut anim,
                &active_track.spline,
                theme,
            );
            spawn_track_billboards(
                &mut commands,
                &mut meshes,
                &mut materials,
                &active_track.spline,
                &banner_store,
            );
            load_state.stage = 2;
            load_state.progress = 0.54;
            load_state.stage_label_en = "Building track scenery & obstacles...";
            load_state.stage_label_id = "Membangun pemandangan & rintangan lintasan...";
        }
        2 => {
            spawn_scenery_props(
                &mut commands,
                &mut meshes,
                &mut materials,
                &active_track.spline,
                theme,
                buildings,
            );
            load_state.stage = 3;
            load_state.progress = 0.76;
            load_state.stage_label_en = "Spawning karts & gift item boxes...";
            load_state.stage_label_id = "Menyiapkan kart & kotak hadiah...";
        }
        3 => {
            spawn_race_karts_and_items_for_track(
                &mut commands,
                &settings,
                &active_track.spline,
                &custom,
                &face_store,
                &lan,
                &asset_server,
                &mut meshes,
                &mut materials,
                false,
            );
            load_state.stage = 4;
            load_state.progress = 0.90;
            load_state.warmup_frames = 0;
            load_state.stage_label_en = "Warming up shaders & grid...";
            load_state.stage_label_id = "Memanaskan shader & garis start...";
        }
        _ => {
            load_state.warmup_frames = load_state.warmup_frames.saturating_add(1);
            load_state.progress = (0.90 + (load_state.warmup_frames as f32 / 12.0) * 0.10).min(1.0);
            if load_state.warmup_frames >= 12 {
                *race_clock = RaceClock::default();
                next_state.set(AppState::Racing);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn ensure_racing_ready_if_direct(
    mut commands: Commands,
    cam_q: Query<Entity, With<RaceCamera>>,
    settings: Res<RaceSettings>,
    custom_tracks: Res<CustomTrackStore>,
    banner_store: Res<SponsorBannerStore>,
    custom: Res<CustomHumanConfig>,
    face_store: Res<FaceTextureStore>,
    lan: Res<LanSession>,
    asset_server: Res<AssetServer>,
    mut active_track: ResMut<ActiveTrack>,
    mut anim: ResMut<BoostPadAnim>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut race_clock: ResMut<RaceClock>,
    mut touch: ResMut<TouchInputState>,
) {
    if !cam_q.is_empty() {
        return;
    }
    *race_clock = RaceClock::default();
    *touch = TouchInputState::default();

    let spline = custom_tracks.spline_for(settings.selected_track);
    let theme = custom_tracks.theme_for(settings.selected_track);
    let buildings = custom_tracks.buildings_for(settings.selected_track);
    active_track.id = settings.selected_track;
    active_track.spline = spline.clone();

    spawn_track_road_and_gantry(&mut commands, &mut meshes, &mut materials, &spline, theme);
    spawn_track_guardrails_and_pads(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut anim,
        &spline,
        theme,
    );
    spawn_track_billboards(&mut commands, &mut meshes, &mut materials, &spline, &banner_store);
    spawn_scenery_props(
        &mut commands,
        &mut meshes,
        &mut materials,
        &spline,
        theme,
        buildings,
    );
    spawn_race_karts_and_items_for_track(
        &mut commands,
        &settings,
        &spline,
        &custom,
        &face_store,
        &lan,
        &asset_server,
        &mut meshes,
        &mut materials,
        true,
    );
}

fn cleanup_race_entities(mut commands: Commands, query: Query<Entity, With<RaceEntity>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
