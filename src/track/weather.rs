use bevy::pbr::CascadeShadowConfigBuilder;
use bevy::prelude::*;
use rand::seq::SliceRandom;
use rand::Rng;

use crate::kart::{Kart, LocalPlayerKart};
use crate::state::{GraphicsQuality, RaceEntity, RaceSettings, WeatherKind};
use crate::track::mesh::{HotAirBalloon, SolidObstacle};
use crate::track::osm_import::CustomTrackTheme;
use crate::track::pbr_assets::PbrAssetStore;
use crate::track::spline::TrackSpline;
use crate::track::ActiveTrack;

#[derive(Component, Debug, Clone, Copy)]
pub struct PuddleRipple {
    pub phase: f32,
    pub max_scale: f32,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct WaterSplashDroplet {
    pub velocity: Vec3,
    pub age: f32,
    pub max_age: f32,
}

#[derive(Component)]
pub struct SkyCloud {
    pub drift_vel: Vec2,
    pub center: Vec3,
    pub wrap_radius: f32,
}

#[derive(Component)]
pub struct WeatherParticle {
    pub velocity: Vec3,
    pub phase: f32,
    pub is_snow: bool,
}

#[derive(Component)]
pub struct RainPuddle {
    pub radius: f32,
}

#[derive(Component)]
pub struct StreetLamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChickenPlumage {
    Red,
    Yellow,
    Black,
    White,
}

impl ChickenPlumage {
    pub fn color(self) -> Color {
        match self {
            ChickenPlumage::Red => Color::srgb(0.84, 0.22, 0.14),
            ChickenPlumage::Yellow => Color::srgb(0.96, 0.78, 0.16),
            ChickenPlumage::Black => Color::srgb(0.11, 0.12, 0.14),
            ChickenPlumage::White => Color::srgb(0.96, 0.95, 0.91),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChickenColorScheme {
    pub body: ChickenPlumage,
    pub head: ChickenPlumage,
    pub wings_tail: ChickenPlumage,
}

impl ChickenColorScheme {
    pub fn distinct_count(self) -> usize {
        let mut uniq = [self.body; 3];
        let mut len = 1;
        for c in [self.head, self.wings_tail] {
            if !uniq[..len].contains(&c) {
                uniq[len] = c;
                len += 1;
            }
        }
        len
    }
}

fn random_solid_scheme(rng: &mut impl Rng) -> ChickenColorScheme {
    let col = if rng.gen_bool(0.5) {
        ChickenPlumage::Black
    } else {
        ChickenPlumage::White
    };
    ChickenColorScheme {
        body: col,
        head: col,
        wings_tail: col,
    }
}

fn random_combo_scheme(want_three: bool, rng: &mut impl Rng) -> ChickenColorScheme {
    let mut pool = [
        ChickenPlumage::Red,
        ChickenPlumage::Yellow,
        ChickenPlumage::Black,
        ChickenPlumage::White,
    ];
    pool.shuffle(rng);
    if want_three {
        ChickenColorScheme {
            body: pool[0],
            head: pool[1],
            wings_tail: pool[2],
        }
    } else {
        let (a, b) = (pool[0], pool[1]);
        match rng.gen_range(0..3) {
            0 => ChickenColorScheme {
                body: a,
                head: b,
                wings_tail: a,
            },
            1 => ChickenColorScheme {
                body: a,
                head: a,
                wings_tail: b,
            },
            _ => ChickenColorScheme {
                body: a,
                head: b,
                wings_tail: b,
            },
        }
    }
}

pub fn generate_chicken_color_schemes(
    count: usize,
    rng: &mut impl Rng,
) -> Vec<ChickenColorScheme> {
    if count == 0 {
        return Vec::new();
    }
    let mut schemes = Vec::with_capacity(count);
    if count >= 2 {
        schemes.push(random_solid_scheme(rng));
        schemes.push(random_combo_scheme(rng.gen_bool(0.5), rng));
    }
    while schemes.len() < count {
        let roll = rng.gen_range(0..100);
        if roll < 30 {
            schemes.push(random_solid_scheme(rng));
        } else if roll < 65 {
            schemes.push(random_combo_scheme(false, rng));
        } else {
            schemes.push(random_combo_scheme(true, rng));
        }
    }
    schemes.shuffle(rng);
    schemes
}

#[derive(Component)]
pub struct CrossingChicken {
    pub s: f32,
    pub lateral: f32,
    pub dir: f32,
    pub max_lat: f32,
    pub speed: f32,
    pub phase: f32,
    pub waiting_timer: f32,
    pub hit_cooldown: f32,
}

pub fn apply_weather_lighting(
    commands: &mut Commands,
    clear_color: Option<&mut ClearColor>,
    theme: CustomTrackTheme,
    weather: WeatherKind,
    quality: GraphicsQuality,
) {
    let (sky_col, sun_col, sun_lux, amb_col, amb_lux) = match weather {
        WeatherKind::Clear => match theme {
            CustomTrackTheme::Meadow => (
                Color::srgb(0.46, 0.72, 0.94),
                Color::srgb(1.0, 0.96, 0.88),
                12_500.0,
                Color::srgb(0.68, 0.80, 0.96),
                440.0,
            ),
            CustomTrackTheme::Canyon => (
                Color::srgb(0.55, 0.74, 0.92),
                Color::srgb(1.0, 0.90, 0.76),
                14_500.0,
                Color::srgb(0.92, 0.78, 0.64),
                440.0,
            ),
            CustomTrackTheme::CityAsphalt => (
                Color::srgb(0.48, 0.70, 0.92),
                Color::srgb(1.0, 0.97, 0.92),
                13_000.0,
                Color::srgb(0.74, 0.80, 0.90),
                440.0,
            ),
        },
        WeatherKind::Rain => (
            Color::srgb(0.14, 0.17, 0.23),
            Color::srgb(0.62, 0.72, 0.88),
            3_600.0,
            Color::srgb(0.28, 0.34, 0.44),
            160.0,
        ),
        WeatherKind::Snow => (
            Color::srgb(0.68, 0.75, 0.84),
            Color::srgb(0.92, 0.96, 1.0),
            9_200.0,
            Color::srgb(0.80, 0.86, 0.94),
            480.0,
        ),
    };

    if let Some(cc) = clear_color {
        cc.0 = sky_col;
    }

    let (sun_scale, amb_scale) = if cfg!(target_os = "android") {
        // Without tonemapping on Android, high PBR lux values clip asphalt/grass to white
        (0.24, 0.45)
    } else {
        (1.0, 1.0)
    };

    commands.insert_resource(AmbientLight {
        color: amb_col,
        brightness: amb_lux * amb_scale,
        ..default()
    });

    let shadows = !cfg!(target_os = "android")
        && weather != WeatherKind::Rain
        && quality != GraphicsQuality::Low;
    let mut sun = commands.spawn((
        RaceEntity,
        DirectionalLight {
            color: sun_col,
            illuminance: sun_lux * sun_scale,
            shadows_enabled: shadows,
            ..default()
        },
        Transform::from_xyz(60.0, 120.0, 40.0).looking_at(Vec3::new(80.0, 0.0, 0.0), Vec3::Y),
    ));
    #[cfg(not(target_os = "android"))]
    if shadows {
        let csm = match quality {
            GraphicsQuality::High => CascadeShadowConfigBuilder {
                num_cascades: 4,
                minimum_distance: 0.5,
                first_cascade_far_bound: 14.0,
                maximum_distance: 150.0,
                overlap_proportion: 0.25,
            }
            .build(),
            GraphicsQuality::Medium => CascadeShadowConfigBuilder {
                num_cascades: 2,
                minimum_distance: 0.5,
                first_cascade_far_bound: 18.0,
                maximum_distance: 95.0,
                overlap_proportion: 0.2,
            }
            .build(),
            GraphicsQuality::Low => unreachable!(),
        };
        sun.insert(csm);
    }
    #[cfg(target_os = "android")]
    let _ = &mut sun;
}

pub fn weather_distance_fog(theme: CustomTrackTheme, weather: WeatherKind) -> DistanceFog {
    match weather {
        WeatherKind::Clear => {
            let color = match theme {
                CustomTrackTheme::Meadow => Color::srgba(0.66, 0.82, 0.96, 1.0),
                CustomTrackTheme::Canyon => Color::srgba(0.84, 0.72, 0.58, 1.0),
                CustomTrackTheme::CityAsphalt => Color::srgba(0.68, 0.79, 0.92, 1.0),
            };
            DistanceFog {
                color,
                falloff: FogFalloff::Linear {
                    start: 92.0,
                    end: 380.0,
                },
                ..default()
            }
        }
        WeatherKind::Rain => DistanceFog {
            color: Color::srgba(0.18, 0.22, 0.29, 1.0),
            falloff: FogFalloff::Linear {
                start: 38.0,
                end: 190.0,
            },
            ..default()
        },
        WeatherKind::Snow => DistanceFog {
            color: Color::srgba(0.76, 0.82, 0.90, 1.0),
            falloff: FogFalloff::Linear {
                start: 46.0,
                end: 230.0,
            },
            ..default()
        },
    }
}

pub fn spawn_weather_and_hazards(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pbr: &PbrAssetStore,
    spline: &TrackSpline,
    weather: WeatherKind,
    quality: GraphicsQuality,
) {
    let mut rng = rand::thread_rng();
    let start_pos = spline.sample_at_distance(0.0).pos;

    // 1. Sky Clouds (thin translucent wisps on Clear; dark storm clouds on Rain; overcast on Snow)
    let (base_clouds, cloud_color, min_y, max_y, thickness) = match weather {
        WeatherKind::Clear => (16usize, Color::srgba(1.0, 1.0, 1.0, 0.44), 36.0f32, 58.0f32, 0.95f32),
        WeatherKind::Rain => (20usize, Color::srgba(0.16, 0.19, 0.25, 0.90), 24.0f32, 38.0f32, 2.8f32),
        WeatherKind::Snow => (16usize, Color::srgba(0.85, 0.89, 0.94, 0.74), 30.0f32, 46.0f32, 1.9f32),
    };
    let cloud_count = match quality {
        GraphicsQuality::Low => (base_clouds / 2).max(8),
        GraphicsQuality::Medium => ((base_clouds * 3) / 4).max(10),
        GraphicsQuality::High => base_clouds,
    };
    let cloud_mat = materials.add(StandardMaterial {
        base_color: cloud_color,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let slab_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    for i in 0..cloud_count {
        let s = spline.total_length * (i as f32 / cloud_count as f32);
        let samp = spline.sample_at_distance(s);
        let spread_lat = rng.gen_range(-85.0..85.0);
        let h = rng.gen_range(min_y..max_y);
        let pos = samp.pos + samp.right * spread_lat + Vec3::Y * h;
        let w = rng.gen_range(16.0..34.0);
        let l = rng.gen_range(9.0..18.0);
        let rot = Quat::from_rotation_y(rng.gen_range(-0.4..0.4));

        commands
            .spawn((
                RaceEntity,
                SkyCloud {
                    drift_vel: Vec2::new(rng.gen_range(1.2..2.8), rng.gen_range(-0.6..0.6)),
                    center: pos,
                    wrap_radius: 110.0,
                },
                Transform::from_translation(pos).with_rotation(rot),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(slab_mesh.clone()),
                    MeshMaterial3d(cloud_mat.clone()),
                    Transform::from_scale(Vec3::new(w, thickness, l)),
                ));
                p.spawn((
                    Mesh3d(slab_mesh.clone()),
                    MeshMaterial3d(cloud_mat.clone()),
                    Transform::from_xyz(w * 0.24, thickness * 0.42, l * 0.14)
                        .with_scale(Vec3::new(w * 0.62, thickness * 0.72, l * 0.68)),
                ));
            });
    }

    // 2. Precipitation particles (Raindrops / Snowflakes) - scaled cleanly by GraphicsQuality
    let precip_count = match (cfg!(target_os = "android"), quality) {
        (true, _) | (false, GraphicsQuality::Low) => 48,
        (false, GraphicsQuality::Medium) => 75,
        (false, GraphicsQuality::High) => 110,
    };
    match weather {
        WeatherKind::Rain => {
            let rain_mesh = meshes.add(Cuboid::new(0.038, 1.15, 0.038));
            let rain_mat = materials.add(StandardMaterial {
                base_color: Color::srgba(0.70, 0.84, 0.98, 0.56),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            });
            for i in 0..precip_count {
                let offset = Vec3::new(
                    rng.gen_range(-34.0..34.0),
                    rng.gen_range(0.0..24.0),
                    rng.gen_range(-34.0..34.0),
                );
                commands.spawn((
                    RaceEntity,
                    WeatherParticle {
                        velocity: Vec3::new(-2.2, -32.0, 0.8),
                        phase: i as f32 * 0.37,
                        is_snow: false,
                    },
                    Mesh3d(rain_mesh.clone()),
                    MeshMaterial3d(rain_mat.clone()),
                    Transform::from_translation(start_pos + offset),
                ));
            }
        }
        WeatherKind::Snow => {
            let snow_mesh = meshes.add(Sphere::new(0.11));
            let snow_mat = materials.add(StandardMaterial {
                base_color: Color::srgba(0.96, 0.98, 1.0, 0.92),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            });
            for i in 0..precip_count {
                let offset = Vec3::new(
                    rng.gen_range(-34.0..34.0),
                    rng.gen_range(0.0..24.0),
                    rng.gen_range(-34.0..34.0),
                );
                commands.spawn((
                    RaceEntity,
                    WeatherParticle {
                        velocity: Vec3::new(0.6, -5.2, -0.4),
                        phase: i as f32 * 0.53,
                        is_snow: true,
                    },
                    Mesh3d(snow_mesh.clone()),
                    MeshMaterial3d(snow_mat.clone()),
                    Transform::from_translation(start_pos + offset),
                ));
            }
        }
        WeatherKind::Clear => {}
    }

    // 3. Rain Puddles (reflective surface + concentric animated ripples) + Roadside Streetlamps
    if weather == WeatherKind::Rain {
        let puddle_mesh = meshes.add(Cylinder::new(1.0, 0.03));
        let puddle_mat = materials.add(StandardMaterial {
            base_color: Color::srgba(0.10, 0.24, 0.42, 0.82),
            alpha_mode: AlphaMode::Blend,
            metallic: 0.86,
            perceptual_roughness: 0.04,
            clearcoat: 1.0,
            clearcoat_perceptual_roughness: 0.02,
            ..default()
        });
        let rim_mat = materials.add(StandardMaterial {
            base_color: Color::srgba(0.32, 0.52, 0.72, 0.45),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        let ripple_mesh = meshes.add(Plane3d::default().mesh().size(1.0, 1.0));
        let ripple_mat = materials.add(StandardMaterial {
            base_color: Color::srgba(0.86, 0.95, 1.0, 0.72),
            base_color_texture: Some(pbr.water_ripple.clone()),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });

        for (idx, frac) in [0.11f32, 0.20, 0.30, 0.43, 0.55, 0.65, 0.77, 0.88, 0.94]
            .iter()
            .enumerate()
        {
            let samp = spline.sample_at_distance(spline.total_length * *frac);
            let max_lat = (samp.road_width * 0.34).max(1.2);
            let lat = if idx % 2 == 0 { max_lat * 0.6 } else { -max_lat * 0.6 };
            let radius = 2.3 + (idx % 3) as f32 * 0.35;
            let pos = samp.pos + samp.right * lat + samp.up * 0.04;
            let rot = Quat::from_mat3(&Mat3::from_cols(samp.right, samp.up, -samp.forward));

            commands
                .spawn((
                    RaceEntity,
                    RainPuddle { radius },
                    Transform::from_translation(pos).with_rotation(rot),
                    Visibility::Visible,
                ))
                .with_children(|p| {
                    p.spawn((
                        Mesh3d(puddle_mesh.clone()),
                        MeshMaterial3d(puddle_mat.clone()),
                        Transform::from_scale(Vec3::new(radius, 1.0, radius * 1.15)),
                    ));
                    p.spawn((
                        Mesh3d(puddle_mesh.clone()),
                        MeshMaterial3d(rim_mat.clone()),
                        Transform::from_xyz(0.0, 0.008, 0.0)
                            .with_scale(Vec3::new(radius * 0.72, 1.0, radius * 0.84)),
                    ));
                    for r_idx in 0..2 {
                        p.spawn((
                            PuddleRipple {
                                phase: idx as f32 * 0.37 + r_idx as f32 * 0.5,
                                max_scale: radius * 1.75,
                            },
                            Mesh3d(ripple_mesh.clone()),
                            MeshMaterial3d(ripple_mat.clone()),
                            Transform::from_xyz(0.0, 0.024 + r_idx as f32 * 0.003, 0.0)
                                .with_scale(Vec3::splat(radius)),
                        ));
                    }
                });
        }

        // Roadside Streetlamps illuminating the rainy track
        let pole_mesh = meshes.add(Cylinder::new(0.11, 5.8));
        let arm_mesh = meshes.add(Cuboid::new(2.2, 0.12, 0.12));
        let head_mesh = meshes.add(Cuboid::new(0.55, 0.16, 0.34));
        let pole_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.20, 0.24),
            metallic: 0.65,
            perceptual_roughness: 0.4,
            ..default()
        });
        let bulb_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.94, 0.74),
            emissive: LinearRgba::rgb(6.0, 4.5, 1.8),
            unlit: true,
            ..default()
        });

