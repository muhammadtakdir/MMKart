use bevy::prelude::*;

use crate::character::custom::CustomHumanConfig;
use crate::config::save_profile;
use crate::network::LanSession;
use crate::state::{AppState, CharacterId, MenuEntity, RaceSettings, TrackId};
use crate::ui::{
    spawn_compact_button, spawn_section_title, spawn_styled_button, ButtonTone, BG_CARD, BG_PANEL,
    BORDER_HAIRLINE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};

#[derive(Component)]
pub enum MainMenuBtn {
    QuickRace,
    CharacterSelect,
    Customizer,
    LanLobby,
    ToggleTouch,
    ToggleCockpitDefault,
    Quit,
}

#[derive(Component)]
pub struct TouchToggleLabel;

#[derive(Component)]
pub struct ViewToggleLabel;

#[derive(Component)]
pub enum CharSelectBtn {
    PickCharacter(CharacterId),
    PickTrack(TrackId),
    SetLaps(u8),
    StartRace,
    Back,
}

#[derive(Component)]
pub struct CharSummaryText;

pub fn setup_main_menu(
    mut commands: Commands,
    settings: Res<RaceSettings>,
    mut lan: ResMut<LanSession>,
) {
    lan.leave_room();

    commands
        .spawn((
            MenuEntity,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(24.0)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Stretch,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(396.0),
                    padding: UiRect::all(Val::Px(24.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor(BORDER_HAIRLINE),
                BorderRadius::all(Val::Px(12.0)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("MMKart"),
                    TextFont {
                        font_size: 32.0,
                        ..default()
                    },
                    TextColor(TEXT_PRIMARY),
                ));
                panel.spawn((
                    Text::new("Cross-platform arcade kart racing in Rust"),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(TEXT_SECONDARY),
                    Node {
                        margin: UiRect::bottom(Val::Px(8.0)),
                        ..default()
                    },
                ));

                // Active setup card
                panel
                    .spawn((
                        Node {
                            padding: UiRect::all(Val::Px(12.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor(BORDER_HAIRLINE),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            Text::new(format!(
                                "Driver: {}   |   Track: {}",
                                settings.selected_character.label(),
                                settings.selected_track.label()
                            )),
                            TextFont {
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(TEXT_PRIMARY),
                        ));
                        card.spawn((
                            Text::new(format!(
                                "Default camera: {}   |   {} laps",
                                settings.camera_mode.label(),
                                settings.total_laps
                            )),
                            TextFont {
                                font_size: 12.0,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                        ));
                    });

                spawn_section_title(panel, "Play");
                spawn_styled_button(panel, "Quick Race", ButtonTone::Primary, MainMenuBtn::QuickRace);
                spawn_styled_button(
                    panel,
                    "Select Racer & Track",
                    ButtonTone::Secondary,
                    MainMenuBtn::CharacterSelect,
                );
                spawn_styled_button(
                    panel,
                    "Customize Human & Face Photo",
                    ButtonTone::Secondary,
                    MainMenuBtn::Customizer,
                );
                spawn_styled_button(
                    panel,
                    "LAN Multiplayer",
                    ButtonTone::Secondary,
                    MainMenuBtn::LanLobby,
                );

                spawn_section_title(panel, "Preferences");
                spawn_styled_button(
                    panel,
                    &format!("Camera: {}", settings.camera_mode.label()),
                    ButtonTone::Secondary,
                    MainMenuBtn::ToggleCockpitDefault,
                );

                spawn_styled_button(
                    panel,
                    if settings.touch_controls {
                        "Touch Controls: On"
                    } else {
                        "Touch Controls: Off"
                    },
                    ButtonTone::Secondary,
                    MainMenuBtn::ToggleTouch,
                );

                #[cfg(not(target_os = "android"))]
                {
                    panel.spawn((Node { flex_grow: 1.0, ..default() },));
                    spawn_styled_button(panel, "Exit", ButtonTone::Secondary, MainMenuBtn::Quit);
                }

                panel.spawn((
                    Text::new("Drive: WASD / Arrows  |  Drift: Shift  |  Cockpit View: V"),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));
            });
        });
}

pub fn handle_main_menu_actions(
    mut interaction_q: Query<(&Interaction, &MainMenuBtn, &Children), (Changed<Interaction>, With<Button>)>,
    mut text_q: Query<&mut Text>,
    mut settings: ResMut<RaceSettings>,
    custom: Res<CustomHumanConfig>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction, btn, children) in &mut interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            MainMenuBtn::QuickRace => {
                settings.is_lan_race = false;
                next_state.set(AppState::Racing);
            }
            MainMenuBtn::CharacterSelect => {
                next_state.set(AppState::CharacterSelect);
            }
            MainMenuBtn::Customizer => {
                settings.selected_character = CharacterId::CustomHuman;
                next_state.set(AppState::Customizer);
            }
            MainMenuBtn::LanLobby => {
                next_state.set(AppState::LanLobby);
            }
            MainMenuBtn::ToggleCockpitDefault => {
                settings.camera_mode = settings.camera_mode.toggle();
                for child in children.iter() {
                    if let Ok(mut t) = text_q.get_mut(child) {
                        **t = format!("Camera: {}", settings.camera_mode.label());
                    }
                }
            }
            MainMenuBtn::ToggleTouch => {
                settings.touch_controls = !settings.touch_controls;
                save_profile(&settings, &custom);
                for child in children.iter() {
                    if let Ok(mut t) = text_q.get_mut(child) {
                        **t = if settings.touch_controls {
                            "Touch Controls: On".to_string()
                        } else {
                            "Touch Controls: Off".to_string()
                        };
                    }
                }
            }
            MainMenuBtn::Quit => {
                exit.write(AppExit::Success);
            }
        }
    }
}

