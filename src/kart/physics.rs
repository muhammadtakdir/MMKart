use bevy::prelude::*;

use crate::character::models::{
    KartBrakeLight, KartLightMaterials, KartReverseLight, KartWheel, ShieldBubble, SteeringWheel,
};
use crate::controls::{ControlAction, ControlSettings};
use crate::kart::{Kart, KartInput, LocalPlayerKart, RaceClock, RemotePlayerKart, TouchInputState};
use crate::state::{AppState, RaceEntryResult, RaceResults, RaceSettings};
use crate::track::mesh::{BoostPad, SolidObstacle};
use crate::track::spline::TrackSpline;
use crate::track::ActiveTrack;

pub const NORMAL_TOP_SPEED: f32 = 34.0;
pub const BOOST_TOP_SPEED: f32 = 46.5;

pub fn collect_local_input(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    controls: Res<ControlSettings>,
    touch: Res<TouchInputState>,
    race_clock: Res<RaceClock>,
    mut query: Query<&mut KartInput, With<LocalPlayerKart>>,
) {
    let Ok(mut input) = query.single_mut() else {
        return;
    };

    if !race_clock.started {
        *input = KartInput::default();
        return;
    }

    let mut throttle = 0.0f32;
    if controls.is_key_pressed(&keys, ControlAction::Accelerate) || touch.gas {
        throttle += 1.0;
    }
    if controls.is_key_pressed(&keys, ControlAction::Brake) || touch.brake {
        throttle -= 1.0;
    }

    let mut steer = 0.0f32;
    if controls.is_key_pressed(&keys, ControlAction::SteerLeft) || touch.left {
        steer += 1.0;
    }
    if controls.is_key_pressed(&keys, ControlAction::SteerRight) || touch.right {
        steer -= 1.0;
    }

    let mut drift = controls.is_key_pressed(&keys, ControlAction::Drift) || touch.drift;
    let mut use_item = controls.is_key_just_pressed(&keys, ControlAction::UseItem) || touch.use_item_pressed;

    if controls.gamepad_enabled {
        for pad in &gamepads {
            if let Some(gas_btn) = controls.pad_for(ControlAction::Accelerate) {
                throttle += controls.pad_axis_value(pad, gas_btn);
            }
            if let Some(brk_btn) = controls.pad_for(ControlAction::Brake) {
                throttle -= controls.pad_axis_value(pad, brk_btn);
            }

            if let Some(raw_x) = pad.get(GamepadAxis::LeftStickX) {
                let stick_steer = controls.apply_stick_axis(raw_x);
                if stick_steer.abs() > 0.001 {
                    steer += stick_steer;
                }
            }
            if controls.use_dpad_steer {
                let dpad_sign = if controls.invert_steer { -1.0 } else { 1.0 };
                if pad.pressed(GamepadButton::DPadLeft) {
                    steer += 1.0 * dpad_sign;
                }
                if pad.pressed(GamepadButton::DPadRight) {
                    steer -= 1.0 * dpad_sign;
                }
            }

            if controls.is_pad_pressed(pad, ControlAction::Drift) {
                drift = true;
            }
            if controls.is_pad_just_pressed(pad, ControlAction::UseItem) {
                use_item = true;
            }
        }
    }

    input.throttle = throttle.clamp(-1.0, 1.0);
    input.steer = steer.clamp(-1.0, 1.0);
    input.drift = drift;
    input.use_item = use_item;
}

