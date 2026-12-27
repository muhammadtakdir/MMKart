use bevy::prelude::*;

use crate::i18n::{camera_label, item_label, tr};
use crate::kart::{Kart, LocalPlayerKart, RaceClock, TouchInputState};
use crate::network::LanSession;
use crate::state::{AppState, MenuEntity, RaceEntity, RaceResults, RaceSettings};
use crate::ui::{
    spawn_compact_button, ButtonTone, ACCENT_RED, BG_CARD, BG_CONTROL, BG_PANEL, BORDER_HAIRLINE,
    SEMANTIC_AMBER, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct HudPosText;

#[derive(Component)]
pub struct HudLapText;

#[derive(Component)]
pub struct HudTimeText;

#[derive(Component)]
pub struct HudSpeedText;

#[derive(Component)]
pub struct HudCountdownText;

#[derive(Component)]
pub struct HudCameraLabel;

#[derive(Component)]
pub struct HudItemText;

#[derive(Component)]
pub struct HudDriftFill;

#[derive(Component)]
pub enum HudBtn {
    ToggleCamera,
    ExitToMenu,
}

#[derive(Component, Debug, Clone, Copy)]
pub enum TouchControlBtn {
    Left,
    Right,
    Gas,
    Brake,
    Drift,
    Item,
}

#[derive(Component)]
pub enum FinishBtn {
    RaceAgain,
    MainMenu,
}

pub fn setup_hud(mut commands: Commands, settings: Res<RaceSettings>) {
    let lang = settings.language;

    commands
        .spawn((
            RaceEntity,
            HudRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
        ))
        .with_children(|root| {
            // Top bar
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                ..default()
            })
            .with_children(|top| {
                // Top-left: Position, Lap, Timer
                top.spawn((
                    Node {
                        padding: UiRect::all(Val::Px(14.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BG_PANEL),
                    BorderColor(BORDER_HAIRLINE),
                    BorderRadius::all(Val::Px(10.0)),
                ))
                .with_children(|card| {
                    card.spawn((
                        HudPosText,
                        Text::new("POS 1 / 6"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(TEXT_PRIMARY),
                    ));
                    card.spawn((
                        HudLapText,
                        Text::new(format!("{} 1 / {}", tr(lang, "Lap", "Putaran"), settings.total_laps)),
                        TextFont {
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(TEXT_SECONDARY),
                    ));
                    card.spawn((
                        HudTimeText,
                        Text::new("00:00.00"),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(TEXT_MUTED),
                    ));
                });

                // Top-center: Countdown & Camera badge
                top.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|center| {
                    center
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(BG_PANEL),
                            BorderColor(BORDER_HAIRLINE),
                            BorderRadius::all(Val::Px(8.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                HudCameraLabel,
                                Text::new(camera_label(lang, settings.camera_mode)),
                                TextFont {
                                    font_size: 13.0,
                                    ..default()
                                },
                                TextColor(TEXT_SECONDARY),
                            ));
                        });

                    center.spawn((
                        HudCountdownText,
                        Text::new("3"),
                        TextFont {
                            font_size: 54.0,
                            ..default()
                        },
                        TextColor(ACCENT_RED),
                    ));
                });

                // Top-right: Item box + View toggle + Menu
                top.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|right| {
                    right
                        .spawn((
                            Node {
                                min_width: Val::Px(132.0),
                                padding: UiRect::all(Val::Px(12.0)),
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(BG_PANEL),
                            BorderColor(BORDER_HAIRLINE),
                            BorderRadius::all(Val::Px(10.0)),
                        ))
                        .with_children(|box_node| {
                            box_node.spawn((
                                HudItemText,
                                Text::new(tr(lang, "NO ITEM", "KOSONG")),
                                TextFont {
                                    font_size: 15.0,
                                    ..default()
                                },
                                TextColor(SEMANTIC_AMBER),
                            ));
                        });

                    right
                        .spawn(Node {
                            column_gap: Val::Px(8.0),
                            flex_direction: FlexDirection::Row,
                            ..default()
                        })
                        .with_children(|btns| {
                            spawn_compact_button(
                                btns,
                                tr(lang, "View [V]", "Kamera [V]"),
                                ButtonTone::Secondary,
                                HudBtn::ToggleCamera,
                            );
                            spawn_compact_button(
                                btns,
                                "Menu",
                                ButtonTone::Secondary,
                                HudBtn::ExitToMenu,
                            );
                        });
                });
            });

            // Bottom area: Touch controls OR desktop telemetry + hints
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|bottom| {
                if settings.touch_controls {
                    bottom
                        .spawn(Node {
                            column_gap: Val::Px(10.0),
                            flex_direction: FlexDirection::Row,
                            ..default()
                        })
                        .with_children(|pad| {
                            spawn_touch_pad(pad, tr(lang, "LEFT", "KIRI"), TouchControlBtn::Left, false);
                            spawn_touch_pad(pad, tr(lang, "RIGHT", "KANAN"), TouchControlBtn::Right, false);
                        });
                } else {
                    bottom
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(BG_PANEL),
                            BorderColor(BORDER_HAIRLINE),
                            BorderRadius::all(Val::Px(8.0)),
                        ))
                        .with_children(|hint| {
                            hint.spawn((
                                Text::new(tr(
                                    lang,
                                    "WASD Drive  |  Shift Drift  |  E Item  |  V Cockpit  |  B Rear",
                                    "WASD Jalan  |  Shift Drift  |  E Item  |  V Kokpit  |  B Belakang",
                                )),
                                TextFont {
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(TEXT_MUTED),
                            ));
                        });
                }

                bottom
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexEnd,
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|right_bottom| {
                        // Speed + drift bar card
                        right_bottom
                            .spawn((
                                Node {
                                    width: Val::Px(180.0),
                                    padding: UiRect::all(Val::Px(12.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(6.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(BG_PANEL),
                                BorderColor(BORDER_HAIRLINE),
                                BorderRadius::all(Val::Px(10.0)),
                            ))
                            .with_children(|speed_card| {
                                speed_card.spawn((
                                    HudSpeedText,
                                    Text::new("0 KM/H"),
                                    TextFont {
                                        font_size: 22.0,
                                        ..default()
                                    },
                                    TextColor(TEXT_PRIMARY),
                                ));
                                speed_card
                                    .spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Px(6.0),
                                            ..default()
                                        },
                                        BackgroundColor(BG_CARD),
                                        BorderRadius::all(Val::Px(3.0)),
                                    ))
                                    .with_children(|bar| {
                                        bar.spawn((
                                            HudDriftFill,
                                            Node {
                                                width: Val::Percent(0.0),
                                                height: Val::Percent(100.0),
                                                ..default()
                                            },
                                            BackgroundColor(SEMANTIC_AMBER),
                                            BorderRadius::all(Val::Px(3.0)),
                                        ));
                                    });
                            });

                        if settings.touch_controls {
                            right_bottom
                                .spawn(Node {
                                    column_gap: Val::Px(8.0),
                                    flex_direction: FlexDirection::Row,
                                    ..default()
                                })
                                .with_children(|pad| {
                                    spawn_touch_pad(pad, "ITEM", TouchControlBtn::Item, false);
                                    spawn_touch_pad(pad, "DRIFT", TouchControlBtn::Drift, false);
                                    spawn_touch_pad(pad, tr(lang, "BRAKE", "REM"), TouchControlBtn::Brake, false);
                                    spawn_touch_pad(pad, "GAS", TouchControlBtn::Gas, true);
                                });
                        }
                    });
            });
        });
}

