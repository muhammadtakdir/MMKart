use std::path::Path;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

use crate::character::custom::{Accessory, CustomHumanConfig, HairStyle};
use crate::state::{CharacterId, GraphicsQuality};
use crate::track::pbr_assets::{mesh_with_tangents, PbrAssetStore};

#[derive(Component)]
pub struct KartWheel {
    pub is_front: bool,
}

#[derive(Component)]
pub struct SteeringWheel;

#[derive(Component)]
pub struct DriverHead {
    pub kart_id: u32,
}

#[derive(Component)]
pub struct ShieldBubble;

#[derive(Component)]
pub struct KartBrakeLight;

#[derive(Component)]
pub struct KartReverseLight;

#[derive(Component, Debug, Clone, Copy)]
pub struct ExhaustFlame {
    pub phase: f32,
    pub is_core: bool,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct HeatHazeShimmer {
    pub phase: f32,
}

#[derive(Resource)]
pub struct KartLightMaterials {
    pub brake_off: Handle<StandardMaterial>,
    pub brake_on: Handle<StandardMaterial>,
    pub reverse_off: Handle<StandardMaterial>,
    pub reverse_on: Handle<StandardMaterial>,
}

pub fn build_face_plate_mesh(head_radius: f32) -> Mesh {
    let cols = 18usize;
    let rows = 14usize;
    let max_az = 42.0_f32.to_radians();
    let max_el = 34.0_f32.to_radians();
    let r = head_radius + 0.012;

    let mut positions = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut normals = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut uvs = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut indices = Vec::with_capacity(cols * rows * 6);

    for iy in 0..=rows {
        let v = iy as f32 / rows as f32;
        let el = max_el * (1.0 - 2.0 * v);
        for ix in 0..=cols {
            let u = ix as f32 / cols as f32;
            let az = -max_az + (2.0 * max_az) * u;

            // Facing -Z (forward); u=0 is viewer's left (+X when looking from -Z toward +Z)
            let x = -r * el.cos() * az.sin();
            let y = r * el.sin();
            let z = -r * el.cos() * az.cos();

            let n = Vec3::new(x, y, z).normalize();
            positions.push([x, y, z]);
            normals.push([n.x, n.y, n.z]);
            uvs.push([u, v]);
        }
    }

    let stride = (cols + 1) as u32;
    for iy in 0..rows as u32 {
        for ix in 0..cols as u32 {
            let p00 = iy * stride + ix;
            let p10 = p00 + 1;
            let p01 = p00 + stride;
            let p11 = p01 + 1;
            indices.extend_from_slice(&[p00, p01, p11, p00, p11, p10]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_kart_visuals(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    pbr: Option<&PbrAssetStore>,
    quality: GraphicsQuality,
    kart_id: u32,
    character: CharacterId,
    custom: &CustomHumanConfig,
    face_texture: Handle<Image>,
) {
    let (body_rgb, accent_rgb) = if character == CharacterId::CustomHuman {
        (custom.kart_color, custom.kart_accent)
    } else {
        character.kart_colors()
    };

    let use_flake_maps = quality != GraphicsQuality::Low;
    let flake_normal = if use_flake_maps {
        pbr.map(|p| p.flake_normal.clone())
    } else {
        None
    };
    let flake_mr = if use_flake_maps {
        pbr.map(|p| p.flake_metallic_roughness.clone())
    } else {
        None
    };

    let body_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(body_rgb[0], body_rgb[1], body_rgb[2]),
        metallic: 0.54,
        perceptual_roughness: 0.24,
        reflectance: 0.88,
        clearcoat: if quality == GraphicsQuality::Low { 0.72 } else { 1.0 },
        clearcoat_perceptual_roughness: if quality == GraphicsQuality::Low {
            0.12
        } else {
            0.06
        },
        normal_map_texture: flake_normal,
        metallic_roughness_texture: flake_mr,
        ..default()
    });
    let accent_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(accent_rgb[0], accent_rgb[1], accent_rgb[2]),
        metallic: 0.36,
        perceptual_roughness: 0.26,
        clearcoat: if quality == GraphicsQuality::Low { 0.65 } else { 0.85 },
        clearcoat_perceptual_roughness: 0.10,
        ..default()
    });
    let dark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.11, 0.14),
        perceptual_roughness: 0.72,
        ..default()
    });
    let chrome_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.89, 0.94),
        metallic: 0.96,
        perceptual_roughness: 0.12,
        reflectance: 0.95,
        ..default()
    });
    let metal_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.70, 0.76),
        metallic: 0.86,
        perceptual_roughness: 0.22,
        ..default()
    });
    let tire_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.07, 0.07, 0.08),
        perceptual_roughness: 0.90,
        ..default()
    });
    let headlight_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.97, 0.88),
        emissive: LinearRgba::rgb(3.4, 3.2, 2.5),
        unlit: true,
        ..default()
    });
    let caliper_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.18, 0.14),
        metallic: 0.45,
        perceptual_roughness: 0.28,
        clearcoat: 0.9,
        ..default()
    });

    // Main sculpted chassis tub & tapered nose cone (forward = -Z)
    parent.spawn((
        Mesh3d(meshes.add(mesh_with_tangents(Cuboid::new(1.18, 0.22, 1.98)))),
        MeshMaterial3d(body_mat.clone()),
        Transform::from_xyz(0.0, 0.31, 0.0),
    ));
    // Sculpted sloped upper cowl
    parent.spawn((
        Mesh3d(meshes.add(mesh_with_tangents(Cuboid::new(0.86, 0.14, 0.90)))),
        MeshMaterial3d(body_mat.clone()),
        Transform::from_xyz(0.0, 0.43, -0.78).with_rotation(Quat::from_rotation_x(0.11)),
    ));
    // Tapered front nose & hood scoop
    parent.spawn((
        Mesh3d(meshes.add(mesh_with_tangents(Cuboid::new(0.76, 0.20, 0.64)))),
        MeshMaterial3d(body_mat.clone()),
        Transform::from_xyz(0.0, 0.33, -1.20).with_rotation(Quat::from_rotation_x(0.16)),
    ));
    // Front aerodynamic splitter lip
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.46, 0.07, 0.26))),
        MeshMaterial3d(dark_mat.clone()),
        Transform::from_xyz(0.0, 0.18, -1.46),
    ));
    // Center racing stripe & LED headlight pods on nose
    parent.spawn((
        Mesh3d(meshes.add(mesh_with_tangents(Cuboid::new(0.24, 0.04, 0.92)))),
        MeshMaterial3d(accent_mat.clone()),
        Transform::from_xyz(0.0, 0.49, -0.96).with_rotation(Quat::from_rotation_x(0.14)),
    ));
    for side in [-1.0f32, 1.0f32] {
        // Cheek fender fairing & LED headlight housing
        parent.spawn((
            Mesh3d(meshes.add(mesh_with_tangents(Cuboid::new(0.26, 0.18, 0.50)))),
            MeshMaterial3d(body_mat.clone()),
            Transform::from_xyz(side * 0.48, 0.34, -1.16)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.14, side * -0.14, 0.0)),
        ));
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.17, 0.07, 0.05))),
            MeshMaterial3d(headlight_mat.clone()),
            Transform::from_xyz(side * 0.44, 0.34, -1.42)
                .with_rotation(Quat::from_rotation_y(side * -0.14)),
        ));
    }

    // Sculpted side pods, recessed intake vents & wheel-arch flares
    for side in [-1.0f32, 1.0f32] {
        parent.spawn((
            Mesh3d(meshes.add(mesh_with_tangents(Cuboid::new(0.28, 0.25, 1.24)))),
            MeshMaterial3d(accent_mat.clone()),
            Transform::from_xyz(side * 0.65, 0.34, 0.06),
        ));
        // Dark side air intake vent scoop
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.10, 0.16, 0.42))),
            MeshMaterial3d(dark_mat.clone()),
            Transform::from_xyz(side * 0.76, 0.35, -0.16),
        ));
        // Rear fender shoulder aero flare
        parent.spawn((
            Mesh3d(meshes.add(mesh_with_tangents(Cuboid::new(0.24, 0.14, 0.56)))),
            MeshMaterial3d(body_mat.clone()),
            Transform::from_xyz(side * 0.64, 0.48, 0.68),
        ));
    }

    // Front impact bumper
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.42, 0.14, 0.14))),
        MeshMaterial3d(dark_mat.clone()),
        Transform::from_xyz(0.0, 0.26, -1.50),
    ));

    // Rear engine bay + carbon under-diffuser + twin chrome exhaust pipes + afterburner flames + lights
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.88, 0.38, 0.48))),
        MeshMaterial3d(dark_mat.clone()),
        Transform::from_xyz(0.0, 0.49, 0.88),
    ));
    for fin_x in [-0.36f32, -0.12, 0.12, 0.36] {
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.04, 0.16, 0.28))),
            MeshMaterial3d(dark_mat.clone()),
            Transform::from_xyz(fin_x, 0.23, 1.06),
        ));
    }

    let tail_housing_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.07, 0.08, 0.10),
        ..default()
    });
    let brake_off_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.06, 0.06),
        perceptual_roughness: 0.4,
        ..default()
    });
    let reverse_off_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.38, 0.40),
        perceptual_roughness: 0.4,
        ..default()
    });
    let tail_housing_mesh = meshes.add(Cuboid::new(0.28, 0.14, 0.08));
    let brake_lamp_mesh = meshes.add(Cuboid::new(0.22, 0.09, 0.06));
    let reverse_lamp_mesh = meshes.add(Cuboid::new(0.14, 0.08, 0.06));
    for side in [-1.0f32, 1.0f32] {
        // Outer red brake light housing & lens
        parent.spawn((
            Mesh3d(tail_housing_mesh.clone()),
            MeshMaterial3d(tail_housing_mat.clone()),
            Transform::from_xyz(side * 0.52, 0.46, 1.06),
        ));
        parent.spawn((
            KartBrakeLight,
            Mesh3d(brake_lamp_mesh.clone()),
            MeshMaterial3d(brake_off_mat.clone()),
            Transform::from_xyz(side * 0.52, 0.46, 1.09),
        ));
        // Inner white reverse light lens
        parent.spawn((
            KartReverseLight,
            Mesh3d(reverse_lamp_mesh.clone()),
            MeshMaterial3d(reverse_off_mat.clone()),
            Transform::from_xyz(side * 0.28, 0.46, 1.09),
        ));
    }

    // Twin chrome exhaust pipes, inner exhaust bores, afterburner flame cones & heat-haze planes
    let outer_flame_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.46, 0.10, 0.85),
        emissive: LinearRgba::rgb(7.5, 2.4, 0.35),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        ..default()
    });
    let inner_flame_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.96, 0.72, 0.95),
        emissive: LinearRgba::rgb(10.0, 8.2, 4.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        ..default()
    });
    let haze_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.82, 0.58, 0.14),
        emissive: LinearRgba::rgb(0.45, 0.22, 0.08),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let flame_cone = meshes.add(Cone::new(0.11, 0.62));
    let flame_core_cone = meshes.add(Cone::new(0.06, 0.42));
    let haze_quad = meshes.add(Plane3d::default().mesh().size(0.32, 0.62));

    for (idx, side) in [-0.26f32, 0.26f32].iter().enumerate() {
        parent.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.085, 0.40))),
            MeshMaterial3d(chrome_mat.clone()),
            Transform::from_xyz(*side, 0.54, 1.18).with_rotation(Quat::from_rotation_x(1.30)),
        ));
        parent.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.062, 0.42))),
            MeshMaterial3d(dark_mat.clone()),
            Transform::from_xyz(*side, 0.54, 1.19).with_rotation(Quat::from_rotation_x(1.30)),
        ));
        parent.spawn((
            ExhaustFlame {
                phase: idx as f32 * 1.9,
                is_core: false,
            },
            Mesh3d(flame_cone.clone()),
            MeshMaterial3d(outer_flame_mat.clone()),
            Transform::from_xyz(*side, 0.58, 1.56)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            Visibility::Hidden,
        ));
        parent.spawn((
            ExhaustFlame {
                phase: idx as f32 * 2.4 + 0.7,
                is_core: true,
            },
            Mesh3d(flame_core_cone.clone()),
            MeshMaterial3d(inner_flame_mat.clone()),
            Transform::from_xyz(*side, 0.58, 1.48)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            Visibility::Hidden,
        ));
        parent.spawn((
            HeatHazeShimmer {
                phase: idx as f32 * 2.7,
            },
            Mesh3d(haze_quad.clone()),
            MeshMaterial3d(haze_mat.clone()),
            Transform::from_xyz(*side, 0.60, 2.02),
            Visibility::Hidden,
        ));
    }

    // Swept aerodynamic rear wing + accent endplates
    parent.spawn((
        Mesh3d(meshes.add(mesh_with_tangents(Cuboid::new(1.40, 0.075, 0.34)))),
        MeshMaterial3d(body_mat.clone()),
        Transform::from_xyz(0.0, 0.96, 1.04).with_rotation(Quat::from_rotation_x(-0.10)),
    ));
    for side in [-0.71f32, 0.71f32] {
        parent.spawn((
            Mesh3d(meshes.add(mesh_with_tangents(Cuboid::new(0.05, 0.22, 0.40)))),
            MeshMaterial3d(accent_mat.clone()),
            Transform::from_xyz(side, 0.96, 1.04),
        ));
    }
    for side in [-0.42f32, 0.42f32] {
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.08, 0.36, 0.20))),
            MeshMaterial3d(dark_mat.clone()),
            Transform::from_xyz(side, 0.78, 0.98).with_rotation(Quat::from_rotation_x(0.16)),
        ));
    }
    // Bucket seat
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.62, 0.48, 0.14))),
        MeshMaterial3d(dark_mat.clone()),
        Transform::from_xyz(0.0, 0.62, 0.42).with_rotation(Quat::from_rotation_x(-0.18)),
    ));

    // Cockpit dashboard & steering column (visible in First-Person Cockpit View)
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.76, 0.18, 0.22))),
        MeshMaterial3d(dark_mat.clone()),
        Transform::from_xyz(0.0, 0.68, -0.58),
    ));
    // RPM / Boost LED bar on dash
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.42, 0.04, 0.04))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.32, 0.20),
            emissive: LinearRgba::rgb(0.9, 0.25, 0.15),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.78, -0.50),
    ));
    parent.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.04, 0.36))),
        MeshMaterial3d(metal_mat.clone()),
        Transform::from_xyz(0.0, 0.74, -0.44).with_rotation(Quat::from_rotation_x(-0.65)),
    ));

    // Rotating Steering Wheel + Hands
    let hand_color = if character == CharacterId::CustomHuman {
        custom.skin_tone
    } else {
        match character {
            CharacterId::Tux => [0.14, 0.16, 0.20],
            CharacterId::Wilber => [0.68, 0.42, 0.22],
            CharacterId::Gnu => [0.42, 0.28, 0.18],
            CharacterId::Konqi => [0.22, 0.72, 0.34],
            CharacterId::CustomHuman => custom.skin_tone,
        }
    };
    let hand_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(hand_color[0], hand_color[1], hand_color[2]),
        ..default()
    });
    parent
        .spawn((
            SteeringWheel,
            Transform::from_xyz(0.0, 0.88, -0.34).with_rotation(Quat::from_rotation_x(-0.55)),
            Visibility::default(),
        ))
        .with_children(|sw| {
            // Wheel outer segments (octagonal ring)
            let rim = meshes.add(Cuboid::new(0.11, 0.045, 0.04));
            let top_marker = materials.add(StandardMaterial {
                base_color: Color::srgb(0.92, 0.24, 0.20),
                ..default()
            });
            for i in 0..8 {
                let angle = (i as f32 / 8.0) * std::f32::consts::TAU;
                let r = 0.16;
                let mat = if i == 2 { top_marker.clone() } else { dark_mat.clone() };
                sw.spawn((
                    Mesh3d(rim.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(angle.cos() * r, angle.sin() * r, 0.0)
                        .with_rotation(Quat::from_rotation_z(angle + std::f32::consts::FRAC_PI_2)),
                ));
            }
            // Center hub & spokes
            sw.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.055, 0.04))),
                MeshMaterial3d(metal_mat.clone()),
                Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
            sw.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.28, 0.03, 0.025))),
                MeshMaterial3d(metal_mat.clone()),
            ));
            // Driver hands gripping left & right of wheel
            for side in [-1.0f32, 1.0f32] {
                sw.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.055))),
                    MeshMaterial3d(hand_mat.clone()),
                    Transform::from_xyz(side * 0.17, 0.02, 0.02),
                ));
            }
        });

    // 4 Multi-Spoke Alloy Wheels + Red Brake Calipers
    let front_tire = meshes.add(Cylinder::new(0.25, 0.20));
    let rear_tire = meshes.add(Cylinder::new(0.29, 0.26));
    let rim_ring_f = meshes.add(Cylinder::new(0.155, 0.215));
    let rim_ring_r = meshes.add(Cylinder::new(0.175, 0.275));
    let spoke_f = meshes.add(Cuboid::new(0.225, 0.26, 0.035));
    let spoke_r = meshes.add(Cuboid::new(0.285, 0.30, 0.042));
    let center_cap = meshes.add(Cylinder::new(0.06, 0.29));
    let caliper_mesh = meshes.add(Cuboid::new(0.12, 0.12, 0.14));
    let wheel_spots = [
        (-0.76, 0.25, -0.82, true),
        (0.76, 0.25, -0.82, true),
        (-0.82, 0.29, 0.78, false),
        (0.82, 0.29, 0.78, false),
    ];
    for (x, y, z, is_front) in wheel_spots {
        parent
            .spawn((
                KartWheel { is_front },
                Transform::from_xyz(x, y, z),
                Visibility::default(),
            ))
            .with_children(|w| {
                let (tire, rim, spoke) = if is_front {
                    (front_tire.clone(), rim_ring_f.clone(), spoke_f.clone())
                } else {
                    (rear_tire.clone(), rim_ring_r.clone(), spoke_r.clone())
                };
                w.spawn((
                    Mesh3d(tire),
                    MeshMaterial3d(tire_mat.clone()),
                    Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                ));
                if quality == GraphicsQuality::Low {
                    w.spawn((
                        Mesh3d(rim),
                        MeshMaterial3d(chrome_mat.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(
                            std::f32::consts::FRAC_PI_2,
                        )),
                    ));
                    w.spawn((
                        Mesh3d(center_cap.clone()),
                        MeshMaterial3d(caliper_mat.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(
                            std::f32::consts::FRAC_PI_2,
                        )),
                    ));
                } else {
                    w.spawn((
                        Mesh3d(rim),
                        MeshMaterial3d(dark_mat.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(
                            std::f32::consts::FRAC_PI_2,
                        )),
                    ));
                    // 3 crossed alloy spoke bars (6-spoke racing wheel silhouette)
                    for s_idx in 0..3 {
                        let ang = s_idx as f32 * (std::f32::consts::PI / 3.0);
                        w.spawn((
                            Mesh3d(spoke.clone()),
                            MeshMaterial3d(chrome_mat.clone()),
                            Transform::from_rotation(Quat::from_rotation_x(ang)),
                        ));
                    }
                    w.spawn((
                        Mesh3d(center_cap.clone()),
                        MeshMaterial3d(caliper_mat.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(
                            std::f32::consts::FRAC_PI_2,
                        )),
                    ));
                    // Brake caliper block
                    let cal_x = if x < 0.0 { 0.05 } else { -0.05 };
                    w.spawn((
                        Mesh3d(caliper_mesh.clone()),
                        MeshMaterial3d(caliper_mat.clone()),
                        Transform::from_xyz(cal_x, 0.09, -0.07),
                    ));
                }
            });
    }

    // Shield bubble (hidden unless shield active)
    parent.spawn((
        ShieldBubble,
        Mesh3d(meshes.add(Sphere::new(1.55))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.20, 0.65, 0.98, 0.26),
            alpha_mode: AlphaMode::Blend,
            emissive: LinearRgba::rgb(0.1, 0.45, 0.9),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.75, 0.0),
        Visibility::Hidden,
    ));

    // Check for optional imported STK glTF model on disk (for Tux, Wilber, Gnu, Konqi)
    if character != CharacterId::CustomHuman {
        let rel_path = format!("characters/{}/model.glb", character.slug());
        let disk_path = Path::new("assets").join(&rel_path);
        if disk_path.exists() {
            let scene_handle = asset_server.load(format!("{rel_path}#Scene0"));
            parent.spawn((
                DriverHead { kart_id },
                SceneRoot(scene_handle),
                Transform::from_xyz(0.0, 0.45, 0.16),
                Visibility::Visible,
            ));
            return;
        }
    }

    // Spawn built-in original procedural 3D driver
    match character {
        CharacterId::Tux => spawn_tux_driver(parent, meshes, materials, kart_id),
        CharacterId::Wilber => spawn_wilber_driver(parent, meshes, materials, kart_id),
        CharacterId::Gnu => spawn_gnu_driver(parent, meshes, materials, kart_id),
        CharacterId::Konqi => spawn_konqi_driver(parent, meshes, materials, kart_id),
        CharacterId::CustomHuman => {
            spawn_custom_human_driver(parent, meshes, materials, kart_id, custom, face_texture)
        }
    }
}

