pub mod banners;
pub mod mesh;
pub mod osm_import;
pub mod pbr_assets;
pub mod preview;
pub mod spline;
pub mod weather;

use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::view::NoIndirectDrawing;

use crate::character::custom::CustomHumanConfig;
use crate::character::face_texture::FaceTextureStore;
use crate::kart::{spawn_race_karts_and_items_for_track, RaceCamera, RaceClock, TouchInputState};
use crate::network::LanSession;
use crate::state::{ActiveWeather, AppState, GraphicsQuality, RaceEntity, RaceSettings, TrackId, WeatherKind};
use crate::track::banners::{
    init_sponsor_banners, poll_network_banners_and_rotate, spawn_track_billboards,
    sync_billboard_materials, SponsorBannerStore,
};
use crate::track::mesh::{
    animate_boost_pads, generate_boost_pad_frames, init_building_facades, spawn_scenery_props,
    spawn_track_guardrails_and_pads, spawn_track_road_and_gantry, BoostPadAnim,
    BuildingFacadeStore,
};
use crate::track::osm_import::CustomTrackStore;
use crate::track::pbr_assets::PbrAssetStore;
use crate::track::preview::{init_track_previews, TrackPreviewStore};
use crate::track::spline::TrackSpline;
use crate::track::weather::{
    animate_weather_effects, apply_weather_lighting, spawn_weather_and_hazards,
    update_puddles_and_chickens, weather_distance_fog,
};
#[cfg(not(target_os = "android"))]
use bevy::core_pipeline::{
    motion_blur::MotionBlur,
    prepass::{DepthPrepass, MotionVectorPrepass},
};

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
        .init_resource::<PbrAssetStore>()
        .init_resource::<SponsorBannerStore>()
        .init_resource::<TrackPreviewStore>()
        .init_resource::<BoostPadAnim>()
        .init_resource::<BuildingFacadeStore>()
        .init_resource::<TrackLoadState>()
        .init_resource::<ActiveWeather>()
        .add_systems(
            Startup,
            (
                init_sponsor_banners,
                init_track_previews,
                init_boost_pad_anim,
                init_building_facades,
            )
                .chain(),
        )
        .add_systems(Update, poll_network_banners_and_rotate)
        .add_systems(
            Update,
            step_track_loading.run_if(in_state(AppState::LoadingTrack)),
        )
        .add_systems(
            Update,
            (
                sync_billboard_materials,
                animate_boost_pads,
                animate_weather_effects,
                update_puddles_and_chickens,
            )
                .run_if(in_state(AppState::Racing)),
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

#[allow(clippy::too_many_arguments)]
fn begin_track_loading(
    mut commands: Commands,
    settings: Res<RaceSettings>,
    custom_tracks: Res<CustomTrackStore>,
    pbr: Res<PbrAssetStore>,
    mut active_track: ResMut<ActiveTrack>,
    mut active_weather: ResMut<ActiveWeather>,
    mut clear_color: Option<ResMut<ClearColor>>,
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

    active_weather.0 = WeatherKind::random();
    apply_weather_lighting(
        &mut commands,
        clear_color.as_deref_mut(),
        theme,
        active_weather.0,
        settings.graphics_quality,
    );

    // Spawn RaceCamera (Msaa::Off avoids DX12 ResolveSubresource #1422;
    // NoIndirectDrawing + disabled Android tonemapping/dither stabilize low-end mobile GPUs)
    let start_tf = spline.grid_transform(0);
    let cam_pos = start_tf.transform_point(Vec3::new(0.0, 3.2, 7.4));
    let mut cam = commands.spawn((
        RaceEntity,
        RaceCamera,
        Camera3d::default(),
        pbr.env_map_for(active_weather.0),
        weather_distance_fog(theme, active_weather.0),
        Msaa::Off,
        NoIndirectDrawing,
        if cfg!(target_os = "android") {
            Tonemapping::None
        } else {
            Tonemapping::TonyMcMapface
        },
        if cfg!(target_os = "android") {
            DebandDither::Disabled
        } else {
            DebandDither::Enabled
        },
        Transform::from_translation(cam_pos).looking_at(start_tf.translation, Vec3::Y),
    ));
    #[cfg(not(target_os = "android"))]
    if settings.graphics_quality == GraphicsQuality::High {
        cam.insert((
            DepthPrepass,
            MotionVectorPrepass,
            MotionBlur {
                shutter_angle: 0.0,
                samples: 2,
            },
        ));
    }
    #[cfg(target_os = "android")]
    let _ = &mut cam;
}

#[derive(SystemParam)]
struct LoadTrackResources<'w> {
    settings: Res<'w, RaceSettings>,
    custom_tracks: Res<'w, CustomTrackStore>,
    banner_store: Res<'w, SponsorBannerStore>,
    facades: ResMut<'w, BuildingFacadeStore>,
    custom: Res<'w, CustomHumanConfig>,
    face_store: Res<'w, FaceTextureStore>,
    lan: Res<'w, LanSession>,
    pbr: Res<'w, PbrAssetStore>,
    active_track: Res<'w, ActiveTrack>,
    active_weather: Res<'w, ActiveWeather>,
}

