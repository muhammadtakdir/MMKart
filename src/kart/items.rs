use bevy::prelude::*;
use rand::Rng;

use crate::kart::{ItemKind, Kart, KartInput, RaceClock, TouchInputState};
use crate::state::RaceEntity;
use crate::track::spline::TrackSpline;

#[derive(Component)]
pub struct ItemBox {
    pub respawn_timer: f32,
}

#[derive(Component)]
pub struct CakeProjectile {
    pub owner_id: u32,
    pub velocity: Vec3,
    pub life: f32,
}

#[derive(Component)]
pub struct BananaHazard {
    pub owner_id: u32,
    pub grace_timer: f32,
}

pub fn spawn_item_boxes(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    spline: &TrackSpline,
) {
    let box_mesh = meshes.add(Cuboid::new(1.22, 1.22, 1.22));
    let ribbon_z_mesh = meshes.add(Cuboid::new(1.28, 1.26, 0.24));
    let ribbon_x_mesh = meshes.add(Cuboid::new(0.24, 1.26, 1.28));
    let bow_loop_mesh = meshes.add(Cuboid::new(0.46, 0.22, 0.20));
    let bow_knot_mesh = meshes.add(Cuboid::new(0.24, 0.24, 0.24));

    let gift_mats = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.18, 0.22), // Red gift wrap
            emissive: LinearRgba::rgb(0.20, 0.03, 0.04),
            perceptual_roughness: 0.28,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.50, 0.96), // Blue gift wrap
            emissive: LinearRgba::rgb(0.03, 0.10, 0.22),
            perceptual_roughness: 0.28,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.82, 0.14), // Yellow gift wrap
            emissive: LinearRgba::rgb(0.22, 0.17, 0.02),
            perceptual_roughness: 0.28,
            ..default()
        }),
    ];
    let pink_ribbon = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.36, 0.68),
        emissive: LinearRgba::rgb(0.28, 0.06, 0.16),
        perceptual_roughness: 0.20,
        metallic: 0.15,
        ..default()
    });

    for (row_idx, frac) in [0.22f32, 0.50, 0.74].iter().enumerate() {
        let s = spline.total_length * *frac;
        let sample = spline.sample_at_distance(s);
        for (col_idx, lat) in [-3.4f32, 0.0, 3.4].iter().enumerate() {
            let pos = sample.pos + sample.right * *lat + sample.up * 1.15;
            let wrap_mat = gift_mats[(row_idx + col_idx) % gift_mats.len()].clone();
            commands
                .spawn((
                    RaceEntity,
                    ItemBox { respawn_timer: 0.0 },
                    Transform::from_translation(pos),
                    Visibility::Visible,
                ))
                .with_children(|p| {
                    // Gift cube
                    p.spawn((Mesh3d(box_mesh.clone()), MeshMaterial3d(wrap_mat)));
                    // Crossing pink ribbon bands
                    p.spawn((
                        Mesh3d(ribbon_z_mesh.clone()),
                        MeshMaterial3d(pink_ribbon.clone()),
                    ));
                    p.spawn((
                        Mesh3d(ribbon_x_mesh.clone()),
                        MeshMaterial3d(pink_ribbon.clone()),
                    ));
                    // Top pink ribbon bow
                    p.spawn((
                        Mesh3d(bow_knot_mesh.clone()),
                        MeshMaterial3d(pink_ribbon.clone()),
                        Transform::from_xyz(0.0, 0.70, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(bow_loop_mesh.clone()),
                        MeshMaterial3d(pink_ribbon.clone()),
                        Transform::from_xyz(-0.26, 0.74, 0.0)
                            .with_rotation(Quat::from_rotation_z(0.38)),
                    ));
                    p.spawn((
                        Mesh3d(bow_loop_mesh.clone()),
                        MeshMaterial3d(pink_ribbon.clone()),
                        Transform::from_xyz(0.26, 0.74, 0.0)
                            .with_rotation(Quat::from_rotation_z(-0.38)),
                    ));
                });
        }
    }
}

pub fn update_item_boxes_and_pickups(
    time: Res<Time>,
    mut boxes: Query<(&mut ItemBox, &mut Transform, &mut Visibility)>,
    mut karts: Query<(&mut Kart, &Transform), Without<ItemBox>>,
) {
    let dt = time.delta_secs();
    let mut rng = rand::thread_rng();

    for (mut ibox, mut tf, mut vis) in &mut boxes {
        tf.rotate_y(dt * 1.8);
        tf.rotate_x(dt * 0.7);

        if ibox.respawn_timer > 0.0 {
            ibox.respawn_timer = (ibox.respawn_timer - dt).max(0.0);
            if ibox.respawn_timer <= 0.0 {
                *vis = Visibility::Visible;
            }
            continue;
        }

        for (mut kart, k_tf) in &mut karts {
            if k_tf.translation.distance(tf.translation) < 2.2 {
                ibox.respawn_timer = 5.0;
                *vis = Visibility::Hidden;
                if kart.held_item.is_none() {
                    let item = match rng.gen_range(0..4) {
                        0 => ItemKind::Turbo,
                        1 => ItemKind::Shield,
                        2 => ItemKind::Cake,
                        _ => ItemKind::Banana,
                    };
                    kart.held_item = Some(item);
                }
                break;
            }
        }
    }
}

