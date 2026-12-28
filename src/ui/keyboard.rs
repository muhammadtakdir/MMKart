use bevy::prelude::*;

use crate::character::custom::CustomHumanConfig;
use crate::config::save_profile;
use crate::controls::ControlSettings;
use crate::i18n::tr;
use crate::network::LanSession;
use crate::state::{AppState, RaceSettings};
use crate::ui::{
    ACCENT_RED, BG_CARD, BG_CONTROL, BG_PANEL, BORDER_HAIRLINE, SEMANTIC_GREEN, TEXT_PRIMARY,
    TEXT_SECONDARY,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualKeyboardMode {
    PlayerName,
    LanIp,
}

#[derive(Resource, Default)]
pub struct VirtualKeyboardState {
    pub active_mode: Option<VirtualKeyboardMode>,
    pub shift: bool,
}

#[derive(Component)]
pub struct OnScreenKeyboardRoot;

#[derive(Component)]
pub struct OnScreenKeyboardPreviewText;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum VirtualKey {
    Char(char),
    Space,
    Backspace,
    Clear,
    Shift,
    Done,
}

pub fn apply_key_to_name(name: &mut String, key: VirtualKey, shift: bool) -> bool {
    match key {
        VirtualKey::Char(ch) => {
            if name.len() < 16 {
                let c = if ch.is_ascii_alphabetic() {
                    if shift {
                        ch.to_ascii_uppercase()
                    } else {
                        ch.to_ascii_lowercase()
                    }
                } else {
                    ch
                };
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    name.push(c);
                }
            }
            false
        }
        VirtualKey::Space => {
            if name.len() < 16 && !name.is_empty() && !name.ends_with(' ') {
                name.push(' ');
            }
            false
        }
        VirtualKey::Backspace => {
            name.pop();
            false
        }
        VirtualKey::Clear => {
            name.clear();
            false
        }
        VirtualKey::Shift => false,
        VirtualKey::Done => {
            let trimmed = name.trim().to_string();
            *name = if trimmed.is_empty() {
                "Driver".to_string()
            } else {
                trimmed
            };
            true
        }
    }
}

pub fn apply_key_to_ip(ip: &mut String, key: VirtualKey) -> bool {
    match key {
        VirtualKey::Char(ch) => {
            if ip.len() < 21 && (ch.is_ascii_digit() || ch == '.' || ch == ':') {
                ip.push(ch);
            }
            false
        }
        VirtualKey::Backspace => {
            ip.pop();
            false
        }
        VirtualKey::Clear => {
            ip.clear();
            false
        }
        VirtualKey::Done => true,
        VirtualKey::Space | VirtualKey::Shift => false,
    }
}

pub fn despawn_onscreen_keyboard(
    commands: &mut Commands,
    kb_state: &mut VirtualKeyboardState,
    roots: &Query<Entity, With<OnScreenKeyboardRoot>>,
) {
    kb_state.active_mode = None;
    for e in roots {
        commands.entity(e).despawn();
    }
}

