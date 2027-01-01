use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::character::custom::CustomHumanConfig;
use crate::controls::ControlSettings;
use crate::state::{CharacterId, DifficultyLevel, GraphicsQuality, Language, RaceSettings, TrackId};

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedProfile {
    pub player_name: String,
    pub selected_character: CharacterId,
    pub selected_track: TrackId,
    pub touch_controls: bool,
    pub custom_human: CustomHumanConfig,
    #[serde(default)]
    pub controls: ControlSettings,
    #[serde(default)]
    pub difficulty: DifficultyLevel,
    #[serde(default)]
    pub graphics_quality: GraphicsQuality,
    #[serde(default)]
    pub language: Language,
    #[serde(default = "default_true")]
    pub audio_enabled: bool,
    #[serde(default)]
    pub touch_steer_right: bool,
    #[serde(default = "default_true")]
    pub show_minimap: bool,
}

impl Default for SavedProfile {
    fn default() -> Self {
        Self {
            player_name: "Driver".to_string(),
            selected_character: CharacterId::Tux,
            selected_track: TrackId::MeadowCircuit,
            touch_controls: cfg!(target_os = "android"),
            custom_human: CustomHumanConfig::default(),
            controls: ControlSettings::default(),
            difficulty: DifficultyLevel::default(),
            graphics_quality: GraphicsQuality::default(),
            language: Language::default(),
            audio_enabled: true,
            touch_steer_right: false,
            show_minimap: true,
        }
    }
}

pub fn profile_path() -> PathBuf {
    PathBuf::from("mmkart_profile.json")
}

pub fn load_profile() -> SavedProfile {
    let path = profile_path();
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return SavedProfile::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_profile(
    settings: &RaceSettings,
    custom: &CustomHumanConfig,
    controls: &ControlSettings,
) {
    let profile = SavedProfile {
        player_name: settings.player_name.clone(),
        selected_character: settings.selected_character,
        selected_track: settings.selected_track,
        touch_controls: settings.touch_controls,
        custom_human: custom.clone(),
        controls: controls.clone(),
        difficulty: settings.difficulty,
        graphics_quality: settings.graphics_quality,
        language: settings.language,
        audio_enabled: settings.audio_enabled,
        touch_steer_right: settings.touch_steer_right,
        show_minimap: settings.show_minimap,
    };
    if let Ok(json) = serde_json::to_string_pretty(&profile) {
        let _ = std::fs::write(profile_path(), json);
    }
}