fn spawn_touch_pad(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    btn: TouchControlBtn,
    primary: bool,
) {
    parent
        .spawn((
            Button,
            if primary {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            btn,
            Node {
                min_width: Val::Px(68.0),
                min_height: Val::Px(54.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(if primary { ACCENT_RED } else { BG_CONTROL }),
            BorderColor(BORDER_HAIRLINE),
            BorderRadius::all(Val::Px(10.0)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(TEXT_PRIMARY),
            ));
        });
}

pub fn cleanup_hud(mut commands: Commands, query: Query<Entity, With<HudRoot>>) {
    for e in &query {
        commands.entity(e).despawn();
    }
}

pub fn update_hud(
    settings: Res<RaceSettings>,
    race_clock: Res<RaceClock>,
    local_q: Query<&Kart, With<LocalPlayerKart>>,
    mut pos_q: Query<&mut Text, With<HudPosText>>,
    mut lap_q: Query<&mut Text, (With<HudLapText>, Without<HudPosText>)>,
    mut time_q: Query<&mut Text, (With<HudTimeText>, Without<HudPosText>, Without<HudLapText>)>,
    mut speed_q: Query<
        &mut Text,
        (
            With<HudSpeedText>,
            Without<HudPosText>,
            Without<HudLapText>,
            Without<HudTimeText>,
        ),
    >,
    mut cd_q: Query<
        &mut Text,
        (
            With<HudCountdownText>,
            Without<HudPosText>,
            Without<HudLapText>,
            Without<HudTimeText>,
            Without<HudSpeedText>,
        ),
    >,
    mut cam_q: Query<
        &mut Text,
        (
            With<HudCameraLabel>,
            Without<HudPosText>,
            Without<HudLapText>,
            Without<HudTimeText>,
            Without<HudSpeedText>,
            Without<HudCountdownText>,
        ),
    >,
    mut item_q: Query<
        &mut Text,
        (
            With<HudItemText>,
            Without<HudPosText>,
            Without<HudLapText>,
            Without<HudTimeText>,
            Without<HudSpeedText>,
            Without<HudCountdownText>,
            Without<HudCameraLabel>,
        ),
    >,
    mut drift_q: Query<&mut Node, With<HudDriftFill>>,
) {
    let Ok(kart) = local_q.single() else {
        return;
    };

    let pos = race_clock
        .standings
        .iter()
        .find(|s| s.is_local)
        .map(|s| s.position)
        .unwrap_or(1);
    let total = race_clock.standings.len().max(1);

    let lang = settings.language;

    if let Ok(mut t) = pos_q.single_mut() {
        **t = format!("POS {} / {}", pos, total);
    }
    if let Ok(mut t) = lap_q.single_mut() {
        **t = format!(
            "{} {} / {}",
            tr(lang, "Lap", "Putaran"),
            kart.lap.min(settings.total_laps),
            settings.total_laps
        );
    }
    if let Ok(mut t) = time_q.single_mut() {
        let mins = (race_clock.race_time / 60.0).floor() as u32;
        let secs = race_clock.race_time % 60.0;
        **t = format!("{mins:02}:{secs:05.2}");
    }
    if let Ok(mut t) = speed_q.single_mut() {
        let kmh = (kart.speed.abs() * 3.2).round() as i32;
        **t = format!("{kmh} KM/H");
    }
    if let Ok(mut t) = cd_q.single_mut() {
        if !race_clock.started {
            let n = race_clock.countdown.ceil() as i32;
            **t = if n > 0 {
                format!("{n}")
            } else {
                tr(lang, "GO", "GAS!").into()
            };
        } else if race_clock.race_time < 0.85 {
            **t = tr(lang, "GO", "GAS!").to_string();
        } else {
            **t = String::new();
        }
    }
    if let Ok(mut t) = cam_q.single_mut() {
        **t = camera_label(lang, settings.camera_mode).to_string();
    }
    if let Ok(mut t) = item_q.single_mut() {
        **t = kart
            .held_item
            .map(|i| item_label(lang, i).to_string())
            .unwrap_or_else(|| tr(lang, "NO ITEM", "KOSONG").to_string());
    }
    if let Ok(mut node) = drift_q.single_mut() {
        let pct = if kart.boost_timer > 0.0 {
            100.0
        } else {
            (kart.drift_charge / 1.5 * 100.0).clamp(0.0, 100.0)
        };
        node.width = Val::Percent(pct);
    }
}

pub fn handle_hud_buttons(
    keys: Res<ButtonInput<KeyCode>>,
    interaction_q: Query<(&Interaction, &HudBtn), (Changed<Interaction>, With<Button>)>,
    mut settings: ResMut<RaceSettings>,
    mut lan: ResMut<LanSession>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        lan.leave_room();
        next_state.set(AppState::MainMenu);
        return;
    }

    for (interaction, btn) in &interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            HudBtn::ToggleCamera => {
                settings.camera_mode = settings.camera_mode.toggle();
            }
            HudBtn::ExitToMenu => {
                lan.leave_room();
                next_state.set(AppState::MainMenu);
            }
        }
    }
}