        let lamp_count = 18usize;
        for idx in 0..lamp_count {
            let s = spline.total_length * (idx as f32 / lamp_count as f32);
            let samp = spline.sample_at_distance(s);
            let side = if idx % 2 == 0 { 1.0f32 } else { -1.0f32 };
            let offset = samp.road_width * 0.5 + 2.3;
            let base_pos = samp.pos + samp.right * (side * offset);
            let mut look = samp.right * (-side);
            look.y = 0.0;
            let yaw = (-look.z).atan2(look.x);

            commands
                .spawn((
                    RaceEntity,
                    StreetLamp,
                    SolidObstacle::Cylinder {
                        center: Vec2::new(base_pos.x, base_pos.z),
                        radius: 0.35,
                    },
                    Transform::from_translation(base_pos).with_rotation(Quat::from_rotation_y(yaw)),
                    Visibility::Visible,
                ))
                .with_children(|p| {
                    p.spawn((
                        Mesh3d(pole_mesh.clone()),
                        MeshMaterial3d(pole_mat.clone()),
                        Transform::from_xyz(0.0, 2.9, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(arm_mesh.clone()),
                        MeshMaterial3d(pole_mat.clone()),
                        Transform::from_xyz(1.05, 5.75, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(head_mesh.clone()),
                        MeshMaterial3d(bulb_mat.clone()),
                        Transform::from_xyz(2.05, 5.62, 0.0),
                    ));
                    let light_step = if cfg!(target_os = "android") || quality == GraphicsQuality::Low {
                        3
                    } else if quality == GraphicsQuality::Medium {
                        2
                    } else {
                        1
                    };
                    if idx % light_step == 0 {
                        p.spawn((
                            PointLight {
                                color: Color::srgb(1.0, 0.86, 0.56),
                                intensity: 260_000.0,
                                range: 29.0,
                                shadows_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(2.05, 5.2, 0.0),
                        ));
                    }
                });
        }
    }

    // 4. Crossing Chickens hazard along the track
    let chicken_body = meshes.add(Sphere::new(0.42));
    let chicken_head = meshes.add(Sphere::new(0.24));
    let comb_mesh = meshes.add(Cuboid::new(0.08, 0.14, 0.20));
    let beak_mesh = meshes.add(Cone::new(0.07, 0.16));
    let wing_mesh = meshes.add(Cuboid::new(0.10, 0.26, 0.42));
    let leg_mesh = meshes.add(Cylinder::new(0.035, 0.24));

    let mat_red = materials.add(StandardMaterial {
        base_color: ChickenPlumage::Red.color(),
        perceptual_roughness: 0.72,
        ..default()
    });
    let mat_yellow = materials.add(StandardMaterial {
        base_color: ChickenPlumage::Yellow.color(),
        perceptual_roughness: 0.72,
        ..default()
    });
    let mat_black = materials.add(StandardMaterial {
        base_color: ChickenPlumage::Black.color(),
        perceptual_roughness: 0.76,
        ..default()
    });
    let mat_white = materials.add(StandardMaterial {
        base_color: ChickenPlumage::White.color(),
        perceptual_roughness: 0.75,
        ..default()
    });
    let plumage_mat = |p: ChickenPlumage| -> Handle<StandardMaterial> {
        match p {
            ChickenPlumage::Red => mat_red.clone(),
            ChickenPlumage::Yellow => mat_yellow.clone(),
            ChickenPlumage::Black => mat_black.clone(),
            ChickenPlumage::White => mat_white.clone(),
        }
    };
    let comb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.14, 0.16),
        ..default()
    });
    let beak_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.62, 0.10),
        ..default()
    });

    let fracs = [0.17f32, 0.34, 0.51, 0.68, 0.85];
    let chicken_schemes = generate_chicken_color_schemes(fracs.len(), &mut rng);

    for (idx, frac) in fracs.iter().enumerate() {
        let scheme = chicken_schemes[idx];
        let body_mat = plumage_mat(scheme.body);
        let head_mat = plumage_mat(scheme.head);
        let wing_mat = plumage_mat(scheme.wings_tail);

        let s = spline.total_length * *frac;
        let samp = spline.sample_at_distance(s);
        let max_lat = samp.road_width * 0.5 + 1.4;
        let start_side = if idx % 2 == 0 { -1.0f32 } else { 1.0f32 };
        let lat = start_side * max_lat;
        let dir = -start_side;
        let pos = samp.pos + samp.right * lat + samp.up * 0.35;

        commands
            .spawn((
                RaceEntity,
                CrossingChicken {
                    s,
                    lateral: lat,
                    dir,
                    max_lat,
                    speed: 5.2 + (idx % 3) as f32 * 0.9,
                    phase: idx as f32 * 1.2,
                    waiting_timer: 0.0,
                    hit_cooldown: 0.0,
                },
                Transform::from_translation(pos),
                Visibility::Visible,
            ))
            .with_children(|p| {
                // Body
                p.spawn((
                    Mesh3d(chicken_body.clone()),
                    MeshMaterial3d(body_mat),
                    Transform::from_xyz(0.0, 0.34, 0.0).with_scale(Vec3::new(0.85, 0.85, 1.15)),
                ));
                // Tail feathers (-Z local is forward, so tail is +Z)
                p.spawn((
                    Mesh3d(wing_mesh.clone()),
                    MeshMaterial3d(wing_mat.clone()),
                    Transform::from_xyz(0.0, 0.56, 0.40)
                        .with_rotation(Quat::from_rotation_x(-0.65)),
                ));
                // Head
                p.spawn((
                    Mesh3d(chicken_head.clone()),
                    MeshMaterial3d(head_mat),
                    Transform::from_xyz(0.0, 0.72, -0.34),
                ));
                // Red comb + wattle
                p.spawn((
                    Mesh3d(comb_mesh.clone()),
                    MeshMaterial3d(comb_mat.clone()),
                    Transform::from_xyz(0.0, 0.95, -0.34),
                ));
                p.spawn((
                    Mesh3d(comb_mesh.clone()),
                    MeshMaterial3d(comb_mat.clone()),
                    Transform::from_xyz(0.0, 0.58, -0.48).with_scale(Vec3::splat(0.65)),
                ));
                // Orange beak pointing -Z
                p.spawn((
                    Mesh3d(beak_mesh.clone()),
                    MeshMaterial3d(beak_mat.clone()),
                    Transform::from_xyz(0.0, 0.70, -0.60)
                        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
                ));
                // Left/Right wings & legs
                for side in [-1.0f32, 1.0f32] {
                    p.spawn((
                        Mesh3d(wing_mesh.clone()),
                        MeshMaterial3d(wing_mat.clone()),
                        Transform::from_xyz(side * 0.36, 0.38, 0.04)
                            .with_rotation(Quat::from_rotation_z(side * 0.22)),
                    ));
                    p.spawn((
                        Mesh3d(leg_mesh.clone()),
                        MeshMaterial3d(beak_mat.clone()),
                        Transform::from_xyz(side * 0.14, 0.12, 0.0),
                    ));
                }
            });
    }
}

