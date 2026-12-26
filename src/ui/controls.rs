use bevy::input::keyboard::KeyboardInput;
use bevy::input::ButtonState;
use bevy::prelude::*;

use crate::character::custom::CustomHumanConfig;
use crate::config::save_profile;
use crate::controls::{BindKey, BindPadButton, ControlAction, ControlSettings, GamepadPreset};
use crate::i18n::{control_action_label, gamepad_preset_label, tr};
use crate::state::{AppState, ControlsReturnState, Language, MenuEntity, RaceSettings};
use crate::ui::{
    spawn_compact_button, spawn_section_title, ButtonTone, ACCENT_RED, BG_CARD, BG_CONTROL,
    BG_PANEL, BORDER_HAIRLINE, SEMANTIC_GREEN, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebindTarget {
    Keyboard,
    Gamepad,
}

#[derive(Resource, Default)]
pub struct RebindState {
    pub listening: Option<(ControlAction, RebindTarget)>,
}

#[derive(Component)]
pub enum ControlsBtn {
    ToggleGamepadEnabled,
    PresetStandard,
    PresetClassic,
    ResetDefaults,
    DeadzoneDown,
    DeadzoneUp,
    SensDown,
    SensUp,
    ToggleInvertSteer,
    ToggleDpadSteer,
    RebindKey(ControlAction),
    RebindPad(ControlAction),
    Back,
}

#[derive(Component)]
pub struct GamepadStatusText;

#[derive(Component)]
pub struct GamepadLiveInputText;

#[derive(Component)]
pub struct ControlsTuningText;

pub fn setup_controls_settings(
    mut commands: Commands,
    controls: Res<ControlSettings>,
    settings: Res<RaceSettings>,
    mut rebind: ResMut<RebindState>,
) {
    rebind.listening = None;
    let lang = settings.language;

    commands
        .spawn((
            MenuEntity,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(14.0)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Stretch,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(560.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor(BORDER_HAIRLINE),
                BorderRadius::all(Val::Px(12.0)),
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new(tr(lang, "Controls & Gamepad", "Kontrol & Gamepad")),
                            TextFont {
                                font_size: 20.0,
                                ..default()
                            },
                            TextColor(TEXT_PRIMARY),
                        ));
                        spawn_compact_button(
                            hdr,
                            tr(lang, "Back (Esc)", "Kembali (Esc)"),
                            ButtonTone::Primary,
                            ControlsBtn::Back,
                        );
                    });

                // Live Gamepad status card
                panel
                    .spawn((
                        Node {
                            padding: UiRect::all(Val::Px(8.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor(BORDER_HAIRLINE),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            GamepadStatusText,
                            Text::new(tr(
                                lang,
                                "Checking connected gamepads...",
                                "Memeriksa gamepad terhubung...",
                            )),
                            TextFont {
                                font_size: 12.0,
                                ..default()
                            },
                            TextColor(SEMANTIC_GREEN),
                        ));
                        card.spawn((
                            GamepadLiveInputText,
                            Text::new(tr(
                                lang,
                                "Live Steer: +0.00  |  Gas: 0%  |  Brake: 0%",
                                "Setir: +0.00  |  Gas: 0%  |  Rem: 0%",
                            )),
                            TextFont {
                                font_size: 11.5,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                        ));
                    });

                // Gamepad toggle & presets
                panel
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_compact_button(
                            row,
                            if controls.gamepad_enabled {
                                tr(lang, "Gamepad: On", "Gamepad: Aktif")
                            } else {
                                tr(lang, "Gamepad: Off", "Gamepad: Mati")
                            },
                            if controls.gamepad_enabled {
                                ButtonTone::Active
                            } else {
                                ButtonTone::Secondary
                            },
                            ControlsBtn::ToggleGamepadEnabled,
                        );
                        spawn_compact_button(
                            row,
                            gamepad_preset_label(lang, GamepadPreset::Standard),
                            if controls.preset == GamepadPreset::Standard {
                                ButtonTone::Active
                            } else {
                                ButtonTone::Secondary
                            },
                            ControlsBtn::PresetStandard,
                        );
                        spawn_compact_button(
                            row,
                            gamepad_preset_label(lang, GamepadPreset::Classic),
                            if controls.preset == GamepadPreset::Classic {
                                ButtonTone::Active
                            } else {
                                ButtonTone::Secondary
                            },
                            ControlsBtn::PresetClassic,
                        );
                        spawn_compact_button(
                            row,
                            tr(lang, "Reset", "Reset"),
                            ButtonTone::Secondary,
                            ControlsBtn::ResetDefaults,
                        );
                    });

                // Deadzone, Sensitivity, Invert, D-Pad
                spawn_section_title(panel, tr(lang, "Steering & Stick Tuning", "Setelan Setir & Analog"));
                panel.spawn((
                    ControlsTuningText,
                    Text::new(format_tuning_line(&controls, lang)),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(TEXT_SECONDARY),
                ));
                panel
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_compact_button(row, "DZ -", ButtonTone::Secondary, ControlsBtn::DeadzoneDown);
                        spawn_compact_button(row, "DZ +", ButtonTone::Secondary, ControlsBtn::DeadzoneUp);
                        spawn_compact_button(row, "Sens -", ButtonTone::Secondary, ControlsBtn::SensDown);
                        spawn_compact_button(row, "Sens +", ButtonTone::Secondary, ControlsBtn::SensUp);
                        spawn_compact_button(
                            row,
                            if controls.invert_steer {
                                tr(lang, "Invert: On", "Balik Setir: Ya")
                            } else {
                                tr(lang, "Invert: Off", "Balik Setir: Tidak")
                            },
                            ButtonTone::Secondary,
                            ControlsBtn::ToggleInvertSteer,
                        );
                        spawn_compact_button(
                            row,
                            if controls.use_dpad_steer {
                                "D-Pad: On"
                            } else {
                                "D-Pad: Off"
                            },
                            ButtonTone::Secondary,
                            ControlsBtn::ToggleDpadSteer,
                        );
                    });

                // Key & Gamepad Binding Table
                spawn_section_title(
                    panel,
                    tr(
                        lang,
                        "Button Mapping (Click a button to rebind, Esc cancels)",
                        "Pemetaan Tombol (Klik tombol untuk ubah, Esc batal)",
                    ),
                );
                for &action in ControlAction::rebindable_actions() {
                    panel
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(BG_CARD),
                            BorderColor(BORDER_HAIRLINE),
                            BorderRadius::all(Val::Px(8.0)),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                Text::new(control_action_label(lang, action)),
                                TextFont {
                                    font_size: 12.5,
                                    ..default()
                                },
                                TextColor(TEXT_PRIMARY),
                                Node {
                                    width: Val::Px(180.0),
                                    ..default()
                                },
                            ));

                            row.spawn(Node {
                                column_gap: Val::Px(8.0),
                                flex_direction: FlexDirection::Row,
                                ..default()
                            })
                            .with_children(|cols| {
                                spawn_binding_cell(
                                    cols,
                                    controls.key_for(action).label(),
                                    ControlsBtn::RebindKey(action),
                                );
                                let pad_lbl = controls
                                    .pad_for(action)
                                    .map(|b| b.label())
                                    .unwrap_or("Stick");
                                spawn_binding_cell(
                                    cols,
                                    pad_lbl,
                                    ControlsBtn::RebindPad(action),
                                );
                            });
                        });
                }

                panel.spawn((
                    Text::new(tr(
                        lang,
                        "Steering keys: W/A/S/D or Arrow keys | Analog: Left Stick",
                        "Tombol setir: W/A/S/D atau Panah | Analog: Stik Kiri",
                    )),
                    TextFont {
                        font_size: 11.5,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));

                panel.spawn((Node { flex_grow: 1.0, ..default() },));
                spawn_compact_button(
                    panel,
                    tr(lang, "Back", "Kembali"),
                    ButtonTone::Primary,
                    ControlsBtn::Back,
                );
            });
        });
}

