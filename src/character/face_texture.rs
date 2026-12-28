use std::collections::HashMap;
use std::io::Cursor;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageReader, Limits, Rgba, RgbaImage};

fn decode_bounded_face(bytes: &[u8], max_dim: u32, max_alloc: u64) -> Result<DynamicImage, String> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("Invalid face image header: {e}"))?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(max_dim);
    limits.max_image_height = Some(max_dim);
    limits.max_alloc = Some(max_alloc);
    reader.limits(limits);
    reader
        .decode()
        .map_err(|e| format!("Could not decode face image (PNG/JPG/WebP): {e}"))
}

#[derive(Resource, Default)]
pub struct FaceTextureStore {
    pub local_source_bytes: Option<Vec<u8>>,
    pub local_texture: Handle<Image>,
    pub local_lan_jpeg: Option<Vec<u8>>,
    pub remote_textures: HashMap<u32, Handle<Image>>,
    pub last_error: Option<String>,
}

impl FaceTextureStore {
    pub fn init_default(images: &mut Assets<Image>, skin_tone: [f32; 3]) -> Self {
        let skin_rgb = [
            (skin_tone[0].clamp(0.0, 1.0) * 255.0) as u8,
            (skin_tone[1].clamp(0.0, 1.0) * 255.0) as u8,
            (skin_tone[2].clamp(0.0, 1.0) * 255.0) as u8,
        ];
        let rgba = generate_default_cartoon_face(skin_rgb);
        let handle = images.add(rgba_to_bevy_image(&rgba));
        Self {
            local_source_bytes: None,
            local_texture: handle,
            local_lan_jpeg: None,
            remote_textures: HashMap::new(),
            last_error: None,
        }
    }

    pub fn set_default_face(&mut self, images: &mut Assets<Image>, skin_tone: [f32; 3]) {
        self.local_source_bytes = None;
        self.local_lan_jpeg = None;
        self.last_error = None;
        let skin_rgb = [
            (skin_tone[0].clamp(0.0, 1.0) * 255.0) as u8,
            (skin_tone[1].clamp(0.0, 1.0) * 255.0) as u8,
            (skin_tone[2].clamp(0.0, 1.0) * 255.0) as u8,
        ];
        let rgba = generate_default_cartoon_face(skin_rgb);
        self.local_texture = images.add(rgba_to_bevy_image(&rgba));
    }

    pub fn apply_photo_bytes(
        &mut self,
        images: &mut Assets<Image>,
        bytes: Vec<u8>,
        zoom: f32,
        offset_y: f32,
        cartoonize: bool,
        skin_tone: [f32; 3],
    ) -> Result<(), String> {
        let (rgba, lan_jpeg) = process_face_photo(&bytes, zoom, offset_y, cartoonize, skin_tone)?;
        self.local_source_bytes = Some(bytes);
        self.local_lan_jpeg = Some(lan_jpeg);
        self.local_texture = images.add(rgba_to_bevy_image(&rgba));
        self.last_error = None;
        Ok(())
    }

    pub fn reprocess_local(
        &mut self,
        images: &mut Assets<Image>,
        zoom: f32,
        offset_y: f32,
        cartoonize: bool,
        skin_tone: [f32; 3],
    ) {
        if let Some(bytes) = self.local_source_bytes.clone() {
            if let Err(err) =
                self.apply_photo_bytes(images, bytes, zoom, offset_y, cartoonize, skin_tone)
            {
                self.last_error = Some(err);
            }
        } else {
            self.set_default_face(images, skin_tone);
        }
    }

