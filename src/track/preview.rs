use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use image::{Rgba, RgbaImage};

use crate::state::TrackId;
use crate::track::osm_import::{CustomTrackStore, CustomTrackTheme};
use crate::track::spline::TrackSpline;

pub const PREVIEW_W: u32 = 264;
pub const PREVIEW_H: u32 = 160;

#[derive(Debug, Clone, Copy)]
pub struct MinimapProjection {
    pub min_x: f32,
    pub min_z: f32,
    pub scale: f32,
    pub off_x: f32,
    pub off_y: f32,
}

impl MinimapProjection {
    pub fn from_spline(spline: &TrackSpline) -> Self {
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_z = f32::MAX;
        let mut max_z = f32::MIN;
        for s in &spline.samples {
            min_x = min_x.min(s.pos.x);
            max_x = max_x.max(s.pos.x);
            min_z = min_z.min(s.pos.z);
            max_z = max_z.max(s.pos.z);
        }
        let pad = 18.0f32;
        let span_x = (max_x - min_x).max(1.0);
        let span_z = (max_z - min_z).max(1.0);
        let scale = ((PREVIEW_W as f32 - pad * 2.0) / span_x)
            .min((PREVIEW_H as f32 - pad * 2.0) / span_z);
        let draw_w = span_x * scale;
        let draw_h = span_z * scale;
        Self {
            min_x,
            min_z,
            scale,
            off_x: (PREVIEW_W as f32 - draw_w) * 0.5,
            off_y: (PREVIEW_H as f32 - draw_h) * 0.5,
        }
    }

    pub fn world_to_widget_px(self, world_pos: Vec3, widget_w: f32, widget_h: f32) -> Vec2 {
        let px = self.off_x + (world_pos.x - self.min_x) * self.scale;
        let py = self.off_y + (world_pos.z - self.min_z) * self.scale;
        let wx = (px / PREVIEW_W as f32) * widget_w;
        let wy = (py / PREVIEW_H as f32) * widget_h;
        Vec2::new(
            wx.clamp(4.0, (widget_w - 4.0).max(4.0)),
            wy.clamp(4.0, (widget_h - 4.0).max(4.0)),
        )
    }
}

#[derive(Debug, Clone)]
pub struct TrackPreviewEntry {
    pub texture: Handle<Image>,
    pub length_m: f32,
    pub max_elevation_m: f32,
    pub projection: MinimapProjection,
}

#[derive(Resource, Default)]
pub struct TrackPreviewStore {
    pub entries: HashMap<TrackId, TrackPreviewEntry>,
}

