use bevy::prelude::*;

use crate::kart::{AiKart, Kart, KartInput, LocalPlayerKart, RaceClock};
use crate::state::{DifficultyLevel, RaceSettings};
use crate::track::ActiveTrack;

pub fn drive_ai_karts(
    time: Res<Time>,
    active_track: Res<ActiveTrack>,
    settings: Res<RaceSettings>,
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
    let diff = settings.difficulty;

    for (kart, tf, mut ai, mut input) in &mut ai_q {
        ai.lane_timer += dt;
        let look_dist = match diff {
            DifficultyLevel::Beginner => 13.0,
            DifficultyLevel::Intermediate => 16.0,
            DifficultyLevel::Expert => 19.0,
        };
        let proj = active_track.spline.project_point(tf.translation);
        let look_ahead = active_track.spline.sample_at_distance(proj.s + look_dist);
        let target_lat = ai.lane_offset + (ai.lane_timer * 0.45 + kart.kart_id as f32).sin() * 1.4;
        let target_pos = look_ahead.pos
            + look_ahead.right * target_lat.clamp(-look_ahead.road_width * 0.36, look_ahead.road_width * 0.36);

        let to_target = target_pos - tf.translation;
        let forward_xz = Vec3::new(-kart.yaw.sin(), 0.0, -kart.yaw.cos());
        let right_xz = Vec3::new(kart.yaw.cos(), 0.0, -kart.yaw.sin());
        let flat_target = Vec3::new(to_target.x, 0.0, to_target.z).normalize_or(forward_xz);

        let right_dot = flat_target.dot(right_xz);
        let steer_gain = match diff {
            DifficultyLevel::Beginner => 1.75,
            DifficultyLevel::Intermediate => 2.2,
            DifficultyLevel::Expert => 2.6,
        };
        let steer = (-right_dot * steer_gain).clamp(-1.0, 1.0);

        // Difficulty-scaled throttle and gentle rubber-banding
        let gap = local_progress - kart.progress_s;
        let skill_bonus = match diff {
            DifficultyLevel::Beginner => ai.skill * 0.08,
            DifficultyLevel::Intermediate => ai.skill * 0.14,
            DifficultyLevel::Expert => ai.skill * 0.06,
        };
        let mut throttle = (diff.ai_throttle_base() + skill_bonus).min(1.0);
        if gap > 35.0 && diff != DifficultyLevel::Beginner {
            throttle = 1.0;
        } else if gap < -45.0 {
            throttle = (diff.ai_throttle_base() - 0.08).max(0.55);
        }
        if steer.abs() > 0.75 && kart.speed > 26.0 {
            throttle *= match diff {
                DifficultyLevel::Beginner => 0.76,
                DifficultyLevel::Intermediate => 0.85,
                DifficultyLevel::Expert => 0.92,
            };
        }

        input.throttle = throttle;
        input.steer = steer;
        input.drift = match diff {
            DifficultyLevel::Beginner => false,
            DifficultyLevel::Intermediate => steer.abs() > 0.65 && kart.speed > 22.0,
            DifficultyLevel::Expert => steer.abs() > 0.45 && kart.speed > 18.0,
        };
        let interval = diff.ai_item_interval_secs();
        input.use_item = kart.held_item.is_some() && (ai.lane_timer % interval) < dt * 2.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn difficulty_levels_scale_ai_monotonically() {
        let b = DifficultyLevel::Beginner;
        let i = DifficultyLevel::Intermediate;
        let e = DifficultyLevel::Expert;
        assert!(b.ai_speed_multiplier() < i.ai_speed_multiplier());
        assert!(i.ai_speed_multiplier() < e.ai_speed_multiplier());
        assert!(b.ai_throttle_base() < i.ai_throttle_base());
        assert!(i.ai_throttle_base() < e.ai_throttle_base());
        assert!(b.ai_item_interval_secs() > i.ai_item_interval_secs());
        assert!(i.ai_item_interval_secs() > e.ai_item_interval_secs());
    }
}