fn spawn_binding_cell(parent: &mut ChildSpawnerCommands, label: &str, marker: ControlsBtn) {
    parent
        .spawn((
            Button,
            ButtonTone::Secondary,
            marker,
            Node {
                width: Val::Px(140.0),
                min_height: Val::Px(28.0),
                padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(BG_CONTROL),
            BorderColor(BORDER_HAIRLINE),
            BorderRadius::all(Val::Px(6.0)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(TEXT_PRIMARY),
            ));
        });
}

fn format_tuning_line(controls: &ControlSettings, lang: Language) -> String {
    format!(
        "{}: {}  |  {}: {:.0}%  |  {}: {:.2}x",
        tr(lang, "Preset", "Preset"),
        gamepad_preset_label(lang, controls.preset),
        tr(lang, "Deadzone", "Deadzone"),
        controls.stick_deadzone * 100.0,
        tr(lang, "Sensitivity", "Sensitivitas"),
        controls.steer_sensitivity
    )
}

pub fn handle_controls_actions(
    interaction_q: Query<(&Interaction, &ControlsBtn), (Changed<Interaction>, With<Button>)>,
    mut controls: ResMut<ControlSettings>,
    mut rebind: ResMut<RebindState>,
    settings: Res<RaceSettings>,
    custom: Res<CustomHumanConfig>,
    return_state: Res<ControlsReturnState>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let mut changed = false;

    for (interaction, btn) in &interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            ControlsBtn::ToggleGamepadEnabled => {
                controls.gamepad_enabled = !controls.gamepad_enabled;
                changed = true;
            }
            ControlsBtn::PresetStandard => {
                controls.apply_preset(GamepadPreset::Standard);
                changed = true;
            }
            ControlsBtn::PresetClassic => {
                controls.apply_preset(GamepadPreset::Classic);
                changed = true;
            }
            ControlsBtn::ResetDefaults => {
                *controls = ControlSettings::default();
                rebind.listening = None;
                changed = true;
            }
            ControlsBtn::DeadzoneDown => {
                controls.stick_deadzone = (controls.stick_deadzone - 0.05).clamp(0.05, 0.40);
                changed = true;
            }
            ControlsBtn::DeadzoneUp => {
                controls.stick_deadzone = (controls.stick_deadzone + 0.05).clamp(0.05, 0.40);
                changed = true;
            }
            ControlsBtn::SensDown => {
                controls.steer_sensitivity = (controls.steer_sensitivity - 0.10).clamp(0.60, 1.60);
                changed = true;
            }
            ControlsBtn::SensUp => {
                controls.steer_sensitivity = (controls.steer_sensitivity + 0.10).clamp(0.60, 1.60);
                changed = true;
            }
            ControlsBtn::ToggleInvertSteer => {
                controls.invert_steer = !controls.invert_steer;
                changed = true;
            }
            ControlsBtn::ToggleDpadSteer => {
                controls.use_dpad_steer = !controls.use_dpad_steer;
                changed = true;
            }
            ControlsBtn::RebindKey(action) => {
                rebind.listening = Some((*action, RebindTarget::Keyboard));
            }
            ControlsBtn::RebindPad(action) => {
                rebind.listening = Some((*action, RebindTarget::Gamepad));
            }
            ControlsBtn::Back => {
                rebind.listening = None;
                save_profile(&settings, &custom, &controls);
                next_state.set(return_state.0);
            }
        }
    }

    if changed {
        save_profile(&settings, &custom, &controls);
    }
}

