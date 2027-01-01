use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Component, Path, PathBuf};

use bevy::asset::RenderAssetUsages;
use bevy::pbr::ParallaxMappingMethod;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use image::imageops::FilterType;
use image::{DynamicImage, ImageReader, Limits};

const MAX_BUILDING_IMAGE_BYTES: u64 = 16 * 1024 * 1024;

pub fn resolve_safe_building_path(untrusted: &str) -> Option<PathBuf> {
    if untrusted.is_empty() || untrusted.contains('\0') {
        return None;
    }
    let normalized = untrusted.replace('\\', "/");
    let raw_path = Path::new(&normalized);
    for comp in raw_path.components() {
        match comp {
            Component::Prefix(_) | Component::RootDir | Component::ParentDir => return None,
            Component::CurDir | Component::Normal(_) => {}
        }
    }
    let root = Path::new("assets/buildings");
    let joined = if normalized == "assets/buildings" || normalized.starts_with("assets/buildings/") {
        PathBuf::from(normalized)
    } else {
        root.join(raw_path)
    };
    if let (Ok(canon_root), Ok(canon_target)) =
        (std::fs::canonicalize(root), std::fs::canonicalize(&joined))
    {
        if !canon_target.starts_with(&canon_root) {
            return None;
        }
    }
    Some(joined)
}

fn decode_bounded_building_image(bytes: &[u8]) -> Option<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().ok()
}

use crate::state::{GraphicsQuality, RaceEntity, WeatherKind};
use crate::track::banners::SponsorBannerStore;
use crate::track::osm_import::{CustomTrackTheme, TrackBuilding};
use crate::track::pbr_assets::PbrAssetStore;
use crate::track::spline::TrackSpline;

#[derive(Component, Debug, Clone, Copy)]
pub struct HotAirBalloon {
    pub base_pos: Vec3,
    pub phase: f32,
}

const FACADE_W: u32 = 256;
const FACADE_H: u32 = 256;

#[derive(Component, Debug, Clone, Copy)]
pub enum SolidObstacle {
    Cylinder {
        center: Vec2,
        radius: f32,
    },
    OrientedBox {
        center: Vec2,
        half_extents: Vec2,
        yaw: f32,
    },
}

#[derive(Resource, Default)]
pub struct BuildingFacadeStore {
    pub front_textures: Vec<Handle<Image>>,
    pub left_textures: Vec<Handle<Image>>,
    pub right_textures: Vec<Handle<Image>>,
    pub side_textures: Vec<Handle<Image>>,
    pub by_path: HashMap<String, Handle<Image>>,
}

impl BuildingFacadeStore {
    pub fn load_cached_image(
        &mut self,
        images: &mut Assets<Image>,
        path_str: &str,
    ) -> Option<Handle<Image>> {
        let safe_path = resolve_safe_building_path(path_str)?;
        let key = safe_path.to_string_lossy().replace('\\', "/");
        if let Some(existing) = self.by_path.get(&key) {
            return Some(existing.clone());
        }
        let meta = std::fs::metadata(&safe_path).ok()?;
        if meta.len() > MAX_BUILDING_IMAGE_BYTES {
            return None;
        }
        let bytes = std::fs::read(&safe_path).ok()?;
        let decoded = decode_bounded_building_image(&bytes)?;
        let resized = decoded
            .resize_exact(512, 512, FilterType::Triangle)
            .to_rgba8();
        let tex = images.add(Image::new(
            Extent3d {
                width: 512,
                height: 512,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            resized.as_raw().clone(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        ));
        self.by_path.insert(key, tex.clone());
        Some(tex)
    }

    pub fn load_dir_buckets(
        &mut self,
        images: &mut Assets<Image>,
        dir: &Path,
    ) -> (
        Vec<Handle<Image>>,
        Vec<Handle<Image>>,
        Vec<Handle<Image>>,
        Vec<Handle<Image>>,
    ) {
        let mut left = Vec::new();
        let mut right = Vec::new();
        let mut generic = Vec::new();
        let mut side_ads = Vec::new();

        let Ok(entries) = std::fs::read_dir(dir) else {
            return (left, right, generic, side_ads);
        };
        let mut paths: Vec<std::path::PathBuf> = entries
            .filter_map(|e| e.ok().map(|d| d.path()))
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .and_then(|s| s.to_str())
                        .map(|ext| {
                            matches!(
                                ext.to_ascii_lowercase().as_str(),
                                "png" | "jpg" | "jpeg" | "webp"
                            )
                        })
                        .unwrap_or(false)
            })
            .collect();
        paths.sort();

        for path in paths.into_iter().take(64) {
            let path_str = path.to_string_lossy().to_string();
            let Some(tex) = self.load_cached_image(images, &path_str) else {
                continue;
            };
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if stem.starts_with("side_") || stem.starts_with("ad_") {
                side_ads.push(tex);
            } else if stem.ends_with("_left") {
                left.push(tex);
            } else if stem.ends_with("_right") {
                right.push(tex);
            } else {
                generic.push(tex);
            }
        }
        (left, right, generic, side_ads)
    }
}

pub fn init_building_facades(
    mut images: ResMut<Assets<Image>>,
    mut store: ResMut<BuildingFacadeStore>,
) {
    store.front_textures.clear();
    store.left_textures.clear();
    store.right_textures.clear();
    store.side_textures.clear();

    let (left, right, generic, side_ads) =
        store.load_dir_buckets(&mut images, Path::new("assets/buildings"));
    store.left_textures = left;
    store.right_textures = right;
    store.front_textures = generic;
    store.side_textures = side_ads;

    if store.front_textures.is_empty()
        && store.left_textures.is_empty()
        && store.right_textures.is_empty()
    {
        for variant in 0..3 {
            let rgba = render_procedural_building_facade_rgba(variant);
            let tex = images.add(Image::new(
                Extent3d {
                    width: FACADE_W,
                    height: FACADE_H,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                rgba,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
            ));
            store.front_textures.push(tex);
        }
    }
}

pub fn render_procedural_building_facade_rgba(variant: usize) -> Vec<u8> {
    let palettes: [([u8; 3], [u8; 3], [u8; 3]); 3] = [
        ([214, 198, 174], [208, 52, 46], [244, 214, 130]), // Warm stucco + red shop awning
        ([188, 200, 214], [38, 118, 206], [190, 230, 250]), // Modern glass + blue awning
        ([224, 188, 152], [46, 150, 82], [250, 224, 148]), // Cozy house/cafe + green awning
    ];
    let (wall, awning, win_glow) = palettes[variant % palettes.len()];
    let w = FACADE_W as usize;
    let h = FACADE_H as usize;
    let mut data = Vec::with_capacity(w * h * 4);

    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let mut col = wall;

            // Upper floor apartment windows (3 rows x 3 cols)
            if v < 0.62 {
                let row_f = (v / 0.20).fract();
                let col_f = (u * 3.0).fract();
                let in_win = v > 0.06
                    && (0.20..=0.78).contains(&row_f)
                    && (0.22..=0.78).contains(&col_f);
                if in_win {
                    let is_frame = row_f < 0.27 || row_f > 0.72 || col_f < 0.28 || col_f > 0.72;
                    col = if is_frame {
                        [52, 58, 68]
                    } else if ((x / 85 + y / 52 + variant) % 3) != 0 {
                        win_glow
                    } else {
                        [62, 82, 108]
                    };
                }
            } else if v < 0.70 {
                // Striped shop awning
                let stripe = ((u * 12.0).floor() as usize) % 2 == 0;
                col = if stripe { awning } else { [244, 244, 246] };
            } else {
                // Ground-floor shopfront: doorway in center + large display windows
                if (0.40..=0.60).contains(&u) && v > 0.74 {
                    col = if (0.43..=0.57).contains(&u) && v > 0.77 {
                        [82, 52, 34]
                    } else {
                        [44, 48, 56]
                    };
                } else if ((0.10..=0.35).contains(&u) || (0.65..=0.90).contains(&u))
                    && (0.74..=0.95).contains(&v)
                {
                    col = win_glow;
                } else if v > 0.96 {
                    col = [78, 82, 90];
                }
            }

            data.push(col[0]);
            data.push(col[1]);
            data.push(col[2]);
            data.push(255);
        }
    }
    data
}

