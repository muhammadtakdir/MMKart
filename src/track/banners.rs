use std::io::{Cursor, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::Mutex;
use std::time::Duration;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageReader, Limits, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

use crate::state::{AppState, RaceEntity};
use crate::track::mesh::SolidObstacle;
use crate::track::spline::TrackSpline;

pub const BANNER_W: u32 = 512;
pub const BANNER_H: u32 = 128;
pub const MAX_BANNERS: usize = 8;
const MAX_HTTP_BODY_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannerConfig {
    pub enabled: bool,
    pub server_url: Option<String>,
    pub rotate_seconds: f32,
}

impl Default for BannerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            server_url: None,
            rotate_seconds: 15.0,
        }
    }
}

impl BannerConfig {
    pub fn load() -> Self {
        let mut cfg = Self::default();
        let path = Path::new("assets/banners/config.json");
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(parsed) = serde_json::from_str::<BannerConfig>(&raw) {
                cfg = parsed;
            }
        }
        if let Ok(env_url) = std::env::var("MMKART_BANNER_URL") {
            let trimmed = env_url.trim();
            if !trimmed.is_empty() {
                cfg.server_url = Some(trimmed.to_string());
                cfg.enabled = true;
            }
        }
        if cfg.rotate_seconds < 3.0 {
            cfg.rotate_seconds = 3.0;
        }
        cfg
    }

    pub fn save(&self) {
        let dir = Path::new("assets/banners");
        let _ = std::fs::create_dir_all(dir);
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(dir.join("config.json"), json);
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannerManifestItem {
    pub id: String,
    pub title: String,
    pub image_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannerManifest {
    pub campaign: Option<String>,
    pub rotate_seconds: Option<f32>,
    pub banners: Vec<BannerManifestItem>,
}

#[derive(Debug, Clone)]
pub struct FetchedBannerSet {
    pub label: String,
    pub rotate_seconds: Option<f32>,
    pub items: Vec<(RgbaImage, Vec<u8>)>,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct SponsorBillboard {
    pub slot_index: usize,
}

#[derive(Resource)]
pub struct SponsorBannerStore {
    pub config: BannerConfig,
    pub textures: Vec<Handle<Image>>,
    pub lan_jpegs: Vec<Vec<u8>>,
    pub titles: Vec<String>,
    pub file_names: Vec<Option<String>>,
    pub is_default: bool,
    pub source_label: String,
    pub revision: u64,
    pub rotation_offset: usize,
    pub rotation_timer: f32,
    pending_rx: Option<Mutex<Receiver<Result<FetchedBannerSet, String>>>>,
}

impl Default for SponsorBannerStore {
    fn default() -> Self {
        Self {
            config: BannerConfig::load(),
            textures: Vec::new(),
            lan_jpegs: Vec::new(),
            titles: Vec::new(),
            file_names: Vec::new(),
            is_default: true,
            source_label: "3 default motorsport banners".to_string(),
            revision: 0,
            rotation_offset: 0,
            rotation_timer: 0.0,
            pending_rx: None,
        }
    }
}

impl SponsorBannerStore {
    pub fn init(images: &mut Assets<Image>) -> Self {
        let mut store = Self::default();
        store.load_local_and_trigger_network(images);
        store
    }

    fn populate_defaults(&mut self, images: &mut Assets<Image>) {
        self.textures.clear();
        self.lan_jpegs.clear();
        self.titles.clear();
        self.file_names.clear();
        self.is_default = true;
        for slot in 0..3 {
            let rgba = generate_default_banner_rgba(slot);
            let jpeg = encode_banner_jpeg(&rgba).unwrap_or_default();
            self.textures.push(images.add(rgba_banner_to_bevy_image(&rgba)));
            self.lan_jpegs.push(jpeg);
            self.titles.push(format!("Default Motorsport #{}", slot + 1));
            self.file_names.push(None);
        }
        self.source_label = "3 default motorsport banners".to_string();
    }

    pub fn load_local_and_trigger_network(&mut self, images: &mut Assets<Image>) {
        self.textures.clear();
        self.lan_jpegs.clear();
        self.titles.clear();
        self.file_names.clear();
        self.rotation_offset = 0;
        self.rotation_timer = 0.0;

        let local_items = load_local_banner_files(Path::new("assets/banners"));
        if local_items.is_empty() {
            self.populate_defaults(images);
        } else {
            let count = local_items.len();
            self.is_default = false;
            for (fname, rgba, jpeg) in local_items {
                self.textures.push(images.add(rgba_banner_to_bevy_image(&rgba)));
                self.lan_jpegs.push(jpeg);
                self.titles.push(fname.clone());
                self.file_names.push(Some(fname));
            }
            self.source_label = format!("{count} local banners (assets/banners)");
        }
        self.revision = self.revision.wrapping_add(1);

        if self.config.enabled {
            if let Some(url) = self.config.server_url.clone() {
                let (tx, rx) = mpsc::channel();
                self.pending_rx = Some(Mutex::new(rx));
                self.source_label = format!("Fetching banners from {url}...");
                std::thread::spawn(move || {
                    let res = fetch_banners_from_server(&url);
                    let _ = tx.send(res);
                });
            }
        }
    }

    pub fn add_banner_files(&mut self, images: &mut Assets<Image>, paths: &[PathBuf]) -> usize {
        let dir = Path::new("assets/banners");
        let _ = std::fs::create_dir_all(dir);

        if self.is_default {
            self.textures.clear();
            self.lan_jpegs.clear();
            self.titles.clear();
            self.file_names.clear();
            self.is_default = false;
        }

        let mut added = 0usize;
        for path in paths {
            if self.textures.len() >= MAX_BANNERS {
                break;
            }
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            let Ok((rgba, jpeg)) = prepare_banner_image(&bytes) else {
                continue;
            };

            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("sponsor");
            let clean_stem: String = stem
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
                .collect();
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() % 100_000)
                .unwrap_or(1);
            let file_name = format!(
                "banner_{:02}_{}_{}.png",
                self.textures.len() + 1,
                clean_stem.trim_matches('_'),
                stamp
            );
            let save_path = dir.join(&file_name);
            let _ = DynamicImage::ImageRgba8(rgba.clone())
                .save_with_format(&save_path, image::ImageFormat::Png);

            self.textures.push(images.add(rgba_banner_to_bevy_image(&rgba)));
            self.lan_jpegs.push(jpeg);
            self.titles.push(file_name.clone());
            self.file_names.push(Some(file_name));
            added += 1;
        }

        if added > 0 {
            self.rotation_offset = 0;
            self.source_label = format!("{} custom sponsor banner(s)", self.textures.len());
            self.revision = self.revision.wrapping_add(1);
        } else if self.textures.is_empty() {
            self.populate_defaults(images);
            self.revision = self.revision.wrapping_add(1);
        }
        added
    }

    pub fn remove_banner(&mut self, images: &mut Assets<Image>, idx: usize) {
        if idx >= self.textures.len() || self.is_default {
            return;
        }
        if let Some(Some(fname)) = self.file_names.get(idx).cloned() {
            let _ = std::fs::remove_file(Path::new("assets/banners").join(fname));
        }
        self.textures.remove(idx);
        self.lan_jpegs.remove(idx);
        if idx < self.titles.len() {
            self.titles.remove(idx);
        }
        if idx < self.file_names.len() {
            self.file_names.remove(idx);
        }

        if self.textures.is_empty() {
            self.populate_defaults(images);
        } else {
            self.source_label = format!("{} custom sponsor banner(s)", self.textures.len());
        }
        self.rotation_offset = 0;
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn clear_custom_banners(&mut self, images: &mut Assets<Image>) {
        for fname in self.file_names.iter().flatten() {
            let _ = std::fs::remove_file(Path::new("assets/banners").join(fname));
        }
        self.populate_defaults(images);
        self.rotation_offset = 0;
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn set_rotate_seconds(&mut self, secs: f32) {
        self.config.rotate_seconds = secs.clamp(5.0, 60.0);
        self.config.save();
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn apply_remote_lan_banner(
        &mut self,
        images: &mut Assets<Image>,
        banner_idx: usize,
        total_banners: usize,
        jpeg_bytes: &[u8],
    ) -> Result<(), String> {
        if total_banners == 0 || banner_idx >= total_banners || total_banners > MAX_BANNERS {
            return Err("Invalid remote banner index".to_string());
        }
        if jpeg_bytes.len() > 128 * 1024 {
            return Err("Remote banner exceeds 128 KB limit".to_string());
        }
        let img = decode_bounded_image(jpeg_bytes, 1024, 8 * 1024 * 1024)
            .map_err(|e| format!("Failed decoding LAN banner JPEG: {e}"))?;
        let rgba = img
            .resize_exact(BANNER_W, BANNER_H, FilterType::Triangle)
            .to_rgba8();
        let handle = images.add(rgba_banner_to_bevy_image(&rgba));

        while self.textures.len() < total_banners {
            let slot = self.textures.len();
            let fallback = generate_default_banner_rgba(slot);
            let fb_jpeg = encode_banner_jpeg(&fallback).unwrap_or_default();
            self.textures
                .push(images.add(rgba_banner_to_bevy_image(&fallback)));
            self.lan_jpegs.push(fb_jpeg);
            self.titles.push(format!("LAN Banner #{}", slot + 1));
            self.file_names.push(None);
        }
        self.textures.truncate(total_banners);
        self.lan_jpegs.truncate(total_banners);
        self.titles.truncate(total_banners);
        self.file_names.truncate(total_banners);

        self.is_default = false;
        self.textures[banner_idx] = handle;
        self.lan_jpegs[banner_idx] = jpeg_bytes.to_vec();
        self.titles[banner_idx] = format!("LAN Sponsor #{}", banner_idx + 1);
        self.file_names[banner_idx] = None;
        self.source_label = format!("{total_banners} synced from LAN host");
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }

    pub fn texture_for_slot(&self, slot: usize) -> Option<Handle<Image>> {
        if self.textures.is_empty() {
            return None;
        }
        let idx = (slot + self.rotation_offset) % self.textures.len();
        Some(self.textures[idx].clone())
    }
}

pub fn rgba_banner_to_bevy_image(rgba: &RgbaImage) -> Image {
    let (w, h) = rgba.dimensions();
    Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba.as_raw().clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

pub fn generate_default_banner_rgba(slot: usize) -> RgbaImage {
    let palettes: [([u8; 3], [u8; 3], [u8; 3]); 3] = [
        ([24, 28, 36], [224, 58, 54], [244, 245, 247]),
        ([20, 23, 28], [245, 158, 11], [244, 245, 247]),
        ([18, 30, 44], [34, 197, 94], [244, 245, 247]),
    ];
    let (bg, accent, stripe) = palettes[slot % palettes.len()];
    let mut img = RgbaImage::from_pixel(BANNER_W, BANNER_H, Rgba([bg[0], bg[1], bg[2], 255]));

    for y in 0..BANNER_H {
        for x in 0..BANNER_W {
            let border = x < 6 || x >= BANNER_W - 6 || y < 6 || y >= BANNER_H - 6;
            if border {
                img.put_pixel(x, y, Rgba([accent[0], accent[1], accent[2], 255]));
                continue;
            }

            // Diagonal motorsport chevrons on left & right wings
            let diag = (x as i32 + y as i32) % 48;
            if (x < 128 || x > BANNER_W - 128) && diag < 16 {
                img.put_pixel(x, y, Rgba([accent[0], accent[1], accent[2], 255]));
            } else if x >= 148 && x <= BANNER_W - 148 && (y >= 46 && y <= 82) {
                // Clean center sponsor emblem bar
                let inner_stripe = ((x - 148) / 28) % 2 == 0;
                let col = if y < 52 || y > 76 {
                    accent
                } else if inner_stripe && x < 210 {
                    stripe
                } else {
                    [bg[0] + 12, bg[1] + 12, bg[2] + 14]
                };
                img.put_pixel(x, y, Rgba([col[0], col[1], col[2], 255]));
            }
        }
    }
    img
}

pub fn encode_banner_jpeg(rgba: &RgbaImage) -> Result<Vec<u8>, String> {
    let rgb = DynamicImage::ImageRgba8(rgba.clone()).to_rgb8();
    let mut buf = Vec::new();
    let mut enc = JpegEncoder::new_with_quality(&mut buf, 76);
    enc.encode_image(&rgb)
        .map_err(|e| format!("Failed encoding banner JPEG: {e}"))?;
    Ok(buf)
}

fn decode_bounded_image(bytes: &[u8], max_dim: u32, max_alloc: u64) -> Result<DynamicImage, String> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("Invalid image header: {e}"))?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(max_dim);
    limits.max_image_height = Some(max_dim);
    limits.max_alloc = Some(max_alloc);
    reader.limits(limits);
    reader
        .decode()
        .map_err(|e| format!("Failed decoding banner image: {e}"))
}

pub fn prepare_banner_image(bytes: &[u8]) -> Result<(RgbaImage, Vec<u8>), String> {
    let decoded = decode_bounded_image(bytes, 4096, 64 * 1024 * 1024)?;
    let rgba = decoded
        .resize_exact(BANNER_W, BANNER_H, FilterType::Triangle)
        .to_rgba8();
    let jpeg = encode_banner_jpeg(&rgba)?;
    Ok((rgba, jpeg))
}

fn load_local_banner_files(dir: &Path) -> Vec<(String, RgbaImage, Vec<u8>)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<_> = entries
        .filter_map(|e| e.ok().map(|de| de.path()))
        .filter(|p| {
            p.extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp"))
                .unwrap_or(false)
        })
        .collect();
    paths.sort();

    let mut out = Vec::new();
    for path in paths.into_iter().take(MAX_BANNERS) {
        if let Ok(bytes) = std::fs::read(&path) {
            if let Ok((rgba, jpeg)) = prepare_banner_image(&bytes) {
                let fname = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("banner.png")
                    .to_string();
                out.push((fname, rgba, jpeg));
            }
        }
    }
    out
}

pub fn parse_http_url(url: &str) -> Option<(String, u16, String)> {
    if url.chars().any(|c| c.is_control() || c == ' ') {
        return None;
    }
    let rest = url.trim().strip_prefix("http://")?;
    let (host_port, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    if host_port.is_empty() || host_port.contains('@') || path.contains('@') {
        return None;
    }
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().ok()?),
        None => (host_port.to_string(), 80),
    };
    if host.is_empty() {
        return None;
    }
    Some((host, port, path.to_string()))
}

pub fn is_same_http_origin(base_host: &str, base_port: u16, candidate_url: &str) -> Option<String> {
    if candidate_url.chars().any(|c| c.is_control() || c == ' ') {
        return None;
    }
    if candidate_url.starts_with("http://") {
        let (h, p, _) = parse_http_url(candidate_url)?;
        if h.eq_ignore_ascii_case(base_host) && p == base_port {
            Some(candidate_url.to_string())
        } else {
            None
        }
    } else if candidate_url.starts_with("https://") || candidate_url.starts_with("//") {
        None
    } else if candidate_url.starts_with('/') {
        Some(format!("http://{base_host}:{base_port}{candidate_url}"))
    } else {
        Some(format!("http://{base_host}:{base_port}/{candidate_url}"))
    }
}

pub fn http_get_bytes(url: &str, timeout: Duration) -> Result<Vec<u8>, String> {
    let (host, port, path) =
        parse_http_url(url).ok_or_else(|| format!("Only http:// URLs are supported: {url}"))?;
    let mut stream = TcpStream::connect((host.as_str(), port))
        .map_err(|e| format!("HTTP connect {host}:{port} failed: {e}"))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let req = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\nUser-Agent: MMKart/0.1\r\n\r\n"
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("HTTP write failed: {e}"))?;

    let mut raw = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if raw.len() + n > MAX_HTTP_BODY_BYTES {
                    return Err("HTTP response exceeded 4 MB limit".to_string());
                }
                raw.extend_from_slice(&buf[..n]);
            }
            Err(e) => return Err(format!("HTTP read failed: {e}")),
        }
    }

    let split_idx = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "Malformed HTTP response (no header terminator)".to_string())?;
    let headers = String::from_utf8_lossy(&raw[..split_idx]);
    let status_line = headers.lines().next().unwrap_or("");
    if !status_line.contains(" 200 ") {
        return Err(format!("HTTP non-200 status: {status_line}"));
    }

    let body = &raw[split_idx + 4..];
    let is_chunked = headers
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked");
    if is_chunked {
        decode_chunked_body(body)
    } else {
        Ok(body.to_vec())
    }
}