pub fn capture_control_rebind(
    mut key_events: EventReader<KeyboardInput>,
    gamepads: Query<&Gamepad>,
    mut rebind: ResMut<RebindState>,
    mut controls: ResMut<ControlSettings>,
    settings: Res<RaceSettings>,
    custom: Res<CustomHumanConfig>,
    return_state: Res<ControlsReturnState>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Some((action, target)) = rebind.listening else {
        for ev in key_events.read() {
            if ev.state == ButtonState::Pressed && ev.key_code == KeyCode::Escape {
                save_profile(&settings, &custom, &controls);
                next_state.set(return_state.0);
                return;
            }
        }
        return;
    };

    for ev in key_events.read() {
        if ev.state != ButtonState::Pressed {
            continue;
        }
        if ev.key_code == KeyCode::Escape {
            rebind.listening = None;
            return;
        }
        if target == RebindTarget::Keyboard {
            if let Some(bk) = BindKey::from_key_code(ev.key_code) {
                controls.set_key(action, bk);
                rebind.listening = None;
                save_profile(&settings, &custom, &controls);
                return;
            }
        }
    }

    if target == RebindTarget::Gamepad {
        for pad in &gamepads {
            for &gbtn in &GamepadButton::all() {
                if pad.just_pressed(gbtn) {
                    if let Some(bp) = BindPadButton::from_gamepad_button(gbtn) {
                        controls.set_pad(action, bp);
                        rebind.listening = None;
                        save_profile(&settings, &custom, &controls);
                        return;
                    }
                }
            }
        }
    }
}