fn step_track_loading(
    mut commands: Commands,
    mut load_state: ResMut<TrackLoadState>,
    mut res: LoadTrackResources,
    asset_server: Res<AssetServer>,
    mut anim: ResMut<BoostPadAnim>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut race_clock: ResMut<RaceClock>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let theme = res.custom_tracks.theme_for(res.active_track.id);
    let buildings = res.custom_tracks.buildings_for(res.active_track.id);
    let facade_dir = res
        .custom_tracks
        .facade_dir_for(res.active_track.id)
        .map(str::to_string);

    match load_state.stage {
        0 => {
            spawn_track_road_and_gantry(
                &mut commands,
                &mut meshes,
                &mut materials,
                &res.pbr,
                &res.active_track.spline,
                theme,
                res.active_weather.0,
                res.settings.graphics_quality,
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
                &res.active_track.spline,
                theme,
                res.active_weather.0,
                res.settings.graphics_quality,
            );
            spawn_track_billboards(
                &mut commands,
                &mut meshes,
                &mut materials,
                &res.active_track.spline,
                &res.banner_store,
            );
            load_state.stage = 2;
            load_state.progress = 0.54;
            load_state.stage_label_en = "Building weather, grass & chickens...";
            load_state.stage_label_id = "Menyiapkan cuaca, rumput & rintangan ayam...";
        }
        2 => {
            spawn_scenery_props(
                &mut commands,
                &mut meshes,
                &mut materials,
                &mut images,
                &res.active_track.spline,
                theme,
                res.active_weather.0,
                res.settings.graphics_quality,
                buildings,
                &mut res.facades,
                facade_dir.as_deref(),
                &res.banner_store,
            );
            spawn_weather_and_hazards(
                &mut commands,
                &mut meshes,
                &mut materials,
                &res.pbr,
                &res.active_track.spline,
                res.active_weather.0,
                res.settings.graphics_quality,
            );
            load_state.stage = 3;
            load_state.progress = 0.76;
            load_state.stage_label_en = "Spawning karts & gift item boxes...";
            load_state.stage_label_id = "Menyiapkan kart & kotak hadiah...";
        }
        3 => {
            spawn_race_karts_and_items_for_track(
                &mut commands,
                &res.settings,
                &res.active_track.spline,
                &res.custom,
                &res.face_store,
                &res.lan,
                &res.pbr,
                &asset_server,
                &mut meshes,
                &mut materials,
                theme,
                res.active_weather.0,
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

#[derive(SystemParam)]
struct DirectRaceResources<'w> {
    settings: Res<'w, RaceSettings>,
    custom_tracks: Res<'w, CustomTrackStore>,
    banner_store: Res<'w, SponsorBannerStore>,
    facades: ResMut<'w, BuildingFacadeStore>,
    custom: Res<'w, CustomHumanConfig>,
    face_store: Res<'w, FaceTextureStore>,
    lan: Res<'w, LanSession>,
    pbr: Res<'w, PbrAssetStore>,
    active_track: ResMut<'w, ActiveTrack>,
    active_weather: ResMut<'w, ActiveWeather>,
}

fn ensure_racing_ready_if_direct(
    mut commands: Commands,
    cam_q: Query<Entity, With<RaceCamera>>,
    mut res: DirectRaceResources,
    asset_server: Res<AssetServer>,
    mut clear_color: Option<ResMut<ClearColor>>,
    mut anim: ResMut<BoostPadAnim>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut race_clock: ResMut<RaceClock>,
    mut touch: ResMut<TouchInputState>,
) {
    if !cam_q.is_empty() {
        return;
    }
    *race_clock = RaceClock::default();
    *touch = TouchInputState::default();

    let spline = res.custom_tracks.spline_for(res.settings.selected_track);
    let theme = res.custom_tracks.theme_for(res.settings.selected_track);
    let buildings = res.custom_tracks.buildings_for(res.settings.selected_track);
    let facade_dir = res
        .custom_tracks
        .facade_dir_for(res.settings.selected_track)
        .map(str::to_string);
    res.active_track.id = res.settings.selected_track;
    res.active_track.spline = spline.clone();
    res.active_weather.0 = WeatherKind::random();

    apply_weather_lighting(
        &mut commands,
        clear_color.as_deref_mut(),
        theme,
        res.active_weather.0,
        res.settings.graphics_quality,
    );
    spawn_track_road_and_gantry(
        &mut commands,
        &mut meshes,
        &mut materials,
        &res.pbr,
        &spline,
        theme,
        res.active_weather.0,
        res.settings.graphics_quality,
    );
    spawn_track_guardrails_and_pads(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut anim,
        &spline,
        theme,
        res.active_weather.0,
        res.settings.graphics_quality,
    );
    spawn_track_billboards(
        &mut commands,
        &mut meshes,
        &mut materials,
        &spline,
        &res.banner_store,
    );
    spawn_scenery_props(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        &spline,
        theme,
        res.active_weather.0,
        res.settings.graphics_quality,
        buildings,
        &mut res.facades,
        facade_dir.as_deref(),
        &res.banner_store,
    );
    spawn_weather_and_hazards(
        &mut commands,
        &mut meshes,
        &mut materials,
        &res.pbr,
        &spline,
        res.active_weather.0,
        res.settings.graphics_quality,
    );
    spawn_race_karts_and_items_for_track(
        &mut commands,
        &res.settings,
        &spline,
        &res.custom,
        &res.face_store,
        &res.lan,
        &res.pbr,
        &asset_server,
        &mut meshes,
        &mut materials,
        theme,
        res.active_weather.0,
        true,
    );
}

fn cleanup_race_entities(
    mut commands: Commands,
    mut clear_color: Option<ResMut<ClearColor>>,
    query: Query<Entity, With<RaceEntity>>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
    if let Some(cc) = clear_color.as_deref_mut() {
        cc.0 = Color::srgb(0.45, 0.68, 0.88);
    }
}
