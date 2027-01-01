use bevy::prelude::*;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    MainMenu,
    CharacterSelect,
    Customizer,
    ControlsSettings,
    LanLobby,
    BannerManager,
    LoadingTrack,
    Racing,
    RaceFinished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TrackId {
    #[default]
    MeadowCircuit,
    CanyonLoop,
    Custom(u32),
}

impl TrackId {
    pub fn built_in() -> &'static [TrackId] {
        &[TrackId::MeadowCircuit, TrackId::CanyonLoop]
    }

    pub fn label(self) -> &'static str {
        match self {
            TrackId::MeadowCircuit => "Meadow Circuit",
            TrackId::CanyonLoop => "Canyon Loop",
            TrackId::Custom(_) => "Custom OSM Track",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            TrackId::MeadowCircuit => "Rolling hills, wide corners, sunny valley",
            TrackId::CanyonLoop => "Banked mesa turns, elevation climb, desert speed",
            TrackId::Custom(_) => "Imported from OpenStreetMap / GPX route",
        }
    }

    pub fn next(self) -> Self {
        match self {
            TrackId::MeadowCircuit => TrackId::CanyonLoop,
            TrackId::CanyonLoop | TrackId::Custom(_) => TrackId::MeadowCircuit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum CharacterId {
    #[default]
    Tux,
    Wilber,
    Gnu,
    Konqi,
    CustomHuman,
}

impl CharacterId {
    pub fn all() -> &'static [CharacterId] {
        &[
            CharacterId::Tux,
            CharacterId::Wilber,
            CharacterId::Gnu,
            CharacterId::Konqi,
            CharacterId::CustomHuman,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            CharacterId::Tux => "Tux",
            CharacterId::Wilber => "Wilber",
            CharacterId::Gnu => "Gnu",
            CharacterId::Konqi => "Konqi",
            CharacterId::CustomHuman => "Custom Human",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            CharacterId::Tux => "tux",
            CharacterId::Wilber => "wilber",
            CharacterId::Gnu => "gnu",
            CharacterId::Konqi => "konqi",
            CharacterId::CustomHuman => "custom_human",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            CharacterId::Tux => "Balanced penguin racer with steady cornering",
            CharacterId::Wilber => "Agile fox-dog with crisp drift response",
            CharacterId::Gnu => "Heavyweight powerhouse with strong top speed",
            CharacterId::Konqi => "Nimble dragon built for rapid acceleration",
            CharacterId::CustomHuman => "Your custom cartoon driver with uploaded face photo",
        }
    }

    pub fn kart_colors(self) -> ([f32; 3], [f32; 3]) {
        match self {
            CharacterId::Tux => ([0.88, 0.22, 0.20], [0.95, 0.96, 0.98]),
            CharacterId::Wilber => ([0.86, 0.45, 0.16], [0.22, 0.25, 0.30]),
            CharacterId::Gnu => ([0.20, 0.48, 0.78], [0.92, 0.78, 0.30]),
            CharacterId::Konqi => ([0.18, 0.66, 0.38], [0.95, 0.82, 0.24]),
            CharacterId::CustomHuman => ([0.88, 0.22, 0.20], [0.18, 0.20, 0.24]),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum CameraMode {
    #[default]
    ThirdPerson,
    FirstPersonCockpit,
}

impl CameraMode {
    pub fn toggle(self) -> Self {
        match self {
            CameraMode::ThirdPerson => CameraMode::FirstPersonCockpit,
            CameraMode::FirstPersonCockpit => CameraMode::ThirdPerson,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CameraMode::ThirdPerson => "Chase View",
            CameraMode::FirstPersonCockpit => "Cockpit View",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DifficultyLevel {
    Beginner,
    #[default]
    Intermediate,
    Expert,
}

impl DifficultyLevel {
    pub fn all() -> &'static [DifficultyLevel] {
        &[
            DifficultyLevel::Beginner,
            DifficultyLevel::Intermediate,
            DifficultyLevel::Expert,
        ]
    }

    pub fn ai_speed_multiplier(self) -> f32 {
        match self {
            DifficultyLevel::Beginner => 0.78,
            DifficultyLevel::Intermediate => 0.94,
            DifficultyLevel::Expert => 1.04,
        }
    }

    pub fn ai_throttle_base(self) -> f32 {
        match self {
            DifficultyLevel::Beginner => 0.68,
            DifficultyLevel::Intermediate => 0.86,
            DifficultyLevel::Expert => 0.96,
        }
    }

    pub fn ai_item_interval_secs(self) -> f32 {
        match self {
            DifficultyLevel::Beginner => 6.0,
            DifficultyLevel::Intermediate => 3.5,
            DifficultyLevel::Expert => 1.8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    English,
    Indonesian,
}

impl Language {
    pub fn toggle(self) -> Self {
        match self {
            Language::English => Language::Indonesian,
            Language::Indonesian => Language::English,
        }
    }

    pub fn code_label(self) -> &'static str {
        match self {
            Language::English => "EN",
            Language::Indonesian => "ID",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Indonesian => "Indonesia",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum GraphicsQuality {
    #[default]
    Low,
    Medium,
    High,
}

impl GraphicsQuality {
    pub fn all() -> &'static [GraphicsQuality] {
        &[
            GraphicsQuality::Low,
            GraphicsQuality::Medium,
            GraphicsQuality::High,
        ]
    }

    pub fn cycle(self) -> Self {
        match self {
            GraphicsQuality::Low => GraphicsQuality::Medium,
            GraphicsQuality::Medium => GraphicsQuality::High,
            GraphicsQuality::High => GraphicsQuality::Low,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum WeatherKind {
    #[default]
    Clear,
    Rain,
    Snow,
}

impl WeatherKind {
    pub fn random() -> Self {
        match rand::thread_rng().gen_range(0..3) {
            0 => WeatherKind::Clear,
            1 => WeatherKind::Rain,
            _ => WeatherKind::Snow,
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct ActiveWeather(pub WeatherKind);

#[derive(Resource, Debug, Clone)]
pub struct RaceSettings {
    pub player_name: String,
    pub selected_track: TrackId,
    pub selected_character: CharacterId,
    pub total_karts: usize,
    pub total_laps: u8,
    pub touch_controls: bool,
    pub touch_steer_right: bool,
    pub camera_mode: CameraMode,
    pub difficulty: DifficultyLevel,
    pub graphics_quality: GraphicsQuality,
    pub language: Language,
    pub audio_enabled: bool,
    pub show_minimap: bool,
    pub name_editing: bool,
    pub is_lan_race: bool,
}

impl Default for RaceSettings {
    fn default() -> Self {
        Self {
            player_name: "Driver".to_string(),
            selected_track: TrackId::MeadowCircuit,
            selected_character: CharacterId::Tux,
            total_karts: 6,
            total_laps: 3,
            touch_controls: cfg!(target_os = "android"),
            touch_steer_right: false,
            camera_mode: CameraMode::ThirdPerson,
            difficulty: DifficultyLevel::default(),
            graphics_quality: GraphicsQuality::default(),
            language: Language::default(),
            audio_enabled: true,
            show_minimap: true,
            name_editing: false,
            is_lan_race: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RaceEntryResult {
    pub position: usize,
    pub name: String,
    pub character: CharacterId,
    pub total_time: Option<f32>,
    pub is_local: bool,
    pub is_remote_human: bool,
}

#[derive(Resource, Debug, Clone, Default)]
pub struct RaceResults {
    pub entries: Vec<RaceEntryResult>,
    pub track: TrackId,
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct ControlsReturnState(pub AppState);

impl Default for ControlsReturnState {
    fn default() -> Self {
        Self(AppState::MainMenu)
    }
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct BannerReturnState(pub AppState);

impl Default for BannerReturnState {
    fn default() -> Self {
        Self(AppState::LanLobby)
    }
}

#[derive(Component)]
pub struct MenuEntity;

#[derive(Component)]
pub struct RaceEntity;

#[derive(Component)]
pub struct PreviewEntity;

#[derive(Component)]
pub struct LoadingEntity;
