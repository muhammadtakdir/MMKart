use bevy::prelude::*;

use crate::state::TrackId;

#[derive(Debug, Clone)]
pub struct TrackControlPoint {
    pub pos: Vec3,
    pub bank_rad: f32,
    pub road_width: f32,
}

#[derive(Debug, Clone)]
pub struct TrackSample {
    pub pos: Vec3,
    pub forward: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub s: f32,
    pub road_width: f32,
    pub bank_rad: f32,
}

#[derive(Debug, Clone)]
pub struct TrackProjection {
    pub s: f32,
    pub lateral: f32,
    pub height: f32,
    pub normal: Vec3,
    pub forward: Vec3,
    pub right: Vec3,
    pub road_half_width: f32,
    pub is_offroad: bool,
}

#[derive(Debug, Clone)]
pub struct TrackSpline {
    pub id: TrackId,
    pub samples: Vec<TrackSample>,
    pub total_length: f32,
}

impl TrackSpline {
    pub fn for_track(id: TrackId) -> Self {
        let cps = match id {
            TrackId::MeadowCircuit => meadow_control_points(),
            TrackId::CanyonLoop => canyon_control_points(),
            TrackId::Custom(_) => meadow_control_points(),
        };
        Self::from_control_points(id, &cps, 240)
    }

    pub fn from_control_points(id: TrackId, cps: &[TrackControlPoint], num_samples: usize) -> Self {
        let n = cps.len();
        assert!(n >= 4, "Track requires at least 4 control points");

        // Dense raw sampling first for uniform arc-length parameterization
        let raw_steps = num_samples * 6;
        let mut raw_pos = Vec::with_capacity(raw_steps);
        let mut raw_bank = Vec::with_capacity(raw_steps);
        let mut raw_width = Vec::with_capacity(raw_steps);
        let mut cum_len = Vec::with_capacity(raw_steps + 1);
        cum_len.push(0.0);

        for i in 0..raw_steps {
            let t_global = (i as f32 / raw_steps as f32) * n as f32;
            let seg = (t_global.floor() as usize) % n;
            let t = t_global - t_global.floor();

            let p0 = &cps[(seg + n - 1) % n];
            let p1 = &cps[seg];
            let p2 = &cps[(seg + 1) % n];
            let p3 = &cps[(seg + 2) % n];

            let pos = catmull_rom_vec3(p0.pos, p1.pos, p2.pos, p3.pos, t);
            let bank = catmull_rom_f32(p0.bank_rad, p1.bank_rad, p2.bank_rad, p3.bank_rad, t);
            let width = catmull_rom_f32(p0.road_width, p1.road_width, p2.road_width, p3.road_width, t);

            if let Some(prev) = raw_pos.last() {
                let d = pos.distance(*prev);
                cum_len.push(cum_len.last().copied().unwrap_or(0.0) + d);
            }
            raw_pos.push(pos);
            raw_bank.push(bank);
            raw_width.push(width);
        }

        let closing_dist = raw_pos.last().unwrap().distance(raw_pos[0]);
        let total_length = *cum_len.last().unwrap() + closing_dist;

        let mut samples = Vec::with_capacity(num_samples);
        let mut raw_idx = 0usize;

        for i in 0..num_samples {
            let target_s = (i as f32 / num_samples as f32) * total_length;
            while raw_idx + 1 < raw_steps && cum_len[raw_idx + 1] < target_s {
                raw_idx += 1;
            }
            let next_idx = (raw_idx + 1) % raw_steps;
            let seg_start = cum_len[raw_idx];
            let seg_end = if raw_idx + 1 < raw_steps {
                cum_len[raw_idx + 1]
            } else {
                total_length
            };
            let span = (seg_end - seg_start).max(1e-5);
            let alpha = ((target_s - seg_start) / span).clamp(0.0, 1.0);

            let pos = raw_pos[raw_idx].lerp(raw_pos[next_idx], alpha);
            let bank = raw_bank[raw_idx] + (raw_bank[next_idx] - raw_bank[raw_idx]) * alpha;
            let width = raw_width[raw_idx] + (raw_width[next_idx] - raw_width[raw_idx]) * alpha;

            samples.push(TrackSample {
                pos,
                forward: Vec3::NEG_Z,
                right: Vec3::X,
                up: Vec3::Y,
                s: target_s,
                road_width: width,
                bank_rad: bank,
            });
        }

        // Compute tangent frames with banking
        for i in 0..num_samples {
            let prev = &samples[(i + num_samples - 1) % num_samples].pos;
            let next = &samples[(i + 1) % num_samples].pos;
            let forward = (*next - *prev).normalize_or(Vec3::NEG_Z);
            let base_right = forward.cross(Vec3::Y).normalize_or(Vec3::X);
            let base_up = base_right.cross(forward).normalize_or(Vec3::Y);
            let bank_rot = Quat::from_axis_angle(forward, samples[i].bank_rad);
            let right = (bank_rot * base_right).normalize();
            let up = (bank_rot * base_up).normalize();

            samples[i].forward = forward;
            samples[i].right = right;
            samples[i].up = up;
        }

        Self {
            id,
            samples,
            total_length,
        }
    }