    pub fn store_remote_jpeg(
        &mut self,
        images: &mut Assets<Image>,
        player_id: u32,
        jpeg_bytes: &[u8],
    ) -> Result<(), String> {
        if jpeg_bytes.len() > 128 * 1024 {
            return Err("Remote face JPEG exceeds 128 KB limit".to_string());
        }
        let img = decode_bounded_face(jpeg_bytes, 1024, 8 * 1024 * 1024)?;
        let mut rgba = img.resize_exact(256, 256, FilterType::Triangle).to_rgba8();
        apply_oval_alpha_feather(&mut rgba);
        let handle = images.add(rgba_to_bevy_image(&rgba));
        self.remote_textures.insert(player_id, handle);
        Ok(())
    }
}

pub fn rgba_to_bevy_image(rgba: &RgbaImage) -> Image {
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

pub fn generate_default_cartoon_face(skin_rgb: [u8; 3]) -> RgbaImage {
    let size = 256u32;
    let mut img = RgbaImage::from_pixel(size, size, Rgba([skin_rgb[0], skin_rgb[1], skin_rgb[2], 255]));

    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 / size as f32) * 2.0 - 1.0;
            let ny = (y as f32 / size as f32) * 2.0 - 1.0;

            // Cheeks
            let cheek_l = ((nx + 0.42).powi(2) + (ny - 0.14).powi(2)).sqrt();
            let cheek_r = ((nx - 0.42).powi(2) + (ny - 0.14).powi(2)).sqrt();
            if cheek_l < 0.18 || cheek_r < 0.18 {
                let c = cheek_l.min(cheek_r);
                let strength = (1.0 - c / 0.18) * 0.28;
                let r = (skin_rgb[0] as f32 * (1.0 - strength) + 235.0 * strength) as u8;
                let g = (skin_rgb[1] as f32 * (1.0 - strength) + 110.0 * strength) as u8;
                let b = (skin_rgb[2] as f32 * (1.0 - strength) + 110.0 * strength) as u8;
                img.put_pixel(x, y, Rgba([r, g, b, 255]));
            }

            // Eyebrows
            let brow_l = ((nx + 0.30) / 0.18).powi(2) + ((ny + 0.26) / 0.045).powi(2);
            let brow_r = ((nx - 0.30) / 0.18).powi(2) + ((ny + 0.26) / 0.045).powi(2);
            if brow_l < 1.0 || brow_r < 1.0 {
                img.put_pixel(x, y, Rgba([38, 32, 30, 255]));
            }

            // Eyes (sclera + iris + highlight)
            for eye_x in [-0.28f32, 0.28f32] {
                let ex = (nx - eye_x) / 0.13;
                let ey = (ny + 0.08) / 0.16;
                if ex * ex + ey * ey < 1.0 {
                    img.put_pixel(x, y, Rgba([248, 249, 252, 255]));
                    let px = (nx - eye_x) / 0.07;
                    let py = (ny + 0.07) / 0.09;
                    if px * px + py * py < 1.0 {
                        img.put_pixel(x, y, Rgba([24, 28, 36, 255]));
                    }
                    let hx = (nx - (eye_x - 0.03)) / 0.028;
                    let hy = (ny + 0.11) / 0.032;
                    if hx * hx + hy * hy < 1.0 {
                        img.put_pixel(x, y, Rgba([255, 255, 255, 255]));
                    }
                }
            }

            // Nose button
            let nose_d = ((nx) / 0.08).powi(2) + ((ny - 0.10) / 0.06).powi(2);
            if nose_d < 1.0 {
                let r = (skin_rgb[0] as f32 * 0.85) as u8;
                let g = (skin_rgb[1] as f32 * 0.78) as u8;
                let b = (skin_rgb[2] as f32 * 0.74) as u8;
                img.put_pixel(x, y, Rgba([r, g, b, 255]));
            }

            // Smile arc
            if ny > 0.22 && ny < 0.48 && nx.abs() < 0.34 {
                let curve_y = 0.24 + (nx / 0.34).powi(2) * 0.06;
                let dist = (ny - curve_y).abs();
                if dist < 0.035 {
                    img.put_pixel(x, y, Rgba([44, 28, 28, 255]));
                } else if ny > curve_y && ny < curve_y + 0.075 && nx.abs() < 0.24 {
                    img.put_pixel(x, y, Rgba([245, 245, 248, 255]));
                }
            }
        }
    }

    apply_oval_alpha_feather(&mut img);
    img
}

