use std::path::{Path, PathBuf};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::state::TrackId;
use crate::track::spline::{TrackControlPoint, TrackSpline};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CustomTrackTheme {
    #[default]
    CityAsphalt,
    Meadow,
    Canyon,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomControlPoint {
    pub pos: [f32; 3],
    pub bank_rad: f32,
    pub road_width: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackBuilding {
    pub pos: [f32; 3],
    pub size: [f32; 3],
    pub yaw: f32,
    #[serde(default)]
    pub side: f32,
    #[serde(default)]
    pub facade_image: Option<String>,
    #[serde(default)]
    pub side_image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomTrackDef {
    pub id: u32,
    pub name: String,
    pub subtitle: String,
    pub theme: CustomTrackTheme,
    pub attribution: String,
    pub points: Vec<CustomControlPoint>,
    #[serde(default)]
    pub buildings: Vec<TrackBuilding>,
    #[serde(default)]
    pub facade_dir: Option<String>,
}

#[derive(Resource, Default)]
pub struct CustomTrackStore {
    pub tracks: Vec<CustomTrackDef>,
    pub last_status: Option<String>,
}

impl CustomTrackStore {
    pub fn load_from_disk() -> Self {
        let mut store = Self::default();
        let dir = Path::new("assets/tracks");
        let Ok(entries) = std::fs::read_dir(dir) else {
            return store;
        };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|d| d.path()))
            .filter(|p| {
                p.extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("json"))
                    .unwrap_or(false)
            })
            .collect();
        paths.sort();

        for path in paths {
            if let Ok(raw) = std::fs::read_to_string(&path) {
                if let Ok(def) = serde_json::from_str::<CustomTrackDef>(&raw) {
                    if def.points.len() >= 4 {
                        store.upsert_track(def);
                    }
                }
            }
        }
        store
    }

    pub fn next_free_id(&self) -> u32 {
        self.tracks
            .iter()
            .map(|t| t.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1)
    }

    pub fn upsert_track(&mut self, def: CustomTrackDef) -> TrackId {
        let id = TrackId::Custom(def.id);
        if let Some(existing) = self.tracks.iter_mut().find(|t| t.id == def.id) {
            *existing = def;
        } else {
            self.tracks.push(def);
        }
        id
    }

    pub fn get(&self, id: TrackId) -> Option<&CustomTrackDef> {
        match id {
            TrackId::Custom(cid) => self.tracks.iter().find(|t| t.id == cid),
            _ => None,
        }
    }

    pub fn all_track_ids(&self) -> Vec<TrackId> {
        let mut out = vec![TrackId::MeadowCircuit, TrackId::CanyonLoop];
        for t in &self.tracks {
            out.push(TrackId::Custom(t.id));
        }
        out
    }

    pub fn label_for(&self, id: TrackId) -> String {
        match id {
            TrackId::Custom(_) => self
                .get(id)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| id.label().to_string()),
            _ => id.label().to_string(),
        }
    }

    pub fn subtitle_for(&self, id: TrackId) -> String {
        match id {
            TrackId::Custom(_) => self
                .get(id)
                .map(|t| t.subtitle.clone())
                .unwrap_or_else(|| id.subtitle().to_string()),
            _ => id.subtitle().to_string(),
        }
    }

    pub fn next_track(&self, current: TrackId) -> TrackId {
        let all = self.all_track_ids();
        let idx = all.iter().position(|&t| t == current).unwrap_or(0);
        all[(idx + 1) % all.len()]
    }

    pub fn theme_for(&self, id: TrackId) -> CustomTrackTheme {
        match id {
            TrackId::MeadowCircuit => CustomTrackTheme::Meadow,
            TrackId::CanyonLoop => CustomTrackTheme::Canyon,
            TrackId::Custom(_) => self
                .get(id)
                .map(|t| t.theme)
                .unwrap_or(CustomTrackTheme::CityAsphalt),
        }
    }

    pub fn buildings_for(&self, id: TrackId) -> &[TrackBuilding] {
        self.get(id).map(|t| t.buildings.as_slice()).unwrap_or(&[])
    }

    pub fn facade_dir_for(&self, id: TrackId) -> Option<&str> {
        self.get(id).and_then(|t| t.facade_dir.as_deref())
    }

    pub fn spline_for(&self, id: TrackId) -> TrackSpline {
        if let Some(def) = self.get(id) {
            if def.points.len() >= 4 {
                let cps: Vec<TrackControlPoint> = def
                    .points
                    .iter()
                    .map(|p| TrackControlPoint {
                        pos: Vec3::from_array(p.pos),
                        bank_rad: p.bank_rad,
                        road_width: p.road_width,
                    })
                    .collect();
                return TrackSpline::from_control_points(id, &cps, 240);
            }
        }
        TrackSpline::for_track(id)
    }

    pub fn import_from_path(&mut self, path: &Path) -> Result<TrackId, String> {
        let next_id = self.next_free_id();
        let def = import_track_file(path, next_id)?;
        let title = def.name.clone();
        let id = self.upsert_track(def);
        self.last_status = Some(format!("Imported track: {title}"));
        Ok(id)
    }
}