fn decode_chunked_body(mut body: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let Some(crlf) = body.windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_str = std::str::from_utf8(&body[..crlf])
            .unwrap_or("0")
            .split(';')
            .next()
            .unwrap_or("0")
            .trim();
        let chunk_len = usize::from_str_radix(size_str, 16)
            .map_err(|_| "Invalid HTTP chunk size".to_string())?;
        body = &body[crlf + 2..];
        if chunk_len == 0 {
            break;
        }
        if body.len() < chunk_len {
            return Err("Truncated chunked HTTP body".to_string());
        }
        if out.len() + chunk_len > MAX_HTTP_BODY_BYTES {
            return Err("Chunked HTTP response exceeded 4 MB limit".to_string());
        }
        out.extend_from_slice(&body[..chunk_len]);
        body = &body[chunk_len..];
        if body.starts_with(b"\r\n") {
            body = &body[2..];
        }
    }
    Ok(out)
}

pub fn fetch_banners_from_server(manifest_url: &str) -> Result<FetchedBannerSet, String> {
    let timeout = Duration::from_secs(3);
    let manifest_bytes = http_get_bytes(manifest_url, timeout)?;
    let manifest: BannerManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| format!("Invalid banner manifest JSON: {e}"))?;

    let (base_host, base_port, _) =
        parse_http_url(manifest_url).ok_or_else(|| "Invalid manifest URL".to_string())?;

    let mut items = Vec::new();
    for entry in manifest.banners.into_iter().take(MAX_BANNERS) {
        let Some(img_url) = is_same_http_origin(&base_host, base_port, &entry.image_url) else {
            continue;
        };
        if let Ok(img_bytes) = http_get_bytes(&img_url, timeout) {
            if let Ok(prepared) = prepare_banner_image(&img_bytes) {
                items.push(prepared);
            }
        }
    }

    if items.is_empty() {
        return Err("Banner manifest returned 0 valid images".to_string());
    }

    let campaign = manifest.campaign.unwrap_or_else(|| "Network".to_string());
    let label = format!("{} {} banners ({base_host}:{base_port})", items.len(), campaign);
    Ok(FetchedBannerSet {
        label,
        rotate_seconds: manifest.rotate_seconds,
        items,
    })
}

