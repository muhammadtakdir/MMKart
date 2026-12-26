use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum HairStyle {
    #[default]
    Spiky,
    Bob,
    Curly,
    RacingCap,
    Bald,
}

impl HairStyle {
    pub fn all() -> &'static [HairStyle] {
        &[
            HairStyle::Spiky,
            HairStyle::Bob,
            HairStyle::Curly,
            HairStyle::RacingCap,
            HairStyle::Bald,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            HairStyle::Spiky => "Spiky",
            HairStyle::Bob => "Bob",
            HairStyle::Curly => "Curly",
            HairStyle::RacingCap => "Racing Cap",
            HairStyle::Bald => "Bald",
        }
    }

    pub fn next(self) -> Self {
        let all = Self::all();
        let idx = all.iter().position(|&x| x == self).unwrap_or(0);
        all[(idx + 1) % all.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Accessory {
    #[default]
    None,
    Sunglasses,
    RacingGoggles,
    HelmetVisor,
}

impl Accessory {
    pub fn all() -> &'static [Accessory] {
        &[
            Accessory::None,
            Accessory::Sunglasses,
            Accessory::RacingGoggles,
            Accessory::HelmetVisor,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Accessory::None => "None",
            Accessory::Sunglasses => "Sunglasses",
            Accessory::RacingGoggles => "Racing Goggles",
            Accessory::HelmetVisor => "Helmet Visor",
        }
    }

    pub fn next(self) -> Self {
        let all = Self::all();
        let idx = all.iter().position(|&x| x == self).unwrap_or(0);
        all[(idx + 1) % all.len()]
    }
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomHumanConfig {
    pub name: String,
    pub skin_tone: [f32; 3],
    pub hair_style: HairStyle,
    pub hair_color: [f32; 3],
    pub outfit_color: [f32; 3],
    pub kart_color: [f32; 3],
    pub kart_accent: [f32; 3],
    pub accessory: Accessory,
    pub face_zoom: f32,
    pub face_offset_y: f32,
    pub cartoonize_face: bool,
    pub face_image_path: Option<String>,
}

impl Default for CustomHumanConfig {
    fn default() -> Self {
        Self {
            name: "Custom Driver".to_string(),
            skin_tone: SKIN_PRESETS[1].1,
            hair_style: HairStyle::Spiky,
            hair_color: HAIR_PRESETS[0].1,
            outfit_color: OUTFIT_PRESETS[0].1,
            kart_color: KART_PRESETS[0].1,
            kart_accent: [0.95, 0.96, 0.98],
            accessory: Accessory::None,
            face_zoom: 1.25,
            face_offset_y: 0.0,
            cartoonize_face: true,
            face_image_path: None,
        }
    }
}

pub const SKIN_PRESETS: &[(&str, [f32; 3])] = &[
    ("Porcelain", [0.96, 0.84, 0.76]),
    ("Warm Sand", [0.91, 0.75, 0.62]),
    ("Golden Tan", [0.80, 0.60, 0.44]),
    ("Caramel", [0.64, 0.44, 0.30]),
    ("Deep Espresso", [0.42, 0.27, 0.18]),
];

pub const HAIR_PRESETS: &[(&str, [f32; 3])] = &[
    ("Jet Black", [0.10, 0.11, 0.13]),
    ("Chestnut", [0.36, 0.20, 0.12]),
    ("Honey Blonde", [0.82, 0.66, 0.30]),
    ("Copper Red", [0.72, 0.24, 0.14]),
    ("Silver", [0.78, 0.80, 0.84]),
    ("Cobalt", [0.18, 0.40, 0.78]),
];

pub const OUTFIT_PRESETS: &[(&str, [f32; 3])] = &[
    ("Crimson Suit", [0.82, 0.20, 0.18]),
    ("Cobalt Suit", [0.16, 0.42, 0.78]),
    ("Forest Suit", [0.18, 0.56, 0.34]),
    ("Ochre Suit", [0.84, 0.58, 0.14]),
    ("Graphite Suit", [0.22, 0.24, 0.29]),
    ("Ivory Suit", [0.88, 0.89, 0.91]),
];

pub const KART_PRESETS: &[(&str, [f32; 3])] = &[
    ("Racing Red", [0.88, 0.22, 0.20]),
    ("Azure Blue", [0.15, 0.46, 0.84]),
    ("Emerald", [0.16, 0.64, 0.38]),
    ("Amber Gold", [0.90, 0.62, 0.14]),
    ("Carbon", [0.20, 0.22, 0.26]),
    ("Pearl White", [0.90, 0.91, 0.94]),
];

pub fn cycle_preset(current: [f32; 3], presets: &[(&str, [f32; 3])]) -> [f32; 3] {
    let mut best_idx = 0;
    let mut best_dist = f32::MAX;
    for (i, (_, c)) in presets.iter().enumerate() {
        let d = (c[0] - current[0]).powi(2)
            + (c[1] - current[1]).powi(2)
            + (c[2] - current[2]).powi(2);
        if d < best_dist {
            best_dist = d;
            best_idx = i;
        }
    }
    presets[(best_idx + 1) % presets.len()].1
}

pub fn preset_name<'a>(current: [f32; 3], presets: &[(&'a str, [f32; 3])]) -> &'a str {
    let mut best_idx = 0;
    let mut best_dist = f32::MAX;
    for (i, (_, c)) in presets.iter().enumerate() {
        let d = (c[0] - current[0]).powi(2)
            + (c[1] - current[1]).powi(2)
            + (c[2] - current[2]).powi(2);
        if d < best_dist {
            best_dist = d;
            best_idx = i;
        }
    }
    presets[best_idx].0
}
