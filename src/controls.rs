use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ControlAction {
    Accelerate,
    Brake,
    SteerLeft,
    SteerRight,
    Drift,
    UseItem,
    ToggleCamera,
    LookBehind,
}

impl ControlAction {
    pub fn rebindable_actions() -> &'static [ControlAction] {
        &[
            ControlAction::Accelerate,
            ControlAction::Brake,
            ControlAction::Drift,
            ControlAction::UseItem,
            ControlAction::ToggleCamera,
            ControlAction::LookBehind,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            ControlAction::Accelerate => "Accelerate",
            ControlAction::Brake => "Brake / Reverse",
            ControlAction::SteerLeft => "Steer Left",
            ControlAction::SteerRight => "Steer Right",
            ControlAction::Drift => "Drift / Mini-Turbo",
            ControlAction::UseItem => "Use Item",
            ControlAction::ToggleCamera => "Cockpit / Chase View",
            ControlAction::LookBehind => "Look Behind",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum GamepadPreset {
    #[default]
    Standard,
    Classic,
    Custom,
}

impl GamepadPreset {
    pub fn label(self) -> &'static str {
        match self {
            GamepadPreset::Standard => "Standard (RT/LT)",
            GamepadPreset::Classic => "Classic (A/B)",
            GamepadPreset::Custom => "Custom",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BindKey {
    KeyW,
    KeyA,
    KeyS,
    KeyD,
    KeyE,
    KeyF,
    KeyQ,
    KeyR,
    KeyV,
    KeyC,
    KeyB,
    KeyX,
    KeyZ,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Space,
    ShiftLeft,
    ShiftRight,
    ControlLeft,
    Tab,
    Enter,
}

impl BindKey {
    pub fn all() -> &'static [BindKey] {
        &[
            BindKey::KeyW,
            BindKey::KeyA,
            BindKey::KeyS,
            BindKey::KeyD,
            BindKey::KeyE,
            BindKey::KeyF,
            BindKey::KeyQ,
            BindKey::KeyR,
            BindKey::KeyV,
            BindKey::KeyC,
            BindKey::KeyB,
            BindKey::KeyX,
            BindKey::KeyZ,
            BindKey::ArrowUp,
            BindKey::ArrowDown,
            BindKey::ArrowLeft,
            BindKey::ArrowRight,
            BindKey::Space,
            BindKey::ShiftLeft,
            BindKey::ShiftRight,
            BindKey::ControlLeft,
            BindKey::Tab,
            BindKey::Enter,
        ]
    }

    pub fn to_key_code(self) -> KeyCode {
        match self {
            BindKey::KeyW => KeyCode::KeyW,
            BindKey::KeyA => KeyCode::KeyA,
            BindKey::KeyS => KeyCode::KeyS,
            BindKey::KeyD => KeyCode::KeyD,
            BindKey::KeyE => KeyCode::KeyE,
            BindKey::KeyF => KeyCode::KeyF,
            BindKey::KeyQ => KeyCode::KeyQ,
            BindKey::KeyR => KeyCode::KeyR,
            BindKey::KeyV => KeyCode::KeyV,
            BindKey::KeyC => KeyCode::KeyC,
            BindKey::KeyB => KeyCode::KeyB,
            BindKey::KeyX => KeyCode::KeyX,
            BindKey::KeyZ => KeyCode::KeyZ,
            BindKey::ArrowUp => KeyCode::ArrowUp,
            BindKey::ArrowDown => KeyCode::ArrowDown,
            BindKey::ArrowLeft => KeyCode::ArrowLeft,
            BindKey::ArrowRight => KeyCode::ArrowRight,
            BindKey::Space => KeyCode::Space,
            BindKey::ShiftLeft => KeyCode::ShiftLeft,
            BindKey::ShiftRight => KeyCode::ShiftRight,
            BindKey::ControlLeft => KeyCode::ControlLeft,
            BindKey::Tab => KeyCode::Tab,
            BindKey::Enter => KeyCode::Enter,
        }
    }

    pub fn from_key_code(kc: KeyCode) -> Option<Self> {
        Self::all().iter().copied().find(|k| k.to_key_code() == kc)
    }

    pub fn label(self) -> &'static str {
        match self {
            BindKey::KeyW => "W",
            BindKey::KeyA => "A",
            BindKey::KeyS => "S",
            BindKey::KeyD => "D",
            BindKey::KeyE => "E",
            BindKey::KeyF => "F",
            BindKey::KeyQ => "Q",
            BindKey::KeyR => "R",
            BindKey::KeyV => "V",
            BindKey::KeyC => "C",
            BindKey::KeyB => "B",
            BindKey::KeyX => "X",
            BindKey::KeyZ => "Z",
            BindKey::ArrowUp => "Up",
            BindKey::ArrowDown => "Down",
            BindKey::ArrowLeft => "Left",
            BindKey::ArrowRight => "Right",
            BindKey::Space => "Space",
            BindKey::ShiftLeft => "L-Shift",
            BindKey::ShiftRight => "R-Shift",
            BindKey::ControlLeft => "L-Ctrl",
            BindKey::Tab => "Tab",
            BindKey::Enter => "Enter",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BindPadButton {
    South,
    East,
    North,
    West,
    LeftTrigger,
    LeftTrigger2,
    RightTrigger,
    RightTrigger2,
    Select,
    Start,
    LeftThumb,
    RightThumb,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
}

impl BindPadButton {
    pub fn all() -> &'static [BindPadButton] {
        &[
            BindPadButton::South,
            BindPadButton::East,
            BindPadButton::North,
            BindPadButton::West,
            BindPadButton::LeftTrigger,
            BindPadButton::LeftTrigger2,
            BindPadButton::RightTrigger,
            BindPadButton::RightTrigger2,
            BindPadButton::Select,
            BindPadButton::Start,
            BindPadButton::LeftThumb,
            BindPadButton::RightThumb,
            BindPadButton::DPadUp,
            BindPadButton::DPadDown,
            BindPadButton::DPadLeft,
            BindPadButton::DPadRight,
        ]
    }

    pub fn to_gamepad_button(self) -> GamepadButton {
        match self {
            BindPadButton::South => GamepadButton::South,
            BindPadButton::East => GamepadButton::East,
            BindPadButton::North => GamepadButton::North,
            BindPadButton::West => GamepadButton::West,
            BindPadButton::LeftTrigger => GamepadButton::LeftTrigger,
            BindPadButton::LeftTrigger2 => GamepadButton::LeftTrigger2,
            BindPadButton::RightTrigger => GamepadButton::RightTrigger,
            BindPadButton::RightTrigger2 => GamepadButton::RightTrigger2,
            BindPadButton::Select => GamepadButton::Select,
            BindPadButton::Start => GamepadButton::Start,
            BindPadButton::LeftThumb => GamepadButton::LeftThumb,
            BindPadButton::RightThumb => GamepadButton::RightThumb,
            BindPadButton::DPadUp => GamepadButton::DPadUp,
            BindPadButton::DPadDown => GamepadButton::DPadDown,
            BindPadButton::DPadLeft => GamepadButton::DPadLeft,
            BindPadButton::DPadRight => GamepadButton::DPadRight,
        }
    }

    pub fn from_gamepad_button(btn: GamepadButton) -> Option<Self> {
        Self::all()
            .iter()
            .copied()
            .find(|b| b.to_gamepad_button() == btn)
    }

    pub fn label(self) -> &'static str {
        match self {
            BindPadButton::South => "A / Cross",
            BindPadButton::East => "B / Circle",
            BindPadButton::North => "Y / Triangle",
            BindPadButton::West => "X / Square",
            BindPadButton::LeftTrigger => "LB / L1",
            BindPadButton::LeftTrigger2 => "LT / L2",
            BindPadButton::RightTrigger => "RB / R1",
            BindPadButton::RightTrigger2 => "RT / R2",
            BindPadButton::Select => "Back / Select",
            BindPadButton::Start => "Start",
            BindPadButton::LeftThumb => "L3",
            BindPadButton::RightThumb => "R3",
            BindPadButton::DPadUp => "D-Pad Up",
            BindPadButton::DPadDown => "D-Pad Down",
            BindPadButton::DPadLeft => "D-Pad Left",
            BindPadButton::DPadRight => "D-Pad Right",
        }
    }
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ControlSettings {
    pub gamepad_enabled: bool,
    pub preset: GamepadPreset,
    pub stick_deadzone: f32,
    pub steer_sensitivity: f32,
    pub invert_steer: bool,
    pub use_dpad_steer: bool,
    pub key_accelerate: BindKey,
    pub key_brake: BindKey,
    pub key_steer_left: BindKey,
    pub key_steer_right: BindKey,
    pub key_drift: BindKey,
    pub key_use_item: BindKey,
    pub key_toggle_camera: BindKey,
    pub key_look_behind: BindKey,
    pub pad_accelerate: BindPadButton,
    pub pad_brake: BindPadButton,
    pub pad_drift: BindPadButton,
    pub pad_use_item: BindPadButton,
    pub pad_toggle_camera: BindPadButton,
    pub pad_look_behind: BindPadButton,
}

impl Default for ControlSettings {
    fn default() -> Self {
        Self {
            gamepad_enabled: true,
            preset: GamepadPreset::Standard,
            stick_deadzone: 0.15,
            steer_sensitivity: 1.0,
            invert_steer: false,
            use_dpad_steer: true,
            key_accelerate: BindKey::KeyW,
            key_brake: BindKey::KeyS,
            key_steer_left: BindKey::KeyA,
            key_steer_right: BindKey::KeyD,
            key_drift: BindKey::ShiftLeft,
            key_use_item: BindKey::KeyE,
            key_toggle_camera: BindKey::KeyV,
            key_look_behind: BindKey::KeyB,
            pad_accelerate: BindPadButton::RightTrigger2,
            pad_brake: BindPadButton::LeftTrigger2,
            pad_drift: BindPadButton::RightTrigger,
            pad_use_item: BindPadButton::West,
            pad_toggle_camera: BindPadButton::North,
            pad_look_behind: BindPadButton::LeftThumb,
        }
    }
}

impl ControlSettings {
    pub fn apply_preset(&mut self, preset: GamepadPreset) {
        self.preset = preset;
        match preset {
            GamepadPreset::Standard => {
                self.pad_accelerate = BindPadButton::RightTrigger2;
                self.pad_brake = BindPadButton::LeftTrigger2;
                self.pad_drift = BindPadButton::RightTrigger;
                self.pad_use_item = BindPadButton::West;
                self.pad_toggle_camera = BindPadButton::North;
                self.pad_look_behind = BindPadButton::LeftThumb;
            }
            GamepadPreset::Classic => {
                self.pad_accelerate = BindPadButton::South;
                self.pad_brake = BindPadButton::East;
                self.pad_drift = BindPadButton::RightTrigger;
                self.pad_use_item = BindPadButton::LeftTrigger;
                self.pad_toggle_camera = BindPadButton::North;
                self.pad_look_behind = BindPadButton::West;
            }
            GamepadPreset::Custom => {}
        }
    }

    pub fn key_for(&self, action: ControlAction) -> BindKey {
        match action {
            ControlAction::Accelerate => self.key_accelerate,
            ControlAction::Brake => self.key_brake,
            ControlAction::SteerLeft => self.key_steer_left,
            ControlAction::SteerRight => self.key_steer_right,
            ControlAction::Drift => self.key_drift,
            ControlAction::UseItem => self.key_use_item,
            ControlAction::ToggleCamera => self.key_toggle_camera,
            ControlAction::LookBehind => self.key_look_behind,
        }
    }

    pub fn set_key(&mut self, action: ControlAction, key: BindKey) {
        match action {
            ControlAction::Accelerate => self.key_accelerate = key,
            ControlAction::Brake => self.key_brake = key,
            ControlAction::SteerLeft => self.key_steer_left = key,
            ControlAction::SteerRight => self.key_steer_right = key,
            ControlAction::Drift => self.key_drift = key,
            ControlAction::UseItem => self.key_use_item = key,
            ControlAction::ToggleCamera => self.key_toggle_camera = key,
            ControlAction::LookBehind => self.key_look_behind = key,
        }
    }

    pub fn pad_for(&self, action: ControlAction) -> Option<BindPadButton> {
        match action {
            ControlAction::Accelerate => Some(self.pad_accelerate),
            ControlAction::Brake => Some(self.pad_brake),
            ControlAction::Drift => Some(self.pad_drift),
            ControlAction::UseItem => Some(self.pad_use_item),
            ControlAction::ToggleCamera => Some(self.pad_toggle_camera),
            ControlAction::LookBehind => Some(self.pad_look_behind),
            ControlAction::SteerLeft | ControlAction::SteerRight => None,
        }
    }

    pub fn set_pad(&mut self, action: ControlAction, btn: BindPadButton) {
        self.preset = GamepadPreset::Custom;
        match action {
            ControlAction::Accelerate => self.pad_accelerate = btn,
            ControlAction::Brake => self.pad_brake = btn,
            ControlAction::Drift => self.pad_drift = btn,
            ControlAction::UseItem => self.pad_use_item = btn,
            ControlAction::ToggleCamera => self.pad_toggle_camera = btn,
            ControlAction::LookBehind => self.pad_look_behind = btn,
            ControlAction::SteerLeft | ControlAction::SteerRight => {}
        }
    }

    pub fn is_key_pressed(&self, keys: &ButtonInput<KeyCode>, action: ControlAction) -> bool {
        if keys.pressed(self.key_for(action).to_key_code()) {
            return true;
        }
        // Keep convenient default secondary keys active unless rebound elsewhere
        match action {
            ControlAction::Accelerate if self.key_accelerate == BindKey::KeyW => {
                keys.pressed(KeyCode::ArrowUp)
            }
            ControlAction::Brake if self.key_brake == BindKey::KeyS => {
                keys.pressed(KeyCode::ArrowDown)
            }
            ControlAction::SteerLeft if self.key_steer_left == BindKey::KeyA => {
                keys.pressed(KeyCode::ArrowLeft)
            }
            ControlAction::SteerRight if self.key_steer_right == BindKey::KeyD => {
                keys.pressed(KeyCode::ArrowRight)
            }
            ControlAction::Drift if self.key_drift == BindKey::ShiftLeft => {
                keys.pressed(KeyCode::ShiftRight) || keys.pressed(KeyCode::Space)
            }
            ControlAction::LookBehind if self.key_look_behind == BindKey::KeyB => {
                keys.pressed(KeyCode::Tab)
            }
            _ => false,
        }
    }

    pub fn is_key_just_pressed(&self, keys: &ButtonInput<KeyCode>, action: ControlAction) -> bool {
        if keys.just_pressed(self.key_for(action).to_key_code()) {
            return true;
        }
        match action {
            ControlAction::UseItem if self.key_use_item == BindKey::KeyE => {
                keys.just_pressed(KeyCode::KeyF)
            }
            ControlAction::ToggleCamera if self.key_toggle_camera == BindKey::KeyV => {
                keys.just_pressed(KeyCode::KeyC)
            }
            _ => false,
        }
    }

    /// Converts LeftStickX (-1.0 left .. +1.0 right) into kart steer (+1.0 left .. -1.0 right).
    pub fn apply_stick_axis(&self, raw_x: f32) -> f32 {
        let dz = self.stick_deadzone.clamp(0.05, 0.40);
        let abs_x = raw_x.abs();
        if abs_x <= dz {
            return 0.0;
        }
        let rescaled = ((abs_x - dz) / (1.0 - dz)).clamp(0.0, 1.0);
        let signed = -raw_x.signum() * rescaled * self.steer_sensitivity.clamp(0.60, 1.60);
        let oriented = if self.invert_steer { -signed } else { signed };
        oriented.clamp(-1.0, 1.0)
    }

    pub fn pad_axis_value(&self, pad: &Gamepad, btn: BindPadButton) -> f32 {
        let gbtn = btn.to_gamepad_button();
        let analog = pad.get(gbtn).unwrap_or(0.0);
        if analog > 0.08 {
            return analog.clamp(0.0, 1.0);
        }
        if pad.pressed(gbtn) {
            1.0
        } else {
            0.0
        }
    }

    pub fn is_pad_pressed(&self, pad: &Gamepad, action: ControlAction) -> bool {
        let Some(btn) = self.pad_for(action) else {
            return false;
        };
        self.pad_axis_value(pad, btn) > 0.20
    }

    pub fn is_pad_just_pressed(&self, pad: &Gamepad, action: ControlAction) -> bool {
        let Some(btn) = self.pad_for(action) else {
            return false;
        };
        pad.just_pressed(btn.to_gamepad_button())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadzone_sensitivity_and_invert_behavior() {
        let mut cfg = ControlSettings::default();
        assert_eq!(cfg.apply_stick_axis(0.10), 0.0);
        // Full left stick (-1.0) yields +1.0 kart steer
        assert!((cfg.apply_stick_axis(-1.0) - 1.0).abs() < 1e-4);
        // Partial right stick (+0.575 -> rescaled 0.5) yields -0.5 kart steer
        assert!((cfg.apply_stick_axis(0.575) + 0.5).abs() < 1e-3);

        cfg.steer_sensitivity = 1.4;
        cfg.invert_steer = true;
        let v = cfg.apply_stick_axis(-0.575);
        assert!(v < 0.0 && (v + 0.7).abs() < 1e-3, "got {v}");
    }

    #[test]
    fn presets_and_json_roundtrip_backwards_compatible() {
        let mut cfg = ControlSettings::default();
        cfg.apply_preset(GamepadPreset::Classic);
        assert_eq!(cfg.pad_accelerate, BindPadButton::South);
        assert_eq!(cfg.pad_brake, BindPadButton::East);

        let json = serde_json::to_string(&cfg).unwrap();
        let decoded: ControlSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, cfg);

        // Partial JSON from older profile loads cleanly via #[serde(default)]
        let partial: ControlSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(partial, ControlSettings::default());
    }
}