pub fn spawn_track_billboards(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    spline: &TrackSpline,
    banner_store: &SponsorBannerStore,
) {
    let post_mesh = meshes.add(Cylinder::new(0.14, 3.6));
    let post_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.18, 0.22),
        metallic: 0.6,
        perceptual_roughness: 0.4,
        ..default()
    });
    let frame_mesh = meshes.add(Cuboid::new(6.6, 1.85, 0.20));
    let frame_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.11, 0.14),
        perceptual_roughness: 0.7,
        ..default()
    });
    let face_mesh = meshes.add(Rectangle::new(6.2, 1.55));

    for idx in 0..10usize {
        let frac = 0.06 + idx as f32 * 0.095;
        let sample = spline.sample_at_distance(spline.total_length * frac);
        let side = if idx % 2 == 0 { 1.0f32 } else { -1.0f32 };
        let dist_out = sample.road_width * 0.5 + 3.0;
        let base_pos = sample.pos + sample.right * (side * dist_out) - Vec3::Y * 0.1;

        // Avoid placing billboard overlapping another curve on tight tracks
        let check = spline.project_point(base_pos);
        if check.lateral.abs() < check.road_half_width + 1.8 {
            continue;
        }

        // Front (+Z) faces oncoming racers and tilts slightly toward the track
        let front_normal = (-sample.forward - sample.right * (side * 0.30)).normalize_or(-sample.forward);
        let right_axis = Vec3::Y.cross(front_normal).normalize_or(sample.right);
        let up_axis = front_normal.cross(right_axis).normalize_or(Vec3::Y);
        let rot = Quat::from_mat3(&Mat3::from_cols(right_axis, up_axis, front_normal));

        let tex = banner_store.texture_for_slot(idx);
        let face_mat = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: tex,
            unlit: false,
            perceptual_roughness: 0.65,
            ..default()
        });

        let pos_l = base_pos - right_axis * 2.2;
        let pos_r = base_pos + right_axis * 2.2;
        commands.spawn((
            RaceEntity,
            SolidObstacle::Cylinder {
                center: Vec2::new(pos_l.x, pos_l.z),
                radius: 0.34,
            },
        ));
        commands.spawn((
            RaceEntity,
            SolidObstacle::Cylinder {
                center: Vec2::new(pos_r.x, pos_r.z),
                radius: 0.34,
            },
        ));

        commands
            .spawn((
                RaceEntity,
                Transform::from_translation(base_pos).with_rotation(rot),
                Visibility::default(),
            ))
            .with_children(|p| {
                for px in [-2.2f32, 2.2f32] {
                    p.spawn((
                        Mesh3d(post_mesh.clone()),
                        MeshMaterial3d(post_mat.clone()),
                        Transform::from_xyz(px, 1.8, 0.0),
                    ));
                }
                p.spawn((
                    Mesh3d(frame_mesh.clone()),
                    MeshMaterial3d(frame_mat.clone()),
                    Transform::from_xyz(0.0, 2.85, 0.0),
                ));
                p.spawn((
                    SponsorBillboard { slot_index: idx },
                    Mesh3d(face_mesh.clone()),
                    MeshMaterial3d(face_mat),
                    Transform::from_xyz(0.0, 2.85, 0.12),
                ));
            });
    }

    // Also attach a live sponsor banner to the front of the Start/Finish Gantry crossbar
    let start_sample = spline.sample_at_distance(0.0);
    let gantry_rot = Quat::from_mat3(&Mat3::from_cols(
        start_sample.right,
        start_sample.up,
        -start_sample.forward,
    ));
    let gantry_w = (start_sample.road_width * 0.92).max(10.0);
    let gantry_face_mesh = meshes.add(Rectangle::new(gantry_w, 1.10));
    let gantry_face_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: banner_store.texture_for_slot(0),
        perceptual_roughness: 0.6,
        ..default()
    });
    commands.spawn((
        RaceEntity,
        SponsorBillboard { slot_index: 0 },
        Mesh3d(gantry_face_mesh),
        MeshMaterial3d(gantry_face_mat),
        Transform::from_translation(
            start_sample.pos + start_sample.up * 6.2 - start_sample.forward * 0.48,
        )
        .with_rotation(gantry_rot),
    ));
}