    pub fn wrap_s(&self, s: f32) -> f32 {
        let m = s % self.total_length;
        if m < 0.0 {
            m + self.total_length
        } else {
            m
        }
    }

    pub fn sample_at_distance(&self, s: f32) -> TrackSample {
        let wrapped = self.wrap_s(s);
        let n = self.samples.len();
        let f_idx = (wrapped / self.total_length) * n as f32;
        let i0 = (f_idx.floor() as usize) % n;
        let i1 = (i0 + 1) % n;
        let t = f_idx - f_idx.floor();

        let a = &self.samples[i0];
        let b = &self.samples[i1];

        let pos = a.pos.lerp(b.pos, t);
        let forward = a.forward.lerp(b.forward, t).normalize_or(a.forward);
        let up = a.up.lerp(b.up, t).normalize_or(Vec3::Y);
        let right = forward.cross(up).normalize_or(a.right);
        let up = right.cross(forward).normalize_or(Vec3::Y);

        TrackSample {
            pos,
            forward,
            right,
            up,
            s: wrapped,
            road_width: a.road_width + (b.road_width - a.road_width) * t,
            bank_rad: a.bank_rad + (b.bank_rad - a.bank_rad) * t,
        }
    }

    pub fn project_point(&self, world_pos: Vec3) -> TrackProjection {
        let n = self.samples.len();
        let mut best_idx = 0usize;
        let mut best_d2 = f32::MAX;

        for (i, sample) in self.samples.iter().enumerate() {
            let dx = world_pos.x - sample.pos.x;
            let dz = world_pos.z - sample.pos.z;
            let dy = (world_pos.y - sample.pos.y) * 0.4;
            let d2 = dx * dx + dz * dz + dy * dy;
            if d2 < best_d2 {
                best_d2 = d2;
                best_idx = i;
            }
        }

        // Local refinement along segment [best_idx - 1 .. best_idx + 1]
        let prev_idx = (best_idx + n - 1) % n;
        let next_idx = (best_idx + 1) % n;

        let p_prev = self.samples[prev_idx].pos;
        let p_curr = self.samples[best_idx].pos;
        let p_next = self.samples[next_idx].pos;

        let seg_a = p_curr - p_prev;
        let seg_b = p_next - p_curr;
        let len_a2 = seg_a.length_squared().max(1e-5);
        let len_b2 = seg_b.length_squared().max(1e-5);

        let ta = ((world_pos - p_prev).dot(seg_a) / len_a2).clamp(0.0, 1.0);
        let tb = ((world_pos - p_curr).dot(seg_b) / len_b2).clamp(0.0, 1.0);

        let proj_a = p_prev + seg_a * ta;
        let proj_b = p_curr + seg_b * tb;

        let step_s = self.total_length / n as f32;
        let s_raw = if world_pos.distance_squared(proj_a) < world_pos.distance_squared(proj_b) {
            (prev_idx as f32 + ta) * step_s
        } else {
            (best_idx as f32 + tb) * step_s
        };

        let sample = self.sample_at_distance(s_raw);
        let delta = world_pos - sample.pos;
        let lateral = delta.dot(sample.right);
        let road_half = sample.road_width * 0.5;
        let surface_pos = sample.pos + sample.right * lateral;

        TrackProjection {
            s: sample.s,
            lateral,
            height: surface_pos.y,
            normal: sample.up,
            forward: sample.forward,
            right: sample.right,
            road_half_width: road_half,
            is_offroad: lateral.abs() > road_half,
        }
    }

    pub fn grid_transform(&self, slot: usize) -> Transform {
        let row = slot / 2;
        let col = slot % 2;
        let s = self.wrap_s(self.total_length - 8.0 - row as f32 * 5.2);
        let lateral = if col == 0 { -2.6 } else { 2.6 };
        let sample = self.sample_at_distance(s);
        let pos = sample.pos + sample.right * lateral + sample.up * 0.05;

        let rot = Quat::from_mat3(&Mat3::from_cols(
            sample.right,
            sample.up,
            -sample.forward,
        ));

        Transform::from_translation(pos).with_rotation(rot)
    }
}

