use bevy::prelude::*;

use crate::kart::{AiKart, Kart, KartInput, LocalPlayerKart, RaceClock};
use crate::track::ActiveTrack;

pub fn drive_ai_karts(
    time: Res<Time>,
    active_track: Res<ActiveTrack>,
    race_clock: Res<RaceClock>,
    local_q: Query<&Kart, With<LocalPlayerKart>>,
    mut ai_q: Query<(&Kart, &Transform, &mut AiKart, &mut KartInput)>,
) {
    if !race_clock.started {
        for (_, _, _, mut input) in &mut ai_q {
            *input = KartInput::default();
        }
        return;
    }

    let local_progress = local_q.single().map(|k| k.progress_s).unwrap_or(0.0);
    let dt = time.delta_secs().clamp(0.0, 0.05);

    for (kart, tf, mut ai, mut input) in &mut ai_q {
        ai.lane_timer += dt;
        let proj = active_track.spline.project_point(tf.translation);
        let look_ahead = active_track.spline.sample_at_distance(proj.s + 16.0);
        let target_lat = ai.lane_offset + (ai.lane_timer * 0.45 + kart.kart_id as f32).sin() * 1.4;
        let target_pos = look_ahead.pos
            + look_ahead.right * target_lat.clamp(-look_ahead.road_width * 0.36, look_ahead.road_width * 0.36);

        let to_target = target_pos - tf.translation;
        let forward_xz = Vec3::new(-kart.yaw.sin(), 0.0, -kart.yaw.cos());
        let right_xz = Vec3::new(kart.yaw.cos(), 0.0, -kart.yaw.sin());
        let flat_target = Vec3::new(to_target.x, 0.0, to_target.z).normalize_or(forward_xz);

        let right_dot = flat_target.dot(right_xz);
        let steer = (-right_dot * 2.2).clamp(-1.0, 1.0);

        // Gentle rubber-banding so AI stays competitive without feeling unfair
        let gap = local_progress - kart.progress_s;
        let mut throttle = (0.86 + ai.skill * 0.14).min(1.0);
        if gap > 35.0 {
            throttle = 1.0;
        } else if gap < -45.0 {
            throttle = 0.78;
        }
        if steer.abs() > 0.75 && kart.speed > 26.0 {
            throttle *= 0.85;
        }

        input.throttle = throttle;
        input.steer = steer;
        input.drift = steer.abs() > 0.65 && kart.speed > 22.0;
        input.use_item = kart.held_item.is_some() && (ai.lane_timer % 3.0) < dt * 2.0;
    }
}