const BOOST_TEX_W: u32 = 128;
const BOOST_TEX_H: u32 = 256;
const BOOST_FRAME_COUNT: usize = 8;

#[derive(Resource, Default)]
pub struct BoostPadAnim {
    pub frames: Vec<Handle<Image>>,
    pub material: Option<Handle<StandardMaterial>>,
    pub timer: f32,
    pub frame_idx: usize,
}

#[derive(Component, Debug, Clone)]
pub struct BoostPad {
    pub s: f32,
    pub lateral: f32,
    pub half_width: f32,
    pub half_length: f32,
}

pub fn generate_boost_pad_frames(images: &mut Assets<Image>) -> Vec<Handle<Image>> {
    let mut frames = Vec::with_capacity(BOOST_FRAME_COUNT);
    for frame in 0..BOOST_FRAME_COUNT {
        let rgba = render_boost_pad_frame_rgba(frame);
        let img = Image::new(
            Extent3d {
                width: BOOST_TEX_W,
                height: BOOST_TEX_H,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            rgba,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        frames.push(images.add(img));
    }
    frames
}

pub fn render_boost_pad_frame_rgba(frame: usize) -> Vec<u8> {
    let phase = (frame % BOOST_FRAME_COUNT) as f32 / BOOST_FRAME_COUNT as f32;
    let w = BOOST_TEX_W as usize;
    let h = BOOST_TEX_H as usize;
    let mut data = Vec::with_capacity(w * h * 4);

    let chevron_colors: [[f32; 3]; 3] = [
        [0.10, 0.94, 1.00], // bright cyan
        [1.00, 0.88, 0.14], // bright gold
        [1.00, 0.34, 0.16], // vibrant orange-red
    ];

    for y in 0..h {
        let v = y as f32 / h as f32; // 0 = -Z (forward), 1 = +Z (rear)
        for x in 0..w {
            let u = x as f32 / w as f32;
            let dist_center = (u - 0.5).abs();

            // Dark metallic base + side edge rails
            let mut r = 20.0_f32;
            let mut g = 24.0_f32;
            let mut b = 34.0_f32;

            if !(0.07..=0.93).contains(&u) {
                r = 35.0;
                g = 210.0;
                b = 245.0;
            } else {
                // 3 scrolling chevrons pointing forward toward v = 0 (-Z)
                let tip_base = v - dist_center * 0.65;
                for c_idx in 0..3 {
                    // Advance chevron tip toward v = 0 over animation frames
                    let slot = (c_idx as f32 - phase).rem_euclid(1.0);
                    let chevron_v = slot;
                    let mut dv = (tip_base - chevron_v).rem_euclid(1.0);
                    if dv > 0.5 {
                        dv = 1.0 - dv;
                    }
                    let band = 0.085;
                    if dv < band && dist_center < 0.40 {
                        let intensity = (1.0 - dv / band).powf(0.45);
                        let color = chevron_colors[(c_idx + frame / 3) % chevron_colors.len()];
                        let pulse = if (c_idx + frame) % 3 == 0 { 1.15 } else { 0.92 };
                        r = (r + color[0] * 255.0 * intensity * pulse).min(255.0);
                        g = (g + color[1] * 255.0 * intensity * pulse).min(255.0);
                        b = (b + color[2] * 255.0 * intensity * pulse).min(255.0);
                    }
                }
            }

            data.push(r.round().clamp(0.0, 255.0) as u8);
            data.push(g.round().clamp(0.0, 255.0) as u8);
            data.push(b.round().clamp(0.0, 255.0) as u8);
            data.push(255);
        }
    }
    data
}

pub fn animate_boost_pads(
    time: Res<Time>,
    mut anim: ResMut<BoostPadAnim>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if anim.frames.is_empty() {
        return;
    }
    anim.timer += time.delta_secs();
    if anim.timer < 1.0 / 12.0 {
        return;
    }
    anim.timer = 0.0;
    anim.frame_idx = (anim.frame_idx + 1) % anim.frames.len();

    if let Some(ref mat_handle) = anim.material {
        if let Some(mat) = materials.get_mut(mat_handle) {
            let tex = anim.frames[anim.frame_idx].clone();
            mat.base_color_texture = Some(tex.clone());
            mat.emissive_texture = Some(tex);
        }
    }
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

    // 1. Road ribbon mesh (5 vertices across per sample: -half, -0.32, 0.0, +0.32, +half)
    // Includes world-meter UVs and explicit tangent vectors for POM / normal mapping.
    let mut r_pos = Vec::new();
    let mut r_norm = Vec::new();
    let mut r_tangent = Vec::new();
    let mut r_uv = Vec::new();
    let mut r_col = Vec::new();
    let mut r_idx = Vec::new();

    for i in 0..=n {
        let s = &spline.samples[i % n];
        let dist = if i == n { spline.total_length } else { s.s };
        let half = s.road_width * 0.5;
        let is_dash = (i / 2) % 2 == 0;
        let is_start_strip = i < 2 || i >= n - 1;
        let (road_l, road_c, road_r) = match theme {
            CustomTrackTheme::Meadow => (
                [0.09, 0.095, 0.11, 1.0],
                [0.065, 0.07, 0.082, 1.0],
                [0.09, 0.095, 0.11, 1.0],
            ),
            CustomTrackTheme::Canyon => (
                [0.16, 0.125, 0.10, 1.0],
                [0.11, 0.085, 0.07, 1.0],
                [0.16, 0.125, 0.10, 1.0],
            ),
            CustomTrackTheme::CityAsphalt => (
                [0.095, 0.10, 0.115, 1.0],
                [0.06, 0.065, 0.078, 1.0],
                [0.095, 0.10, 0.115, 1.0],
            ),
        };
        let _ = (road_dark, road_edge);
        let center_col = if is_start_strip {
            [0.95, 0.95, 0.95, 1.0]
        } else if is_dash {
            dash_color
        } else {
            road_c
        };

        let offsets = [-half, -0.32, 0.0, 0.32, half];
        let cols = [road_l, road_c, center_col, road_c, road_r];
        let v_coord = dist / 4.2;

        for (k, &lat) in offsets.iter().enumerate() {
            let p = s.pos + s.right * lat + s.up * 0.02;
            r_pos.push([p.x, p.y, p.z]);
            r_norm.push([s.up.x, s.up.y, s.up.z]);
            r_tangent.push([s.right.x, s.right.y, s.right.z, 1.0]);
            r_uv.push([lat / 4.2, v_coord]);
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
    road_mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, r_tangent);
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

#[allow(clippy::too_many_arguments)]
pub fn spawn_track_environment(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    anim: &mut BoostPadAnim,
    pbr: &PbrAssetStore,
    spline: &TrackSpline,
    theme: CustomTrackTheme,
    weather: WeatherKind,
    quality: GraphicsQuality,
    buildings: &[TrackBuilding],
    facades: &mut BuildingFacadeStore,
    facade_dir: Option<&str>,
    banner_store: &SponsorBannerStore,
) {
    spawn_track_road_and_gantry(commands, meshes, materials, pbr, spline, theme, weather, quality);
    spawn_track_guardrails_and_pads(
        commands, meshes, materials, anim, spline, theme, weather, quality,
    );
    spawn_scenery_props(
        commands,
        meshes,
        materials,
        images,
        spline,
        theme,
        weather,
        quality,
        buildings,
        facades,
        facade_dir,
        banner_store,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_track_road_and_gantry(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pbr: &PbrAssetStore,
    spline: &TrackSpline,
    theme: CustomTrackTheme,
    weather: WeatherKind,
    quality: GraphicsQuality,
) {
    let (road_mesh, curb_mesh, ground_mesh) = build_road_and_curb_meshes(spline, theme);

    let is_rain = weather == WeatherKind::Rain;
    let road_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(pbr.asphalt_albedo.clone()),
        normal_map_texture: if quality != GraphicsQuality::Low {
            Some(pbr.asphalt_normal.clone())
        } else {
            None
        },
        #[cfg(not(target_os = "android"))]
        depth_map: if quality == GraphicsQuality::High {
            Some(pbr.asphalt_depth.clone())
        } else {
            None
        },
        #[cfg(not(target_os = "android"))]
        parallax_depth_scale: if quality == GraphicsQuality::High { 0.032 } else { 0.0 },
        #[cfg(not(target_os = "android"))]
        parallax_mapping_method: if quality == GraphicsQuality::High {
            ParallaxMappingMethod::Occlusion
        } else {
            ParallaxMappingMethod::default()
        },
        perceptual_roughness: if is_rain { 0.24 } else { 0.84 },
        reflectance: if is_rain { 0.86 } else { 0.50 },
        clearcoat: if is_rain { 0.65 } else { 0.0 },
        clearcoat_perceptual_roughness: 0.12,
        ..default()
    });
    let neutral_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: if is_rain { 0.42 } else { 0.88 },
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
        MeshMaterial3d(road_mat),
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

    for side in [-1.0_f32, 1.0_f32] {
        let pillar_pos = start_sample.pos + start_sample.right * (side * half_w);
        commands.spawn((
            RaceEntity,
            SolidObstacle::Cylinder {
                center: Vec2::new(pillar_pos.x, pillar_pos.z),
                radius: 0.62,
            },
        ));
    }

    // Guardrail posts & Boost Pads
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_track_guardrails_and_pads(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    anim: &mut BoostPadAnim,
    spline: &TrackSpline,
    theme: CustomTrackTheme,
    weather: WeatherKind,
    quality: GraphicsQuality,
) {
    // Lush wild grass tufts, bushes, and saplings bordering the road instead of wooden posts
    let leaf_trans = if quality == GraphicsQuality::High && !cfg!(target_os = "android") {
        0.42
    } else {
        0.0
    };
    let grass_mat_a = materials.add(StandardMaterial {
        base_color: match (theme, weather) {
            (_, WeatherKind::Snow) => Color::srgb(0.42, 0.56, 0.44),
            (CustomTrackTheme::Canyon, _) => Color::srgb(0.44, 0.48, 0.20),
            _ => Color::srgb(0.16, 0.52, 0.18),
        },
        perceptual_roughness: 0.78,
        diffuse_transmission: leaf_trans,
        thickness: 0.35,
        ..default()
    });
    let grass_mat_b = materials.add(StandardMaterial {
        base_color: match (theme, weather) {
            (_, WeatherKind::Snow) => Color::srgb(0.86, 0.90, 0.95),
            (CustomTrackTheme::Canyon, _) => Color::srgb(0.56, 0.52, 0.24),
            _ => Color::srgb(0.30, 0.68, 0.24),
        },
        perceptual_roughness: 0.74,
        diffuse_transmission: leaf_trans,
        thickness: 0.35,
        ..default()
    });
    let stem_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.24, 0.14),
        perceptual_roughness: 0.95,
        ..default()
    });

    let tuft_mesh = meshes.add(Cone::new(0.48, 1.05));
    let bush_mesh = meshes.add(Sphere::new(0.68));
    let sapling_trunk = meshes.add(Cylinder::new(0.14, 1.4));
    let sapling_crown = meshes.add(Cone::new(0.92, 2.2));

    let border_step = (spline.samples.len() / 110).max(5);
    for (idx, i) in (0..spline.samples.len()).step_by(border_step).enumerate() {
        let s = &spline.samples[i];
        let offset = s.road_width * 0.5 + 4.9;
        for side in [-1.0f32, 1.0f32] {
            let p = s.pos + s.right * (side * offset);
            let yaw = ((i * 13) as f32) * 0.7 + side;
            let mat_main = if (idx + if side > 0.0 { 1 } else { 0 }) % 2 == 0 {
                grass_mat_a.clone()
            } else {
                grass_mat_b.clone()
            };

            if idx % 5 == 0 {
                // Roadside sapling tree
                commands
                    .spawn((
                        RaceEntity,
                        Transform::from_translation(p).with_rotation(Quat::from_rotation_y(yaw)),
                        Visibility::Visible,
                    ))
                    .with_children(|c| {
                        c.spawn((
                            Mesh3d(sapling_trunk.clone()),
                            MeshMaterial3d(stem_mat.clone()),
                            Transform::from_xyz(0.0, 0.7, 0.0),
                        ));
                        c.spawn((
                            Mesh3d(sapling_crown.clone()),
                            MeshMaterial3d(grass_mat_a.clone()),
                            Transform::from_xyz(0.0, 2.1, 0.0),
                        ));
                        c.spawn((
                            Mesh3d(sapling_crown.clone()),
                            MeshMaterial3d(mat_main),
                            Transform::from_xyz(0.0, 2.9, 0.0).with_scale(Vec3::splat(0.72)),
                        ));
                    });
            } else {
                // Wild grass clump & leafy bush
                commands
                    .spawn((
                        RaceEntity,
                        Transform::from_translation(p).with_rotation(Quat::from_rotation_y(yaw)),
                        Visibility::Visible,
                    ))
                    .with_children(|c| {
                        c.spawn((
                            Mesh3d(bush_mesh.clone()),
                            MeshMaterial3d(mat_main.clone()),
                            Transform::from_xyz(0.0, 0.42, 0.0).with_scale(Vec3::new(1.15, 0.85, 1.0)),
                        ));
                        c.spawn((
                            Mesh3d(tuft_mesh.clone()),
                            MeshMaterial3d(grass_mat_b.clone()),
                            Transform::from_xyz(0.32, 0.50, 0.16)
                                .with_rotation(Quat::from_rotation_z(-0.24)),
                        ));
                        c.spawn((
                            Mesh3d(tuft_mesh.clone()),
                            MeshMaterial3d(grass_mat_a.clone()),
                            Transform::from_xyz(-0.30, 0.48, -0.18)
                                .with_rotation(Quat::from_rotation_z(0.22)),
                        ));
                    });
            }
        }
    }

    // Red/White racing tire-stack barriers along outside of sharp turns (Medium / High)
    if quality != GraphicsQuality::Low {
        let tire_stack_mesh = meshes.add(Cylinder::new(0.48, 0.36));
        let tire_red_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.18, 0.16),
            perceptual_roughness: 0.65,
            clearcoat: 0.35,
            ..default()
        });
        let tire_white_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.95, 0.97),
            perceptual_roughness: 0.62,
            clearcoat: 0.35,
            ..default()
        });
        let n_samples = spline.samples.len();
        let barrier_step = (n_samples / 80).max(4);
        let tiers = if quality == GraphicsQuality::High { 3 } else { 2 };
        for i in (0..n_samples).step_by(barrier_step) {
            let s_prev = &spline.samples[(i + n_samples - 2) % n_samples];
            let s_cur = &spline.samples[i];
            let s_next = &spline.samples[(i + 2) % n_samples];
            let turn_dot = s_prev.forward.dot(s_next.forward);
            if turn_dot > 0.968 {
                continue;
            }
            let turn_cross_y = s_prev.forward.cross(s_next.forward).y;
            let outside_side = if turn_cross_y > 0.0 { 1.0f32 } else { -1.0f32 };
            let barrier_pos =
                s_cur.pos + s_cur.right * (outside_side * (s_cur.road_width * 0.5 + 1.85));
            let proj = spline.project_point(barrier_pos);
            if proj.lateral.abs() < proj.road_half_width + 1.35 {
                continue;
            }
            commands
                .spawn((
                    RaceEntity,
                    SolidObstacle::Cylinder {
                        center: Vec2::new(barrier_pos.x, barrier_pos.z),
                        radius: 0.56,
                    },
                    Transform::from_translation(barrier_pos),
                    Visibility::Visible,
                ))
                .with_children(|t| {
                    for tier in 0..tiers {
                        let mat = if (tier + i) % 2 == 0 {
                            tire_red_mat.clone()
                        } else {
                            tire_white_mat.clone()
                        };
                        t.spawn((
                            Mesh3d(tire_stack_mesh.clone()),
                            MeshMaterial3d(mat),
                            Transform::from_xyz(0.0, 0.18 + tier as f32 * 0.35, 0.0),
                        ));
                    }
                });
        }
    }

    // Animated >>> Boost Pads at 4 strategic track positions
    let base_mesh = meshes.add(Cuboid::new(3.2, 0.05, 5.4));
    let base_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.12, 0.16),
        metallic: 0.4,
        ..default()
    });
    let top_mesh = meshes.add(Plane3d::default().mesh().size(3.0, 5.2));
    let first_tex = anim.frames.first().cloned();
    let pad_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: first_tex.clone(),
        emissive: LinearRgba::rgb(0.85, 0.85, 0.85),
        emissive_texture: first_tex,
        unlit: true,
        ..default()
    });
    anim.material = Some(pad_mat.clone());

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
        commands
            .spawn((
                RaceEntity,
                BoostPad {
                    s: dist,
                    lateral: lat,
                    half_width: 1.7,
                    half_length: 2.7,
                },
                Transform::from_translation(pos).with_rotation(rot),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(base_mesh.clone()),
                    MeshMaterial3d(base_mat.clone()),
                ));
                p.spawn((
                    Mesh3d(top_mesh.clone()),
                    MeshMaterial3d(pad_mat.clone()),
                    Transform::from_xyz(0.0, 0.032, 0.0),
                ));
            });
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_scenery_props(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    spline: &TrackSpline,
    theme: CustomTrackTheme,
    weather: WeatherKind,
    quality: GraphicsQuality,
    buildings: &[TrackBuilding],
    facades: &mut BuildingFacadeStore,
    facade_dir: Option<&str>,
    banner_store: &SponsorBannerStore,
) {
    let leaf_trans = if quality == GraphicsQuality::High && !cfg!(target_os = "android") {
        0.44
    } else {
        0.0
    };

    // Volumetric sunbeam God-Ray material (Clear / Snow daylight)
    let god_ray_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.94, 0.76, 0.13),
        emissive: LinearRgba::rgb(0.95, 0.85, 0.55),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let god_ray_mesh = meshes.add(Plane3d::default().mesh().size(2.8, 18.0));

    match theme {
        CustomTrackTheme::Meadow => {
            let trunk_mesh = meshes.add(Cylinder::new(0.42, 3.1));
            let branch_mesh = meshes.add(Cylinder::new(0.18, 1.9));
            let canopy_mesh = meshes.add(Sphere::new(1.75));
            let trunk_mat = materials.add(StandardMaterial {
                base_color: Color::srgb(0.38, 0.24, 0.14),
                perceptual_roughness: 0.92,
                ..default()
            });
            let crown_mat_deep = materials.add(StandardMaterial {
                base_color: Color::srgb(0.14, 0.48, 0.18),
                perceptual_roughness: 0.72,
                diffuse_transmission: leaf_trans,
                thickness: 0.35,
                ..default()
            });
            let crown_mat_sunlit = materials.add(StandardMaterial {
                base_color: Color::srgb(0.34, 0.70, 0.22),
                perceptual_roughness: 0.68,
                diffuse_transmission: leaf_trans * 1.1,
                thickness: 0.30,
                ..default()
            });

            let tree_step = (spline.samples.len() / 85).max(8);
            for i in (3..spline.samples.len()).step_by(tree_step) {
                let s = &spline.samples[i];
                let side = if (i / 9) % 2 == 0 { 1.0 } else { -1.0 };
                let dist_out = s.road_width * 0.5 + 8.5 + ((i * 7) % 9) as f32;
                let base_pos = s.pos + s.right * (side * dist_out) - Vec3::Y * 0.4;
                let check = spline.project_point(base_pos);
                if check.lateral.abs() < check.road_half_width + 6.8 {
                    continue;
                }
                let scale = 0.85 + ((i % 5) as f32) * 0.14;
                let yaw = ((i * 19) as f32) * 0.5;
                commands
                    .spawn((
                        RaceEntity,
                        SolidObstacle::Cylinder {
                            center: Vec2::new(base_pos.x, base_pos.z),
                            radius: 0.70 * scale,
                        },
                        Transform::from_translation(base_pos)
                            .with_rotation(Quat::from_rotation_y(yaw))
                            .with_scale(Vec3::splat(scale)),
                        Visibility::default(),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(trunk_mesh.clone()),
                            MeshMaterial3d(trunk_mat.clone()),
                            Transform::from_xyz(0.0, 1.55, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(canopy_mesh.clone()),
                            MeshMaterial3d(crown_mat_deep.clone()),
                            Transform::from_xyz(0.0, 4.1, 0.0)
                                .with_scale(Vec3::new(1.28, 0.96, 1.18)),
                        ));
                        p.spawn((
                            Mesh3d(canopy_mesh.clone()),
                            MeshMaterial3d(crown_mat_sunlit.clone()),
                            Transform::from_xyz(0.2, 5.3, -0.1)
                                .with_scale(Vec3::new(0.95, 0.85, 0.95)),
                        ));
                        if quality != GraphicsQuality::Low {
                            p.spawn((
                                Mesh3d(branch_mesh.clone()),
                                MeshMaterial3d(trunk_mat.clone()),
                                Transform::from_xyz(0.6, 2.7, 0.1)
                                    .with_rotation(Quat::from_rotation_z(-0.55)),
                            ));
                            p.spawn((
                                Mesh3d(canopy_mesh.clone()),
                                MeshMaterial3d(crown_mat_deep.clone()),
                                Transform::from_xyz(-1.1, 3.8, 0.5)
                                    .with_scale(Vec3::splat(0.85)),
                            ));
                        }
                    });

                if weather == WeatherKind::Clear
                    && quality == GraphicsQuality::High
                    && !cfg!(target_os = "android")
                    && i % (tree_step * 5) == 3
                {
                    commands.spawn((
                        RaceEntity,
                        Mesh3d(god_ray_mesh.clone()),
                        MeshMaterial3d(god_ray_mat.clone()),
                        Transform::from_translation(base_pos + Vec3::new(-side * 3.5, 5.2, 0.0))
                            .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.82, 0.35, -0.35)),
                    ));
                }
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

            let spire_step = (spline.samples.len() / 80).max(10);
            for i in (4..spline.samples.len()).step_by(spire_step) {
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
                        SolidObstacle::Cylinder {
                            center: Vec2::new(base_pos.x, base_pos.z),
                            radius: 2.35 * scale,
                        },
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
            let unit_box = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
            let unit_wall = meshes.add(Plane3d::default().mesh().size(1.0, 1.0));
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

            let (dir_left, dir_right, dir_front, dir_side) = if let Some(dir) =
                facade_dir.and_then(resolve_safe_building_path)
            {
                facades.load_dir_buckets(images, &dir)
            } else {
                (Vec::new(), Vec::new(), Vec::new(), Vec::new())
            };

            let front_pool: Vec<Handle<Image>> = if !dir_front.is_empty() {
                dir_front
            } else {
                facades.front_textures.clone()
            };
            let left_pool: Vec<Handle<Image>> = if !dir_left.is_empty() {
                dir_left
            } else if !facades.left_textures.is_empty() {
                facades.left_textures.clone()
            } else {
                front_pool.clone()
            };
            let right_pool: Vec<Handle<Image>> = if !dir_right.is_empty() {
                dir_right
            } else if !facades.right_textures.is_empty() {
                facades.right_textures.clone()
            } else {
                front_pool.clone()
            };
            let side_tex_source: Vec<Handle<Image>> = if !dir_side.is_empty() {
                dir_side
            } else if !facades.side_textures.is_empty() {
                facades.side_textures.clone()
            } else {
                banner_store.textures.clone()
            };

            let mut front_mat_cache: HashMap<AssetId<Image>, Handle<StandardMaterial>> =
                HashMap::new();
            let mut side_mat_cache: HashMap<AssetId<Image>, Handle<StandardMaterial>> =
                HashMap::new();

            let rot_pos_x = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
                * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            let rot_neg_x = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)
                * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            let rot_pos_z = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            let rot_neg_z = Quat::from_rotation_y(std::f32::consts::PI)
                * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);

            let mut left_idx = 0usize;
            let mut right_idx = 0usize;

            for (idx, b) in buildings.iter().enumerate() {
                let mat = bldg_mats[idx % bldg_mats.len()].clone();

                // Priority: exact per-building 360 photo -> side-specific _left/_right pool -> generic front pool
                let chosen_front_tex = b
                    .facade_image
                    .as_deref()
                    .and_then(|p| facades.load_cached_image(images, p))
                    .or_else(|| {
                        if b.side < -0.1 && !left_pool.is_empty() {
                            let t = left_pool[left_idx % left_pool.len()].clone();
                            left_idx += 1;
                            Some(t)
                        } else if b.side > 0.1 && !right_pool.is_empty() {
                            let t = right_pool[right_idx % right_pool.len()].clone();
                            right_idx += 1;
                            Some(t)
                        } else if !front_pool.is_empty() {
                            Some(front_pool[idx % front_pool.len()].clone())
                        } else {
                            None
                        }
                    });
                let front_mat = chosen_front_tex.as_ref().map(|tex| {
                    front_mat_cache
                        .entry(tex.id())
                        .or_insert_with(|| {
                            materials.add(StandardMaterial {
                                base_color: Color::WHITE,
                                base_color_texture: Some(tex.clone()),
                                perceptual_roughness: 0.72,
                                ..default()
                            })
                        })
                        .clone()
                });

                let chosen_side_tex = b
                    .side_image
                    .as_deref()
                    .and_then(|p| facades.load_cached_image(images, p))
                    .or_else(|| {
                        if side_tex_source.is_empty() {
                            None
                        } else {
                            Some(side_tex_source[idx % side_tex_source.len()].clone())
                        }
                    });
                let side_mat = chosen_side_tex.as_ref().map(|tex| {
                    side_mat_cache
                        .entry(tex.id())
                        .or_insert_with(|| {
                            materials.add(StandardMaterial {
                                base_color: Color::WHITE,
                                base_color_texture: Some(tex.clone()),
                                emissive: LinearRgba::rgb(0.08, 0.08, 0.08),
                                emissive_texture: Some(tex.clone()),
                                perceptual_roughness: 0.45,
                                ..default()
                            })
                        })
                        .clone()
                });

                commands
                    .spawn((
                        RaceEntity,
                        SolidObstacle::OrientedBox {
                            center: Vec2::new(b.pos[0], b.pos[2]),
                            half_extents: Vec2::new(b.size[0] * 0.5, b.size[2] * 0.5),
                            yaw: b.yaw,
                        },
                        Transform::from_xyz(b.pos[0], b.pos[1], b.pos[2])
                            .with_rotation(Quat::from_rotation_y(b.yaw)),
                        Visibility::default(),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(unit_box.clone()),
                            MeshMaterial3d(mat),
                            Transform::from_scale(Vec3::new(b.size[0], b.size[1], b.size[2])),
                        ));
                        p.spawn((
                            Mesh3d(unit_box.clone()),
                            MeshMaterial3d(roof_mat.clone()),
                            Transform::from_xyz(0.0, b.size[1] * 0.5 + 0.3, 0.0)
                                .with_scale(Vec3::new(b.size[0] + 0.4, 0.6, b.size[2] + 0.4)),
                        ));

                        // House/shopfront photo facade facing the road (+X for left side, -X for right side)
                        if let Some(fmat) = front_mat {
                            let facade_scale = Vec3::new(b.size[2] * 0.94, 1.0, b.size[1] * 0.92);
                            if b.side <= 0.1 {
                                p.spawn((
                                    Mesh3d(unit_wall.clone()),
                                    MeshMaterial3d(fmat.clone()),
                                    Transform::from_xyz(b.size[0] * 0.5 + 0.05, 0.0, 0.0)
                                        .with_rotation(rot_pos_x)
                                        .with_scale(facade_scale),
                                ));
                            }
                            if b.side >= -0.1 {
                                p.spawn((
                                    Mesh3d(unit_wall.clone()),
                                    MeshMaterial3d(fmat),
                                    Transform::from_xyz(-b.size[0] * 0.5 - 0.05, 0.0, 0.0)
                                        .with_rotation(rot_neg_x)
                                        .with_scale(facade_scale),
                                ));
                            }
                        }

                        // Advertising / sponsor or custom side photos on the oncoming +-Z walls
                        if let Some(smat) = side_mat {
                            let ad_h = (b.size[1] * 0.42).clamp(3.0, 7.5);
                            let ad_scale = Vec3::new(b.size[0] * 0.86, 1.0, ad_h);
                            let ad_y = -b.size[1] * 0.10;
                            p.spawn((
                                Mesh3d(unit_wall.clone()),
                                MeshMaterial3d(smat.clone()),
                                Transform::from_xyz(0.0, ad_y, b.size[2] * 0.5 + 0.05)
                                    .with_rotation(rot_pos_z)
                                    .with_scale(ad_scale),
                            ));
                            p.spawn((
                                Mesh3d(unit_wall.clone()),
                                MeshMaterial3d(smat),
                                Transform::from_xyz(0.0, ad_y, -b.size[2] * 0.5 - 0.05)
                                    .with_rotation(rot_neg_z)
                                    .with_scale(ad_scale),
                            ));
                        }
                    });
            }
        }
    }

    spawn_grandstands(commands, meshes, materials, spline, buildings, quality);
    spawn_hot_air_balloons(commands, meshes, materials, spline, quality);
    spawn_scenic_tunnel_and_god_rays(
        commands,
        meshes,
        materials,
        spline,
        buildings,
        weather,
        quality,
        &god_ray_mesh,
        &god_ray_mat,
    );
}