pub fn setup_character_select(mut commands: Commands, settings: Res<RaceSettings>) {
    commands
        .spawn((
            MenuEntity,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(24.0)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Stretch,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(440.0),
                    padding: UiRect::all(Val::Px(24.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor(BORDER_HAIRLINE),
                BorderRadius::all(Val::Px(12.0)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("Racer & Track"),
                    TextFont {
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(TEXT_PRIMARY),
                ));

                spawn_section_title(panel, "Select Character");
                for &cid in CharacterId::all() {
                    let tone = if settings.selected_character == cid {
                        ButtonTone::Active
                    } else {
                        ButtonTone::Secondary
                    };
                    spawn_styled_button(
                        panel,
                        cid.label(),
                        tone,
                        CharSelectBtn::PickCharacter(cid),
                    );
                }

                panel.spawn((
                    CharSummaryText,
                    Text::new(settings.selected_character.tagline()),
                    TextFont {
                        font_size: 13.0,
                        ..default()
                    },
                    TextColor(TEXT_SECONDARY),
                ));

                spawn_section_title(panel, "Select Track");
                panel
                    .spawn(Node {
                        column_gap: Val::Px(8.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        for &tid in TrackId::all() {
                            let tone = if settings.selected_track == tid {
                                ButtonTone::Active
                            } else {
                                ButtonTone::Secondary
                            };
                            spawn_compact_button(
                                row,
                                tid.label(),
                                tone,
                                CharSelectBtn::PickTrack(tid),
                            );
                        }
                    });

                spawn_section_title(panel, "Laps");
                panel
                    .spawn(Node {
                        column_gap: Val::Px(8.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        for laps in [2u8, 3, 5] {
                            let tone = if settings.total_laps == laps {
                                ButtonTone::Active
                            } else {
                                ButtonTone::Secondary
                            };
                            spawn_compact_button(
                                row,
                                &format!("{laps} Laps"),
                                tone,
                                CharSelectBtn::SetLaps(laps),
                            );
                        }
                    });

                panel.spawn((Node { flex_grow: 1.0, ..default() },));

                spawn_styled_button(panel, "Start Race", ButtonTone::Primary, CharSelectBtn::StartRace);
                spawn_styled_button(panel, "Back", ButtonTone::Secondary, CharSelectBtn::Back);
            });
        });
}

pub fn handle_character_select_actions(
    mut interaction_q: Query<(&Interaction, &CharSelectBtn), (Changed<Interaction>, With<Button>)>,
    mut settings: ResMut<RaceSettings>,
    custom: Res<CustomHumanConfig>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, btn) in &mut interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            CharSelectBtn::PickCharacter(cid) => {
                settings.selected_character = *cid;
                save_profile(&settings, &custom);
            }
            CharSelectBtn::PickTrack(tid) => {
                settings.selected_track = *tid;
                save_profile(&settings, &custom);
            }
            CharSelectBtn::SetLaps(laps) => {
                settings.total_laps = *laps;
            }
            CharSelectBtn::StartRace => {
                settings.is_lan_race = false;
                next_state.set(AppState::Racing);
            }
            CharSelectBtn::Back => {
                next_state.set(AppState::MainMenu);
            }
        }
    }
}

pub fn update_character_select_labels(
    settings: Res<RaceSettings>,
    mut btn_q: Query<(&CharSelectBtn, &mut ButtonTone, &mut BackgroundColor), With<Button>>,
    mut summary_q: Query<&mut Text, With<CharSummaryText>>,
) {
    if !settings.is_changed() {
        return;
    }
    for (btn, mut tone, mut bg) in &mut btn_q {
        let active = match btn {
            CharSelectBtn::PickCharacter(c) => *c == settings.selected_character,
            CharSelectBtn::PickTrack(t) => *t == settings.selected_track,
            CharSelectBtn::SetLaps(l) => *l == settings.total_laps,
            _ => continue,
        };
        *tone = if active {
            ButtonTone::Active
        } else {
            ButtonTone::Secondary
        };
        *bg = BackgroundColor(if active {
            crate::ui::ACCENT_RED
        } else {
            crate::ui::BG_CONTROL
        });
    }

    if let Ok(mut text) = summary_q.single_mut() {
        **text = format!(
            "{} — {}",
            settings.selected_character.tagline(),
            settings.selected_track.subtitle()
        );
    }
}