pub fn update_touch_controls(
    mut touch: ResMut<TouchInputState>,
    touch_btns: Query<(&Interaction, &TouchControlBtn), With<Button>>,
) {
    touch.left = false;
    touch.right = false;
    touch.gas = false;
    touch.brake = false;
    touch.drift = false;

    for (interaction, btn) in &touch_btns {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            TouchControlBtn::Left => touch.left = true,
            TouchControlBtn::Right => touch.right = true,
            TouchControlBtn::Gas => touch.gas = true,
            TouchControlBtn::Brake => touch.brake = true,
            TouchControlBtn::Drift => touch.drift = true,
            TouchControlBtn::Item => touch.use_item_pressed = true,
        }
    }
}

pub fn setup_finish_overlay(
    mut commands: Commands,
    results: Res<RaceResults>,
    settings: Res<RaceSettings>,
) {
    let lang = settings.language;

    commands
        .spawn((
            MenuEntity,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.72)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(500.0),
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
            .with_children(|card| {
                card.spawn((
                    Text::new(format!("{} - {}", tr(lang, "Finish", "Finis"), results.track.label())),
                    TextFont {
                        font_size: 26.0,
                        ..default()
                    },
                    TextColor(TEXT_PRIMARY),
                ));

                for entry in &results.entries {
                    let time_str = entry
                        .total_time
                        .map(|t| {
                            let m = (t / 60.0).floor() as u32;
                            let s = t % 60.0;
                            format!("{m:02}:{s:05.2}")
                        })
                        .unwrap_or_else(|| tr(lang, "Racing", "Masih Balap").to_string());

                    let bg = if entry.is_local {
                        Color::srgba(0.88, 0.23, 0.21, 0.20)
                    } else {
                        BG_CARD
                    };

                    card.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                            justify_content: JustifyContent::SpaceBetween,
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(bg),
                        BorderColor(BORDER_HAIRLINE),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Text::new(format!(
                                "#{}  {} ({})",
                                entry.position,
                                entry.name,
                                entry.character.label()
                            )),
                            TextFont {
                                font_size: 14.0,
                                ..default()
                            },
                            TextColor(TEXT_PRIMARY),
                        ));
                        row.spawn((
                            Text::new(time_str),
                            TextFont {
                                font_size: 14.0,
                                ..default()
                            },
                            TextColor(TEXT_SECONDARY),
                        ));
                    });
                }

                card.spawn(Node {
                    column_gap: Val::Px(10.0),
                    margin: UiRect::top(Val::Px(8.0)),
                    flex_direction: FlexDirection::Row,
                    ..default()
                })
                .with_children(|btns| {
                    spawn_compact_button(
                        btns,
                        tr(lang, "Race Again", "Balapan Lagi"),
                        ButtonTone::Primary,
                        FinishBtn::RaceAgain,
                    );
                    spawn_compact_button(
                        btns,
                        tr(lang, "Main Menu", "Menu Utama"),
                        ButtonTone::Secondary,
                        FinishBtn::MainMenu,
                    );
                });
            });
        });
}

pub fn handle_finish_actions(
    interaction_q: Query<(&Interaction, &FinishBtn), (Changed<Interaction>, With<Button>)>,
    mut lan: ResMut<LanSession>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, btn) in &interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            FinishBtn::RaceAgain => {
                next_state.set(AppState::LoadingTrack);
            }
            FinishBtn::MainMenu => {
                lan.leave_room();
                next_state.set(AppState::MainMenu);
            }
        }
    }
}