const MAX_TRACK_FILE_BYTES: u64 = 16 * 1024 * 1024;

pub fn sanitize_remote_custom_track(def: &mut CustomTrackDef) -> bool {
    def.name = def
        .name
        .chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .take(32)
        .collect();
    if def.name.trim().is_empty() {
        def.name = "LAN Circuit".to_string();
    }
    def.subtitle = def
        .subtitle
        .chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .take(80)
        .collect();
    def.attribution = def
        .attribution
        .chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .take(80)
        .collect();
    // Never accept filesystem paths from remote hosts
    def.facade_dir = None;

    def.points.retain(|p| {
        p.pos.iter().all(|v| v.is_finite() && v.abs() <= 20_000.0)
            && p.bank_rad.is_finite()
            && p.road_width.is_finite()
    });
    def.points.truncate(256);
    for p in &mut def.points {
        p.bank_rad = p.bank_rad.clamp(-0.35, 0.35);
        p.road_width = p.road_width.clamp(8.0, 40.0);
    }
    if def.points.len() < 4 {
        return false;
    }

    def.buildings.retain(|b| {
        b.pos.iter().all(|v| v.is_finite() && v.abs() <= 20_000.0)
            && b.size.iter().all(|v| v.is_finite() && *v > 0.5 && *v <= 120.0)
            && b.yaw.is_finite()
    });
    def.buildings.truncate(128);
    for b in &mut def.buildings {
        b.facade_image = None;
        b.side_image = None;
    }
    true
}

pub fn init_custom_tracks(mut commands: Commands) {
    commands.insert_resource(CustomTrackStore::load_from_disk());
}

pub fn import_track_file(path: &Path, assigned_id: u32) -> Result<CustomTrackDef, String> {
    if let Ok(meta) = std::fs::metadata(path) {
        if meta.len() > MAX_TRACK_FILE_BYTES {
            return Err("Track file exceeds 16 MB safety limit".to_string());
        }
    }
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed reading track file {}: {e}", path.display()))?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("osm_track")
        .replace(['_', '-'], " ");
    let clean_name = stem.trim().to_string();
    let display_name = if clean_name.is_empty() {
        format!("OSM Circuit {assigned_id}")
    } else {
        clean_name.chars().take(24).collect()
    };

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let def = if ext == "gpx" || raw.trim_start().starts_with('<') {
        let pts = parse_gpx_points(&raw);
        build_custom_track_from_geo_points(assigned_id, display_name, &pts)?
    } else {
        // Either already a CustomTrackDef JSON or a GeoJSON file
        if let Ok(mut parsed) = serde_json::from_str::<CustomTrackDef>(&raw) {
            if parsed.points.len() >= 4 {
                parsed.id = assigned_id;
                parsed
            } else {
                let pts = parse_geojson_points(&raw)?;
                build_custom_track_from_geo_points(assigned_id, display_name, &pts)?
            }
        } else {
            let pts = parse_geojson_points(&raw)?;
            build_custom_track_from_geo_points(assigned_id, display_name, &pts)?
        }
    };

    let out_dir = Path::new("assets/tracks");
    let _ = std::fs::create_dir_all(out_dir);
    let slug: String = def
        .name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let out_path = out_dir.join(format!("track_{}_{}.json", def.id, slug.trim_matches('_')));
    if let Ok(json) = serde_json::to_string_pretty(&def) {
        let _ = std::fs::write(out_path, json);
    }

    Ok(def)
}

