use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};

use crate::state::WeatherKind;

const FLAKE_SIZE: u32 = 128;
const ASPHALT_SIZE: u32 = 256;
const SMOKE_SIZE: u32 = 128;
const RIPPLE_SIZE: u32 = 128;
const ENV_SPEC_SIZE: u32 = 64;
const ENV_DIFF_SIZE: u32 = 32;

#[derive(Resource, Clone)]
pub struct PbrAssetStore {
    pub flake_normal: Handle<Image>,
    pub flake_metallic_roughness: Handle<Image>,
    pub asphalt_albedo: Handle<Image>,
    pub asphalt_normal: Handle<Image>,
    pub asphalt_depth: Handle<Image>,
    pub smoke_puff: Handle<Image>,
    pub water_ripple: Handle<Image>,
    pub env_clear_diffuse: Handle<Image>,
    pub env_clear_specular: Handle<Image>,
    pub env_rain_diffuse: Handle<Image>,
    pub env_rain_specular: Handle<Image>,
    pub env_snow_diffuse: Handle<Image>,
    pub env_snow_specular: Handle<Image>,
}

impl FromWorld for PbrAssetStore {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        build_pbr_asset_store(&mut images)
    }
}

impl PbrAssetStore {
    pub fn env_map_for(&self, weather: WeatherKind) -> EnvironmentMapLight {
        let scale = if cfg!(target_os = "android") {
            0.22
        } else {
            1.0
        };
        match weather {
            WeatherKind::Clear => EnvironmentMapLight {
                diffuse_map: self.env_clear_diffuse.clone(),
                specular_map: self.env_clear_specular.clone(),
                intensity: 900.0 * scale,
                ..default()
            },
            WeatherKind::Rain => EnvironmentMapLight {
                diffuse_map: self.env_rain_diffuse.clone(),
                specular_map: self.env_rain_specular.clone(),
                intensity: 520.0 * scale,
                ..default()
            },
            WeatherKind::Snow => EnvironmentMapLight {
                diffuse_map: self.env_snow_diffuse.clone(),
                specular_map: self.env_snow_specular.clone(),
                intensity: 820.0 * scale,
                ..default()
            },
        }
    }
}

