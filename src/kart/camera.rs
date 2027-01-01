#[cfg(not(target_os = "android"))]
use bevy::core_pipeline::motion_blur::MotionBlur;
use bevy::prelude::*;

use crate::character::models::DriverHead;
use crate::controls::{ControlAction, ControlSettings};
use crate::kart::{Kart, LocalPlayerKart, RaceCamera};
use crate::state::{CameraMode, RaceSettings};

pub fn toggle_camera_view_input(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    controls: Res<ControlSettings>,
    mut settings: ResMut<RaceSettings>,
) {
    let mut toggle = controls.is_key_just_pressed(&keys, ControlAction::ToggleCamera);
    if controls.gamepad_enabled {
        for pad in &gamepads {
            if controls.is_pad_just_pressed(pad, ControlAction::ToggleCamera) {
                toggle = true;
            }
        }
    }
    if toggle {
        settings.camera_mode = settings.camera_mode.toggle();
    }
}

#[cfg(not(target_os = "android"))]
type RaceCamQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Projection, Option<&'static mut MotionBlur>),
    (With<RaceCamera>, Without<LocalPlayerKart>),
>;

#[cfg(target_os = "android")]
type RaceCamQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Projection),
    (With<RaceCamera>, Without<LocalPlayerKart>),
>;

pub fn update_race_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    controls: Res<ControlSettings>,
    settings: Res<RaceSettings>,
    kart_query: Query<(&Kart, &Transform), With<LocalPlayerKart>>,
    mut cam_query: RaceCamQuery,
    mut heads: Query<(&DriverHead, &mut Visibility)>,
) {
    let Ok((kart, kart_tf)) = kart_query.single() else {
        return;
    };
    #[cfg(not(target_os = "android"))]
    let Ok((mut cam_tf, mut proj, mut motion_blur)) = cam_query.single_mut() else {
        return;
    };
    #[cfg(target_os = "android")]
    let Ok((mut cam_tf, mut proj)) = cam_query.single_mut() else {
        return;
    };

    let dt = time.delta_secs().clamp(0.0, 0.05);
    let mut look_back = controls.is_key_pressed(&keys, ControlAction::LookBehind);
    if controls.gamepad_enabled {
        for pad in &gamepads {
            if controls.is_pad_pressed(pad, ControlAction::LookBehind) {
                look_back = true;
            }
        }
    }

    // Hide local driver head in First-Person Cockpit View to eliminate clipping; restore in Third-Person
    for (head, mut vis) in &mut heads {
        if head.kart_id == kart.kart_id {
            *vis = if settings.camera_mode == CameraMode::FirstPersonCockpit && !look_back {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        }
    }

    let boost_fov = if kart.boost_timer > 0.0 { 74.0_f32 } else { 62.0_f32 };
    if let Projection::Perspective(ref mut persp) = *proj {
        let target_fov = if settings.camera_mode == CameraMode::FirstPersonCockpit {
            (boost_fov + 6.0).to_radians()
        } else {
            boost_fov.to_radians()
        };
        persp.fov = persp.fov + (target_fov - persp.fov) * (8.0 * dt).min(1.0);
    }

    #[cfg(not(target_os = "android"))]
    if let Some(ref mut mb) = motion_blur {
        let speed_ratio = ((kart.speed.abs() - 18.0) / 26.0).clamp(0.0, 1.0);
        let target_shutter = if look_back {
            0.0
        } else if kart.boost_timer > 0.0 {
            0.62
        } else {
            speed_ratio * 0.36
        };
        mb.shutter_angle += (target_shutter - mb.shutter_angle) * (8.0 * dt).min(1.0);
    }

    match settings.camera_mode {
        CameraMode::ThirdPerson => {
            let local_cam_offset = if look_back {
                Vec3::new(0.0, 2.7, -6.2)
            } else {
                Vec3::new(0.0, 3.0, 7.0)
            };
            let local_look_target = if look_back {
                Vec3::new(0.0, 1.0, 8.0)
            } else {
                Vec3::new(0.0, 1.05, -6.5)
            };

            let desired_pos = kart_tf.transform_point(local_cam_offset);
            let look_target = kart_tf.transform_point(local_look_target);
            let alpha = (12.0 * dt).min(1.0);

            if cam_tf.translation.distance(desired_pos) > 25.0 {
                cam_tf.translation = desired_pos;
            } else {
                cam_tf.translation = cam_tf.translation.lerp(desired_pos, alpha);
            }
            let up = kart_tf.up().as_vec3().lerp(Vec3::Y, 0.65).normalize_or(Vec3::Y);
            cam_tf.look_at(look_target, up);
        }
        CameraMode::FirstPersonCockpit => {
            // Driver eye height behind steering wheel & over kart nose (-Z forward)
            let local_eye = if look_back {
                Vec3::new(0.0, 1.48, 0.35)
            } else {
                Vec3::new(0.0, 1.32, 0.08)
            };
            let local_look = if look_back {
                Vec3::new(0.0, 1.18, 12.0)
            } else {
                Vec3::new(0.0, 1.06, -12.0)
            };

            cam_tf.translation = kart_tf.transform_point(local_eye);
            let look_target = kart_tf.transform_point(local_look);

            // Slight dynamic roll lean into turns for tactile cockpit feel
            let base_up = kart_tf.up().as_vec3();
            let roll = if look_back { 0.0 } else { kart.steer_visual * 0.06 };
            let up = (base_up + kart_tf.right().as_vec3() * roll).normalize_or(Vec3::Y);
            cam_tf.look_at(look_target, up);
        }
    }
}