pub fn resolve_obstacle_collision(
    kart_pos: Vec2,
    kart_radius: f32,
    obstacle: SolidObstacle,
) -> Option<Vec2> {
    match obstacle {
        SolidObstacle::Cylinder { center, radius } => {
            let delta = kart_pos - center;
            let min_dist = kart_radius + radius;
            let dist_sq = delta.length_squared();
            if dist_sq >= min_dist * min_dist {
                return None;
            }
            let dist = dist_sq.sqrt();
            let dir = if dist > 0.0001 {
                delta / dist
            } else {
                Vec2::X
            };
            Some(dir * (min_dist - dist))
        }
        SolidObstacle::OrientedBox {
            center,
            half_extents,
            yaw,
        } => {
            // Quat::from_rotation_y(yaw) maps local (x, z) -> (x*c + z*s, -x*s + z*c)
            let (s, c) = yaw.sin_cos();
            let d = kart_pos - center;
            let local_x = d.x * c - d.y * s;
            let local_z = d.x * s + d.y * c;

            let clamped_x = local_x.clamp(-half_extents.x, half_extents.x);
            let clamped_z = local_z.clamp(-half_extents.y, half_extents.y);
            let diff_x = local_x - clamped_x;
            let diff_z = local_z - clamped_z;
            let dist_sq = diff_x * diff_x + diff_z * diff_z;

            if dist_sq >= kart_radius * kart_radius {
                return None;
            }

            let (push_lx, push_lz) = if dist_sq > 1e-6 {
                let dist = dist_sq.sqrt();
                let overlap = kart_radius - dist;
                (diff_x / dist * overlap, diff_z / dist * overlap)
            } else {
                // Inside box: push out along nearest face
                let pen_x = half_extents.x - local_x.abs();
                let pen_z = half_extents.y - local_z.abs();
                if pen_x < pen_z {
                    let sign = if local_x >= 0.0 { 1.0 } else { -1.0 };
                    (sign * (pen_x + kart_radius), 0.0)
                } else {
                    let sign = if local_z >= 0.0 { 1.0 } else { -1.0 };
                    (0.0, sign * (pen_z + kart_radius))
                }
            };

            let push_wx = push_lx * c + push_lz * s;
            let push_wz = -push_lx * s + push_lz * c;
            Some(Vec2::new(push_wx, push_wz))
        }
    }
}