fn catmull_rom_f32(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

fn catmull_rom_vec3(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    Vec3::new(
        catmull_rom_f32(p0.x, p1.x, p2.x, p3.x, t),
        catmull_rom_f32(p0.y, p1.y, p2.y, p3.y, t),
        catmull_rom_f32(p0.z, p1.z, p2.z, p3.z, t),
    )
}

fn meadow_control_points() -> Vec<TrackControlPoint> {
    vec![
        TrackControlPoint { pos: Vec3::new(0.0, 0.0, 0.0), bank_rad: 0.0, road_width: 15.5 },
        TrackControlPoint { pos: Vec3::new(0.0, 0.8, -68.0), bank_rad: 0.04, road_width: 15.5 },
        TrackControlPoint { pos: Vec3::new(38.0, 3.2, -124.0), bank_rad: -0.10, road_width: 16.0 },
        TrackControlPoint { pos: Vec3::new(105.0, 5.5, -130.0), bank_rad: -0.12, road_width: 16.0 },
        TrackControlPoint { pos: Vec3::new(152.0, 3.0, -82.0), bank_rad: -0.08, road_width: 15.0 },
        TrackControlPoint { pos: Vec3::new(136.0, 1.0, -24.0), bank_rad: 0.06, road_width: 15.0 },
        TrackControlPoint { pos: Vec3::new(178.0, 2.2, 26.0), bank_rad: -0.10, road_width: 15.5 },
        TrackControlPoint { pos: Vec3::new(166.0, 4.5, 92.0), bank_rad: -0.11, road_width: 16.0 },
        TrackControlPoint { pos: Vec3::new(98.0, 2.5, 118.0), bank_rad: -0.06, road_width: 15.5 },
        TrackControlPoint { pos: Vec3::new(26.0, 0.6, 98.0), bank_rad: -0.04, road_width: 15.5 },
        TrackControlPoint { pos: Vec3::new(-4.0, 0.0, 54.0), bank_rad: 0.0, road_width: 15.5 },
    ]
}

fn canyon_control_points() -> Vec<TrackControlPoint> {
    vec![
        TrackControlPoint { pos: Vec3::new(0.0, 0.0, 0.0), bank_rad: 0.0, road_width: 16.0 },
        TrackControlPoint { pos: Vec3::new(0.0, 2.5, -75.0), bank_rad: 0.06, road_width: 16.0 },
        TrackControlPoint { pos: Vec3::new(54.0, 8.0, -142.0), bank_rad: -0.15, road_width: 16.5 },
        TrackControlPoint { pos: Vec3::new(134.0, 12.0, -126.0), bank_rad: -0.16, road_width: 16.5 },
        TrackControlPoint { pos: Vec3::new(168.0, 9.5, -52.0), bank_rad: -0.10, road_width: 15.5 },
        TrackControlPoint { pos: Vec3::new(124.0, 6.0, 4.0), bank_rad: 0.12, road_width: 15.0 },
        TrackControlPoint { pos: Vec3::new(165.0, 4.0, 68.0), bank_rad: -0.14, road_width: 16.0 },
        TrackControlPoint { pos: Vec3::new(120.0, 1.5, 130.0), bank_rad: -0.10, road_width: 16.0 },
        TrackControlPoint { pos: Vec3::new(36.0, 0.5, 122.0), bank_rad: -0.06, road_width: 16.0 },
        TrackControlPoint { pos: Vec3::new(-4.0, 0.0, 64.0), bank_rad: 0.0, road_width: 16.0 },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spline_samples_and_projection_are_consistent() {
        for track in TrackId::built_in() {
            let spline = TrackSpline::for_track(*track);
            assert!(spline.total_length > 400.0);
            assert_eq!(spline.samples.len(), 240);

            let sample = spline.sample_at_distance(120.0);
            let test_pos = sample.pos + sample.right * 2.5 + sample.up * 0.5;
            let proj = spline.project_point(test_pos);
            assert!((proj.lateral - 2.5).abs() < 0.35);
            assert!(!proj.is_offroad);

            let offroad_pos = sample.pos + sample.right * (sample.road_width * 0.5 + 2.0);
            let off_proj = spline.project_point(offroad_pos);
            assert!(off_proj.is_offroad);
        }
    }

    #[test]
    fn grid_slots_stay_on_road() {
        let spline = TrackSpline::for_track(TrackId::MeadowCircuit);
        for slot in 0..6 {
            let tf = spline.grid_transform(slot);
            let proj = spline.project_point(tf.translation);
            assert!(!proj.is_offroad, "slot {slot} should be on road");
        }
    }
}