pub fn init_sponsor_banners(
    mut store: ResMut<SponsorBannerStore>,
    mut images: ResMut<Assets<Image>>,
) {
    store.load_local_and_trigger_network(&mut images);
}

pub fn poll_network_banners_and_rotate(
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut store: ResMut<SponsorBannerStore>,
    mut images: ResMut<Assets<Image>>,
) {
    let fetched = if let Some(ref rx_mutex) = store.pending_rx {
        if let Ok(rx) = rx_mutex.lock() {
            rx.try_recv().ok()
        } else {
            None
        }
    } else {
        None
    };

    if let Some(result) = fetched {
        store.pending_rx = None;
        match result {
            Ok(set) => {
                store.textures.clear();
                store.lan_jpegs.clear();
                store.titles.clear();
                store.file_names.clear();
                store.is_default = false;
                for (idx, (rgba, jpeg)) in set.items.into_iter().enumerate() {
                    store.textures.push(images.add(rgba_banner_to_bevy_image(&rgba)));
                    store.lan_jpegs.push(jpeg);
                    store.titles.push(format!("Network Banner #{}", idx + 1));
                    store.file_names.push(None);
                }
                if let Some(rot) = set.rotate_seconds {
                    store.config.rotate_seconds = rot.max(3.0);
                }
                store.source_label = set.label;
                store.rotation_offset = 0;
                store.revision = store.revision.wrapping_add(1);
            }
            Err(err) => {
                store.source_label = format!("Default banners (network error: {err})");
            }
        }
    }

    if *state.get() == AppState::Racing && store.textures.len() > 1 {
        store.rotation_timer += time.delta_secs();
        if store.rotation_timer >= store.config.rotate_seconds {
            store.rotation_timer = 0.0;
            store.rotation_offset = (store.rotation_offset + 1) % store.textures.len();
        }
    }
}

