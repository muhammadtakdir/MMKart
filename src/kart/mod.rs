pub mod ai;
pub mod camera;
pub mod items;
pub mod physics;
pub mod vfx;

#[cfg(not(target_os = "android"))]
use bevy::core_pipeline::{
    motion_blur::MotionBlur,
    prepass::{DepthPrepass, MotionVectorPrepass},
};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::prelude::*;
use bevy::render::view::NoIndirectDrawing;

use crate::character::custom::CustomHumanConfig;
use crate::character::face_texture::FaceTextureStore;
use crate::character::models::{spawn_kart_visuals, KartLightMaterials};
use crate::kart::ai::drive_ai_karts;
use crate::kart::camera::{toggle_camera_view_input, update_race_camera};
use crate::kart::items::{
    handle_item_activation, spawn_item_boxes, update_hazards_and_projectiles,
    update_item_boxes_and_pickups,
};
use crate::kart::physics::{animate_kart_parts, collect_local_input, step_all_karts};
use crate::kart::vfx::{init_vfx_assets, update_kart_vfx, VfxSharedAssets};
use crate::network::LanSession;
use crate::state::{AppState, CharacterId, GraphicsQuality, RaceEntity, RaceSettings, WeatherKind};
use crate::track::osm_import::CustomTrackTheme;
use crate::track::pbr_assets::PbrAssetStore;
use crate::track::spline::TrackSpline;
use crate::track::weather::weather_distance_fog;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Turbo,
    Shield,
    Cake,
    Banana,
}

impl ItemKind {
    pub fn label(self) -> &'static str {
        match self {
            ItemKind::Turbo => "TURBO",
            ItemKind::Shield => "SHIELD",
            ItemKind::Cake => "CAKE",
            ItemKind::Banana => "BANANA",
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct Kart {
    pub kart_id: u32,
    pub name: String,
    pub character: CharacterId,
    pub speed: f32,
    pub yaw: f32,
    pub steer_visual: f32,
    pub wheel_spin: f32,
    pub drift_dir: f32,
    pub drift_charge: f32,
    pub boost_timer: f32,
    pub shield_timer: f32,
    pub spin_timer: f32,
    pub puddle_cooldown: f32,
    pub braking: bool,
    pub reversing: bool,
    pub lap: u8,
    pub sector_mask: u8,
    pub last_s: f32,
    pub progress_s: f32,
    pub held_item: Option<ItemKind>,
    pub finished: bool,
    pub finish_time: Option<f32>,
    pub is_local: bool,
    pub is_remote_human: bool,
}

impl Kart {
    pub fn new(
        kart_id: u32,
        name: String,
        character: CharacterId,
        is_local: bool,
        is_remote_human: bool,
    ) -> Self {
        Self {
            kart_id,
            name,
            character,
            speed: 0.0,
            yaw: 0.0,
            steer_visual: 0.0,
            wheel_spin: 0.0,
            drift_dir: 0.0,
            drift_charge: 0.0,
            boost_timer: 0.0,
            shield_timer: 0.0,
            spin_timer: 0.0,
            puddle_cooldown: 0.0,
            braking: false,
            reversing: false,
            lap: 1,
            sector_mask: 0b0001,
            last_s: 0.0,
            progress_s: 0.0,
            held_item: None,
            finished: false,
            finish_time: None,
            is_local,
            is_remote_human,
        }
    }
}

#[derive(Component)]
pub struct LocalPlayerKart;

#[derive(Component, Debug, Clone)]
pub struct RemotePlayerKart {
    pub player_id: u32,
    pub target_pos: Vec3,
    pub target_yaw: f32,
    pub target_speed: f32,
    pub initialized: bool,
}

#[derive(Component, Debug, Clone)]
pub struct AiKart {
    pub lane_offset: f32,
    pub skill: f32,
    pub lane_timer: f32,
}

#[derive(Component, Debug, Clone, Default)]
pub struct KartInput {
    pub throttle: f32,
    pub steer: f32,
    pub drift: bool,
    pub use_item: bool,
}

#[derive(Resource, Debug, Clone, Default)]
pub struct TouchInputState {
    pub left: bool,
    pub right: bool,
    pub gas: bool,
    pub brake: bool,
    pub drift: bool,
    pub use_item_pressed: bool,
}

#[derive(Component)]
pub struct RaceCamera;

#[derive(Debug, Clone)]
pub struct StandingEntry {
    pub position: usize,
    pub kart_id: u32,
    pub name: String,
    pub character: CharacterId,
    pub is_local: bool,
}

#[derive(Resource, Debug, Clone)]
pub struct RaceClock {
    pub countdown: f32,
    pub race_time: f32,
    pub started: bool,
    pub finished: bool,
    pub standings: Vec<StandingEntry>,
}

impl Default for RaceClock {
    fn default() -> Self {
        Self {
            countdown: 3.0,
            race_time: 0.0,
            started: false,
            finished: false,
            standings: Vec::new(),
        }
    }
}

pub struct KartPlugin;

impl Plugin for KartPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchInputState>()
            .init_resource::<RaceClock>()
            .init_resource::<VfxSharedAssets>()
            .add_systems(
                Startup,
                (init_kart_light_materials, init_vfx_assets),
            )
            .add_systems(
                Update,
                (
                    toggle_camera_view_input,
                    collect_local_input,
                    drive_ai_karts,
                    step_all_karts,
                    update_item_boxes_and_pickups,
                    handle_item_activation,
                    update_hazards_and_projectiles,
                    animate_kart_parts,
                    update_kart_vfx,
                    update_race_camera,
                )
                    .chain()
                    .run_if(in_state(AppState::Racing)),
            );
    }
}