pub fn sync_onscreen_keyboard(
    mut commands: Commands,
    state: Res<State<AppState>>,
    settings: Res<RaceSettings>,
    lan: Res<LanSession>,
    mut kb_state: ResMut<VirtualKeyboardState>,
    roots: Query<Entity, With<OnScreenKeyboardRoot>>,
    mut last_rendered: Local<(Option<VirtualKeyboardMode>, bool)>,
) {
    let mobile_kb_allowed = cfg!(target_os = "android") || settings.touch_controls;
    let desired_mode = if !mobile_kb_allowed {
        None
    } else {
        match state.get() {
            AppState::CharacterSelect if settings.name_editing => {
                Some(VirtualKeyboardMode::PlayerName)
            }
            AppState::LanLobby if settings.name_editing => {
                Some(VirtualKeyboardMode::PlayerName)
            }
            AppState::LanLobby if lan.ip_editing => Some(VirtualKeyboardMode::LanIp),
            _ => None,
        }
    };

    if desired_mode != kb_state.active_mode && desired_mode.is_some() {
        kb_state.shift = true;
    }
    kb_state.active_mode = desired_mode;

    let current_sig = (desired_mode, kb_state.shift);
    if *last_rendered == current_sig && (!roots.is_empty() || desired_mode.is_none()) {
        return;
    }
    *last_rendered = current_sig;

    for e in &roots {
        commands.entity(e).despawn();
    }

    let Some(mode) = desired_mode else {
        return;
    };

    let lang = settings.language;
    let preview_val = match mode {
        VirtualKeyboardMode::PlayerName => format!("{}|", settings.player_name),
        VirtualKeyboardMode::LanIp => format!("{}|", lan.manual_ip_input),
    };
    let title_str = match mode {
        VirtualKeyboardMode::PlayerName => tr(lang, "Driver Name", "Nama Pembalap"),
        VirtualKeyboardMode::LanIp => tr(lang, "Host IP Address", "Alamat IP Host"),
    };

    commands
        .spawn((
            OnScreenKeyboardRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(8.0),
                right: Val::Px(8.0),
                bottom: Val::Px(8.0),
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(BG_PANEL),
            BorderColor(BORDER_HAIRLINE),
            BorderRadius::all(Val::Px(12.0)),
            ZIndex(100),
        ))
        .with_children(|root| {
            // Top bar: label + live preview + Clear + Done
            root.spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Row,
                ..default()
            })
            .with_children(|bar| {
                bar.spawn((
                    Text::new(title_str),
                    TextFont {
                        font_size: 13.0,
                        ..default()
                    },
                    TextColor(TEXT_SECONDARY),
                ));
                bar.spawn((
                    Node {
                        flex_grow: 1.0,
                        min_height: Val::Px(32.0),
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor(BORDER_HAIRLINE),
                    BorderRadius::all(Val::Px(6.0)),
                ))
                .with_children(|box_node| {
                    box_node.spawn((
                        OnScreenKeyboardPreviewText,
                        Text::new(preview_val),
                        TextFont {
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(TEXT_PRIMARY),
                    ));
                });
                spawn_vkey(
                    bar,
                    tr(lang, "CLR", "HAPUS"),
                    VirtualKey::Clear,
                    66.0,
                    BG_CONTROL,
                );
                spawn_vkey(
                    bar,
                    tr(lang, "DONE", "SELESAI"),
                    VirtualKey::Done,
                    84.0,
                    SEMANTIC_GREEN,
                );
            });

            match mode {
                VirtualKeyboardMode::PlayerName => {
                    let shift = kb_state.shift;
                    let rows: [&[&str]; 3] = [
                        &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
                        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
                        &["A", "S", "D", "F", "G", "H", "J", "K", "L", "-"],
                    ];
                    for r in rows {
                        root.spawn(Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(4.0),
                            justify_content: JustifyContent::Center,
                            flex_direction: FlexDirection::Row,
                            ..default()
                        })
                        .with_children(|row| {
                            for lbl in r {
                                let ch = lbl.chars().next().unwrap_or('A');
                                let shown = if ch.is_ascii_alphabetic() {
                                    if shift {
                                        ch.to_ascii_uppercase().to_string()
                                    } else {
                                        ch.to_ascii_lowercase().to_string()
                                    }
                                } else {
                                    lbl.to_string()
                                };
                                spawn_vkey(row, &shown, VirtualKey::Char(ch), 0.0, BG_CONTROL);
                            }
                        });
                    }
                    // 4th row: Shift + Z..M + _ + Backspace
                    root.spawn(Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(4.0),
                        justify_content: JustifyContent::Center,
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_vkey(
                            row,
                            if shift { "CAPS*" } else { "caps" },
                            VirtualKey::Shift,
                            62.0,
                            if shift { ACCENT_RED } else { BG_CONTROL },
                        );
                        for ch in ['Z', 'X', 'C', 'V', 'B', 'N', 'M', '_'] {
                            let shown = if ch.is_ascii_alphabetic() {
                                if shift {
                                    ch.to_ascii_uppercase().to_string()
                                } else {
                                    ch.to_ascii_lowercase().to_string()
                                }
                            } else {
                                ch.to_string()
                            };
                            spawn_vkey(row, &shown, VirtualKey::Char(ch), 0.0, BG_CONTROL);
                        }
                        spawn_vkey(row, "DEL", VirtualKey::Backspace, 58.0, ACCENT_RED);
                    });
                    // Space + Done row
                    root.spawn(Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(6.0),
                        justify_content: JustifyContent::Center,
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_vkey(
                            row,
                            tr(lang, "SPACE", "SPASI"),
                            VirtualKey::Space,
                            0.0,
                            BG_CONTROL,
                        );
                        spawn_vkey(
                            row,
                            tr(lang, "OK", "OK"),
                            VirtualKey::Done,
                            110.0,
                            SEMANTIC_GREEN,
                        );
                    });
                }
                VirtualKeyboardMode::LanIp => {
                    let row1 = ['1', '2', '3', '4', '5', '.'];
                    let row2 = ['6', '7', '8', '9', '0', ':'];
                    for r in [row1, row2] {
                        root.spawn(Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(6.0),
                            justify_content: JustifyContent::Center,
                            flex_direction: FlexDirection::Row,
                            ..default()
                        })
                        .with_children(|row| {
                            for ch in r {
                                spawn_vkey(
                                    row,
                                    &ch.to_string(),
                                    VirtualKey::Char(ch),
                                    0.0,
                                    BG_CONTROL,
                                );
                            }
                        });
                    }
                    root.spawn(Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(6.0),
                        justify_content: JustifyContent::Center,
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_vkey(row, "DEL", VirtualKey::Backspace, 0.0, ACCENT_RED);
                        spawn_vkey(
                            row,
                            tr(lang, "OK", "OK"),
                            VirtualKey::Done,
                            0.0,
                            SEMANTIC_GREEN,
                        );
                    });
                }
            }
        });
}

