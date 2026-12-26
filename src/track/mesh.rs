use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

use crate::state::RaceEntity;
use crate::track::osm_import::{CustomTrackTheme, TrackBuilding};
use crate::track::spline::TrackSpline;

#[derive(Component, Debug, Clone)]
pub struct BoostPad {
    pub s: f32,
    pub lateral: f32,
    pub half_width: f32,
    pub half_length: f32,
}

pub fn build_road_and_curb_meshes(spline: &TrackSpline, theme: CustomTrackTheme) -> (Mesh, Mesh, Mesh) {
    let n = spline.samples.len();

    let (road_dark, road_edge, dash_color, curb_a, curb_b, ground_a, ground_b) = match theme {
        CustomTrackTheme::Meadow => (
            [0.14, 0.15, 0.17, 1.0],
            [0.20, 0.21, 0.24, 1.0],
            [0.86, 0.87, 0.90, 1.0],
            [0.82, 0.16, 0.16, 1.0],
            [0.94, 0.94, 0.94, 1.0],
            [0.16, 0.44, 0.18, 1.0],
            [0.22, 0.52, 0.22, 1.0],
        ),
        CustomTrackTheme::Canyon => (
            [0.18, 0.16, 0.15, 1.0],
            [0.28, 0.23, 0.20, 1.0],
            [0.92, 0.78, 0.40, 1.0],
            [0.86, 0.36, 0.12, 1.0],
            [0.94, 0.90, 0.82, 1.0],
            [0.62, 0.32, 0.18, 1.0],
            [0.72, 0.42, 0.24, 1.0],
        ),
        CustomTrackTheme::CityAsphalt => (
            [0.12, 0.13, 0.16, 1.0],
            [0.22, 0.24, 0.27, 1.0],
            [0.92, 0.88, 0.46, 1.0],
            [0.82, 0.18, 0.18, 1.0],
            [0.90, 0.91, 0.94, 1.0],
            [0.25, 0.27, 0.31, 1.0],
            [0.29, 0.31, 0.35, 1.0],
        ),
    };

    // 1. Road ribbon mesh (5 vertices across per sample: -half, -0.35, 0.0, +0.35, +half)
    let mut r_pos = Vec::new();
    let mut r_norm = Vec::new();
    let mut r_uv = Vec::new();
    let mut r_col = Vec::new();
    let mut r_idx = Vec::new();

    for i in 0..=n {
        let s = &spline.samples[i % n];
        let half = s.road_width * 0.5;
        let is_dash = (i / 2) % 2 == 0;
        let is_start_strip = i < 2 || i >= n - 1;
        let center_col = if is_start_strip {
            [0.95, 0.95, 0.95, 1.0]
        } else if is_dash {
            dash_color
        } else {
            road_dark
        };

        let offsets = [-half, -0.32, 0.0, 0.32, half];
        let cols = [road_edge, road_dark, center_col, road_dark, road_edge];
        let v_coord = i as f32 * 0.25;

        for (k, &lat) in offsets.iter().enumerate() {
            let p = s.pos + s.right * lat + s.up * 0.02;
            r_pos.push([p.x, p.y, p.z]);
            r_norm.push([s.up.x, s.up.y, s.up.z]);
            r_uv.push([k as f32 / 4.0, v_coord]);
            r_col.push(cols[k]);
        }
    }

    let stride = 5u32;
    for i in 0..n as u32 {
        let row0 = i * stride;
        let row1 = (i + 1) * stride;
        for col in 0..(stride - 1) {
            let a = row0 + col;
            let b = row0 + col + 1;
            let c = row1 + col;
            let d = row1 + col + 1;
            r_idx.extend_from_slice(&[a, b, d, a, d, c]);
        }
    }

    let mut road_mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    road_mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, r_pos);
    road_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, r_norm);
    road_mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, r_uv);
    road_mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, r_col);
    road_mesh.insert_indices(Indices::U32(r_idx));

    // 2. Curb strips on left and right edges (segmented quads so colors stay crisp)
    let mut c_pos = Vec::new();
    let mut c_norm = Vec::new();
    let mut c_uv = Vec::new();
    let mut c_col = Vec::new();
    let mut c_idx = Vec::new();

    for i in 0..n {
        let s0 = &spline.samples[i];
        let s1 = &spline.samples[(i + 1) % n];
        let col = if (i / 2) % 2 == 0 { curb_a } else { curb_b };
        let h0 = s0.road_width * 0.5;
        let h1 = s1.road_width * 0.5;
        let curb_w = 1.05;

        for side in [-1.0f32, 1.0f32] {
            let base = c_pos.len() as u32;
            let inner0 = s0.pos + s0.right * (side * h0) + s0.up * 0.03;
            let outer0 = s0.pos + s0.right * (side * (h0 + curb_w)) + s0.up * 0.08;
            let inner1 = s1.pos + s1.right * (side * h1) + s1.up * 0.03;
            let outer1 = s1.pos + s1.right * (side * (h1 + curb_w)) + s1.up * 0.08;

            let (p0, p1, p2, p3) = if side < 0.0 {
                (outer0, inner0, outer1, inner1)
            } else {
                (inner0, outer0, inner1, outer1)
            };

            c_pos.push([p0.x, p0.y, p0.z]);
            c_pos.push([p1.x, p1.y, p1.z]);
            c_pos.push([p2.x, p2.y, p2.z]);
            c_pos.push([p3.x, p3.y, p3.z]);

            let nrm = s0.up.lerp(s1.up, 0.5).normalize_or(Vec3::Y);
            for _ in 0..4 {
                c_norm.push([nrm.x, nrm.y, nrm.z]);
                c_col.push(col);
            }
            c_uv.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]);
            c_idx.extend_from_slice(&[base, base + 1, base + 3, base, base + 3, base + 2]);
        }
    }

    let mut curb_mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    curb_mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, c_pos);
    curb_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, c_norm);
    curb_mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, c_uv);
    curb_mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, c_col);
    curb_mesh.insert_indices(Indices::U32(c_idx));

    // 3. Terrain shoulder / ground skirt flanking the track
    let mut g_pos = Vec::new();
    let mut g_norm = Vec::new();
    let mut g_uv = Vec::new();
    let mut g_col = Vec::new();
    let mut g_idx = Vec::new();

    for i in 0..n {
        let s0 = &spline.samples[i];
        let s1 = &spline.samples[(i + 1) % n];
        let col = if (i / 4) % 2 == 0 { ground_a } else { ground_b };
        let h0 = s0.road_width * 0.5 + 0.9;
        let h1 = s1.road_width * 0.5 + 0.9;
        let skirt = 22.0;

        for side in [-1.0f32, 1.0f32] {
            let base = g_pos.len() as u32;
            let in0 = s0.pos + s0.right * (side * h0) - Vec3::Y * 0.05;
            let out0 = s0.pos + s0.right * (side * (h0 + skirt)) - Vec3::Y * 1.4;
            let in1 = s1.pos + s1.right * (side * h1) - Vec3::Y * 0.05;
            let out1 = s1.pos + s1.right * (side * (h1 + skirt)) - Vec3::Y * 1.4;

            let (p0, p1, p2, p3) = if side < 0.0 {
                (out0, in0, out1, in1)
            } else {
                (in0, out0, in1, out1)
            };
            g_pos.extend_from_slice(&[
                [p0.x, p0.y, p0.z],
                [p1.x, p1.y, p1.z],
                [p2.x, p2.y, p2.z],
                [p3.x, p3.y, p3.z],
            ]);
            for _ in 0..4 {
                g_norm.push([0.0, 1.0, 0.0]);
                g_col.push(col);
            }
            g_uv.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]);
            g_idx.extend_from_slice(&[base, base + 1, base + 3, base, base + 3, base + 2]);
        }
    }

    let mut ground_mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    ground_mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, g_pos);
    ground_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, g_norm);
    ground_mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, g_uv);
    ground_mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, g_col);
    ground_mesh.insert_indices(Indices::U32(g_idx));

    (road_mesh, curb_mesh, ground_mesh)
}