pub fn init_kart_light_materials(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(KartLightMaterials {
        brake_off: materials.add(StandardMaterial {
            base_color: Color::srgb(0.38, 0.06, 0.06),
            perceptual_roughness: 0.4,
            ..default()
        }),
        brake_on: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.16, 0.12),
            emissive: LinearRgba::rgb(4.8, 0.24, 0.12),
            unlit: true,
            ..default()
        }),
        reverse_off: materials.add(StandardMaterial {
            base_color: Color::srgb(0.36, 0.38, 0.40),
            perceptual_roughness: 0.4,
            ..default()
        }),
        reverse_on: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.98, 0.92),
            emissive: LinearRgba::rgb(4.2, 4.1, 3.6),
            unlit: true,
            ..default()
        }),
    });
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_race_karts_and_items_for_track(
    commands: &mut Commands,
    settings: &RaceSettings,
    spline: &TrackSpline,
    custom: &CustomHumanConfig,
    face_store: &FaceTextureStore,
    lan: &LanSession,
    pbr: &PbrAssetStore,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    theme: CustomTrackTheme,
    weather: WeatherKind,
    spawn_camera: bool,
) {
    spawn_item_boxes(commands, meshes, materials, spline);

    if spawn_camera {
        let start_tf = spline.grid_transform(0);
        let cam_pos = start_tf.transform_point(Vec3::new(0.0, 3.2, 7.4));
        let mut cam = commands.spawn((
            RaceEntity,
            RaceCamera,
            Camera3d::default(),
            pbr.env_map_for(weather),
            weather_distance_fog(theme, weather),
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

    let mut slot = 0usize;

    if settings.is_lan_race && !lan.grid_players.is_empty() {
        for p in &lan.grid_players {
            let tf = spline.grid_transform(slot);
            let fwd = tf.forward().as_vec3();
            let yaw = (-fwd.x).atan2(-fwd.z);
            let is_local = p.player_id == lan.local_player_id;
            let tex = if is_local {
                face_store.local_texture.clone()
            } else {
                face_store
                    .remote_textures
                    .get(&p.player_id)
                    .cloned()
                    .unwrap_or_else(|| face_store.local_texture.clone())
            };

            let mut ec = commands.spawn((
                RaceEntity,
                Kart {
                    yaw,
                    ..Kart::new(p.player_id, p.name.clone(), p.character, is_local, !is_local)
                },
                KartInput::default(),
                tf,
                Visibility::default(),
            ));

            if is_local {
                ec.insert(LocalPlayerKart);
            } else {
                ec.insert(RemotePlayerKart {
                    player_id: p.player_id,
                    target_pos: tf.translation,
                    target_yaw: yaw,
                    target_speed: 0.0,
                    initialized: false,
                });
            }

            ec.with_children(|parent| {
                spawn_kart_visuals(
                    parent,
                    meshes,
                    materials,
                    asset_server,
                    Some(pbr),
                    settings.graphics_quality,
                    p.player_id,
                    p.character,
                    &p.custom,
                    tex,
                );
            });
            slot += 1;
        }
    } else {
        // Offline race: local player in slot 0 + AI opponents
        let tf0 = spline.grid_transform(0);
        let fwd0 = tf0.forward().as_vec3();
        let yaw0 = (-fwd0.x).atan2(-fwd0.z);

        let local_name = if settings.selected_character == CharacterId::CustomHuman {
            custom.name.clone()
        } else {
            settings.player_name.clone()
        };

        commands
            .spawn((
                RaceEntity,
                LocalPlayerKart,
                Kart {
                    yaw: yaw0,
                    ..Kart::new(0, local_name, settings.selected_character, true, false)
                },
                KartInput::default(),
                tf0,
                Visibility::default(),
            ))
            .with_children(|parent| {
                spawn_kart_visuals(
                    parent,
                    meshes,
                    materials,
                    asset_server,
                    Some(pbr),
                    settings.graphics_quality,
                    0,
                    settings.selected_character,
                    custom,
                    face_store.local_texture.clone(),
                );
            });
        slot = 1;
    }

    // Fill remaining slots up to total_karts with AI bots
    let ai_pool = [
        CharacterId::Tux,
        CharacterId::Wilber,
        CharacterId::Gnu,
        CharacterId::Konqi,
    ];
    let mut ai_idx = 0usize;
    while slot < settings.total_karts {
        let mut char_pick = ai_pool[ai_idx % ai_pool.len()];
        if slot == 1 && char_pick == settings.selected_character {
            ai_idx += 1;
            char_pick = ai_pool[ai_idx % ai_pool.len()];
        }
        let tf = spline.grid_transform(slot);
        let fwd = tf.forward().as_vec3();
        let yaw = (-fwd.x).atan2(-fwd.z);
        let kart_id = 100 + slot as u32;
        let lane_offset = ((slot as f32 % 3.0) - 1.0) * 2.2;
        let skill = 0.45 + (slot as f32 * 0.1) % 0.55;

        commands
            .spawn((
                RaceEntity,
                AiKart {
                    lane_offset,
                    skill,
                    lane_timer: slot as f32 * 1.1,
                },
                Kart {
                    yaw,
                    ..Kart::new(
                        kart_id,
                        format!("{} Bot", char_pick.label()),
                        char_pick,
                        false,
                        false,
                    )
                },
                KartInput::default(),
                tf,
                Visibility::default(),
            ))
            .with_children(|parent| {
                spawn_kart_visuals(
                    parent,
                    meshes,
                    materials,
                    asset_server,
                    Some(pbr),
                    settings.graphics_quality,
                    kart_id,
                    char_pick,
                    custom,
                    face_store.local_texture.clone(),
                );
            });

        slot += 1;
        ai_idx += 1;
    }
}