fn building_clearance_ok(pos: Vec3, min_dist: f32, buildings: &[TrackBuilding]) -> bool {
    buildings.iter().all(|b| {
        let bp = Vec3::new(b.pos[0], pos.y, b.pos[2]);
        bp.distance(pos) > min_dist + b.size[0].max(b.size[2]) * 0.5
    })
}

fn spawn_grandstands(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    spline: &TrackSpline,
    buildings: &[TrackBuilding],
    quality: GraphicsQuality,
) {
    let tier_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let spectator_body = meshes.add(Cuboid::new(0.45, 0.55, 0.35));
    let spectator_head = meshes.add(Sphere::new(0.20));
    let stand_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.32, 0.36),
        perceptual_roughness: 0.85,
        ..default()
    });
    let canopy_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.22, 0.18),
        clearcoat: 0.4,
        ..default()
    });
    let spec_mats = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.26, 0.22),
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.62, 0.96),
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.80, 0.16),
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.82, 0.42),
            ..default()
        }),
    ];
    let skin_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.76, 0.62),
        ..default()
    });

    let stand_fracs: &[f32] = if quality == GraphicsQuality::Low {
        &[0.025]
    } else {
        &[0.025, 0.50]
    };

    for (idx, frac) in stand_fracs.iter().enumerate() {
        let s = spline.sample_at_distance(spline.total_length * *frac);
        let side = if idx % 2 == 0 { 1.0f32 } else { -1.0f32 };
        let stand_pos = s.pos + s.right * (side * (s.road_width * 0.5 + 12.5));
        let proj = spline.project_point(stand_pos);
        if proj.lateral.abs() < proj.road_half_width + 9.5
            || !building_clearance_ok(stand_pos, 14.0, buildings)
        {
            continue;
        }
        let face_to_road = (-s.right * side).normalize_or(Vec3::X);
        let rot = Quat::from_rotation_y(
            (-face_to_road.z).atan2(face_to_road.x) - std::f32::consts::FRAC_PI_2,
        );

        commands
            .spawn((
                RaceEntity,
                SolidObstacle::OrientedBox {
                    center: Vec2::new(stand_pos.x, stand_pos.z),
                    half_extents: Vec2::new(10.0, 3.8),
                    yaw: rot.to_euler(EulerRot::YXZ).0,
                },
                Transform::from_translation(stand_pos).with_rotation(rot),
                Visibility::Visible,
            ))
            .with_children(|g| {
                for row in 0..4 {
                    let ry = 0.6 + row as f32 * 0.95;
                    let rz = 1.6 - row as f32 * 1.15;
                    g.spawn((
                        Mesh3d(tier_mesh.clone()),
                        MeshMaterial3d(stand_mat.clone()),
                        Transform::from_xyz(0.0, ry * 0.5, rz)
                            .with_scale(Vec3::new(19.0, ry, 1.3)),
                    ));
                    if quality == GraphicsQuality::Low {
                        for seg in 0..4 {
                            let sx = -6.8 + seg as f32 * 4.5;
                            let smat = spec_mats[(seg + row) % spec_mats.len()].clone();
                            g.spawn((
                                Mesh3d(tier_mesh.clone()),
                                MeshMaterial3d(smat),
                                Transform::from_xyz(sx, ry + 0.35, rz)
                                    .with_scale(Vec3::new(3.8, 0.65, 0.45)),
                            ));
                        }
                    } else {
                        for col in 0..8 {
                            let cx = -7.8 + col as f32 * 2.2 + ((row % 2) as f32 * 0.5);
                            let smat = spec_mats[(col + row + idx) % spec_mats.len()].clone();
                            g.spawn((
                                Mesh3d(spectator_body.clone()),
                                MeshMaterial3d(smat),
                                Transform::from_xyz(cx, ry + 0.35, rz),
                            ));
                            g.spawn((
                                Mesh3d(spectator_head.clone()),
                                MeshMaterial3d(skin_mat.clone()),
                                Transform::from_xyz(cx, ry + 0.78, rz),
                            ));
                        }
                    }
                }
                g.spawn((
                    Mesh3d(tier_mesh.clone()),
                    MeshMaterial3d(canopy_mat.clone()),
                    Transform::from_xyz(0.0, 6.4, -0.3)
                        .with_rotation(Quat::from_rotation_x(-0.18))
                        .with_scale(Vec3::new(20.4, 0.32, 6.8)),
                ));
                for px in [-9.2f32, 9.2] {
                    g.spawn((
                        Mesh3d(tier_mesh.clone()),
                        MeshMaterial3d(stand_mat.clone()),
                        Transform::from_xyz(px, 3.2, -2.4).with_scale(Vec3::new(0.45, 6.4, 0.45)),
                    ));
                }
            });
    }
}