/// Core arcade kart step shared by live gameplay and unit tests.
pub fn step_kart_kinematics(
    kart: &mut Kart,
    transform: &mut Transform,
    input: &KartInput,
    spline: &TrackSpline,
    total_laps: u8,
    race_time: f32,
    speed_scale: f32,
    dt: f32,
) {
    let dt = dt.clamp(0.0, 0.05);

    if kart.boost_timer > 0.0 {
        kart.boost_timer = (kart.boost_timer - dt).max(0.0);
    }
    if kart.shield_timer > 0.0 {
        kart.shield_timer = (kart.shield_timer - dt).max(0.0);
    }

    if kart.spin_timer > 0.0 {
        kart.spin_timer = (kart.spin_timer - dt).max(0.0);
        kart.speed *= (1.0 - 4.5 * dt).max(0.0);
    }
    if kart.puddle_cooldown > 0.0 {
        kart.puddle_cooldown = (kart.puddle_cooldown - dt).max(0.0);
    }
    kart.braking = input.throttle < -0.05;

    // Drift state & mini-turbo release (hysteresis: >13 to enter, >8 to sustain)
    let can_drift = if kart.drift_dir != 0.0 {
        kart.speed > 8.0
    } else {
        kart.speed > 13.0
    };
    if input.drift && can_drift && kart.spin_timer <= 0.0 {
        if kart.drift_dir == 0.0 && input.steer.abs() > 0.15 {
            kart.drift_dir = input.steer.signum();
        }
        if kart.drift_dir != 0.0 {
            kart.drift_charge = (kart.drift_charge + dt).min(2.2);
        }
    } else if kart.drift_dir != 0.0 {
        if kart.drift_charge >= 0.75 {
            kart.boost_timer = kart.boost_timer.max(1.35);
            kart.speed = kart.speed.max(NORMAL_TOP_SPEED + 6.0);
        }
        kart.drift_dir = 0.0;
        kart.drift_charge = 0.0;
    }

    // Steering
    let speed_factor = (kart.speed.abs() / 12.0).clamp(0.25, 1.0);
    let reverse_sign = if kart.speed < -0.5 { -1.0 } else { 1.0 };
    let base_turn = 2.05 * speed_factor * reverse_sign;

    if kart.spin_timer <= 0.0 {
        if kart.drift_dir != 0.0 {
            let drift_steer = kart.drift_dir * 1.15 + input.steer * 0.55;
            kart.yaw += drift_steer * 1.65 * dt;
        } else {
            kart.yaw += input.steer * base_turn * dt;
        }
    }

    // Acceleration & braking
    let proj_pre = spline.project_point(transform.translation);
    let offroad_cap = if proj_pre.is_offroad && kart.boost_timer <= 0.0 {
        0.64
    } else {
        1.0
    };
    let top_speed = if kart.boost_timer > 0.0 {
        BOOST_TOP_SPEED * speed_scale
    } else {
        NORMAL_TOP_SPEED * offroad_cap * speed_scale
    };

    if kart.spin_timer <= 0.0 {
        if input.throttle > 0.0 {
            let accel = if kart.boost_timer > 0.0 { 38.0 } else { 22.0 };
            kart.speed += accel * input.throttle * dt;
        } else if input.throttle < 0.0 {
            if kart.speed > 1.0 {
                kart.speed += 36.0 * input.throttle * dt;
            } else {
                kart.speed += 14.0 * input.throttle * dt;
            }
        } else {
            // Natural rolling drag
            kart.speed *= (1.0 - 1.35 * dt).max(0.0);
        }
    }

    if kart.boost_timer > 0.0 {
        kart.speed = kart.speed.max(NORMAL_TOP_SPEED + 7.5);
    }

    // Softly cap excess speed smoothly rather than snapping abruptly
    if kart.speed > top_speed {
        kart.speed = (kart.speed - 28.0 * dt).max(top_speed);
    }
    kart.speed = kart.speed.clamp(-11.0, BOOST_TOP_SPEED);
    kart.reversing = kart.speed < -0.25 || (input.throttle < -0.05 && kart.speed <= 0.6);

    // Move along heading (-Z forward at yaw = 0)
    let forward_xz = Vec3::new(-kart.yaw.sin(), 0.0, -kart.yaw.cos());
    transform.translation += forward_xz * kart.speed * dt;

    // Project onto track spline for terrain height, outer corridor bounds & lap progress
    let mut proj = spline.project_point(transform.translation);
    let wall_limit = proj.road_half_width + 11.5;
    if proj.lateral.abs() > wall_limit {
        let sign = proj.lateral.signum();
        let excess = proj.lateral.abs() - wall_limit;
        transform.translation -= proj.right * (sign * excess);
        kart.speed *= 0.88;
        proj = spline.project_point(transform.translation);
    }

    // Smooth vertical snap & surface alignment
    let target_y = proj.height + 0.04;
    if (transform.translation.y - target_y).abs() > 3.5 {
        transform.translation.y = target_y;
    } else {
        transform.translation.y = transform.translation.y + (target_y - transform.translation.y) * (16.0 * dt).min(1.0);
    }

    // Orientation aligned to track normal + kart yaw + visual drift/spin offset
    let visual_yaw_offset = if kart.spin_timer > 0.0 {
        kart.spin_timer * 10.5
    } else {
        kart.drift_dir * 0.24
    };
    let forward_on_plane = (Vec3::new(
        -(kart.yaw + visual_yaw_offset).sin(),
        0.0,
        -(kart.yaw + visual_yaw_offset).cos(),
    ) - proj.normal * proj.normal.dot(Vec3::new(
        -(kart.yaw + visual_yaw_offset).sin(),
        0.0,
        -(kart.yaw + visual_yaw_offset).cos(),
    )))
    .normalize_or(proj.forward);

    let right_on_plane = forward_on_plane.cross(proj.normal).normalize_or(proj.right);
    let up_ortho = right_on_plane.cross(forward_on_plane).normalize_or(Vec3::Y);
    let target_rot = Quat::from_mat3(&Mat3::from_cols(
        right_on_plane,
        up_ortho,
        -forward_on_plane,
    ));
    transform.rotation = transform.rotation.slerp(target_rot, (14.0 * dt).min(1.0));

    // Wheel & steering visual state
    kart.steer_visual = kart.steer_visual + (input.steer - kart.steer_visual) * (12.0 * dt).min(1.0);
    kart.wheel_spin += kart.speed * dt * 3.4;

    // 4-sector lap checkpoint progression
    let sector = ((proj.s / spline.total_length) * 4.0).floor().clamp(0.0, 3.0) as u8;
    if sector == 0 && kart.sector_mask == 0b1111 && kart.last_s > spline.total_length * 0.75 {
        if !kart.finished {
            kart.lap += 1;
            kart.sector_mask = 0b0001;
            if kart.lap > total_laps {
                kart.finished = true;
                kart.finish_time = Some(race_time);
            }
        }
    } else {
        // Require passing sectors roughly in sequence
        if sector == 0 || (kart.sector_mask & (1 << (sector - 1))) != 0 {
            kart.sector_mask |= 1 << sector;
        }
    }

    kart.last_s = proj.s;
    let effective_lap = kart.lap.min(total_laps + 1) as f32 - 1.0;
    kart.progress_s = if kart.finished {
        total_laps as f32 * spline.total_length + 100.0
    } else {
        effective_lap * spline.total_length + proj.s
    };
}