fn spawn_tux_driver(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    kart_id: u32,
) {
    let black = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.11, 0.14),
        ..default()
    });
    let white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.97, 0.98),
        ..default()
    });
    let orange = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.56, 0.12),
        ..default()
    });
    let eye_black = materials.add(StandardMaterial {
        base_color: Color::srgb(0.04, 0.04, 0.06),
        ..default()
    });

    // Torso
    parent.spawn((
        Mesh3d(meshes.add(Sphere::new(0.32))),
        MeshMaterial3d(black.clone()),
        Transform::from_xyz(0.0, 0.72, 0.20).with_scale(Vec3::new(1.0, 1.15, 0.9)),
    ));
    parent.spawn((
        Mesh3d(meshes.add(Sphere::new(0.25))),
        MeshMaterial3d(white.clone()),
        Transform::from_xyz(0.0, 0.70, 0.08).with_scale(Vec3::new(0.92, 1.05, 0.65)),
    ));

    // Head (hidden in cockpit mode)
    parent
        .spawn((
            DriverHead { kart_id },
            Transform::from_xyz(0.0, 1.22, 0.16),
            Visibility::Visible,
        ))
        .with_children(|h| {
            h.spawn((
                Mesh3d(meshes.add(Sphere::new(0.27))),
                MeshMaterial3d(black),
            ));
            // Beak pointing forward (-Z)
            h.spawn((
                Mesh3d(meshes.add(Cone::new(0.11, 0.26))),
                MeshMaterial3d(orange),
                Transform::from_xyz(0.0, -0.02, -0.30)
                    .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
            ));
            for side in [-1.0f32, 1.0f32] {
                h.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.075))),
                    MeshMaterial3d(white.clone()),
                    Transform::from_xyz(side * 0.10, 0.07, -0.22),
                ));
                h.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.04))),
                    MeshMaterial3d(eye_black.clone()),
                    Transform::from_xyz(side * 0.10, 0.07, -0.28),
                ));
            }
        });
}

