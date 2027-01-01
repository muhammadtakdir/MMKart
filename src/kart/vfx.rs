use bevy::prelude::*;
use rand::Rng;

use crate::character::models::{ExhaustFlame, HeatHazeShimmer};
use crate::kart::{Kart, RaceCamera};
use crate::state::{GraphicsQuality, RaceEntity, RaceSettings};
use crate::track::pbr_assets::PbrAssetStore;

#[derive(Component, Debug, Clone, Copy)]
pub struct TireSmokePuff {
    pub velocity: Vec3,
    pub age: f32,
    pub max_age: f32,
    pub start_scale: f32,
    pub end_scale: f32,
    pub spin: f32,
    pub spin_rate: f32,
}

#[derive(Resource, Default)]
pub struct VfxSharedAssets {
    pub quad_mesh: Handle<Mesh>,
    pub smoke_mats: Vec<Handle<StandardMaterial>>,
    pub spawn_accum: f32,
}

pub fn init_vfx_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    pbr: Res<PbrAssetStore>,
) {
    let quad_mesh = meshes.add(Rectangle::new(1.0, 1.0));
    let mut smoke_mats = Vec::with_capacity(4);
    for alpha in [0.68_f32, 0.48, 0.30, 0.14] {
        smoke_mats.push(materials.add(StandardMaterial {
            base_color: Color::srgba(0.95, 0.96, 0.98, alpha),
            base_color_texture: Some(pbr.smoke_puff.clone()),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.95,
            ..default()
        }));
    }

    commands.insert_resource(VfxSharedAssets {
        quad_mesh,
        smoke_mats,
        spawn_accum: 0.0,
    });
}

#[inline]
pub fn smoke_material_stage(age: f32, max_age: f32, stage_count: usize) -> usize {
    if stage_count == 0 || max_age <= 0.0 {
        return 0;
    }
    let frac = (age / max_age).clamp(0.0, 0.999);
    ((frac * stage_count as f32) as usize).min(stage_count - 1)
}