pub fn spawn_track_environment(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    spline: &TrackSpline,
    theme: CustomTrackTheme,
    buildings: &[TrackBuilding],
) {
    let (road_mesh, curb_mesh, ground_mesh) = build_road_and_curb_meshes(spline, theme);

    let neutral_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.88,
        ..default()
    });
    let ground_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.96,
        ..default()
    });

    // Base valley/desert/city floor plane below the track
    let base_floor_color = match theme {
        CustomTrackTheme::Meadow => Color::srgb(0.15, 0.38, 0.16),
        CustomTrackTheme::Canyon => Color::srgb(0.55, 0.28, 0.16),
        CustomTrackTheme::CityAsphalt => Color::srgb(0.20, 0.24, 0.22),
    };
    commands.spawn((
        RaceEntity,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(900.0, 900.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: base_floor_color,
            perceptual_roughness: 0.98,
            ..default()
        })),
        Transform::from_xyz(80.0, -2.2, 0.0),
    ));

    commands.spawn((
        RaceEntity,
        Mesh3d(meshes.add(road_mesh)),
        MeshMaterial3d(neutral_mat.clone()),
    ));
    commands.spawn((
        RaceEntity,
        Mesh3d(meshes.add(curb_mesh)),
        MeshMaterial3d(neutral_mat),
    ));
    commands.spawn((
        RaceEntity,
        Mesh3d(meshes.add(ground_mesh)),
        MeshMaterial3d(ground_mat),
    ));

    // Start/Finish Gantry at s = 0
    let start_sample = spline.sample_at_distance(0.0);
    let gantry_rot = Quat::from_mat3(&Mat3::from_cols(
        start_sample.right,
        start_sample.up,
        -start_sample.forward,
    ));
    let half_w = start_sample.road_width * 0.5 + 1.4;
    let pillar_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.24, 0.28),
        metallic: 0.4,
        ..default()
    });
    let banner_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.22, 0.20),
        ..default()
    });
    let checker_white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.95, 0.96),
        ..default()
    });
    let checker_black = materials.add(StandardMaterial {
        base_color: Color::srgb(0.09, 0.10, 0.12),
        ..default()
    });

    commands
        .spawn((
            RaceEntity,
            Transform::from_translation(start_sample.pos).with_rotation(gantry_rot),
            Visibility::default(),
        ))
        .with_children(|p| {
            let pillar = meshes.add(Cuboid::new(0.7, 6.4, 0.7));
            p.spawn((
                Mesh3d(pillar.clone()),
                MeshMaterial3d(pillar_mat.clone()),
                Transform::from_xyz(-half_w, 3.2, 0.0),
            ));
            p.spawn((
                Mesh3d(pillar),
                MeshMaterial3d(pillar_mat),
                Transform::from_xyz(half_w, 3.2, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(half_w * 2.0 + 1.2, 1.35, 0.9))),
                MeshMaterial3d(banner_mat),
                Transform::from_xyz(0.0, 6.2, 0.0),
            ));

            // Checkered start line blocks flush on road
            let sq = meshes.add(Cuboid::new(1.25, 0.05, 1.25));
            let cols = (start_sample.road_width / 1.3) as i32;
            for ix in -(cols / 2)..=(cols / 2) {
                for iz in 0..2 {
                    let mat = if (ix + iz) % 2 == 0 {
                        checker_white.clone()
                    } else {
                        checker_black.clone()
                    };
                    p.spawn((
                        Mesh3d(sq.clone()),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(ix as f32 * 1.25, 0.04, (iz as f32 - 0.5) * 1.25),
                    ));
                }
            }
        });

    // Guardrail posts every 6 samples
    let post_mesh = meshes.add(Cuboid::new(0.28, 1.0, 0.28));
    let post_mat = materials.add(StandardMaterial {
        base_color: match theme {
            CustomTrackTheme::Meadow => Color::srgb(0.54, 0.36, 0.20),
            CustomTrackTheme::Canyon => Color::srgb(0.40, 0.36, 0.34),
            CustomTrackTheme::CityAsphalt => Color::srgb(0.58, 0.62, 0.68),
        },
        ..default()
    });

    for i in (0..spline.samples.len()).step_by(6) {
        let s = &spline.samples[i];
        let offset = s.road_width * 0.5 + 5.2;
        for side in [-1.0f32, 1.0f32] {
            let p = s.pos + s.right * (side * offset) + s.up * 0.45;
            commands.spawn((
                RaceEntity,
                Mesh3d(post_mesh.clone()),
                MeshMaterial3d(post_mat.clone()),
                Transform::from_translation(p),
            ));
        }
    }

    // Boost Pads at 4 strategic track positions
    let pad_mesh = meshes.add(Cuboid::new(2.8, 0.07, 4.6));
    let pad_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.85, 0.95),
        emissive: LinearRgba::rgb(0.1, 0.8, 1.2),
        ..default()
    });
    let pad_spots = [
        (0.14, -2.5),
        (0.38, 2.5),
        (0.62, -2.0),
        (0.84, 2.2),
    ];
    for (frac, lat) in pad_spots {
        let dist = spline.total_length * frac;
        let sample = spline.sample_at_distance(dist);
        let rot = Quat::from_mat3(&Mat3::from_cols(
            sample.right,
            sample.up,
            -sample.forward,
        ));
        let pos = sample.pos + sample.right * lat + sample.up * 0.06;
        commands.spawn((
            RaceEntity,
            BoostPad {
                s: dist,
                lateral: lat,
                half_width: 1.6,
                half_length: 2.6,
            },
            Mesh3d(pad_mesh.clone()),
            MeshMaterial3d(pad_mat.clone()),
            Transform::from_translation(pos).with_rotation(rot),
        ));
    }

    // Scenery props (trees for Meadow, sandstone spires for Canyon, buildings for OSM City)
    spawn_scenery_props(commands, meshes, materials, spline, theme, buildings);
}