fn spawn_hot_air_balloons(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    spline: &TrackSpline,
    quality: GraphicsQuality,
) {
    let envelope = meshes.add(Sphere::new(4.8));
    let equator_ring = meshes.add(Cylinder::new(4.95, 1.8));
    let basket = meshes.add(Cuboid::new(1.8, 1.4, 1.8));
    let rope = meshes.add(Cylinder::new(0.05, 3.2));

    let palettes = [
        (Color::srgb(0.95, 0.28, 0.22), Color::srgb(0.98, 0.86, 0.18)),
        (Color::srgb(0.18, 0.62, 0.96), Color::srgb(0.96, 0.96, 0.98)),
        (Color::srgb(0.96, 0.56, 0.14), Color::srgb(0.24, 0.82, 0.46)),
        (Color::srgb(0.68, 0.28, 0.88), Color::srgb(0.98, 0.84, 0.24)),
    ];
    let basket_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.54, 0.34, 0.18),
        perceptual_roughness: 0.9,
        ..default()
    });
    let burner_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.78, 0.22),
        emissive: LinearRgba::rgb(2.5, 1.4, 0.3),
        unlit: true,
        ..default()
    });

    let balloon_fracs: &[f32] = if quality == GraphicsQuality::Low {
        &[0.12, 0.64]
    } else {
        &[0.12, 0.37, 0.64, 0.89]
    };

    for (idx, frac) in balloon_fracs.iter().enumerate() {
        let samp = spline.sample_at_distance(spline.total_length * *frac);
        let side = if idx % 2 == 0 { 1.0f32 } else { -1.0f32 };
        let base_pos = samp.pos + samp.right * (side * 42.0) + Vec3::Y * (32.0 + idx as f32 * 4.5);
        let (c_a, c_b) = palettes[idx % palettes.len()];
        let mat_a = materials.add(StandardMaterial {
            base_color: c_a,
            perceptual_roughness: 0.45,
            ..default()
        });
        let mat_b = materials.add(StandardMaterial {
            base_color: c_b,
            perceptual_roughness: 0.42,
            ..default()
        });

        commands
            .spawn((
                RaceEntity,
                HotAirBalloon {
                    base_pos,
                    phase: idx as f32 * 1.5,
                },
                Transform::from_translation(base_pos),
                Visibility::Visible,
            ))
            .with_children(|b| {
                b.spawn((
                    Mesh3d(envelope.clone()),
                    MeshMaterial3d(mat_a),
                    Transform::from_xyz(0.0, 4.5, 0.0).with_scale(Vec3::new(1.0, 1.24, 1.0)),
                ));
                b.spawn((
                    Mesh3d(equator_ring.clone()),
                    MeshMaterial3d(mat_b),
                    Transform::from_xyz(0.0, 4.4, 0.0),
                ));
                b.spawn((
                    Mesh3d(basket.clone()),
                    MeshMaterial3d(basket_mat.clone()),
                    Transform::from_xyz(0.0, -2.6, 0.0),
                ));
                if quality != GraphicsQuality::Low {
                    b.spawn((
                        Mesh3d(rope.clone()),
                        MeshMaterial3d(burner_mat.clone()),
                        Transform::from_xyz(0.0, -0.8, 0.0).with_scale(Vec3::new(4.0, 0.35, 4.0)),
                    ));
                    for rx in [-0.75f32, 0.75] {
                        for rz in [-0.75f32, 0.75] {
                            b.spawn((
                                Mesh3d(rope.clone()),
                                MeshMaterial3d(basket_mat.clone()),
                                Transform::from_xyz(rx, -0.6, rz),
                            ));
                        }
                    }
                }
            });
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_scenic_tunnel_and_god_rays(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    spline: &TrackSpline,
    buildings: &[TrackBuilding],
    weather: WeatherKind,
    quality: GraphicsQuality,
    god_ray_mesh: &Handle<Mesh>,
    god_ray_mat: &Handle<StandardMaterial>,
) {
    let n = spline.samples.len();
    let window_len = 8usize;
    let mut best_start: Option<(usize, f32)> = None;

    for i in (n / 5)..((n * 4) / 5) {
        let mut straightness = 0.0_f32;
        let mut clear = true;
        for step in 0..window_len {
            let s0 = &spline.samples[(i + step) % n];
            let s1 = &spline.samples[(i + step + 1) % n];
            straightness += s0.forward.dot(s1.forward);
            for side in [-1.0f32, 1.0f32] {
                let wall_p = s0.pos + s0.right * (side * (s0.road_width * 0.5 + 3.8));
                let proj = spline.project_point(wall_p);
                if proj.lateral.abs() < proj.road_half_width + 2.0
                    || !building_clearance_ok(wall_p, 8.0, buildings)
                {
                    clear = false;
                    break;
                }
            }
            if !clear {
                break;
            }
        }
        if clear && straightness > (window_len as f32 * 0.992) {
            if best_start.map(|(_, sc)| straightness > sc).unwrap_or(true) {
                best_start = Some((i, straightness));
            }
        }
    }

    let Some((start_idx, _)) = best_start else {
        return;
    };

    let wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.30, 0.34),
        perceptual_roughness: 0.90,
        ..default()
    });
    let stripe_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.44, 0.14),
        emissive: LinearRgba::rgb(0.6, 0.25, 0.05),
        perceptual_roughness: 0.5,
        ..default()
    });
    let lamp_strip_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.95, 0.80),
        emissive: LinearRgba::rgb(4.8, 4.2, 2.8),
        unlit: true,
        ..default()
    });

    let seg_len = if quality == GraphicsQuality::Low { 7.8 } else { 4.2 };
    let step_inc = if quality == GraphicsQuality::Low { 2 } else { 1 };
    let wall_seg_mesh = meshes.add(Cuboid::new(0.85, 5.2, seg_len));
    let arch_beam_mesh = meshes.add(Cuboid::new(1.0, 0.85, seg_len));
    let lamp_strip_mesh = meshes.add(Cuboid::new(0.55, 0.20, 2.6));
    let safety_stripe_mesh = meshes.add(Cuboid::new(0.14, 0.28, seg_len));

    for step in (0..window_len).step_by(step_inc) {
        let s = &spline.samples[(start_idx + step) % n];
        let half_w = s.road_width * 0.5 + 2.3;
        let rot = Quat::from_mat3(&Mat3::from_cols(s.right, s.up, -s.forward));

        commands
            .spawn((
                RaceEntity,
                Transform::from_translation(s.pos).with_rotation(rot),
                Visibility::Visible,
            ))
            .with_children(|t| {
                for side in [-1.0f32, 1.0f32] {
                    t.spawn((
                        Mesh3d(wall_seg_mesh.clone()),
                        MeshMaterial3d(wall_mat.clone()),
                        Transform::from_xyz(side * half_w, 2.6, 0.0),
                    ));
                    t.spawn((
                        Mesh3d(safety_stripe_mesh.clone()),
                        MeshMaterial3d(stripe_mat.clone()),
                        Transform::from_xyz(side * (half_w - 0.45), 1.4, 0.0),
                    ));
                    t.spawn((
                        Mesh3d(arch_beam_mesh.clone()),
                        MeshMaterial3d(wall_mat.clone()),
                        Transform::from_xyz(side * (half_w * 0.65), 6.5, 0.0)
                            .with_rotation(Quat::from_rotation_z(side * 0.46))
                            .with_scale(Vec3::new(half_w * 0.82, 1.0, 1.0)),
                    ));
                }
                t.spawn((
                    Mesh3d(arch_beam_mesh.clone()),
                    MeshMaterial3d(wall_mat.clone()),
                    Transform::from_xyz(0.0, 7.85, 0.0)
                        .with_scale(Vec3::new(half_w * 0.85, 1.0, 1.0)),
                ));
                t.spawn((
                    Mesh3d(lamp_strip_mesh.clone()),
                    MeshMaterial3d(lamp_strip_mat.clone()),
                    Transform::from_xyz(0.0, 7.30, 0.0),
                ));
                if quality != GraphicsQuality::Low
                    && !cfg!(target_os = "android")
                    && (step == 2 || step == 5)
                {
                    t.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.90, 0.72),
                            intensity: 320_000.0,
                            range: 24.0,
                            shadows_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 6.8, 0.0),
                    ));
                }
            });
    }

    if weather != WeatherKind::Rain {
        let exit_s = &spline.samples[(start_idx + window_len) % n];
        let exit_rot = Quat::from_mat3(&Mat3::from_cols(exit_s.right, exit_s.up, -exit_s.forward));
        let rays: &[f32] = if quality == GraphicsQuality::Low {
            &[-2.2, 2.2]
        } else {
            &[-3.4, 0.0, 3.6]
        };
        for (idx, lat_off) in rays.iter().enumerate() {
            commands.spawn((
                RaceEntity,
                Mesh3d(god_ray_mesh.clone()),
                MeshMaterial3d(god_ray_mat.clone()),
                Transform::from_translation(
                    exit_s.pos
                        + exit_s.right * *lat_off
                        + exit_s.up * 4.4
                        + exit_s.forward * (3.0 + idx as f32 * 1.4),
                )
                .with_rotation(exit_rot * Quat::from_euler(EulerRot::XYZ, 0.92, 0.12, -0.18)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boost_pad_animation_frames_have_valid_dimensions_and_colors() {
        let mut has_bright_chevron = false;
        for f in 0..BOOST_FRAME_COUNT {
            let bytes = render_boost_pad_frame_rgba(f);
            assert_eq!(bytes.len(), (BOOST_TEX_W * BOOST_TEX_H * 4) as usize);
            if bytes.chunks_exact(4).any(|px| px[0] > 200 || px[1] > 200) {
                has_bright_chevron = true;
            }
        }
        assert!(has_bright_chevron);
    }

    #[test]
    fn procedural_building_facade_has_valid_size() {
        for v in 0..3 {
            let bytes = render_procedural_building_facade_rgba(v);
            assert_eq!(bytes.len(), (FACADE_W * FACADE_H * 4) as usize);
        }
    }

    #[test]
    fn safe_building_path_blocks_traversal_and_absolute_paths() {
        assert!(resolve_safe_building_path("../../etc/passwd").is_none());
        assert!(resolve_safe_building_path("assets/buildings/../../secret.png").is_none());
        assert!(resolve_safe_building_path("/etc/passwd").is_none());
        assert!(resolve_safe_building_path(r"C:\Windows\win.ini").is_none());
        assert!(resolve_safe_building_path("bad\0path.png").is_none());
        assert_eq!(
            resolve_safe_building_path("assets/buildings/street/front_left.jpg"),
            Some(PathBuf::from("assets/buildings/street/front_left.jpg"))
        );
    }

    #[test]
    fn road_mesh_has_tangents_and_world_scaled_uvs() {
        let spline = TrackSpline::for_track(crate::state::TrackId::MeadowCircuit);
        let (road_mesh, _, _) = build_road_and_curb_meshes(&spline, CustomTrackTheme::Meadow);
        assert!(
            road_mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(),
            "road mesh must carry tangent vectors for POM and normal mapping"
        );
        let Some(bevy::render::mesh::VertexAttributeValues::Float32x2(uvs)) =
            road_mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("road mesh must carry Float32x2 UV_0");
        };
        let max_v = uvs.iter().map(|uv| uv[1]).fold(0.0_f32, f32::max);
        assert!(
            max_v > 20.0,
            "road UVs should tile continuously in world meters along track, max_v={max_v}"
        );
    }
}
