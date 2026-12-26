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
    let box_mesh = meshes.add(Cuboid::new(1.25, 1.25, 1.25));
    let box_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.98, 0.76, 0.16, 0.85),
        alpha_mode: AlphaMode::Blend,
        emissive: LinearRgba::rgb(0.85, 0.52, 0.08),
        perceptual_roughness: 0.25,
        ..default()
    });

    for frac in [0.22f32, 0.50, 0.74] {
        let s = spline.total_length * frac;
        let sample = spline.sample_at_distance(s);
        for lat in [-3.4f32, 0.0, 3.4] {
            let pos = sample.pos + sample.right * lat + sample.up * 1.15;
            commands.spawn((
                RaceEntity,
                ItemBox { respawn_timer: 0.0 },
                Mesh3d(box_mesh.clone()),
                MeshMaterial3d(box_mat.clone()),
                Transform::from_translation(pos),
            ));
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
                let drop_pos = tf.translation - fwd * 2.2 + Vec3::Y * 0.35;
                commands.spawn((
                    RaceEntity,
                    BananaHazard {
                        owner_id: kart.kart_id,
                        grace_timer: 0.8,
                    },
                    Mesh3d(meshes.add(Cone::new(0.42, 0.75))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: Color::srgb(0.96, 0.84, 0.16),
                        ..default()
                    })),
                    Transform::from_translation(drop_pos),
                ));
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