fn spawn_wilber_driver(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    kart_id: u32,
) {
    let coat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.34, 0.24),
        ..default()
    });
    let tan = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.60, 0.42),
        ..default()
    });
    let nose_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.08, 0.10),
        ..default()
    });

    parent.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.24, 0.50))),
        MeshMaterial3d(coat.clone()),
        Transform::from_xyz(0.0, 0.72, 0.20),
    ));

    parent
        .spawn((
            DriverHead { kart_id },
            Transform::from_xyz(0.0, 1.22, 0.16),
            Visibility::Visible,
        ))
        .with_children(|h| {
            h.spawn((
                Mesh3d(meshes.add(Sphere::new(0.26))),
                MeshMaterial3d(coat.clone()),
            ));
            // Snout (-Z)
            h.spawn((
                Mesh3d(meshes.add(Sphere::new(0.14))),
                MeshMaterial3d(tan),
                Transform::from_xyz(0.0, -0.05, -0.24).with_scale(Vec3::new(1.0, 0.85, 1.25)),
            ));
            h.spawn((
                Mesh3d(meshes.add(Sphere::new(0.05))),
                MeshMaterial3d(nose_mat.clone()),
                Transform::from_xyz(0.0, -0.02, -0.39),
            ));
            // Pointed ears
            for side in [-1.0f32, 1.0f32] {
                h.spawn((
                    Mesh3d(meshes.add(Cone::new(0.09, 0.24))),
                    MeshMaterial3d(coat.clone()),
                    Transform::from_xyz(side * 0.18, 0.25, 0.0)
                        .with_rotation(Quat::from_rotation_z(-side * 0.25)),
                ));
                h.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.045))),
                    MeshMaterial3d(nose_mat.clone()),
                    Transform::from_xyz(side * 0.11, 0.06, -0.24),
                ));
            }
        });
}