pub fn update_controls_ui(
    controls: Res<ControlSettings>,
    settings: Res<RaceSettings>,
    rebind: Res<RebindState>,
    gamepads: Query<(&Gamepad, Option<&Name>)>,
    mut status_q: Query<&mut Text, With<GamepadStatusText>>,
    mut live_q: Query<&mut Text, (With<GamepadLiveInputText>, Without<GamepadStatusText>)>,
    mut tuning_q: Query<
        &mut Text,
        (
            With<ControlsTuningText>,
            Without<GamepadStatusText>,
            Without<GamepadLiveInputText>,
        ),
    >,
    mut btn_q: Query<(&ControlsBtn, &mut ButtonTone, &mut BackgroundColor, &Children), With<Button>>,
    mut btn_text_q: Query<
        &mut Text,
        (
            Without<GamepadStatusText>,
            Without<GamepadLiveInputText>,
            Without<ControlsTuningText>,
        ),
    >,
) {
    let mut connected_names: Vec<String> = Vec::new();
    let mut live_steer = 0.0f32;
    let mut live_gas = 0.0f32;
    let mut live_brake = 0.0f32;

    for (pad, name) in &gamepads {
        let label = name
            .map(|n| n.as_str().to_string())
            .unwrap_or_else(|| "Gamepad Controller".to_string());
        connected_names.push(label);

        if let Some(raw_x) = pad.get(GamepadAxis::LeftStickX) {
            live_steer = controls.apply_stick_axis(raw_x);
        }
        if let Some(g) = controls.pad_for(ControlAction::Accelerate) {
            live_gas = live_gas.max(controls.pad_axis_value(pad, g));
        }
        if let Some(b) = controls.pad_for(ControlAction::Brake) {
            live_brake = live_brake.max(controls.pad_axis_value(pad, b));
        }
    }

    let lang = settings.language;

    if let Ok(mut t) = status_q.single_mut() {
        **t = if connected_names.is_empty() {
            tr(
                lang,
                "No gamepad detected - plug in USB or pair Bluetooth controller",
                "Gamepad tidak terdeteksi - colok USB atau hubungkan Bluetooth",
            )
            .to_string()
        } else {
            format!(
                "{} ({}): {}",
                tr(lang, "Connected", "Terhubung"),
                connected_names.len(),
                connected_names.join(", ")
            )
        };
    }

    if let Ok(mut t) = live_q.single_mut() {
        **t = format!(
            "{}: {:+.2}  |  {}: {:.0}%  |  {}: {:.0}%",
            tr(lang, "Live Steer", "Setir"),
            live_steer,
            tr(lang, "Gas", "Gas"),
            live_gas * 100.0,
            tr(lang, "Brake", "Rem"),
            live_brake * 100.0
        );
    }

    if let Ok(mut t) = tuning_q.single_mut() {
        **t = format_tuning_line(&controls, lang);
    }

    for (btn, mut tone, mut bg, children) in &mut btn_q {
        let (new_label, active) = match btn {
            ControlsBtn::ToggleGamepadEnabled => (
                Some(
                    if controls.gamepad_enabled {
                        tr(lang, "Gamepad: On", "Gamepad: Aktif")
                    } else {
                        tr(lang, "Gamepad: Off", "Gamepad: Mati")
                    }
                    .to_string(),
                ),
                controls.gamepad_enabled,
            ),
            ControlsBtn::PresetStandard => {
                (None, controls.preset == GamepadPreset::Standard)
            }
            ControlsBtn::PresetClassic => {
                (None, controls.preset == GamepadPreset::Classic)
            }
            ControlsBtn::ToggleInvertSteer => (
                Some(
                    if controls.invert_steer {
                        tr(lang, "Invert: On", "Balik Setir: Ya")
                    } else {
                        tr(lang, "Invert: Off", "Balik Setir: Tidak")
                    }
                    .to_string(),
                ),
                controls.invert_steer,
            ),
            ControlsBtn::ToggleDpadSteer => (
                Some(if controls.use_dpad_steer {
                    "D-Pad: On"
                } else {
                    "D-Pad: Off"
                }.to_string()),
                controls.use_dpad_steer,
            ),
            ControlsBtn::RebindKey(action) => {
                let is_listening = rebind.listening == Some((*action, RebindTarget::Keyboard));
                let txt = if is_listening {
                    tr(lang, "Press key...", "Tekan tombol...").to_string()
                } else {
                    controls.key_for(*action).label().to_string()
                };
                (Some(txt), is_listening)
            }
            ControlsBtn::RebindPad(action) => {
                let is_listening = rebind.listening == Some((*action, RebindTarget::Gamepad));
                let txt = if is_listening {
                    tr(lang, "Press pad...", "Tekan pad...").to_string()
                } else {
                    controls
                        .pad_for(*action)
                        .map(|b| b.label().to_string())
                        .unwrap_or_else(|| "Stick".to_string())
                };
                (Some(txt), is_listening)
            }
            ControlsBtn::Back => (None, true),
            _ => (None, false),
        };

        *tone = if active {
            ButtonTone::Active
        } else {
            ButtonTone::Secondary
        };
        if active {
            *bg = BackgroundColor(ACCENT_RED);
        }

        if let Some(lbl) = new_label {
            for child in children.iter() {
                if let Ok(mut text) = btn_text_q.get_mut(child) {
                    **text = lbl.clone();
                }
            }
        }
    }
}