fn spawn_vkey(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    key: VirtualKey,
    fixed_width: f32,
    bg: Color,
) {
    let mut node = Node {
        min_height: Val::Px(36.0),
        padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border: UiRect::all(Val::Px(1.0)),
        ..default()
    };
    if fixed_width > 0.0 {
        node.width = Val::Px(fixed_width);
    } else {
        node.flex_grow = 1.0;
        node.flex_basis = Val::Px(28.0);
    }
    parent
        .spawn((
            Button,
            key,
            node,
            BackgroundColor(bg),
            BorderColor(BORDER_HAIRLINE),
            BorderRadius::all(Val::Px(6.0)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(TEXT_PRIMARY),
            ));
        });
}

pub fn handle_onscreen_keyboard(
    interaction_q: Query<(&Interaction, &VirtualKey), (Changed<Interaction>, With<Button>)>,
    mut kb_state: ResMut<VirtualKeyboardState>,
    mut settings: ResMut<RaceSettings>,
    mut custom: ResMut<CustomHumanConfig>,
    controls: Res<ControlSettings>,
    mut lan: ResMut<LanSession>,
    mut preview_q: Query<&mut Text, With<OnScreenKeyboardPreviewText>>,
) {
    let Some(mode) = kb_state.active_mode else {
        return;
    };

    let mut changed = false;
    for (interaction, vkey) in &interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        changed = true;
        match mode {
            VirtualKeyboardMode::PlayerName => match vkey {
                VirtualKey::Shift => {
                    kb_state.shift = !kb_state.shift;
                }
                _ => {
                    if apply_key_to_name(&mut settings.player_name, *vkey, kb_state.shift) {
                        settings.name_editing = false;
                        custom.name = settings.player_name.clone();
                        save_profile(&settings, &custom, &controls);
                    }
                }
            },
            VirtualKeyboardMode::LanIp => {
                if apply_key_to_ip(&mut lan.manual_ip_input, *vkey) {
                    lan.ip_editing = false;
                }
            }
        }
    }

    if changed {
        if let Ok(mut t) = preview_q.single_mut() {
            **t = match mode {
                VirtualKeyboardMode::PlayerName => format!("{}|", settings.player_name),
                VirtualKeyboardMode::LanIp => format!("{}|", lan.manual_ip_input),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_keyboard_edits_name_and_ip_cleanly() {
        let mut name = String::from("Ab");
        assert!(!apply_key_to_name(&mut name, VirtualKey::Char('c'), false));
        assert!(!apply_key_to_name(&mut name, VirtualKey::Space, false));
        assert!(!apply_key_to_name(&mut name, VirtualKey::Char('d'), true));
        assert_eq!(name, "Abc D");
        assert!(!apply_key_to_name(&mut name, VirtualKey::Backspace, false));
        assert_eq!(name, "Abc ");
        assert!(apply_key_to_name(&mut name, VirtualKey::Done, false));
        assert_eq!(name, "Abc");

        let mut empty = String::from("   ");
        assert!(apply_key_to_name(&mut empty, VirtualKey::Done, false));
        assert_eq!(empty, "Driver");

        let mut ip = String::new();
        apply_key_to_ip(&mut ip, VirtualKey::Char('1'));
        apply_key_to_ip(&mut ip, VirtualKey::Char('9'));
        apply_key_to_ip(&mut ip, VirtualKey::Char('a')); // ignored
        apply_key_to_ip(&mut ip, VirtualKey::Char('.'));
        assert_eq!(ip, "19.");
    }
}