pub fn sync_billboard_materials(
    store: Res<SponsorBannerStore>,
    billboards: Query<(&SponsorBillboard, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last_applied: Local<(u64, usize)>,
) {
    let current = (store.revision, store.rotation_offset);
    if !store.is_changed() && *last_applied == current {
        return;
    }
    *last_applied = current;

    for (billboard, mat_handle) in &billboards {
        if let Some(mat) = materials.get_mut(&mat_handle.0) {
            mat.base_color_texture = store.texture_for_slot(billboard.slot_index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::codecs::png::PngEncoder;
    use image::ImageEncoder;
    use std::net::TcpListener;

    #[test]
    fn default_banner_generation_and_jpeg_encoding() {
        for slot in 0..3 {
            let rgba = generate_default_banner_rgba(slot);
            assert_eq!(rgba.dimensions(), (BANNER_W, BANNER_H));
            let jpeg = encode_banner_jpeg(&rgba).unwrap();
            assert!(!jpeg.is_empty());
            assert!(jpeg.len() < 48_000, "banner jpeg size: {}", jpeg.len());
        }
    }

    #[test]
    fn loopback_http_manifest_and_banner_fetch() {
        let mut src = RgbaImage::new(256, 64);
        for (x, y, px) in src.enumerate_pixels_mut() {
            *px = Rgba([(x % 255) as u8, (y * 3) as u8, 200, 255]);
        }
        let mut png_bytes = Vec::new();
        PngEncoder::new(&mut png_bytes)
            .write_image(src.as_raw(), 256, 64, image::ExtendedColorType::Rgba8)
            .unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let png_clone = png_bytes.clone();

        std::thread::spawn(move || {
            for _ in 0..2 {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                let mut req_buf = [0u8; 1024];
                let n = stream.read(&mut req_buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&req_buf[..n]);
                if req.contains("GET /banners.json") {
                    let body = serde_json::json!({
                        "campaign": "TestCorp",
                        "rotate_seconds": 12.0,
                        "banners": [{
                            "id": "sponsor_1",
                            "title": "TestCorp Racing",
                            "image_url": "/sponsor_1.png"
                        }]
                    })
                    .to_string();
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                } else {
                    let hdr = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        png_clone.len()
                    );
                    let _ = stream.write_all(hdr.as_bytes());
                    let _ = stream.write_all(&png_clone);
                }
            }
        });

        let manifest_url = format!("http://{addr}/banners.json");
        let fetched = fetch_banners_from_server(&manifest_url).unwrap();
        assert_eq!(fetched.items.len(), 1);
        assert_eq!(fetched.items[0].0.dimensions(), (BANNER_W, BANNER_H));
        assert!(!fetched.items[0].1.is_empty());
        assert!(fetched.label.contains("TestCorp"));
    }

    #[test]
    fn parse_http_url_blocks_crlf_and_invalid_schemes() {
        assert!(parse_http_url("http://127.0.0.1:8080/banners.json\r\nEvil: 1").is_none());
        assert!(parse_http_url("http://user@127.0.0.1:8080/banners.json").is_none());
        assert!(parse_http_url("https://example.com/banners.json").is_none());
        assert!(parse_http_url("http://192.168.1.10:8080/banners.json").is_some());
    }

    #[test]
    fn same_origin_check_blocks_ssrf_urls() {
        assert!(is_same_http_origin("192.168.1.10", 8080, "http://169.254.169.254/latest").is_none());
        assert!(is_same_http_origin("192.168.1.10", 8080, "http://192.168.1.10:9090/a.png").is_none());
        assert!(is_same_http_origin("192.168.1.10", 8080, "//evil.com/a.png").is_none());
        assert_eq!(
            is_same_http_origin("192.168.1.10", 8080, "/sponsor.png").as_deref(),
            Some("http://192.168.1.10:8080/sponsor.png")
        );
    }
}