fn spawn_scenery_props(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    spline: &TrackSpline,
    theme: CustomTrackTheme,
    buildings: &[TrackBuilding],
) {
    match theme {
        CustomTrackTheme::Meadow => {
            let trunk_mesh = meshes.add(Cylinder::new(0.45, 2.8));
            let trunk_mat = materials.add(StandardMaterial {
                base_color: Color::srgb(0.38, 0.24, 0.14),
                ..default()
            });
            let crown_mesh = meshes.add(Cone::new(2.4, 5.2));
            let crown_mat_a = materials.add(StandardMaterial {
                base_color: Color::srgb(0.14, 0.48, 0.20),
                ..default()
            });
            let crown_mat_b = materials.add(StandardMaterial {
                base_color: Color::srgb(0.18, 0.56, 0.24),
                ..default()
            });

            for i in (3..spline.samples.len()).step_by(9) {
                let s = &spline.samples[i];
                let side = if (i / 9) % 2 == 0 { 1.0 } else { -1.0 };
                let dist_out = s.road_width * 0.5 + 11.5 + ((i * 7) % 10) as f32;
                let base_pos = s.pos + s.right * (side * dist_out) - Vec3::Y * 0.4;
                // Ensure prop is not near any other segment of the road
                let check = spline.project_point(base_pos);
                if check.lateral.abs() < check.road_half_width + 7.5 {
                    continue;
                }
                let scale = 0.85 + ((i % 5) as f32) * 0.14;
                let crown_mat = if i % 2 == 0 {
                    crown_mat_a.clone()
                } else {
                    crown_mat_b.clone()
                };
                commands
                    .spawn((
                        RaceEntity,
                        Transform::from_translation(base_pos).with_scale(Vec3::splat(scale)),
                        Visibility::default(),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(trunk_mesh.clone()),
                            MeshMaterial3d(trunk_mat.clone()),
                            Transform::from_xyz(0.0, 1.4, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(crown_mesh.clone()),
                            MeshMaterial3d(crown_mat.clone()),
                            Transform::from_xyz(0.0, 4.4, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(crown_mesh.clone()),
                            MeshMaterial3d(crown_mat),
                            Transform::from_xyz(0.0, 6.4, 0.0).with_scale(Vec3::splat(0.75)),
                        ));
                    });
            }
        }
        CustomTrackTheme::Canyon => {
            let spire_mesh = meshes.add(Cylinder::new(2.2, 11.0));
            let spire_mat = materials.add(StandardMaterial {
                base_color: Color::srgb(0.68, 0.34, 0.20),
                perceptual_roughness: 0.95,
                ..default()
            });
            let cap_mesh = meshes.add(Cylinder::new(3.2, 2.2));
            let cap_mat = materials.add(StandardMaterial {
                base_color: Color::srgb(0.78, 0.44, 0.26),
                perceptual_roughness: 0.92,
                ..default()
            });

            for i in (4..spline.samples.len()).step_by(11) {
                let s = &spline.samples[i];
                let side = if (i / 11) % 2 == 0 { 1.0 } else { -1.0 };
                let dist_out = s.road_width * 0.5 + 14.0 + ((i * 5) % 12) as f32;
                let base_pos = s.pos + s.right * (side * dist_out) - Vec3::Y * 1.0;
                let check = spline.project_point(base_pos);
                if check.lateral.abs() < check.road_half_width + 8.5 {
                    continue;
                }
                let scale = 0.8 + ((i % 4) as f32) * 0.35;
                commands
                    .spawn((
                        RaceEntity,
                        Transform::from_translation(base_pos).with_scale(Vec3::splat(scale)),
                        Visibility::default(),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(spire_mesh.clone()),
                            MeshMaterial3d(spire_mat.clone()),
                            Transform::from_xyz(0.0, 5.5, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(cap_mesh.clone()),
                            MeshMaterial3d(cap_mat.clone()),
                            Transform::from_xyz(0.0, 11.4, 0.0),
                        ));
                    });
            }
        }
        CustomTrackTheme::CityAsphalt => {
            let bldg_mats = [
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.38, 0.42, 0.48),
                    perceptual_roughness: 0.85,
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.50, 0.46, 0.42),
                    perceptual_roughness: 0.85,
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.30, 0.36, 0.44),
                    perceptual_roughness: 0.82,
                    ..default()
                }),
            ];
            let roof_mat = materials.add(StandardMaterial {
                base_color: Color::srgb(0.20, 0.22, 0.26),
                ..default()
            });

            for (idx, b) in buildings.iter().enumerate() {
                let mat = bldg_mats[idx % bldg_mats.len()].clone();
                commands
                    .spawn((
                        RaceEntity,
                        Transform::from_xyz(b.pos[0], b.pos[1], b.pos[2])
                            .with_rotation(Quat::from_rotation_y(b.yaw)),
                        Visibility::default(),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(b.size[0], b.size[1], b.size[2]))),
                            MeshMaterial3d(mat),
                        ));
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(b.size[0] + 0.4, 0.6, b.size[2] + 0.4))),
                            MeshMaterial3d(roof_mat.clone()),
                            Transform::from_xyz(0.0, b.size[1] * 0.5 + 0.3, 0.0),
                        ));
                    });
            }
        }
    }
}
