use crate::controls::{ControlAction, GamepadPreset};
use crate::kart::ItemKind;
use crate::state::{
    CameraMode, CharacterId, DifficultyLevel, GraphicsQuality, Language, WeatherKind,
};

/// Returns the English or Indonesian string depending on the active language.
/// All UI strings stay pure ASCII so Bevy's built-in font renders cleanly without missing-glyph boxes.
pub fn tr(lang: Language, en: &'static str, id: &'static str) -> &'static str {
    match lang {
        Language::English => en,
        Language::Indonesian => id,
    }
}

pub fn difficulty_label(lang: Language, diff: DifficultyLevel) -> &'static str {
    match diff {
        DifficultyLevel::Beginner => tr(lang, "Beginner", "Pemula"),
        DifficultyLevel::Intermediate => tr(lang, "Intermediate", "Menengah"),
        DifficultyLevel::Expert => tr(lang, "Expert", "Expert"),
    }
}

pub fn graphics_quality_label(lang: Language, q: GraphicsQuality) -> &'static str {
    match q {
        GraphicsQuality::Low => tr(lang, "Low", "Ringan"),
        GraphicsQuality::Medium => tr(lang, "Medium", "Sedang"),
        GraphicsQuality::High => tr(lang, "High", "Tinggi"),
    }
}

pub fn camera_label(lang: Language, mode: CameraMode) -> &'static str {
    match mode {
        CameraMode::ThirdPerson => tr(lang, "Chase View", "Kamera Luar"),
        CameraMode::FirstPersonCockpit => tr(lang, "Cockpit View", "Kamera Kokpit"),
    }
}

pub fn control_action_label(lang: Language, action: ControlAction) -> &'static str {
    match action {
        ControlAction::Accelerate => tr(lang, "Accelerate", "Gas / Maju"),
        ControlAction::Brake => tr(lang, "Brake / Reverse", "Rem / Mundur"),
        ControlAction::SteerLeft => tr(lang, "Steer Left", "Belok Kiri"),
        ControlAction::SteerRight => tr(lang, "Steer Right", "Belok Kanan"),
        ControlAction::Drift => tr(lang, "Drift / Mini-Turbo", "Drift / Mini-Turbo"),
        ControlAction::UseItem => tr(lang, "Use Item", "Pakai Item"),
        ControlAction::ToggleCamera => tr(lang, "Cockpit / Chase View", "Kamera Kokpit / Luar"),
        ControlAction::LookBehind => tr(lang, "Look Behind", "Lihat Belakang"),
    }
}

pub fn gamepad_preset_label(lang: Language, preset: GamepadPreset) -> &'static str {
    match preset {
        GamepadPreset::Standard => tr(lang, "Standard (RT/LT)", "Standar (RT/LT)"),
        GamepadPreset::Classic => tr(lang, "Classic (A/B)", "Klasik (A/B)"),
        GamepadPreset::Custom => tr(lang, "Custom", "Kustom"),
    }
}

pub fn item_label(lang: Language, item: ItemKind) -> &'static str {
    match item {
        ItemKind::Turbo => "TURBO",
        ItemKind::Shield => tr(lang, "SHIELD", "PERISAI"),
        ItemKind::Cake => tr(lang, "CAKE", "KUE"),
        ItemKind::Banana => tr(lang, "BANANA", "PISANG"),
    }
}

pub fn character_desc(lang: Language, ch: CharacterId) -> &'static str {
    match ch {
        CharacterId::Tux => tr(
            lang,
            "Balanced classic penguin racer",
            "Pembalap penguin klasik yang seimbang",
        ),
        CharacterId::Wilber => tr(
            lang,
            "Nimble fox engineer with sharp cornering",
            "Insinyur rubah lincah dengan belokan tajam",
        ),
        CharacterId::Gnu => tr(
            lang,
            "Heavy turbo cruiser with high top speed",
            "Pembalap bertenaga dengan kecepatan puncak tinggi",
        ),
        CharacterId::Konqi => tr(
            lang,
            "Friendly green dragon with punchy drift boost",
            "Naga hijau ramah dengan dorongan drift kuat",
        ),
        CharacterId::CustomHuman => tr(
            lang,
            "Your custom cartoon driver with uploaded face photo",
            "Pembalap kartun kustom dengan foto wajah unggahan",
        ),
    }
}

pub fn weather_label(lang: Language, weather: WeatherKind) -> &'static str {
    match weather {
        WeatherKind::Clear => tr(lang, "Clear", "Cerah"),
        WeatherKind::Rain => tr(lang, "Rain", "Hujan"),
        WeatherKind::Snow => tr(lang, "Snow", "Salju"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translations_are_pure_ascii_and_non_empty() {
        for lang in [Language::English, Language::Indonesian] {
            for diff in DifficultyLevel::all() {
                let s = difficulty_label(lang, *diff);
                assert!(!s.is_empty() && s.is_ascii());
            }
            for q in GraphicsQuality::all() {
                let s = graphics_quality_label(lang, *q);
                assert!(!s.is_empty() && s.is_ascii());
            }
            for mode in [CameraMode::ThirdPerson, CameraMode::FirstPersonCockpit] {
                let s = camera_label(lang, mode);
                assert!(!s.is_empty() && s.is_ascii());
            }
            for action in [
                ControlAction::Accelerate,
                ControlAction::Brake,
                ControlAction::SteerLeft,
                ControlAction::SteerRight,
                ControlAction::Drift,
                ControlAction::UseItem,
                ControlAction::ToggleCamera,
                ControlAction::LookBehind,
            ] {
                let s = control_action_label(lang, action);
                assert!(!s.is_empty() && s.is_ascii());
            }
            for preset in [
                GamepadPreset::Standard,
                GamepadPreset::Classic,
                GamepadPreset::Custom,
            ] {
                let s = gamepad_preset_label(lang, preset);
                assert!(!s.is_empty() && s.is_ascii());
            }
            for item in [
                ItemKind::Turbo,
                ItemKind::Shield,
                ItemKind::Cake,
                ItemKind::Banana,
            ] {
                let s = item_label(lang, item);
                assert!(!s.is_empty() && s.is_ascii());
            }
            for ch in CharacterId::all() {
                let s = character_desc(lang, *ch);
                assert!(!s.is_empty() && s.is_ascii());
            }
            for w in [WeatherKind::Clear, WeatherKind::Rain, WeatherKind::Snow] {
                let s = weather_label(lang, w);
                assert!(!s.is_empty() && s.is_ascii());
            }
        }
    }
}