pub fn parse_gpx_points(xml: &str) -> Vec<(f64, f64, f64)> {
    let mut pts = Vec::new();
    let mut cursor = 0usize;

    while let Some(rel_idx) = find_next_gpx_point_tag(&xml[cursor..]) {
        let start = cursor + rel_idx;
        let Some(tag_end_rel) = xml[start..].find('>') else {
            break;
        };
        let tag = &xml[start..start + tag_end_rel + 1];
        let lat = extract_xml_attr(tag, "lat").and_then(|s| s.parse::<f64>().ok());
        let lon = extract_xml_attr(tag, "lon").and_then(|s| s.parse::<f64>().ok());

        let after_tag = start + tag_end_rel + 1;
        let ele = if !tag.ends_with("/>") {
            let next_close = xml[after_tag..]
                .find("</trkpt>")
                .or_else(|| xml[after_tag..].find("</rtept>"))
                .unwrap_or(0);
            let inner = &xml[after_tag..after_tag + next_close];
            extract_xml_element(inner, "ele")
                .and_then(|s| s.trim().parse::<f64>().ok())
                .unwrap_or(0.0)
        } else {
            0.0
        };

        if let (Some(la), Some(lo)) = (lat, lon) {
            pts.push((la, lo, ele));
        }
        cursor = after_tag;
    }

    pts
}

fn find_next_gpx_point_tag(haystack: &str) -> Option<usize> {
    let a = haystack.find("<trkpt");
    let b = haystack.find("<rtept");
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

fn extract_xml_attr<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
    for quote in ['"', '\''] {
        let pat = format!("{attr}={quote}");
        if let Some(pos) = tag.find(&pat) {
            let rest = &tag[pos + pat.len()..];
            if let Some(end) = rest.find(quote) {
                return Some(&rest[..end]);
            }
        }
    }
    None
}

fn extract_xml_element<'a>(xml: &'a str, elem: &str) -> Option<&'a str> {
    let open = format!("<{elem}>");
    let close = format!("</{elem}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)?;
    Some(&xml[start..start + end])
}

pub fn parse_geojson_points(json_str: &str) -> Result<Vec<(f64, f64, f64)>, String> {
    let val: Value =
        serde_json::from_str(json_str).map_err(|e| format!("Invalid GeoJSON/JSON: {e}"))?;
    let mut coords = Vec::new();
    collect_geojson_coords(&val, &mut coords);
    if coords.len() < 4 {
        return Err("GeoJSON did not contain a route with at least 4 coordinates".to_string());
    }
    Ok(coords)
}

fn collect_geojson_coords(val: &Value, out: &mut Vec<(f64, f64, f64)>) {
    if !out.is_empty() {
        return;
    }
    match val.get("type").and_then(|t| t.as_str()) {
        Some("FeatureCollection") => {
            if let Some(arr) = val.get("features").and_then(|f| f.as_array()) {
                for feat in arr {
                    collect_geojson_coords(feat, out);
                    if !out.is_empty() {
                        return;
                    }
                }
            }
        }
        Some("Feature") => {
            if let Some(geom) = val.get("geometry") {
                collect_geojson_coords(geom, out);
            }
        }
        Some("LineString") => {
            if let Some(arr) = val.get("coordinates").and_then(|c| c.as_array()) {
                push_coord_array(arr, out);
            }
        }
        Some("MultiLineString") => {
            if let Some(lines) = val.get("coordinates").and_then(|c| c.as_array()) {
                for line in lines {
                    if let Some(arr) = line.as_array() {
                        push_coord_array(arr, out);
                    }
                }
            }
        }
        Some("Polygon") => {
            if let Some(rings) = val.get("coordinates").and_then(|c| c.as_array()) {
                if let Some(outer) = rings.first().and_then(|r| r.as_array()) {
                    push_coord_array(outer, out);
                }
            }
        }
        _ => {}
    }
}

