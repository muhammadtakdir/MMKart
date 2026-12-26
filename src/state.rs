use bevy::prelude::*;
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

#[derive(Resource, Debug, Clone)]
pub struct RaceSettings {
    pub player_name: String,
    pub selected_track: TrackId,
    pub selected_character: CharacterId,
    pub total_karts: usize,
    pub total_laps: u8,
    pub touch_controls: bool,
    pub camera_mode: CameraMode,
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
            camera_mode: CameraMode::ThirdPerson,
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