#[allow(clippy::type_complexity)]
pub fn update_kart_vfx(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<RaceSettings>,
    mut vfx: ResMut<VfxSharedAssets>,
    cam_q: Query<&Transform, (With<RaceCamera>, Without<TireSmokePuff>, Without<Kart>)>,
    karts: Query<(&Kart, &Transform, &Children), (Without<TireSmokePuff>, Without<RaceCamera>)>,
    mut flames: Query<
        (&ExhaustFlame, &mut Transform, &mut Visibility),
        (
            Without<Kart>,
            Without<TireSmokePuff>,
            Without<RaceCamera>,
            Without<HeatHazeShimmer>,
        ),
    >,
    mut hazes: Query<
        (&HeatHazeShimmer, &mut Transform, &mut Visibility),
        (
            Without<Kart>,
            Without<TireSmokePuff>,
            Without<RaceCamera>,
            Without<ExhaustFlame>,
        ),
    >,
    mut puffs: Query<
        (
            Entity,
            &mut TireSmokePuff,
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (
            Without<Kart>,
            Without<RaceCamera>,
            Without<ExhaustFlame>,
            Without<HeatHazeShimmer>,
        ),
    >,
) {
    let dt = time.delta_secs().clamp(0.0, 0.05);
    let elapsed = time.elapsed_secs();
    let cam_pos = cam_q.single().map(|t| t.translation).unwrap_or(Vec3::ZERO);

    // 1. Update & billboard existing volumetric tire smoke puffs
    let mut active_puffs = 0usize;
    let stage_count = vfx.smoke_mats.len();
    for (ent, mut puff, mut tf, mut mat) in &mut puffs {
        puff.age += dt;
        if puff.age >= puff.max_age {
            commands.entity(ent).despawn();
            continue;
        }
        active_puffs += 1;

        let t = (puff.age / puff.max_age).clamp(0.0, 1.0);
        puff.velocity *= (1.0 - 2.4 * dt).max(0.0);
        puff.velocity.y += 1.45 * dt;
        tf.translation += puff.velocity * dt;

        let sc = puff.start_scale + (puff.end_scale - puff.start_scale) * t.powf(0.65);
        tf.scale = Vec3::splat(sc);

        puff.spin += puff.spin_rate * dt;
        let to_cam = (cam_pos - tf.translation).normalize_or(Vec3::Z);
        let billboard = Transform::from_translation(tf.translation)
            .looking_to(-to_cam, Vec3::Y)
            .rotation;
        tf.rotation = billboard * Quat::from_rotation_z(puff.spin);

        if stage_count > 0 {
            let idx = smoke_material_stage(puff.age, puff.max_age, stage_count);
            mat.0 = vfx.smoke_mats[idx].clone();
        }
    }

    // 2. Spawn fresh volumetric smoke behind rear tires when drifting or hard-braking,
    // and animate twin afterburner exhaust flames + heat haze shimmer
    let (max_puffs, spawn_interval) = match (cfg!(target_os = "android"), settings.graphics_quality) {
        (true, _) | (false, GraphicsQuality::Low) => (28usize, 0.080_f32),
        (false, GraphicsQuality::Medium) => (56usize, 0.055_f32),
        (false, GraphicsQuality::High) => (90usize, 0.045_f32),
    };
    vfx.spawn_accum += dt;
    let allow_spawn = if vfx.spawn_accum >= spawn_interval && !vfx.smoke_mats.is_empty() {
        vfx.spawn_accum = 0.0;
        true
    } else {
        false
    };
    let mut rng = rand::thread_rng();

    for (kart, k_tf, children) in &karts {
        // Exhaust flame & heat-haze state
        let boost_active = kart.boost_timer > 0.0 || kart.drift_charge >= 1.25;
        let flame_power = if kart.boost_timer > 0.0 {
            1.15
        } else if kart.drift_charge >= 1.25 {
            0.65
        } else {
            0.0
        };

        for child in children.iter() {
            if let Ok((flame, mut f_tf, mut vis)) = flames.get_mut(child) {
                if boost_active {
                    *vis = Visibility::Visible;
                    let flicker =
                        0.78 + 0.42 * ((elapsed * 44.0 + flame.phase).sin() * 0.5 + 0.5);
                    let len = flicker * flame_power * if flame.is_core { 0.90 } else { 1.15 };
                    let radial = 0.85 + 0.25 * (elapsed * 32.0 + flame.phase).cos();
                    f_tf.scale = Vec3::new(radial, len, radial);
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            if let Ok((haze, mut h_tf, mut vis)) = hazes.get_mut(child) {
                if boost_active {
                    *vis = Visibility::Visible;
                    let wave = (elapsed * 28.0 + haze.phase).sin();
                    let pulse = 0.88 + 0.24 * (elapsed * 36.0 + haze.phase).cos();
                    h_tf.scale = Vec3::new(pulse, 1.0, flicker_length(flame_power, wave));
                    h_tf.rotation = Quat::from_rotation_z(wave * 0.35);
                } else {
                    *vis = Visibility::Hidden;
                }
            }
        }

        let is_smoking =
            (kart.drift_dir.abs() > 0.1 && kart.speed > 10.0) || (kart.braking && kart.speed > 14.0);
        if allow_spawn && is_smoking && active_puffs < max_puffs {
            for tire_x in [-0.78_f32, 0.78] {
                if active_puffs >= max_puffs {
                    break;
                }
                let jitter_x = rng.gen_range(-0.14..0.14);
                let world_pos = k_tf.transform_point(Vec3::new(tire_x + jitter_x, 0.22, 0.95));
                let drift_push = k_tf.rotation
                    * Vec3::new(
                        -kart.drift_dir * rng.gen_range(0.8..2.2) + rng.gen_range(-0.6..0.6),
                        rng.gen_range(0.6..1.5),
                        rng.gen_range(2.0..4.5),
                    );
                commands.spawn((
                    RaceEntity,
                    TireSmokePuff {
                        velocity: drift_push,
                        age: 0.0,
                        max_age: rng.gen_range(0.55..0.88),
                        start_scale: rng.gen_range(0.36..0.52),
                        end_scale: rng.gen_range(1.45..2.15),
                        spin: rng.gen_range(0.0..std::f32::consts::TAU),
                        spin_rate: rng.gen_range(-2.4..2.4),
                    },
                    Mesh3d(vfx.quad_mesh.clone()),
                    MeshMaterial3d(vfx.smoke_mats[0].clone()),
                    Transform::from_translation(world_pos),
                ));
                active_puffs += 1;
            }
        }
    }
}

#[inline]
fn flicker_length(power: f32, wave: f32) -> f32 {
    (0.95 + wave * 0.20) * power.clamp(0.5, 1.3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_material_stage_progresses_cleanly() {
        assert_eq!(smoke_material_stage(0.0, 0.8, 4), 0);
        assert_eq!(smoke_material_stage(0.25, 0.8, 4), 1);
        assert_eq!(smoke_material_stage(0.50, 0.8, 4), 2);
        assert_eq!(smoke_material_stage(0.79, 0.8, 4), 3);
        assert_eq!(smoke_material_stage(1.5, 0.8, 4), 3);
    }
}