fn spawn_gnu_driver(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    kart_id: u32,
) {
    let fur = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.24, 0.16),
        ..default()
    });
    let beard = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.14, 0.10),
        ..default()
    });
    let horn = materials.add(StandardMaterial {
        base_color: Color::srgb(0.90, 0.86, 0.74),
        ..default()
    });

    parent.spawn((
        Mesh3d(meshes.add(Sphere::new(0.34))),
        MeshMaterial3d(fur.clone()),
        Transform::from_xyz(0.0, 0.74, 0.20),
    ));

    parent
        .spawn((
            DriverHead { kart_id },
            Transform::from_xyz(0.0, 1.24, 0.16),
            Visibility::Visible,
        ))
        .with_children(|h| {
            h.spawn((
                Mesh3d(meshes.add(Sphere::new(0.28))),
                MeshMaterial3d(fur),
            ));
            h.spawn((
                Mesh3d(meshes.add(Cone::new(0.16, 0.28))),
                MeshMaterial3d(beard.clone()),
                Transform::from_xyz(0.0, -0.22, -0.18)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
            ));
            for side in [-1.0f32, 1.0f32] {
                h.spawn((
                    Mesh3d(meshes.add(Cone::new(0.07, 0.30))),
                    MeshMaterial3d(horn.clone()),
                    Transform::from_xyz(side * 0.24, 0.22, -0.02)
                        .with_rotation(Quat::from_rotation_z(-side * 0.8)),
                ));
                h.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.045))),
                    MeshMaterial3d(beard.clone()),
                    Transform::from_xyz(side * 0.12, 0.06, -0.26),
                ));
            }
        });
}