pub fn handle_item_activation(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut touch: ResMut<TouchInputState>,
    race_clock: Res<RaceClock>,
    mut karts: Query<(&mut Kart, &Transform, &KartInput)>,
) {
    touch.use_item_pressed = false;
    if !race_clock.started {
        return;
    }

    for (mut kart, tf, input) in &mut karts {
        if !input.use_item {
            continue;
        }
        let Some(item) = kart.held_item.take() else {
            continue;
        };

        let fwd = Vec3::new(-kart.yaw.sin(), 0.0, -kart.yaw.cos());
        match item {
            ItemKind::Turbo => {
                kart.boost_timer = kart.boost_timer.max(2.2);
                kart.speed = kart.speed.max(40.0);
            }
            ItemKind::Shield => {
                kart.shield_timer = 6.0;
            }
            ItemKind::Cake => {
                let spawn_pos = tf.translation + fwd * 2.4 + Vec3::Y * 0.7;
                commands.spawn((
                    RaceEntity,
                    CakeProjectile {
                        owner_id: kart.kart_id,
                        velocity: fwd * 58.0,
                        life: 3.5,
                    },
                    Mesh3d(meshes.add(Cylinder::new(0.45, 0.36))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: Color::srgb(0.95, 0.38, 0.48),
                        emissive: LinearRgba::rgb(0.4, 0.1, 0.15),
                        ..default()
                    })),
                    Transform::from_translation(spawn_pos),
                ));
            }
            ItemKind::Banana => {
                let drop_pos = tf.translation - fwd * 2.2 + Vec3::Y * 0.20;
                let peel_mat = materials.add(StandardMaterial {
                    base_color: Color::srgb(1.0, 0.88, 0.10),
                    emissive: LinearRgba::rgb(0.24, 0.20, 0.02),
                    perceptual_roughness: 0.35,
                    ..default()
                });
                let tip_mat = materials.add(StandardMaterial {
                    base_color: Color::srgb(0.28, 0.18, 0.08),
                    perceptual_roughness: 0.7,
                    ..default()
                });
                let cone_mesh = meshes.add(Cone::new(0.28, 0.58));
                let petal_mesh = meshes.add(Cuboid::new(0.18, 0.06, 0.52));
                let stem_mesh = meshes.add(Cylinder::new(0.055, 0.14));

                commands
                    .spawn((
                        RaceEntity,
                        BananaHazard {
                            owner_id: kart.kart_id,
                            grace_timer: 0.8,
                        },
                        Transform::from_translation(drop_pos),
                        Visibility::Visible,
                    ))
                    .with_children(|p| {
                        // Central yellow banana core
                        p.spawn((
                            Mesh3d(cone_mesh),
                            MeshMaterial3d(peel_mat.clone()),
                            Transform::from_xyz(0.0, 0.26, 0.0),
                        ));
                        // Dark brown top stem
                        p.spawn((
                            Mesh3d(stem_mesh),
                            MeshMaterial3d(tip_mat),
                            Transform::from_xyz(0.0, 0.56, 0.0),
                        ));
                        // 4 flared yellow banana peel petals
                        for k in 0..4 {
                            let angle = (k as f32) * std::f32::consts::FRAC_PI_2;
                            let dir = Quat::from_rotation_y(angle);
                            let offset = dir * Vec3::new(0.0, -0.02, 0.30);
                            p.spawn((
                                Mesh3d(petal_mesh.clone()),
                                MeshMaterial3d(peel_mat.clone()),
                                Transform::from_translation(offset)
                                    .with_rotation(dir * Quat::from_rotation_x(0.45)),
                            ));
                        }
                    });
            }
        }
    }
}

pub fn update_hazards_and_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut cakes: Query<(Entity, &mut CakeProjectile, &mut Transform), Without<BananaHazard>>,
    mut bananas: Query<(Entity, &mut BananaHazard, &Transform), Without<CakeProjectile>>,
    mut karts: Query<(&mut Kart, &Transform), (Without<CakeProjectile>, Without<BananaHazard>)>,
) {
    let dt = time.delta_secs();

    for (entity, mut cake, mut tf) in &mut cakes {
        cake.life -= dt;
        tf.translation += cake.velocity * dt;
        tf.rotate_y(dt * 8.0);
        if cake.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        for (mut kart, k_tf) in &mut karts {
            if kart.kart_id == cake.owner_id {
                continue;
            }
            if k_tf.translation.distance(tf.translation) < 2.0 {
                if kart.shield_timer > 0.0 {
                    kart.shield_timer = 0.0;
                } else {
                    kart.spin_timer = 1.25;
                }
                commands.entity(entity).despawn();
                break;
            }
        }
    }

    for (entity, mut banana, tf) in &mut bananas {
        if banana.grace_timer > 0.0 {
            banana.grace_timer = (banana.grace_timer - dt).max(0.0);
            continue;
        }
        for (mut kart, k_tf) in &mut karts {
            if kart.kart_id == banana.owner_id && banana.grace_timer > 0.0 {
                continue;
            }
            if k_tf.translation.distance(tf.translation) < 1.8 {
                if kart.shield_timer > 0.0 {
                    kart.shield_timer = 0.0;
                } else {
                    kart.spin_timer = 1.05;
                }
                commands.entity(entity).despawn();
                break;
            }
        }
    }
}