pub fn process_face_photo(
    bytes: &[u8],
    zoom: f32,
    offset_y: f32,
    cartoonize: bool,
    skin_tone: [f32; 3],
) -> Result<(RgbaImage, Vec<u8>), String> {
    let decoded = decode_bounded_face(bytes, 4096, 64 * 1024 * 1024)?;

    let (src_w, src_h) = (decoded.width().max(1), decoded.height().max(1));
    let min_dim = src_w.min(src_h) as f32;
    let clamped_zoom = zoom.clamp(1.0, 2.5);
    let crop_size = (min_dim / clamped_zoom).max(16.0).round() as u32;

    let cx = src_w as f32 * 0.5;
    let cy = src_h as f32 * 0.5 + offset_y.clamp(-0.4, 0.4) * (min_dim * 0.5);
    let x0 = (cx - crop_size as f32 * 0.5)
        .clamp(0.0, (src_w.saturating_sub(crop_size)) as f32) as u32;
    let y0 = (cy - crop_size as f32 * 0.5)
        .clamp(0.0, (src_h.saturating_sub(crop_size)) as f32) as u32;

    let cropped = decoded.crop_imm(
        x0,
        y0,
        crop_size.min(src_w - x0),
        crop_size.min(src_h - y0),
    );

    let mut rgba = cropped.resize_exact(256, 256, FilterType::Lanczos3).to_rgba8();

    if cartoonize {
        apply_cartoon_filter(&mut rgba);
    }

    // Encode 128x128 RGB JPEG before alpha feathering (blended over skin tone at edges)
    let mut lan_rgba = DynamicImage::ImageRgba8(rgba.clone())
        .resize_exact(128, 128, FilterType::Triangle)
        .to_rgba8();
    let bg = [
        (skin_tone[0].clamp(0.0, 1.0) * 255.0) as u8,
        (skin_tone[1].clamp(0.0, 1.0) * 255.0) as u8,
        (skin_tone[2].clamp(0.0, 1.0) * 255.0) as u8,
    ];
    for p in lan_rgba.pixels_mut() {
        let a = p[3] as f32 / 255.0;
        p[0] = (p[0] as f32 * a + bg[0] as f32 * (1.0 - a)) as u8;
        p[1] = (p[1] as f32 * a + bg[1] as f32 * (1.0 - a)) as u8;
        p[2] = (p[2] as f32 * a + bg[2] as f32 * (1.0 - a)) as u8;
        p[3] = 255;
    }
    let lan_rgb = DynamicImage::ImageRgba8(lan_rgba).to_rgb8();
    let mut jpeg_buf = Vec::new();
    {
        let mut encoder = JpegEncoder::new_with_quality(&mut jpeg_buf, 76);
        encoder
            .encode_image(&lan_rgb)
            .map_err(|e| format!("Failed encoding LAN JPEG: {e}"))?;
    }

    apply_oval_alpha_feather(&mut rgba);
    Ok((rgba, jpeg_buf))
}