fn build_pbr_asset_store(images: &mut Assets<Image>) -> PbrAssetStore {
    let (flake_norm_bytes, flake_mr_bytes) = render_metallic_flake_maps(FLAKE_SIZE);
    let flake_normal = images.add(make_repeat_image(
        FLAKE_SIZE,
        flake_norm_bytes,
        TextureFormat::Rgba8Unorm,
    ));
    let flake_metallic_roughness = images.add(make_repeat_image(
        FLAKE_SIZE,
        flake_mr_bytes,
        TextureFormat::Rgba8Unorm,
    ));

    let (asp_albedo, asp_normal, asp_depth) = render_cracked_asphalt_maps(ASPHALT_SIZE);
    let asphalt_albedo = images.add(make_repeat_image(
        ASPHALT_SIZE,
        asp_albedo,
        TextureFormat::Rgba8UnormSrgb,
    ));
    let asphalt_normal = images.add(make_repeat_image(
        ASPHALT_SIZE,
        asp_normal,
        TextureFormat::Rgba8Unorm,
    ));
    let asphalt_depth = images.add(make_repeat_image(
        ASPHALT_SIZE,
        asp_depth,
        TextureFormat::Rgba8Unorm,
    ));

    let smoke_bytes = render_volumetric_smoke_puff(SMOKE_SIZE);
    let smoke_puff = images.add(make_clamp_image(
        SMOKE_SIZE,
        smoke_bytes,
        TextureFormat::Rgba8UnormSrgb,
    ));

    let ripple_bytes = render_water_ripple_ring(RIPPLE_SIZE);
    let water_ripple = images.add(make_clamp_image(
        RIPPLE_SIZE,
        ripple_bytes,
        TextureFormat::Rgba8UnormSrgb,
    ));

    // Clear sunny sky cubemap
    let env_clear_diffuse = images.add(build_procedural_sky_cubemap(
        ENV_DIFF_SIZE,
        Vec3::new(0.24, 0.56, 0.92),
        Vec3::new(0.76, 0.88, 0.98),
        Vec3::new(0.18, 0.24, 0.16),
        Vec3::new(0.45, 0.72, 0.38).normalize(),
        Vec3::new(1.0, 0.95, 0.84),
        1.5,
        true,
    ));
    let env_clear_specular = images.add(build_procedural_sky_cubemap(
        ENV_SPEC_SIZE,
        Vec3::new(0.16, 0.48, 0.92),
        Vec3::new(0.78, 0.90, 1.0),
        Vec3::new(0.12, 0.16, 0.13),
        Vec3::new(0.45, 0.72, 0.38).normalize(),
        Vec3::new(1.0, 0.96, 0.86),
        28.0,
        false,
    ));

    // Stormy rain cubemap (dark slate clouds + warm streetlamp bounce glints)
    let env_rain_diffuse = images.add(build_procedural_sky_cubemap(
        ENV_DIFF_SIZE,
        Vec3::new(0.12, 0.16, 0.24),
        Vec3::new(0.28, 0.34, 0.44),
        Vec3::new(0.08, 0.10, 0.14),
        Vec3::new(-0.3, 0.65, 0.5).normalize(),
        Vec3::new(0.55, 0.68, 0.84),
        1.5,
        true,
    ));
    let env_rain_specular = images.add(build_procedural_sky_cubemap(
        ENV_SPEC_SIZE,
        Vec3::new(0.10, 0.14, 0.22),
        Vec3::new(0.32, 0.40, 0.52),
        Vec3::new(0.06, 0.08, 0.11),
        Vec3::new(-0.3, 0.65, 0.5).normalize(),
        Vec3::new(0.72, 0.82, 0.95),
        14.0,
        false,
    ));

    // Crisp winter snow cubemap
    let env_snow_diffuse = images.add(build_procedural_sky_cubemap(
        ENV_DIFF_SIZE,
        Vec3::new(0.56, 0.68, 0.82),
        Vec3::new(0.84, 0.89, 0.95),
        Vec3::new(0.58, 0.64, 0.70),
        Vec3::new(0.35, 0.62, 0.45).normalize(),
        Vec3::new(0.95, 0.98, 1.0),
        2.0,
        true,
    ));
    let env_snow_specular = images.add(build_procedural_sky_cubemap(
        ENV_SPEC_SIZE,
        Vec3::new(0.50, 0.64, 0.82),
        Vec3::new(0.88, 0.92, 0.97),
        Vec3::new(0.52, 0.58, 0.66),
        Vec3::new(0.35, 0.62, 0.45).normalize(),
        Vec3::new(1.0, 0.99, 0.96),
        18.0,
        false,
    ));

    PbrAssetStore {
        flake_normal,
        flake_metallic_roughness,
        asphalt_albedo,
        asphalt_normal,
        asphalt_depth,
        smoke_puff,
        water_ripple,
        env_clear_diffuse,
        env_clear_specular,
        env_rain_diffuse,
        env_rain_specular,
        env_snow_diffuse,
        env_snow_specular,
    }
}

pub fn mesh_with_tangents(mesh: impl Into<Mesh>) -> Mesh {
    let mut m: Mesh = mesh.into();
    if m.attribute(Mesh::ATTRIBUTE_TANGENT).is_none() {
        let _ = m.generate_tangents();
    }
    m
}

fn make_repeat_image(size: u32, data: Vec<u8>, format: TextureFormat) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

fn make_clamp_image(size: u32, data: Vec<u8>, format: TextureFormat) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

#[inline]
fn hash2d(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut h = (ix as u32).wrapping_mul(374_761_393)
        ^ (iy as u32).wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(1_442_695_041);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0x00FF_FFFF) as f32 / 16_777_215.0
}

fn tile_value_noise(u: f32, v: f32, freq: i32, seed: u32) -> f32 {
    let fx = u.rem_euclid(1.0) * freq as f32;
    let fy = v.rem_euclid(1.0) * freq as f32;
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);

    let x1 = (x0 + 1).rem_euclid(freq);
    let y1 = (y0 + 1).rem_euclid(freq);
    let x0w = x0.rem_euclid(freq);
    let y0w = y0.rem_euclid(freq);

    let a = hash2d(x0w, y0w, seed);
    let b = hash2d(x1, y0w, seed);
    let c = hash2d(x0w, y1, seed);
    let d = hash2d(x1, y1, seed);

    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}

fn tile_fbm(u: f32, v: f32, base_freq: i32, octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    let mut freq = base_freq;
    for o in 0..octaves {
        sum += tile_value_noise(u, v, freq, seed + o * 97) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2;
    }
    sum / norm.max(1e-5)
}