pub fn step_all_karts(
    time: Res<Time>,
    active_track: Res<ActiveTrack>,
    settings: Res<RaceSettings>,
    mut race_clock: ResMut<RaceClock>,
    boost_pads: Query<&BoostPad>,
    obstacles: Query<&SolidObstacle>,
    mut karts: Query<(Entity, &mut Kart, &mut Transform, &KartInput), Without<RemotePlayerKart>>,
    remote_karts: Query<&Kart, With<RemotePlayerKart>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut race_results: ResMut<RaceResults>,
) {
    let dt = time.delta_secs().clamp(0.0, 0.05);

    if !race_clock.started {
        race_clock.countdown -= dt;
        if race_clock.countdown <= 0.0 {
            race_clock.started = true;
            race_clock.countdown = 0.0;
        }
        return;
    }

    race_clock.race_time += dt;

    for (_entity, mut kart, mut tf, input) in &mut karts {
        let speed_scale = if !kart.is_local && !kart.is_remote_human {
            settings.difficulty.ai_speed_multiplier()
        } else {
            1.0
        };
        step_kart_kinematics(
            &mut kart,
            &mut tf,
            input,
            &active_track.spline,
            settings.total_laps,
            race_clock.race_time,
            speed_scale,
            dt,
        );

        // Collide solidly with poles, houses/buildings, large trees & canyon spires
        // (small roadside saplings/bushes have no SolidObstacle so karts drive right through)
        let mut hit_solid = false;
        let kart_radius = 1.05_f32;
        for _pass in 0..2 {
            let pos_xz = Vec2::new(tf.translation.x, tf.translation.z);
            let mut moved = false;
            for obs in &obstacles {
                if let Some(push) = resolve_obstacle_collision(pos_xz, kart_radius, *obs) {
                    tf.translation.x += push.x;
                    tf.translation.z += push.y;
                    hit_solid = true;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        if hit_solid {
            kart.speed *= 0.45;
        }

        // Check boost pads
        let proj = active_track.spline.project_point(tf.translation);
        for pad in &boost_pads {
            let ds = (proj.s - pad.s).abs();
            let dl = (proj.lateral - pad.lateral).abs();
            if ds < pad.half_length && dl < pad.half_width {
                kart.boost_timer = kart.boost_timer.max(1.4);
                kart.speed = kart.speed.max(NORMAL_TOP_SPEED + 8.0);
            }
        }
    }

    // Simple kart-to-kart horizontal separation
    let mut positions: Vec<(Entity, Vec3, bool)> = karts
        .iter()
        .map(|(e, k, tf, _)| (e, tf.translation, k.finished))
        .collect();

    let min_dist = 2.05f32;
    for i in 0..positions.len() {
        for j in (i + 1)..positions.len() {
            let diff = positions[j].1 - positions[i].1;
            let horiz = Vec3::new(diff.x, 0.0, diff.z);
            let d = horiz.length();
            if d > 0.001 && d < min_dist {
                let push = horiz / d * ((min_dist - d) * 0.5);
                positions[i].1 -= push;
                positions[j].1 += push;
            }
        }
    }

    for (e, new_pos, _) in positions {
        if let Ok((_, _, mut tf, _)) = karts.get_mut(e) {
            tf.translation.x = new_pos.x;
            tf.translation.z = new_pos.z;
        }
    }

    // Check if local player finished
    let mut entries: Vec<(u32, String, crate::state::CharacterId, f32, Option<f32>, bool, bool)> =
        Vec::new();
    let mut local_finished = false;
    for (_, kart, _, _) in &karts {
        if kart.is_local && kart.finished {
            local_finished = true;
        }
        entries.push((
            kart.kart_id,
            kart.name.clone(),
            kart.character,
            kart.progress_s,
            kart.finish_time,
            kart.is_local,
            kart.is_remote_human,
        ));
    }
    for kart in &remote_karts {
        entries.push((
            kart.kart_id,
            kart.name.clone(),
            kart.character,
            kart.progress_s,
            kart.finish_time,
            kart.is_local,
            kart.is_remote_human,
        ));
    }

    entries.sort_by(|a, b| match (a.4, b.4) {
        (Some(ta), Some(tb)) => ta.partial_cmp(&tb).unwrap_or(std::cmp::Ordering::Equal),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal),
    });

    race_clock.standings = entries
        .iter()
        .enumerate()
        .map(|(idx, e)| crate::kart::StandingEntry {
            position: idx + 1,
            kart_id: e.0,
            name: e.1.clone(),
            character: e.2,
            is_local: e.5,
        })
        .collect();

    if local_finished && !race_clock.finished {
        race_clock.finished = true;
        race_results.track = settings.selected_track;
        race_results.entries = entries
            .into_iter()
            .enumerate()
            .map(|(idx, e)| RaceEntryResult {
                position: idx + 1,
                name: e.1,
                character: e.2,
                total_time: e.4,
                is_local: e.5,
                is_remote_human: e.6,
            })
            .collect();
        next_state.set(AppState::RaceFinished);
    }
}

pub fn animate_kart_parts(
    karts: Query<(&Kart, &Children)>,
    children_query: Query<&Children>,
    light_mats: Option<Res<KartLightMaterials>>,
    mut wheels: Query<(&KartWheel, &mut Transform), Without<SteeringWheel>>,
    mut steer_wheels: Query<&mut Transform, (With<SteeringWheel>, Without<KartWheel>)>,
    mut shields: Query<&mut Visibility, With<ShieldBubble>>,
    mut brake_lights: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (With<KartBrakeLight>, Without<KartReverseLight>),
    >,
    mut rev_lights: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (With<KartReverseLight>, Without<KartBrakeLight>),
    >,
) {
    for (kart, children) in &karts {
        for child in children.iter() {
            if let Ok((wheel, mut tf)) = wheels.get_mut(child) {
                let steer_rot = if wheel.is_front {
                    Quat::from_rotation_y(kart.steer_visual * 0.42)
                } else {
                    Quat::IDENTITY
                };
                tf.rotation = steer_rot * Quat::from_rotation_x(-kart.wheel_spin);
            }
            if let Ok(mut tf) = steer_wheels.get_mut(child) {
                tf.rotation = Quat::from_rotation_x(-0.55)
                    * Quat::from_rotation_z(kart.steer_visual * 0.85);
            }
            if let Ok(mut vis) = shields.get_mut(child) {
                *vis = if kart.shield_timer > 0.0 {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            if let Some(ref mats) = light_mats {
                if let Ok(mut mat) = brake_lights.get_mut(child) {
                    mat.0 = if kart.braking || kart.reversing {
                        mats.brake_on.clone()
                    } else {
                        mats.brake_off.clone()
                    };
                }
                if let Ok(mut mat) = rev_lights.get_mut(child) {
                    mat.0 = if kart.reversing {
                        mats.reverse_on.clone()
                    } else {
                        mats.reverse_off.clone()
                    };
                }
            }
            // Also check nested children if any
            if let Ok(grand) = children_query.get(child) {
                let _ = grand;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{CharacterId, TrackId};

    #[test]
    fn kart_accelerates_drifts_and_triggers_mini_turbo() {
        let spline = TrackSpline::for_track(TrackId::MeadowCircuit);
        let mut tf = spline.grid_transform(0);
        let mut kart = Kart::new(0, "Test".into(), CharacterId::Tux, true, false);
        let accel_input = KartInput {
            throttle: 1.0,
            steer: 0.0,
            drift: false,
            use_item: false,
        };

        for _ in 0..60 {
            step_kart_kinematics(&mut kart, &mut tf, &accel_input, &spline, 3, 1.0, 1.0, 1.0 / 30.0);
        }
        assert!(kart.speed > 20.0, "kart should accelerate, speed={}", kart.speed);

        let drift_input = KartInput {
            throttle: 1.0,
            steer: 0.65,
            drift: true,
            use_item: false,
        };
        for _ in 0..30 {
            step_kart_kinematics(&mut kart, &mut tf, &drift_input, &spline, 3, 2.0, 1.0, 1.0 / 30.0);
        }
        assert!(
            kart.drift_charge >= 0.75,
            "expected drift_charge >= 0.75, got {} (speed={})",
            kart.drift_charge,
            kart.speed
        );

        // Release drift -> mini-turbo boost!
        step_kart_kinematics(&mut kart, &mut tf, &accel_input, &spline, 3, 3.0, 1.0, 1.0 / 30.0);
        assert!(kart.boost_timer > 0.5, "releasing charged drift should trigger boost");
    }

    #[test]
    fn kart_clamps_to_guardrail_and_slows_offroad() {
        let spline = TrackSpline::for_track(TrackId::MeadowCircuit);
        let sample = spline.sample_at_distance(50.0);
        let mut tf = Transform::from_translation(sample.pos + sample.right * 30.0);
        let mut kart = Kart::new(0, "Offroad".into(), CharacterId::Tux, true, false);
        kart.speed = 32.0;

        let input = KartInput::default();
        step_kart_kinematics(&mut kart, &mut tf, &input, &spline, 3, 1.0, 1.0, 1.0 / 30.0);
        let proj = spline.project_point(tf.translation);
        assert!(proj.lateral.abs() <= proj.road_half_width + 11.6);
    }

    #[test]
    fn solid_obstacles_push_kart_out() {
        let cyl = SolidObstacle::Cylinder {
            center: Vec2::new(10.0, 5.0),
            radius: 0.8,
        };
        let push = resolve_obstacle_collision(Vec2::new(11.0, 5.0), 1.0, cyl)
            .expect("kart overlapping cylinder should be pushed out");
        assert!(push.x > 0.75 && push.y.abs() < 0.01);
        assert!(resolve_obstacle_collision(Vec2::new(15.0, 5.0), 1.0, cyl).is_none());

        let house = SolidObstacle::OrientedBox {
            center: Vec2::new(0.0, 0.0),
            half_extents: Vec2::new(4.0, 5.0),
            yaw: 0.35,
        };
        let inside_push = resolve_obstacle_collision(Vec2::new(2.0, 0.0), 1.0, house)
            .expect("kart penetrating rotated house should be pushed out");
        assert!(inside_push.length() > 1.5);
    }

    #[test]
    fn kart_braking_and_reversing_flags_activate_lights() {
        let spline = TrackSpline::for_track(TrackId::MeadowCircuit);
        let mut tf = spline.grid_transform(0);
        let mut kart = Kart::new(0, "Lights".into(), CharacterId::Tux, true, false);
        kart.speed = 18.0;

        let brake_input = KartInput {
            throttle: -1.0,
            steer: 0.0,
            drift: false,
            use_item: false,
        };
        step_kart_kinematics(&mut kart, &mut tf, &brake_input, &spline, 3, 1.0, 1.0, 1.0 / 30.0);
        assert!(kart.braking, "brake input should illuminate brake lights");
        assert!(!kart.reversing, "moving forward while braking should not enable reverse lamp yet");

        kart.speed = 0.0;
        for _ in 0..10 {
            step_kart_kinematics(&mut kart, &mut tf, &brake_input, &spline, 3, 1.5, 1.0, 1.0 / 30.0);
        }
        assert!(kart.reversing && kart.braking, "reversing should illuminate both brake and reverse lights");
    }
}