fn apply_cartoon_filter(img: &mut RgbaImage) {
    let w = img.width() as i32;
    let h = img.height() as i32;
    let src = img.clone();

    let luma = |x: i32, y: i32| -> f32 {
        let px = src.get_pixel(x.clamp(0, w - 1) as u32, y.clamp(0, h - 1) as u32);
        0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32
    };

    for y in 0..h {
        for x in 0..w {
            // 3x3 box smooth for clean cel-shaded surfaces
            let mut sum = [0u32; 3];
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let p = src.get_pixel((x + dx).clamp(0, w - 1) as u32, (y + dy).clamp(0, h - 1) as u32);
                    sum[0] += p[0] as u32;
                    sum[1] += p[1] as u32;
                    sum[2] += p[2] as u32;
                }
            }
            // Posterize to 7 levels + slight saturation lift
            let levels = 6.0f32;
            let mut r = ((sum[0] as f32 / 9.0) / 255.0 * levels).round() / levels * 255.0;
            let mut g = ((sum[1] as f32 / 9.0) / 255.0 * levels).round() / levels * 255.0;
            let mut b = ((sum[2] as f32 / 9.0) / 255.0 * levels).round() / levels * 255.0;

            let avg = (r + g + b) / 3.0;
            r = (avg + (r - avg) * 1.15).clamp(0.0, 255.0);
            g = (avg + (g - avg) * 1.15).clamp(0.0, 255.0);
            b = (avg + (b - avg) * 1.15).clamp(0.0, 255.0);

            // Subtle Sobel edge darkening
            let gx = luma(x + 1, y) - luma(x - 1, y);
            let gy = luma(x, y + 1) - luma(x, y - 1);
            let edge = (gx * gx + gy * gy).sqrt();
            if edge > 42.0 {
                let dark = (1.0 - ((edge - 42.0) / 90.0).min(0.65)).max(0.35);
                r *= dark;
                g *= dark;
                b *= dark;
            }

            let alpha = src.get_pixel(x as u32, y as u32)[3];
            img.put_pixel(x as u32, y as u32, Rgba([r as u8, g as u8, b as u8, alpha]));
        }
    }
}

pub fn apply_oval_alpha_feather(img: &mut RgbaImage) {
    let w = img.width() as f32;
    let h = img.height() as f32;
    for y in 0..img.height() {
        for x in 0..img.width() {
            let nx = (x as f32 / w) * 2.0 - 1.0;
            let ny = (y as f32 / h) * 2.0 - 1.0;
            let r = ((nx / 0.86).powi(2) + (ny / 0.94).powi(2)).sqrt();
            let mask = if r <= 0.76 {
                1.0
            } else if r >= 0.98 {
                0.0
            } else {
                let t = (r - 0.76) / (0.98 - 0.76);
                1.0 - t * t * (3.0 - 2.0 * t)
            };
            let px = img.get_pixel_mut(x, y);
            px[3] = ((px[3] as f32) * mask).round().clamp(0.0, 255.0) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::codecs::png::PngEncoder;
    use image::ImageEncoder;

    #[test]
    fn default_cartoon_face_has_feathered_corners() {
        let face = generate_default_cartoon_face([230, 190, 158]);
        assert_eq!(face.dimensions(), (256, 256));
        assert_eq!(face.get_pixel(0, 0)[3], 0);
        assert_eq!(face.get_pixel(128, 128)[3], 255);
    }

    #[test]
    fn uploaded_photo_pipeline_crops_cartoonizes_and_encodes_lan_jpeg() {
        let mut src = RgbaImage::new(320, 240);
        for (x, y, px) in src.enumerate_pixels_mut() {
            *px = Rgba([
                ((x * 255) / 320) as u8,
                ((y * 255) / 240) as u8,
                160,
                255,
            ]);
        }
        let mut png_bytes = Vec::new();
        PngEncoder::new(&mut png_bytes)
            .write_image(src.as_raw(), 320, 240, image::ExtendedColorType::Rgba8)
            .unwrap();

        let (rgba, lan_jpeg) =
            process_face_photo(&png_bytes, 1.4, 0.1, true, [0.9, 0.75, 0.6]).unwrap();
        assert_eq!(rgba.dimensions(), (256, 256));
        assert_eq!(rgba.get_pixel(2, 2)[3], 0);
        assert_eq!(rgba.get_pixel(128, 128)[3], 255);
        assert!(!lan_jpeg.is_empty());
        assert!(lan_jpeg.len() < 32_000, "LAN jpeg too large: {}", lan_jpeg.len());
    }
}
