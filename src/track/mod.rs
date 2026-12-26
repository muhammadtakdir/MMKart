pub mod banners;
pub mod mesh;
pub mod osm_import;
pub mod preview;
pub mod spline;

use bevy::prelude::*;

use crate::state::{AppState, RaceEntity, RaceSettings, TrackId};
use crate::track::banners::{
    init_sponsor_banners, poll_network_banners_and_rotate, spawn_track_billboards,
    sync_billboard_materials, SponsorBannerStore,
};
use crate::track::mesh::spawn_track_environment;
use crate::track::osm_import::{CustomTrackStore, CustomTrackTheme};
use crate::track::preview::{init_track_previews, TrackPreviewStore};
use crate::track::spline::TrackSpline;

#[derive(Resource, Debug, Clone)]
pub struct ActiveTrack {
    pub id: TrackId,
    pub spline: TrackSpline,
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
        .add_systems(Startup, (init_sponsor_banners, init_track_previews).chain())
        .add_systems(Update, poll_network_banners_and_rotate)
        .add_systems(
            Update,
            sync_billboard_materials.run_if(in_state(AppState::Racing)),
        )
        .add_systems(OnEnter(AppState::Racing), setup_track_scene)
        .add_systems(OnExit(AppState::RaceFinished), cleanup_race_entities)
        .add_systems(OnEnter(AppState::MainMenu), cleanup_race_entities)
        .add_systems(OnEnter(AppState::LanLobby), cleanup_race_entities);
    }
}

fn setup_track_scene(
    mut commands: Commands,
    settings: Res<RaceSettings>,
    custom_tracks: Res<CustomTrackStore>,
    banner_store: Res<SponsorBannerStore>,
    mut active_track: ResMut<ActiveTrack>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    existing: Query<Entity, With<RaceEntity>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    let spline = custom_tracks.spline_for(settings.selected_track);
    let theme = custom_tracks.theme_for(settings.selected_track);
    let buildings = custom_tracks.buildings_for(settings.selected_track);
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

    spawn_track_environment(
        &mut commands,
        &mut meshes,
        &mut materials,
        &spline,
        theme,
        buildings,
    );

    spawn_track_billboards(
        &mut commands,
        &mut meshes,
        &mut materials,
        &spline,
        &banner_store,
    );
}

fn cleanup_race_entities(mut commands: Commands, query: Query<Entity, With<RaceEntity>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
