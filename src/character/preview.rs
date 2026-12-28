use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::prelude::*;
use bevy::render::view::NoIndirectDrawing;

use crate::character::custom::CustomHumanConfig;
use crate::character::face_texture::FaceTextureStore;
use crate::character::models::spawn_kart_visuals;
use crate::state::{AppState, PreviewEntity, RaceSettings};

#[derive(Component)]
pub struct PreviewTurntable;

#[derive(Resource, Default)]
pub struct PreviewDirty {
    pub needs_rebuild: bool,
}

pub fn setup_preview_stage(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut dirty: ResMut<PreviewDirty>,
    existing: Query<Entity, With<PreviewEntity>>,
) {
    dirty.needs_rebuild = true;
    if !existing.is_empty() {
        return;
    }

    // On Android, menus cover 100% of the screen so a lightweight 2D camera removes
    // the 3D render pass + UI-over-3D pass contention that causes low-end GPU menu flicker.
    #[cfg(target_os = "android")]
    {
        commands.spawn((PreviewEntity, Camera2d, Msaa::Off));
        let _ = (&mut meshes, &mut materials);
        return;
    }

    #[cfg(not(target_os = "android"))]
    {
        commands.insert_resource(AmbientLight {
            color: Color::srgb(0.82, 0.86, 0.94),
            brightness: 450.0,
            ..default()
        });

        commands.spawn((
            PreviewEntity,
            DirectionalLight {
                color: Color::srgb(1.0, 0.96, 0.90),
                illuminance: 11_000.0,
                shadows_enabled: true,
                ..default()
            },
            Transform::from_xyz(4.0, 7.0, -5.0).looking_at(Vec3::ZERO, Vec3::Y),
        ));

        // Positioned slightly right so left-aligned UI panels frame the kart cleanly.
        // Msaa::Off prevents DX12 ResolveSubresource validation error #1422 on main_texture_a.
        commands.spawn((
            PreviewEntity,
            Camera3d::default(),
            Msaa::Off,
            NoIndirectDrawing,
            Tonemapping::TonyMcMapface,
            DebandDither::Enabled,
            Transform::from_xyz(-0.9, 1.75, -4.3).looking_at(Vec3::new(-0.55, 0.72, 0.0), Vec3::Y),
        ));

        // Turntable plinth
        commands.spawn((
            PreviewEntity,
            Mesh3d(meshes.add(Cylinder::new(1.85, 0.16))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.14, 0.16, 0.20),
                metallic: 0.3,
                perceptual_roughness: 0.45,
                ..default()
            })),
            Transform::from_xyz(0.0, -0.08, 0.0),
        ));
        commands.spawn((
            PreviewEntity,
            Mesh3d(meshes.add(Cylinder::new(1.92, 0.05))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.88, 0.22, 0.20),
                ..default()
            })),
            Transform::from_xyz(0.0, -0.04, 0.0),
        ));
    }
}

pub fn cleanup_preview_stage(
    mut commands: Commands,
    query: Query<Entity, With<PreviewEntity>>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

pub fn sync_preview_kart(
    mut commands: Commands,
    mut dirty: ResMut<PreviewDirty>,
    settings: Res<RaceSettings>,
    custom: Res<CustomHumanConfig>,
    face_store: Res<FaceTextureStore>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    existing: Query<Entity, With<PreviewTurntable>>,
    state: Res<State<AppState>>,
) {
    if cfg!(target_os = "android") {
        return;
    }

    let in_preview_state = matches!(
        state.get(),
        AppState::MainMenu
            | AppState::CharacterSelect
            | AppState::Customizer
            | AppState::ControlsSettings
            | AppState::BannerManager
            | AppState::LanLobby
    );
    if !in_preview_state {
        return;
    }

    if settings.is_changed() || custom.is_changed() || face_store.is_changed() {
        dirty.needs_rebuild = true;
    }

    if !dirty.needs_rebuild {
        return;
    }
    dirty.needs_rebuild = false;

    for e in &existing {
        commands.entity(e).despawn();
    }

    let show_char = if *state.get() == AppState::Customizer {
        crate::state::CharacterId::CustomHuman
    } else {
        settings.selected_character
    };

    commands
        .spawn((
            PreviewEntity,
            PreviewTurntable,
            Transform::from_xyz(0.0, 0.02, 0.0).with_rotation(Quat::from_rotation_y(0.42)),
            Visibility::default(),
        ))
        .with_children(|parent| {
            spawn_kart_visuals(
                parent,
                &mut meshes,
                &mut materials,
                &asset_server,
                0,
                show_char,
                &custom,
                face_store.local_texture.clone(),
            );
        });
}

pub fn rotate_preview_turntable(
    time: Res<Time>,
    mut query: Query<&mut Transform, With<PreviewTurntable>>,
) {
    for mut tf in &mut query {
        tf.rotate_y(time.delta_secs() * 0.45);
    }
}