fn push_coord_array(arr: &[Value], out: &mut Vec<(f64, f64, f64)>) {
    for item in arr {
        if let Some(nums) = item.as_array() {
            if nums.len() >= 2 {
                if let (Some(lon), Some(lat)) = (nums[0].as_f64(), nums[1].as_f64()) {
                    let ele = nums.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0);
                    out.push((lat, lon, ele));
                }
            }
        }
    }
}

pub fn build_custom_track_from_geo_points(
    id: u32,
    name: String,
    geo_pts: &[(f64, f64, f64)],
) -> Result<CustomTrackDef, String> {
    if geo_pts.len() < 4 {
        return Err("Route needs at least 4 GPS points to form a circuit".to_string());
    }

    let n = geo_pts.len() as f64;
    let mean_lat = geo_pts.iter().map(|p| p.0).sum::<f64>() / n;
    let mean_lon = geo_pts.iter().map(|p| p.1).sum::<f64>() / n;
    let cos_lat = mean_lat.to_radians().cos().abs().max(0.2);

    let min_ele = geo_pts.iter().map(|p| p.2).fold(f64::MAX, f64::min);
    let max_ele = geo_pts.iter().map(|p| p.2).fold(f64::MIN, f64::max);
    let ele_span = (max_ele - min_ele).max(1.0);

    let mut local_pts: Vec<Vec3> = Vec::with_capacity(geo_pts.len());
    for &(lat, lon, ele) in geo_pts {
        let x = ((lon - mean_lon) * 111_320.0 * cos_lat) as f32;
        let z = -((lat - mean_lat) * 111_132.0) as f32;
        let y = if max_ele - min_ele > 0.5 {
            (((ele - min_ele) / ele_span) * 10.0) as f32
        } else {
            0.0
        };
        let p = Vec3::new(x, y, z);
        if local_pts
            .last()
            .map(|prev| prev.distance(p) > 2.0)
            .unwrap_or(true)
        {
            local_pts.push(p);
        }
    }

    // Drop closing duplicate if route ends right where it started
    if local_pts.len() > 4 && local_pts.first().unwrap().distance(*local_pts.last().unwrap()) < 10.0 {
        local_pts.pop();
    }
    if local_pts.len() < 4 {
        return Err("Route points are too close together".to_string());
    }

    // Measure closed-loop length and scale into comfortable kart racing scale (650m .. 1050m)
    let mut raw_cum = vec![0.0f32];
    for i in 0..local_pts.len() {
        let a = local_pts[i];
        let b = local_pts[(i + 1) % local_pts.len()];
        raw_cum.push(raw_cum.last().copied().unwrap_or(0.0) + a.distance(b));
    }
    let raw_total = *raw_cum.last().unwrap();
    if raw_total < 20.0 {
        return Err("Route total length is too short".to_string());
    }

    let scale = if raw_total < 620.0 {
        680.0 / raw_total
    } else if raw_total > 1100.0 {
        920.0 / raw_total
    } else {
        1.0
    };

    // Uniformly resample 18 smooth control points around the closed loop
    let target_cps = 18usize;
    let mut sampled: Vec<Vec3> = Vec::with_capacity(target_cps);
    for i in 0..target_cps {
        let target_d = (i as f32 / target_cps as f32) * raw_total;
        let mut seg = 0usize;
        while seg + 1 < local_pts.len() && raw_cum[seg + 1] < target_d {
            seg += 1;
        }
        let d0 = raw_cum[seg];
        let d1 = raw_cum[seg + 1];
        let t = ((target_d - d0) / (d1 - d0).max(1e-4)).clamp(0.0, 1.0);
        let a = local_pts[seg];
        let b = local_pts[(seg + 1) % local_pts.len()];
        let p = a.lerp(b, t);
        sampled.push(Vec3::new(p.x * scale, p.y, p.z * scale));
    }

    // Compute gentle banking from curvature
    let mut control_points = Vec::with_capacity(target_cps);
    for i in 0..target_cps {
        let prev = sampled[(i + target_cps - 1) % target_cps];
        let curr = sampled[i];
        let next = sampled[(i + 1) % target_cps];
        let v1 = (curr - prev).normalize_or(Vec3::NEG_Z);
        let v2 = (next - curr).normalize_or(Vec3::NEG_Z);
        let cross_y = v1.x * v2.z - v1.z * v2.x;
        let bank_rad = (cross_y * 0.25).clamp(-0.12, 0.12);
        control_points.push(CustomControlPoint {
            pos: [curr.x, curr.y, curr.z],
            bank_rad,
            road_width: 15.5,
        });
    }

    // Generate procedural city buildings flanking the imported road corridor
    let temp_cps: Vec<TrackControlPoint> = control_points
        .iter()
        .map(|p| TrackControlPoint {
            pos: Vec3::from_array(p.pos),
            bank_rad: p.bank_rad,
            road_width: p.road_width,
        })
        .collect();
    let spline = TrackSpline::from_control_points(TrackId::Custom(id), &temp_cps, 240);

    let mut buildings = Vec::new();
    for i in (0..spline.samples.len()).step_by(8) {
        let s = &spline.samples[i];
        let side = if (i / 8) % 2 == 0 { 1.0 } else { -1.0 };
        let dist_out = s.road_width * 0.5 + 14.0 + ((i * 3) % 8) as f32;
        let b_pos = s.pos + s.right * (side * dist_out) - Vec3::Y * 0.5;
        let proj = spline.project_point(b_pos);
        if proj.lateral.abs() < proj.road_half_width + 9.5 {
            continue;
        }
        let w = 8.0 + ((i * 5) % 7) as f32;
        let d = 8.0 + ((i * 7) % 6) as f32;
        let h = 10.0 + ((i * 11) % 22) as f32;
        let yaw = (-s.forward.x).atan2(-s.forward.z);
        buildings.push(TrackBuilding {
            pos: [b_pos.x, b_pos.y + h * 0.5 - 0.5, b_pos.z],
            size: [w, h, d],
            yaw,
            side,
            facade_image: None,
            side_image: None,
        });
    }

    Ok(CustomTrackDef {
        id,
        name,
        subtitle: format!(
            "OSM Street Circuit ({:.0} m) - Map data OpenStreetMap",
            spline.total_length
        ),
        theme: CustomTrackTheme::CityAsphalt,
        attribution: "Map data © OpenStreetMap contributors (ODbL)".to_string(),
        points: control_points,
        buildings,
        facade_dir: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_gpx_and_build_city_track_spline() {
        let gpx = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.1">
  <trk><name>City Loop</name><trkseg>
    <trkpt lat="-5.1400" lon="119.4100"><ele>4.0</ele></trkpt>
    <trkpt lat="-5.1370" lon="119.4102"><ele>7.0</ele></trkpt>
    <trkpt lat="-5.1372" lon="119.4140"><ele>9.0</ele></trkpt>
    <trkpt lat="-5.1402" lon="119.4138"><ele>5.0</ele></trkpt>
    <trkpt lat="-5.1415" lon="119.4118"><ele>4.0</ele></trkpt>
  </trkseg></trk>
</gpx>"#;

        let pts = parse_gpx_points(gpx);
        assert_eq!(pts.len(), 5);
        let def = build_custom_track_from_geo_points(1, "City Loop".into(), &pts).unwrap();
        assert_eq!(def.points.len(), 18);
        assert!(!def.buildings.is_empty());

        let mut store = CustomTrackStore::default();
        let tid = store.upsert_track(def);
        let spline = store.spline_for(tid);
        assert!(spline.total_length >= 600.0 && spline.total_length <= 1150.0);
    }

    #[test]
    fn parse_geojson_linestring_to_track() {
        let geojson = r#"{
          "type": "FeatureCollection",
          "features": [{
            "type": "Feature",
            "geometry": {
              "type": "LineString",
              "coordinates": [
                [106.820, -6.175, 10],
                [106.824, -6.175, 12],
                [106.825, -6.179, 14],
                [106.821, -6.180, 11],
                [106.819, -6.177, 10]
              ]
            }
          }]
        }"#;

        let pts = parse_geojson_points(geojson).unwrap();
        let def = build_custom_track_from_geo_points(2, "Jakarta Loop".into(), &pts).unwrap();
        assert_eq!(def.theme, CustomTrackTheme::CityAsphalt);
        assert_eq!(def.points.len(), 18);
    }

    #[test]
    fn track_building_facade_fields_roundtrip_and_default_compatible() {
        let legacy_json = r#"{
          "id": 9,
          "name": "Legacy",
          "subtitle": "Sub",
          "theme": "CityAsphalt",
          "attribution": "OSM",
          "points": [
            {"pos": [0.0, 0.0, 0.0], "bank_rad": 0.0, "road_width": 14.0},
            {"pos": [40.0, 0.0, 0.0], "bank_rad": 0.0, "road_width": 14.0},
            {"pos": [40.0, 0.0, 40.0], "bank_rad": 0.0, "road_width": 14.0},
            {"pos": [0.0, 0.0, 40.0], "bank_rad": 0.0, "road_width": 14.0}
          ],
          "buildings": [
            {"pos": [10.0, 5.0, 10.0], "size": [8.0, 10.0, 8.0], "yaw": 0.0}
          ]
        }"#;
        let legacy: CustomTrackDef = serde_json::from_str(legacy_json).unwrap();
        assert!(legacy.facade_dir.is_none());
        assert_eq!(legacy.buildings[0].side, 0.0);
        assert!(legacy.buildings[0].facade_image.is_none());

        let rich_json = r#"{
          "id": 10,
          "name": "Street360",
          "subtitle": "Sub",
          "theme": "CityAsphalt",
          "attribution": "360",
          "facade_dir": "assets/buildings/street360",
          "points": [
            {"pos": [0.0, 0.0, 0.0], "bank_rad": 0.0, "road_width": 14.0},
            {"pos": [40.0, 0.0, 0.0], "bank_rad": 0.0, "road_width": 14.0},
            {"pos": [40.0, 0.0, 40.0], "bank_rad": 0.0, "road_width": 14.0},
            {"pos": [0.0, 0.0, 40.0], "bank_rad": 0.0, "road_width": 14.0}
          ],
          "buildings": [
            {
              "pos": [10.0, 5.0, 10.0],
              "size": [8.0, 10.0, 8.0],
              "yaw": 0.0,
              "side": -1.0,
              "facade_image": "assets/buildings/street360/001_left.jpg",
              "side_image": "assets/buildings/street360/ad_shop.jpg"
            }
          ]
        }"#;
        let rich: CustomTrackDef = serde_json::from_str(rich_json).unwrap();
        assert_eq!(rich.facade_dir.as_deref(), Some("assets/buildings/street360"));
        assert_eq!(rich.buildings[0].side, -1.0);
        assert_eq!(
            rich.buildings[0].facade_image.as_deref(),
            Some("assets/buildings/street360/001_left.jpg")
        );
        assert_eq!(
            rich.buildings[0].side_image.as_deref(),
            Some("assets/buildings/street360/ad_shop.jpg")
        );
    }

    #[test]
    fn sanitize_remote_track_strips_file_paths_and_nan() {
        let mut def = CustomTrackDef {
            id: 5,
            name: "Evil\nTrack".into(),
            subtitle: "Sub".into(),
            theme: CustomTrackTheme::CityAsphalt,
            attribution: "Attr".into(),
            facade_dir: Some("../../Windows/System32".into()),
            points: vec![
                CustomControlPoint { pos: [0.0, 0.0, 0.0], bank_rad: 0.0, road_width: 14.0 },
                CustomControlPoint { pos: [40.0, 0.0, 0.0], bank_rad: 0.0, road_width: 14.0 },
                CustomControlPoint { pos: [f32::NAN, 0.0, 0.0], bank_rad: 0.0, road_width: 14.0 },
                CustomControlPoint { pos: [40.0, 0.0, 40.0], bank_rad: 0.0, road_width: 14.0 },
                CustomControlPoint { pos: [0.0, 0.0, 40.0], bank_rad: 0.0, road_width: 14.0 },
            ],
            buildings: vec![TrackBuilding {
                pos: [10.0, 5.0, 10.0],
                size: [8.0, 10.0, 8.0],
                yaw: 0.0,
                side: 1.0,
                facade_image: Some("/etc/passwd".into()),
                side_image: Some("..\\..\\secret.png".into()),
            }],
        };
        assert!(sanitize_remote_custom_track(&mut def));
        assert!(def.facade_dir.is_none());
        assert_eq!(def.points.len(), 4);
        assert!(def.buildings[0].facade_image.is_none());
        assert!(def.buildings[0].side_image.is_none());
    }
}