impl TrackPreviewStore {
    pub fn insert_or_update(
        &mut self,
        images: &mut Assets<Image>,
        id: TrackId,
        spline: &TrackSpline,
        theme: CustomTrackTheme,
    ) {
        let max_elev = spline
            .samples
            .iter()
            .map(|s| s.pos.y)
            .fold(f32::MIN, f32::max);
        let projection = MinimapProjection::from_spline(spline);
        let rgba = render_track_preview_rgba(spline, theme);
        let texture = images.add(Image::new(
            Extent3d {
                width: PREVIEW_W,
                height: PREVIEW_H,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            rgba.as_raw().clone(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        ));
        self.entries.insert(
            id,
            TrackPreviewEntry {
                texture,
                length_m: spline.total_length,
                max_elevation_m: max_elev.max(0.0),
                projection,
            },
        );
    }
}

pub fn init_track_previews(
    mut store: ResMut<TrackPreviewStore>,
    mut images: ResMut<Assets<Image>>,
    custom_tracks: Res<CustomTrackStore>,
) {
    for id in custom_tracks.all_track_ids() {
        let spline = custom_tracks.spline_for(id);
        let theme = custom_tracks.theme_for(id);
        store.insert_or_update(&mut images, id, &spline, theme);
    }
}

pub fn render_track_preview_rgba(spline: &TrackSpline, theme: CustomTrackTheme) -> RgbaImage {
    let (bg_col, grid_col, border_col, road_col) = match theme {
        CustomTrackTheme::Meadow => (
            Rgba([18, 28, 24, 255]),
            Rgba([28, 44, 36, 255]),
            Rgba([54, 72, 62, 255]),
            [185u8, 198, 190],
        ),
        CustomTrackTheme::Canyon => (
            Rgba([30, 21, 18, 255]),
            Rgba([48, 32, 26, 255]),
            Rgba([82, 54, 42, 255]),
            [218u8, 178, 146],
        ),
        CustomTrackTheme::CityAsphalt => (
            Rgba([20, 23, 30, 255]),
            Rgba([32, 37, 48, 255]),
            Rgba([64, 74, 92, 255]),
            [196u8, 204, 216],
        ),
    };

    let mut img = RgbaImage::from_pixel(PREVIEW_W, PREVIEW_H, bg_col);

    for y in 0..PREVIEW_H {
        for x in 0..PREVIEW_W {
            if x == 0 || x == PREVIEW_W - 1 || y == 0 || y == PREVIEW_H - 1 {
                img.put_pixel(x, y, border_col);
            } else if x % 24 == 0 || y % 24 == 0 {
                img.put_pixel(x, y, grid_col);
            }
        }
    }

    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    let mut min_z = f32::MAX;
    let mut max_z = f32::MIN;
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;
    for s in &spline.samples {
        min_x = min_x.min(s.pos.x);
        max_x = max_x.max(s.pos.x);
        min_z = min_z.min(s.pos.z);
        max_z = max_z.max(s.pos.z);
        min_y = min_y.min(s.pos.y);
        max_y = max_y.max(s.pos.y);
    }

    let pad = 18.0f32;
    let span_x = (max_x - min_x).max(1.0);
    let span_z = (max_z - min_z).max(1.0);
    let scale = ((PREVIEW_W as f32 - pad * 2.0) / span_x)
        .min((PREVIEW_H as f32 - pad * 2.0) / span_z);
    let draw_w = span_x * scale;
    let draw_h = span_z * scale;
    let off_x = (PREVIEW_W as f32 - draw_w) * 0.5;
    let off_y = (PREVIEW_H as f32 - draw_h) * 0.5;

    let to_px = |p: Vec3| -> (i32, i32) {
        let px = off_x + (p.x - min_x) * scale;
        let py = off_y + (p.z - min_z) * scale;
        (px.round() as i32, py.round() as i32)
    };

    let n = spline.samples.len();
    let elev_span = (max_y - min_y).max(0.5);

    for i in 0..n {
        let a = to_px(spline.samples[i].pos);
        let b = to_px(spline.samples[(i + 1) % n].pos);
        draw_thick_line(&mut img, a, b, 6, Rgba([10, 12, 15, 255]));
    }

    for i in 0..n {
        let s0 = &spline.samples[i];
        let s1 = &spline.samples[(i + 1) % n];
        let elev_t = ((s0.pos.y - min_y) / elev_span).clamp(0.0, 1.0);
        let boost = 0.78 + elev_t * 0.22;
        let col = Rgba([
            (road_col[0] as f32 * boost).min(255.0) as u8,
            (road_col[1] as f32 * boost).min(255.0) as u8,
            (road_col[2] as f32 * boost).min(255.0) as u8,
            255,
        ]);
        draw_thick_line(&mut img, to_px(s0.pos), to_px(s1.pos), 4, col);
    }

    for i in 0..n {
        let a = to_px(spline.samples[i].pos);
        let b = to_px(spline.samples[(i + 1) % n].pos);
        draw_thick_line(&mut img, a, b, 1, Rgba([244, 245, 247, 200]));
    }

    for frac in [0.14f32, 0.38, 0.62, 0.84] {
        let s = spline.sample_at_distance(spline.total_length * frac);
        let (cx, cy) = to_px(s.pos);
        draw_disc(&mut img, cx, cy, 3, Rgba([30, 216, 242, 255]));
    }

    let start = spline.sample_at_distance(0.0);
    let (sx, sy) = to_px(start.pos);
    draw_disc(&mut img, sx, sy, 6, Rgba([224, 58, 54, 255]));
    draw_disc(&mut img, sx, sy, 2, Rgba([255, 255, 255, 255]));

    img
}

fn draw_disc(img: &mut RgbaImage, cx: i32, cy: i32, radius: i32, col: Rgba<u8>) {
    let r2 = radius * radius;
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dy * dy <= r2 {
                let x = cx + dx;
                let y = cy + dy;
                if x >= 0 && x < PREVIEW_W as i32 && y >= 0 && y < PREVIEW_H as i32 {
                    img.put_pixel(x as u32, y as u32, col);
                }
            }
        }
    }
}

fn draw_thick_line(img: &mut RgbaImage, a: (i32, i32), b: (i32, i32), radius: i32, col: Rgba<u8>) {
    let dx = (b.0 - a.0) as f32;
    let dy = (b.1 - a.1) as f32;
    let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let x = (a.0 as f32 + dx * t).round() as i32;
        let y = (a.1 as f32 + dy * t).round() as i32;
        draw_disc(img, x, y, radius, col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_track_preview_images() {
        for &id in TrackId::built_in() {
            let spline = TrackSpline::for_track(id);
            let theme = match id {
                TrackId::MeadowCircuit => CustomTrackTheme::Meadow,
                TrackId::CanyonLoop => CustomTrackTheme::Canyon,
                TrackId::Custom(_) => CustomTrackTheme::CityAsphalt,
            };
            let img = render_track_preview_rgba(&spline, theme);
            assert_eq!(img.dimensions(), (PREVIEW_W, PREVIEW_H));
            let unique_colors: std::collections::HashSet<[u8; 4]> =
                img.pixels().map(|p| p.0).collect();
            assert!(
                unique_colors.len() >= 4,
                "track preview for {:?} should contain track graphics",
                id
            );
        }
    }

    #[test]
    fn minimap_projection_maps_spline_points_within_bounds() {
        let spline = TrackSpline::for_track(TrackId::MeadowCircuit);
        let proj = MinimapProjection::from_spline(&spline);
        for s in &spline.samples {
            let pt = proj.world_to_widget_px(s.pos, 198.0, 120.0);
            assert!(pt.x >= 4.0 && pt.x <= 194.0);
            assert!(pt.y >= 4.0 && pt.y <= 116.0);
        }
    }
}