fn spawn_konqi_driver(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    kart_id: u32,
) {
    let green = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.68, 0.34),
        ..default()
    });
    let belly = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.84, 0.32),
        ..default()
    });
    let horn = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.72, 0.24),
        ..default()
    });
    let eye = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.06, 0.08),
        ..default()
    });

    parent.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.24, 0.48))),
        MeshMaterial3d(green.clone()),
        Transform::from_xyz(0.0, 0.72, 0.20),
    ));
    parent.spawn((
        Mesh3d(meshes.add(Sphere::new(0.20))),
        MeshMaterial3d(belly),
        Transform::from_xyz(0.0, 0.70, 0.08).with_scale(Vec3::new(0.85, 1.1, 0.6)),
    ));

    parent
        .spawn((
            DriverHead { kart_id },
            Transform::from_xyz(0.0, 1.22, 0.16),
            Visibility::Visible,
        ))
        .with_children(|h| {
            h.spawn((
                Mesh3d(meshes.add(Sphere::new(0.26))),
                MeshMaterial3d(green.clone()),
            ));
            h.spawn((
                Mesh3d(meshes.add(Sphere::new(0.15))),
                MeshMaterial3d(green),
                Transform::from_xyz(0.0, -0.04, -0.25).with_scale(Vec3::new(1.1, 0.8, 1.2)),
            ));
            for side in [-1.0f32, 1.0f32] {
                h.spawn((
                    Mesh3d(meshes.add(Cone::new(0.06, 0.22))),
                    MeshMaterial3d(horn.clone()),
                    Transform::from_xyz(side * 0.14, 0.26, 0.04)
                        .with_rotation(Quat::from_rotation_z(-side * 0.3)),
                ));
                h.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.042))),
                    MeshMaterial3d(eye.clone()),
                    Transform::from_xyz(side * 0.11, 0.07, -0.24),
                ));
            }
        });
}