#[allow(clippy::type_complexity)]
pub fn animate_weather_effects(
    time: Res<Time>,
    local_q: Query<&Transform, With<LocalPlayerKart>>,
    mut clouds: Query<
        (&SkyCloud, &mut Transform),
        (
            Without<LocalPlayerKart>,
            Without<WeatherParticle>,
            Without<PuddleRipple>,
            Without<HotAirBalloon>,
        ),
    >,
    mut particles: Query<
        (&WeatherParticle, &mut Transform),
        (
            Without<LocalPlayerKart>,
            Without<SkyCloud>,
            Without<PuddleRipple>,
            Without<HotAirBalloon>,
        ),
    >,
    mut ripples: Query<
        (&mut PuddleRipple, &mut Transform),
        (
            Without<LocalPlayerKart>,
            Without<SkyCloud>,
            Without<WeatherParticle>,
            Without<HotAirBalloon>,
        ),
    >,
    mut balloons: Query<
        (&HotAirBalloon, &mut Transform),
        (
            Without<LocalPlayerKart>,
            Without<SkyCloud>,
            Without<WeatherParticle>,
            Without<PuddleRipple>,
        ),
    >,
) {
    let dt = time.delta_secs().clamp(0.0, 0.05);
    let elapsed = time.elapsed_secs();
    let center = local_q
        .single()
        .map(|tf| tf.translation)
        .unwrap_or(Vec3::ZERO);

    for (mut ripple, mut tf) in &mut ripples {
        ripple.phase = (ripple.phase + dt * 0.85) % 1.0;
        let sc = (0.35 + ripple.phase * 0.85) * ripple.max_scale;
        tf.scale = Vec3::new(sc, 1.0, sc);
    }

    for (balloon, mut tf) in &mut balloons {
        tf.translation.y = balloon.base_pos.y + (elapsed * 0.75 + balloon.phase).sin() * 2.2;
        tf.translation.x = balloon.base_pos.x + (elapsed * 0.25 + balloon.phase).cos() * 3.0;
        tf.rotate_y(dt * 0.14);
    }

    for (cloud, mut tf) in &mut clouds {
        tf.translation.x += cloud.drift_vel.x * dt;
        tf.translation.z += cloud.drift_vel.y * dt;
        if tf.translation.x - cloud.center.x > cloud.wrap_radius {
            tf.translation.x -= cloud.wrap_radius * 2.0;
        } else if tf.translation.x - cloud.center.x < -cloud.wrap_radius {
            tf.translation.x += cloud.wrap_radius * 2.0;
        }
        if tf.translation.z - cloud.center.z > cloud.wrap_radius {
            tf.translation.z -= cloud.wrap_radius * 2.0;
        } else if tf.translation.z - cloud.center.z < -cloud.wrap_radius {
            tf.translation.z += cloud.wrap_radius * 2.0;
        }
    }

    for (p, mut tf) in &mut particles {
        tf.translation += p.velocity * dt;
        if p.is_snow {
            tf.translation.x += (elapsed * 1.6 + p.phase).sin() * dt * 1.8;
            tf.translation.z += (elapsed * 1.2 + p.phase * 1.3).cos() * dt * 1.4;
        }

        // Keep precipitation box centered around local player
        let box_half = 34.0;
        if tf.translation.x - center.x > box_half {
            tf.translation.x -= box_half * 2.0;
        } else if tf.translation.x - center.x < -box_half {
            tf.translation.x += box_half * 2.0;
        }
        if tf.translation.z - center.z > box_half {
            tf.translation.z -= box_half * 2.0;
        } else if tf.translation.z - center.z < -box_half {
            tf.translation.z += box_half * 2.0;
        }
        if tf.translation.y < center.y - 1.5 {
            tf.translation.y = center.y + 22.0 + (p.phase % 4.0);
        }
    }
}