/// Generates metallic micro-flake tangent-space normal + glTF metallic-roughness maps.
pub fn render_metallic_flake_maps(size: u32) -> (Vec<u8>, Vec<u8>) {
    let n = (size * size * 4) as usize;
    let mut normal_bytes = Vec::with_capacity(n);
    let mut mr_bytes = Vec::with_capacity(n);

    for y in 0..size {
        for x in 0..size {
            // Coarse 2x2 flake cells for legible metallic sparkle across camera distances
            let fx = (x / 2) as i32;
            let fy = (y / 2) as i32;
            let r1 = hash2d(fx, fy, 101);
            let r2 = hash2d(fx, fy, 202);
            let r3 = hash2d(fx, fy, 303);

            // Most clearcoat surface stays flat, ~28% carries bright micro-flakes with tilted normals
            let (nx, ny, nz, rough, metal) = if r3 > 0.70 {
                let tilt_x = (r1 - 0.5) * 0.42;
                let tilt_y = (r2 - 0.5) * 0.42;
                let len = (tilt_x * tilt_x + tilt_y * tilt_y + 1.0_f32).sqrt();
                (
                    tilt_x / len,
                    tilt_y / len,
                    1.0 / len,
                    0.16 + r1 * 0.14,
                    0.62 + r2 * 0.30,
                )
            } else {
                let jx = (r1 - 0.5) * 0.06;
                let jy = (r2 - 0.5) * 0.06;
                let len = (jx * jx + jy * jy + 1.0_f32).sqrt();
                (jx / len, jy / len, 1.0 / len, 0.25 + r2 * 0.06, 0.52)
            };

            normal_bytes.push(((nx * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8);
            normal_bytes.push(((ny * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8);
            normal_bytes.push(((nz * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8);
            normal_bytes.push(255);

            // glTF / Bevy convention: G = roughness, B = metallic
            mr_bytes.push(255);
            mr_bytes.push((rough * 255.0).round().clamp(0.0, 255.0) as u8);
            mr_bytes.push((metal * 255.0).round().clamp(0.0, 255.0) as u8);
            mr_bytes.push(255);
        }
    }

    (normal_bytes, mr_bytes)
}

/// Generates seamless tileable cracked asphalt (albedo, tangent-space normal, depth map for POM).
pub fn render_cracked_asphalt_maps(size: u32) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let w = size as usize;
    let total = w * w;
    let mut heights = vec![0.0_f32; total];
    let mut crack_mask = vec![0.0_f32; total];

    for y in 0..w {
        let v = y as f32 / w as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;

            // Fine asphalt aggregate stones + coarse wear waves
            let aggregate = tile_fbm(u, v, 24, 3, 17);
            let coarse = tile_fbm(u, v, 6, 2, 53);

            // Ridged crack network from domain-warped FBM zero crossings
            let warp_u = u + (tile_fbm(u, v, 4, 2, 71) - 0.5) * 0.08;
            let warp_v = v + (tile_fbm(u, v, 4, 2, 89) - 0.5) * 0.08;
            let ridge_a = (tile_fbm(warp_u, warp_v, 4, 3, 131) - 0.5).abs();
            let ridge_b = (tile_fbm(warp_u + 0.37, warp_v + 0.19, 6, 2, 193) - 0.5).abs();

            let crack_a = (1.0 - (ridge_a / 0.028).clamp(0.0, 1.0)).powf(1.5);
            let crack_b = (1.0 - (ridge_b / 0.020).clamp(0.0, 1.0)).powf(1.8) * 0.72;
            let crack = crack_a.max(crack_b);

            let h = (0.72 + aggregate * 0.20 + coarse * 0.08 - crack * 0.65).clamp(0.0, 1.0);
            let idx = y * w + x;
            heights[idx] = h;
            crack_mask[idx] = crack;
        }
    }

    let mut albedo = Vec::with_capacity(total * 4);
    let mut normal = Vec::with_capacity(total * 4);
    let mut depth = Vec::with_capacity(total * 4);

    let strength = 4.5_f32;
    for y in 0..w {
        let ym = (y + w - 1) % w;
        let yp = (y + 1) % w;
        for x in 0..w {
            let xm = (x + w - 1) % w;
            let xp = (x + 1) % w;
            let idx = y * w + x;

            let h = heights[idx];
            let crack = crack_mask[idx];

            // Realistic tarmac grayscale albedo multiplier (avoids white clipping on bright/un-tonemapped displays)
            let lum = ((0.64 + h * 0.18 - crack * 0.42).clamp(0.22, 0.86) * 255.0).round() as u8;
            albedo.push(lum);
            albedo.push(lum);
            albedo.push(lum);
            albedo.push(255);

            // Finite-difference tangent normal
            let dx = (heights[y * w + xp] - heights[y * w + xm]) * strength;
            let dy = (heights[yp * w + x] - heights[ym * w + x]) * strength;
            let nrm = Vec3::new(-dx, -dy, 1.0).normalize();
            normal.push(((nrm.x * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8);
            normal.push(((nrm.y * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8);
            normal.push(((nrm.z * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8);
            normal.push(255);

            // Bevy POM depth_map: 0 = surface peak, 255 = deepest recessed crack
            let d = ((1.0 - h).clamp(0.0, 1.0) * 255.0).round() as u8;
            depth.push(d);
            depth.push(d);
            depth.push(d);
            depth.push(255);
        }
    }

    (albedo, normal, depth)
}

/// Generates soft radial volumetric cloud puff sprite for drifting/braking tire smoke.
pub fn render_volumetric_smoke_puff(size: u32) -> Vec<u8> {
    let w = size as usize;
    let mut data = Vec::with_capacity(w * w * 4);
    for y in 0..w {
        let ny = (y as f32 + 0.5) / w as f32 * 2.0 - 1.0;
        for x in 0..w {
            let nx = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
            let r = (nx * nx + ny * ny).sqrt();
            let falloff = (1.0 - r).clamp(0.0, 1.0).powf(1.6);

            let n = tile_fbm(x as f32 / w as f32, y as f32 / w as f32, 4, 3, 409);
            let density = ((falloff * (0.62 + n * 0.58)) - 0.06).clamp(0.0, 1.0);

            // Sunlit top-left shading vs soft cool underside
            let shade = (0.86 + (-nx * 0.08 - ny * 0.12) + n * 0.08).clamp(0.68, 1.0);
            let cr = (shade * 248.0).round().clamp(0.0, 255.0) as u8;
            let cg = (shade * 248.0).round().clamp(0.0, 255.0) as u8;
            let cb = (shade * 252.0).round().clamp(0.0, 255.0) as u8;
            let alpha = (density * 230.0).round().clamp(0.0, 255.0) as u8;

            data.push(cr);
            data.push(cg);
            data.push(cb);
            data.push(alpha);
        }
    }
    data
}

/// Generates crisp concentric expanding water ripple ring sprite.
pub fn render_water_ripple_ring(size: u32) -> Vec<u8> {
    let w = size as usize;
    let mut data = Vec::with_capacity(w * w * 4);
    for y in 0..w {
        let ny = (y as f32 + 0.5) / w as f32 * 2.0 - 1.0;
        for x in 0..w {
            let nx = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
            let r = (nx * nx + ny * ny).sqrt();
            let outer_ring = (1.0 - ((r - 0.78).abs() / 0.12)).clamp(0.0, 1.0);
            let inner_ring = (1.0 - ((r - 0.48).abs() / 0.08)).clamp(0.0, 1.0) * 0.55;
            let alpha = (outer_ring.max(inner_ring) * 215.0).round().clamp(0.0, 255.0) as u8;

            data.push(215);
            data.push(238);
            data.push(255);
            data.push(alpha);
        }
    }
    data
}

#[inline]
fn cubemap_face_dir(face: usize, u: f32, v: f32) -> Vec3 {
    // Standard 6-face cubemap order: +X, -X, +Y, -Y, +Z, -Z
    match face {
        0 => Vec3::new(1.0, -v, -u),  // +X
        1 => Vec3::new(-1.0, -v, u),  // -X
        2 => Vec3::new(u, 1.0, v),    // +Y
        3 => Vec3::new(u, -1.0, -v),  // -Y
        4 => Vec3::new(u, -v, 1.0),   // +Z
        _ => Vec3::new(-u, -v, -1.0), // -Z
    }
    .normalize()
}

pub fn build_procedural_sky_cubemap(
    size: u32,
    sky_zenith: Vec3,
    sky_horizon: Vec3,
    ground_col: Vec3,
    sun_dir: Vec3,
    sun_col: Vec3,
    sun_sharpness: f32,
    is_diffuse: bool,
) -> Image {
    let w = size as usize;
    let mut data = Vec::with_capacity(w * w * 6 * 4);

    for face in 0..6 {
        for y in 0..w {
            let v = (y as f32 + 0.5) / w as f32 * 2.0 - 1.0;
            for x in 0..w {
                let u = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
                let dir = cubemap_face_dir(face, u, v);

                let mut col = if dir.y >= 0.0 {
                    let t = dir.y.powf(0.55);
                    sky_horizon.lerp(sky_zenith, t)
                } else {
                    let t = (-dir.y).powf(0.45);
                    sky_horizon.lerp(ground_col, t)
                };

                // Soft horizon cloud shimmer on specular reflections
                if !is_diffuse && dir.y > 0.03 {
                    let cloud_wave = ((dir.x * 4.0 + dir.z * 3.0).sin() * 0.5 + 0.5)
                        * (1.0 - dir.y).powf(2.0);
                    col = col.lerp(Vec3::splat(0.95), cloud_wave * 0.16);
                }

                // Sun glow / reflection hotspot
                let sun_dot = dir.dot(sun_dir).max(0.0);
                let sun_glow = sun_dot.powf(sun_sharpness);
                col += sun_col * sun_glow * if is_diffuse { 0.35 } else { 1.45 };

                // Subtle road strip cue along ground reflection so car bodies show crisp horizon/ground contrast
                if !is_diffuse && dir.y < -0.05 && dir.x.abs() < 0.35 {
                    col *= 0.72;
                }

                data.push((col.x.clamp(0.0, 1.0) * 255.0).round() as u8);
                data.push((col.y.clamp(0.0, 1.0) * 255.0).round() as u8);
                data.push((col.z.clamp(0.0, 1.0) * 255.0).round() as u8);
                data.push(255);
            }
        }
    }

    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn procedural_cubemap_has_six_cube_layers() {
        let img = build_procedural_sky_cubemap(
            16,
            Vec3::new(0.2, 0.5, 0.9),
            Vec3::new(0.7, 0.8, 0.95),
            Vec3::new(0.1, 0.2, 0.1),
            Vec3::Y,
            Vec3::ONE,
            8.0,
            false,
        );
        assert_eq!(img.texture_descriptor.size.depth_or_array_layers, 6);
        assert_eq!(img.data.as_ref().map(|d| d.len()), Some(16 * 16 * 6 * 4));
        assert_eq!(
            img.texture_view_descriptor
                .as_ref()
                .and_then(|d| d.dimension),
            Some(TextureViewDimension::Cube)
        );
    }

    #[test]
    fn asphalt_pom_maps_have_expected_sizes_and_crack_variation() {
        let (albedo, normal, depth) = render_cracked_asphalt_maps(64);
        assert_eq!(albedo.len(), 64 * 64 * 4);
        assert_eq!(normal.len(), 64 * 64 * 4);
        assert_eq!(depth.len(), 64 * 64 * 4);

        let min_depth = depth.chunks_exact(4).map(|p| p[0]).min().unwrap_or(255);
        let max_depth = depth.chunks_exact(4).map(|p| p[0]).max().unwrap_or(0);
        assert!(
            max_depth > min_depth + 20,
            "asphalt depth map should encode height relief between surface and cracks"
        );
    }

    #[test]
    fn flake_and_vfx_sprites_are_valid() {
        let (fnorm, fmr) = render_metallic_flake_maps(32);
        assert_eq!(fnorm.len(), 32 * 32 * 4);
        assert_eq!(fmr.len(), 32 * 32 * 4);

        let smoke = render_volumetric_smoke_puff(32);
        assert_eq!(smoke.len(), 32 * 32 * 4);
        // Corner pixel fades out cleanly
        assert!(smoke[3] < 20);

        let ripple = render_water_ripple_ring(32);
        assert_eq!(ripple.len(), 32 * 32 * 4);
        assert_eq!(ripple[3], 0);
    }

    #[test]
    fn pbr_store_from_world_populates_valid_cube_env_maps() {
        let mut world = World::new();
        world.insert_resource(Assets::<Image>::default());
        let store = PbrAssetStore::from_world(&mut world);
        let images = world.resource::<Assets<Image>>();

        for h in [
            &store.env_clear_diffuse,
            &store.env_clear_specular,
            &store.env_rain_diffuse,
            &store.env_rain_specular,
            &store.env_snow_diffuse,
            &store.env_snow_specular,
        ] {
            let img = images
                .get(h)
                .expect("PbrAssetStore::from_world must insert every cubemap image immediately");
            assert_eq!(img.texture_descriptor.size.depth_or_array_layers, 6);
            assert_eq!(
                img.texture_view_descriptor
                    .as_ref()
                    .and_then(|d| d.dimension),
                Some(TextureViewDimension::Cube)
            );
        }
    }
}