fn spawn_custom_human_driver(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    kart_id: u32,
    custom: &CustomHumanConfig,
    face_texture: Handle<Image>,
) {
    let skin_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(custom.skin_tone[0], custom.skin_tone[1], custom.skin_tone[2]),
        perceptual_roughness: 0.72,
        ..default()
    });
    let outfit_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(
            custom.outfit_color[0],
            custom.outfit_color[1],
            custom.outfit_color[2],
        ),
        perceptual_roughness: 0.65,
        ..default()
    });
    let hair_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(custom.hair_color[0], custom.hair_color[1], custom.hair_color[2]),
        perceptual_roughness: 0.75,
        ..default()
    });
    let face_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(face_texture),
        alpha_mode: AlphaMode::Blend,
        unlit: false,
        perceptual_roughness: 0.7,
        ..default()
    });

    // Racing suit torso + shoulders + neck
    parent.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.24, 0.50))),
        MeshMaterial3d(outfit_mat.clone()),
        Transform::from_xyz(0.0, 0.72, 0.20),
    ));
    parent.spawn((
        Mesh3d(meshes.add(Sphere::new(0.11))),
        MeshMaterial3d(outfit_mat.clone()),
        Transform::from_xyz(-0.24, 0.88, 0.16),
    ));
    parent.spawn((
        Mesh3d(meshes.add(Sphere::new(0.11))),
        MeshMaterial3d(outfit_mat),
        Transform::from_xyz(0.24, 0.88, 0.16),
    ));
    parent.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.08, 0.16))),
        MeshMaterial3d(skin_mat.clone()),
        Transform::from_xyz(0.0, 1.00, 0.17),
    ));

    // Head + Custom Photo Face Plate + Hair + Accessory
    let head_r = 0.27;
    parent
        .spawn((
            DriverHead { kart_id },
            Transform::from_xyz(0.0, 1.24, 0.16),
            Visibility::Visible,
        ))
        .with_children(|h| {
            // Head sphere
            h.spawn((
                Mesh3d(meshes.add(Sphere::new(head_r))),
                MeshMaterial3d(skin_mat.clone()),
            ));
            // Ears
            for side in [-1.0f32, 1.0f32] {
                h.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.065))),
                    MeshMaterial3d(skin_mat.clone()),
                    Transform::from_xyz(side * (head_r + 0.01), -0.01, 0.02)
                        .with_scale(Vec3::new(0.55, 1.0, 0.8)),
                ));
            }
            // Curved UV Face Plate (maps uploaded/cartoonized photo cleanly)
            h.spawn((
                Mesh3d(meshes.add(build_face_plate_mesh(head_r))),
                MeshMaterial3d(face_mat),
            ));

            // Hair style geometry
            match custom.hair_style {
                HairStyle::Spiky => {
                    h.spawn((
                        Mesh3d(meshes.add(Sphere::new(head_r * 0.98))),
                        MeshMaterial3d(hair_mat.clone()),
                        Transform::from_xyz(0.0, 0.08, 0.06),
                    ));
                    let spike = meshes.add(Cone::new(0.09, 0.24));
                    for (x, y, z, rx, rz) in [
                        (0.0, 0.30, -0.02, -0.2, 0.0),
                        (-0.14, 0.26, 0.02, -0.1, 0.45),
                        (0.14, 0.26, 0.02, -0.1, -0.45),
                        (0.0, 0.24, 0.14, 0.35, 0.0),
                        (-0.12, 0.20, 0.16, 0.35, 0.35),
                        (0.12, 0.20, 0.16, 0.35, -0.35),
                    ] {
                        h.spawn((
                            Mesh3d(spike.clone()),
                            MeshMaterial3d(hair_mat.clone()),
                            Transform::from_xyz(x, y, z)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, rx, 0.0, rz)),
                        ));
                    }
                }
                HairStyle::Bob => {
                    h.spawn((
                        Mesh3d(meshes.add(Sphere::new(head_r * 1.07))),
                        MeshMaterial3d(hair_mat.clone()),
                        Transform::from_xyz(0.0, 0.06, 0.05)
                            .with_scale(Vec3::new(1.06, 0.98, 1.02)),
                    ));
                    for side in [-1.0f32, 1.0f32] {
                        h.spawn((
                            Mesh3d(meshes.add(Cuboid::new(0.10, 0.28, 0.26))),
                            MeshMaterial3d(hair_mat.clone()),
                            Transform::from_xyz(side * 0.24, -0.04, 0.04),
                        ));
                    }
                }
                HairStyle::Curly => {
                    let puff = meshes.add(Sphere::new(0.11));
                    for (x, y, z) in [
                        (0.0, 0.27, 0.0),
                        (-0.14, 0.24, 0.0),
                        (0.14, 0.24, 0.0),
                        (-0.22, 0.14, 0.04),
                        (0.22, 0.14, 0.04),
                        (0.0, 0.22, 0.16),
                        (-0.14, 0.18, 0.18),
                        (0.14, 0.18, 0.18),
                        (0.0, 0.10, 0.24),
                    ] {
                        h.spawn((
                            Mesh3d(puff.clone()),
                            MeshMaterial3d(hair_mat.clone()),
                            Transform::from_xyz(x, y, z),
                        ));
                    }
                }
                HairStyle::RacingCap => {
                    let cap_mat = materials.add(StandardMaterial {
                        base_color: Color::srgb(
                            custom.kart_color[0],
                            custom.kart_color[1],
                            custom.kart_color[2],
                        ),
                        ..default()
                    });
                    h.spawn((
                        Mesh3d(meshes.add(Sphere::new(head_r * 1.05))),
                        MeshMaterial3d(cap_mat.clone()),
                        Transform::from_xyz(0.0, 0.10, 0.02)
                            .with_scale(Vec3::new(1.02, 0.72, 1.05)),
                    ));
                    // Cap brim facing forward (-Z)
                    h.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.36, 0.04, 0.24))),
                        MeshMaterial3d(cap_mat),
                        Transform::from_xyz(0.0, 0.15, -0.26).with_rotation(Quat::from_rotation_x(0.12)),
                    ));
                }
                HairStyle::Bald => {}
            }

            // Accessories
            match custom.accessory {
                Accessory::None => {}
                Accessory::Sunglasses => {
                    let frame = materials.add(StandardMaterial {
                        base_color: Color::srgb(0.08, 0.09, 0.11),
                        metallic: 0.4,
                        ..default()
                    });
                    for side in [-1.0f32, 1.0f32] {
                        h.spawn((
                            Mesh3d(meshes.add(Cuboid::new(0.12, 0.075, 0.04))),
                            MeshMaterial3d(frame.clone()),
                            Transform::from_xyz(side * 0.095, 0.03, -0.285),
                        ));
                    }
                    h.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.08, 0.022, 0.03))),
                        MeshMaterial3d(frame),
                        Transform::from_xyz(0.0, 0.045, -0.285),
                    ));
                }
                Accessory::RacingGoggles => {
                    let strap = materials.add(StandardMaterial {
                        base_color: Color::srgb(0.88, 0.24, 0.20),
                        ..default()
                    });
                    let lens = materials.add(StandardMaterial {
                        base_color: Color::srgba(0.25, 0.75, 0.95, 0.65),
                        alpha_mode: AlphaMode::Blend,
                        metallic: 0.3,
                        ..default()
                    });
                    h.spawn((
                        Mesh3d(meshes.add(Cylinder::new(head_r * 1.04, 0.06))),
                        MeshMaterial3d(strap),
                        Transform::from_xyz(0.0, 0.06, 0.0),
                    ));
                    for side in [-1.0f32, 1.0f32] {
                        h.spawn((
                            Mesh3d(meshes.add(Cylinder::new(0.065, 0.05))),
                            MeshMaterial3d(lens.clone()),
                            Transform::from_xyz(side * 0.095, 0.05, -0.27)
                                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                        ));
                    }
                }
                Accessory::HelmetVisor => {
                    let shell = materials.add(StandardMaterial {
                        base_color: Color::srgb(0.92, 0.93, 0.96),
                        metallic: 0.3,
                        perceptual_roughness: 0.25,
                        ..default()
                    });
                    let visor = materials.add(StandardMaterial {
                        base_color: Color::srgba(0.12, 0.18, 0.28, 0.55),
                        alpha_mode: AlphaMode::Blend,
                        metallic: 0.5,
                        ..default()
                    });
                    h.spawn((
                        Mesh3d(meshes.add(Sphere::new(head_r * 1.14))),
                        MeshMaterial3d(shell),
                        Transform::from_xyz(0.0, 0.06, 0.07)
                            .with_scale(Vec3::new(1.05, 0.95, 1.0)),
                    ));
                    h.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.38, 0.13, 0.10))),
                        MeshMaterial3d(visor),
                        Transform::from_xyz(0.0, 0.04, -0.27),
                    ));
                }
            }
        });
}