pub fn advance_chicken_step(
    lateral: &mut f32,
    dir: &mut f32,
    waiting_timer: &mut f32,
    max_lat: f32,
    speed: f32,
    dt: f32,
) {
    if *waiting_timer > 0.0 {
        *waiting_timer = (*waiting_timer - dt).max(0.0);
        return;
    }
    *lateral += *dir * speed * dt;
    if *lateral >= max_lat {
        *lateral = max_lat;
        *dir = -1.0;
        *waiting_timer = 1.6;
    } else if *lateral <= -max_lat {
        *lateral = -max_lat;
        *dir = 1.0;
        *waiting_timer = 1.6;
    }
}

#[allow(clippy::type_complexity)]
pub fn update_puddles_and_chickens(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<RaceSettings>,
    active_track: Res<ActiveTrack>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    puddles: Query<
        (&RainPuddle, &Transform),
        (
            Without<CrossingChicken>,
            Without<Kart>,
            Without<WaterSplashDroplet>,
        ),
    >,
    mut chickens: Query<
        (&mut CrossingChicken, &mut Transform),
        (
            Without<RainPuddle>,
            Without<Kart>,
            Without<WaterSplashDroplet>,
        ),
    >,
    mut karts: Query<
        (&mut Kart, &Transform),
        (
            Without<RainPuddle>,
            Without<CrossingChicken>,
            Without<WaterSplashDroplet>,
        ),
    >,
    mut splashes: Query<
        (Entity, &mut WaterSplashDroplet, &mut Transform),
        (
            Without<RainPuddle>,
            Without<CrossingChicken>,
            Without<Kart>,
        ),
    >,
) {
    let dt = time.delta_secs().clamp(0.0, 0.05);

    // 0. Animate & expire active water splash spray droplets
    let mut active_splashes = 0usize;
    for (ent, mut drop, mut tf) in &mut splashes {
        drop.age += dt;
        if drop.age >= drop.max_age {
            commands.entity(ent).despawn();
            continue;
        }
        active_splashes += 1;
        drop.velocity.y -= 15.5 * dt;
        tf.translation += drop.velocity * dt;
        let shrink = (1.0 - drop.age / drop.max_age).max(0.15);
        tf.scale = Vec3::splat(shrink);
    }

    let max_splashes = match (cfg!(target_os = "android"), settings.graphics_quality) {
        (true, _) | (false, GraphicsQuality::Low) => 28usize,
        (false, GraphicsQuality::Medium) => 52usize,
        (false, GraphicsQuality::High) => 90usize,
    };
    let mut rng = rand::thread_rng();
    let mut splash_mesh: Option<Handle<Mesh>> = None;
    let mut splash_mat: Option<Handle<StandardMaterial>> = None;

    // 1. Wet road puddle slip + tire splash spray bursts
    for (puddle, p_tf) in &puddles {
        for (mut kart, k_tf) in &mut karts {
            if kart.speed.abs() < 6.0 {
                continue;
            }
            let diff = k_tf.translation - p_tf.translation;
            let flat_dist = Vec2::new(diff.x, diff.z).length();
            if flat_dist < puddle.radius + 0.55 && diff.y.abs() < 2.2 {
                // Spawn water splash spray behind rear tires while rolling through puddle
                if active_splashes < max_splashes {
                    let mesh_h = splash_mesh
                        .get_or_insert_with(|| meshes.add(Sphere::new(0.11)))
                        .clone();
                    let mat_h = splash_mat
                        .get_or_insert_with(|| {
                            materials.add(StandardMaterial {
                                base_color: Color::srgba(0.84, 0.95, 1.0, 0.84),
                                alpha_mode: AlphaMode::Blend,
                                unlit: true,
                                ..default()
                            })
                        })
                        .clone();
                    let count = if cfg!(target_os = "android") { 2 } else { 4 };
                    for _ in 0..count {
                        if active_splashes >= max_splashes {
                            break;
                        }
                        let side_off = rng.gen_range(-0.95..0.95);
                        let spawn_pos = k_tf.transform_point(Vec3::new(side_off, 0.22, 0.88));
                        let spray_vel = k_tf.rotation
                            * Vec3::new(
                                side_off * rng.gen_range(2.2..4.4),
                                rng.gen_range(3.6..6.8),
                                rng.gen_range(2.5..6.0),
                            );
                        commands.spawn((
                            RaceEntity,
                            WaterSplashDroplet {
                                velocity: spray_vel,
                                age: 0.0,
                                max_age: rng.gen_range(0.32..0.52),
                            },
                            Mesh3d(mesh_h.clone()),
                            MeshMaterial3d(mat_h.clone()),
                            Transform::from_translation(spawn_pos),
                        ));
                        active_splashes += 1;
                    }
                }

                if kart.puddle_cooldown <= 0.0 && kart.speed.abs() >= 8.0 {
                    kart.puddle_cooldown = 1.8;
                    if kart.shield_timer > 0.0 {
                        kart.shield_timer = 0.0;
                    } else {
                        kart.spin_timer = kart.spin_timer.max(0.60);
                        kart.speed *= 0.82;
                    }
                }
            }
        }
    }

    // 2. Crossing chickens AI & kart collision
    for (mut chicken, mut c_tf) in &mut chickens {
        chicken.hit_cooldown = (chicken.hit_cooldown - dt).max(0.0);
        chicken.phase += dt * 11.0;

        let mut nearby_kart = false;
        for (_, k_tf) in &karts {
            if k_tf.translation.distance(c_tf.translation) < 58.0 {
                nearby_kart = true;
                break;
            }
        }

        if nearby_kart || chicken.lateral.abs() < chicken.max_lat * 0.92 {
            let c = &mut *chicken;
            advance_chicken_step(
                &mut c.lateral,
                &mut c.dir,
                &mut c.waiting_timer,
                c.max_lat,
                c.speed,
                dt,
            );
        }

        let samp = active_track.spline.sample_at_distance(chicken.s);
        let bob = if chicken.waiting_timer <= 0.0 {
            chicken.phase.sin().abs() * 0.14
        } else {
            0.0
        };
        c_tf.translation = samp.pos + samp.right * chicken.lateral + samp.up * (0.04 + bob);

        let face_dir = (samp.right * chicken.dir).normalize_or(Vec3::X);
        let rot = Quat::from_rotation_y((-face_dir.x).atan2(-face_dir.z));
        c_tf.rotation = rot;

        if chicken.hit_cooldown <= 0.0 {
            for (mut kart, k_tf) in &mut karts {
                if k_tf.translation.distance(c_tf.translation) < 1.85 {
                    chicken.hit_cooldown = 2.4;
                    if kart.shield_timer > 0.0 {
                        kart.shield_timer = 0.0;
                    } else {
                        kart.spin_timer = kart.spin_timer.max(0.85);
                        kart.speed *= 0.65;
                    }
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_kind_random_produces_valid_variants() {
        for _ in 0..30 {
            let w = WeatherKind::random();
            assert!(matches!(
                w,
                WeatherKind::Clear | WeatherKind::Rain | WeatherKind::Snow
            ));
        }
    }

    #[test]
    fn crossing_chicken_stays_within_verge_bounds() {
        let max_lat = 8.4;
        let mut lat = -8.4;
        let mut dir = 1.0;
        let mut wait = 0.0;

        for _ in 0..400 {
            advance_chicken_step(&mut lat, &mut dir, &mut wait, max_lat, 5.5, 0.05);
            assert!(lat >= -max_lat - 0.001 && lat <= max_lat + 0.001);
        }
    }

    #[test]
    fn chicken_color_schemes_follow_solid_and_combo_rules() {
        let mut rng = rand::thread_rng();
        for _ in 0..100 {
            let flock = generate_chicken_color_schemes(5, &mut rng);
            assert_eq!(flock.len(), 5);
            let mut has_solid = false;
            let mut has_combo = false;
            for scheme in &flock {
                let d = scheme.distinct_count();
                if d == 1 {
                    has_solid = true;
                    assert!(
                        matches!(scheme.body, ChickenPlumage::Black | ChickenPlumage::White),
                        "1-color chicken must be Black or White, got {:?}",
                        scheme.body
                    );
                } else {
                    has_combo = true;
                    assert!(d == 2 || d == 3);
                }
            }
            assert!(has_solid, "flock should contain at least one solid black/white chicken");
            assert!(has_combo, "flock should contain at least one 2- or 3-color combo chicken");
        }
    }
}
