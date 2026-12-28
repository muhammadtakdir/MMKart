use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::character::custom::CustomHumanConfig;
use crate::config::save_profile;
use crate::controls::ControlSettings;
use crate::i18n::{camera_label, item_label, tr, weather_label};
use crate::kart::{Kart, LocalPlayerKart, RaceClock, TouchInputState};
use crate::network::LanSession;
use crate::state::{ActiveWeather, AppState, MenuEntity, RaceEntity, RaceResults, RaceSettings};
use crate::ui::{
    spawn_compact_button, ButtonTone, ACCENT_RED, BG_CARD, BG_CONTROL, BG_PANEL, BORDER_HAIRLINE,
    SEMANTIC_AMBER, SEMANTIC_GREEN, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};

#[derive(Resource, Default)]
pub struct TouchWheelTexture(pub Handle<Image>);

pub fn init_touch_wheel_texture(
    mut images: ResMut<Assets<Image>>,
    mut store: ResMut<TouchWheelTexture>,
) {
    let size = 160u32;
    let cx = size as f32 * 0.5;
    let cy = size as f32 * 0.5;
    let mut data = vec![0u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let r = (dx * dx + dy * dy).sqrt();
            let idx = ((y * size + x) * 4) as usize;

            let in_rim = (52.0..=74.0).contains(&r);
            let in_hub = r <= 20.0;
            let in_left_spoke = (-54.0..=-16.0).contains(&dx) && dy.abs() <= 7.5;
            let in_right_spoke = (16.0..=54.0).contains(&dx) && dy.abs() <= 7.5;
            let in_bot_spoke = dx.abs() <= 7.5 && (16.0..=54.0).contains(&dy);

            if in_rim {
                // Red racing top-center stripe
                if dy < -48.0 && dx.abs() <= 9.0 {
                    data[idx] = 235;
                    data[idx + 1] = 52;
                    data[idx + 2] = 48;
                    data[idx + 3] = 245;
                } else if r < 55.0 || r > 71.0 {
                    data[idx] = 95;
                    data[idx + 1] = 104;
                    data[idx + 2] = 118;
                    data[idx + 3] = 240;
                } else {
                    data[idx] = 28;
                    data[idx + 1] = 32;
                    data[idx + 2] = 40;
                    data[idx + 3] = 240;
                }
            } else if in_hub {
                if r <= 12.0 {
                    data[idx] = 224;
                    data[idx + 1] = 58;
                    data[idx + 2] = 54;
                    data[idx + 3] = 245;
                } else {
                    data[idx] = 74;
                    data[idx + 1] = 82;
                    data[idx + 2] = 96;
                    data[idx + 3] = 245;
                }
            } else if in_left_spoke || in_right_spoke || in_bot_spoke {
                data[idx] = 110;
                data[idx + 1] = 118;
                data[idx + 2] = 132;
                data[idx + 3] = 235;
            }
        }
    }

    store.0 = images.add(Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    ));
}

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
pub struct HudWeatherText;

#[derive(Component)]
pub struct HudItemText;

#[derive(Component)]
pub struct HudDriftFill;

#[derive(Component)]
pub struct TouchSteeringWheelVisual;

#[derive(Component, Clone, Copy)]
pub struct TouchPadStyle {
    pub normal: Color,
    pub pressed: Color,
}

#[derive(Component)]
pub enum HudBtn {
    ToggleCamera,
    ToggleTouchSide,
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

pub fn setup_hud(
    mut commands: Commands,
    settings: Res<RaceSettings>,
    weather: Res<ActiveWeather>,
    wheel_tex: Res<TouchWheelTexture>,
) {
    spawn_hud_ui(&mut commands, &settings, &weather, &wheel_tex);
}

fn spawn_hud_ui(
    commands: &mut Commands,
    settings: &RaceSettings,
    weather: &ActiveWeather,
    wheel_tex: &TouchWheelTexture,
) {
    let lang = settings.language;

    commands
        .spawn((
            RaceEntity,
            HudRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(16.0)),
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
                        padding: UiRect::all(Val::Px(12.0)),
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
                            font_size: 22.0,
                            ..default()
                        },
                        TextColor(TEXT_PRIMARY),
                    ));
                    card.spawn((
                        HudLapText,
                        Text::new(format!("{} 1 / {}", tr(lang, "Lap", "Putaran"), settings.total_laps)),
                        TextFont {
                            font_size: 14.5,
                            ..default()
                        },
                        TextColor(TEXT_SECONDARY),
                    ));
                    card.spawn((
                        HudTimeText,
                        Text::new("00:00.00"),
                        TextFont {
                            font_size: 13.5,
                            ..default()
                        },
                        TextColor(TEXT_MUTED),
                    ));
                });

                // Top-center: Camera + Weather badges & Countdown
                top.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|center| {
                    center
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(8.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|badges| {
                            badges
                                .spawn((
                                    Node {
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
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
                                            font_size: 12.5,
                                            ..default()
                                        },
                                        TextColor(TEXT_SECONDARY),
                                    ));
                                });

                            badges
                                .spawn((
                                    Node {
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(BG_PANEL),
                                    BorderColor(BORDER_HAIRLINE),
                                    BorderRadius::all(Val::Px(8.0)),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        HudWeatherText,
                                        Text::new(format!(
                                            "{}: {}",
                                            tr(lang, "Weather", "Cuaca"),
                                            weather_label(lang, weather.0)
                                        )),
                                        TextFont {
                                            font_size: 12.5,
                                            ..default()
                                        },
                                        TextColor(Color::srgb(0.55, 0.85, 0.98)),
                                    ));
                                });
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

                // Top-right: Item box + View toggle + Wheel side toggle (mobile) + Menu
                top.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|right| {
                    right
                        .spawn((
                            Node {
                                min_width: Val::Px(132.0),
                                padding: UiRect::all(Val::Px(10.0)),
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
                                    font_size: 14.5,
                                    ..default()
                                },
                                TextColor(SEMANTIC_AMBER),
                            ));
                        });

                    right
                        .spawn(Node {
                            column_gap: Val::Px(6.0),
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            justify_content: JustifyContent::FlexEnd,
                            ..default()
                        })
                        .with_children(|btns| {
                            spawn_compact_button(
                                btns,
                                tr(lang, "View [V]", "Kamera [V]"),
                                ButtonTone::Secondary,
                                HudBtn::ToggleCamera,
                            );
                            if settings.touch_controls {
                                spawn_compact_button(
                                    btns,
                                    if settings.touch_steer_right {
                                        tr(lang, "Wheel: R", "Setir: Kanan")
                                    } else {
                                        tr(lang, "Wheel: L", "Setir: Kiri")
                                    },
                                    ButtonTone::Secondary,
                                    HudBtn::ToggleTouchSide,
                                );
                            }
                            spawn_compact_button(
                                btns,
                                "Menu",
                                ButtonTone::Secondary,
                                HudBtn::ExitToMenu,
                            );
                        });
                });
            });

            // Bottom area: Mobile steering wheel + gas/brake pedals OR desktop hints + telemetry
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|bottom| {
                if settings.touch_controls {
                    if settings.touch_steer_right {
                        spawn_pedals_cluster(bottom, lang);
                        spawn_speed_card(bottom);
                        spawn_steering_wheel_widget(bottom, &wheel_tex.0);
                    } else {
                        spawn_steering_wheel_widget(bottom, &wheel_tex.0);
                        spawn_speed_card(bottom);
                        spawn_pedals_cluster(bottom, lang);
                    }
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
                    spawn_speed_card(bottom);
                }
            });
        });
}

fn spawn_speed_card(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                width: Val::Px(170.0),
                padding: UiRect::all(Val::Px(10.0)),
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
                    font_size: 20.0,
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
}

fn spawn_steering_wheel_widget(parent: &mut ChildSpawnerCommands, wheel_tex: &Handle<Image>) {
    parent
        .spawn((
            Node {
                width: Val::Px(156.0),
                height: Val::Px(156.0),
                position_type: PositionType::Relative,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|box_node| {
            box_node.spawn((
                TouchSteeringWheelVisual,
                ImageNode::new(wheel_tex.clone()),
                Node {
                    width: Val::Px(152.0),
                    height: Val::Px(152.0),
                    ..default()
                },
            ));

            // Invisible left & right touch halves overlaid on top of the steering wheel
            box_node
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Stretch,
                    ..default()
                })
                .with_children(|halves| {
                    for (label, btn) in [("<", TouchControlBtn::Left), (">", TouchControlBtn::Right)] {
                        halves
                            .spawn((
                                Button,
                                btn,
                                TouchPadStyle {
                                    normal: Color::NONE,
                                    pressed: Color::srgba(1.0, 1.0, 1.0, 0.16),
                                },
                                Node {
                                    width: Val::Percent(50.0),
                                    height: Val::Percent(100.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::FlexEnd,
                                    padding: UiRect::bottom(Val::Px(6.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::NONE),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(label),
                                    TextFont {
                                        font_size: 16.0,
                                        ..default()
                                    },
                                    TextColor(Color::srgba(0.95, 0.96, 0.98, 0.85)),
                                ));
                            });
                    }
                });
        });
}

fn spawn_pedals_cluster(parent: &mut ChildSpawnerCommands, lang: crate::state::Language) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|col| {
            col.spawn(Node {
                column_gap: Val::Px(8.0),
                flex_direction: FlexDirection::Row,
                ..default()
            })
            .with_children(|row| {
                spawn_touch_pad(row, "ITEM", TouchControlBtn::Item, 74.0, 44.0, BG_CONTROL);
                spawn_touch_pad(row, "DRIFT", TouchControlBtn::Drift, 74.0, 44.0, BG_CONTROL);
            });

            col.spawn(Node {
                column_gap: Val::Px(10.0),
                flex_direction: FlexDirection::Row,
                ..default()
            })
            .with_children(|pedals| {
                spawn_touch_pad(
                    pedals,
                    tr(lang, "BRAKE", "REM"),
                    TouchControlBtn::Brake,
                    72.0,
                    82.0,
                    Color::srgba(0.78, 0.20, 0.18, 0.92),
                );
                spawn_touch_pad(
                    pedals,
                    "GAS",
                    TouchControlBtn::Gas,
                    72.0,
                    92.0,
                    Color::srgba(0.14, 0.62, 0.30, 0.94),
                );
            });
        });
}

fn spawn_touch_pad(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    btn: TouchControlBtn,
    width: f32,
    height: f32,
    bg_color: Color,
) {
    let pressed_color = Color::srgba(
        (bg_color.to_srgba().red + 0.14).min(1.0),
        (bg_color.to_srgba().green + 0.14).min(1.0),
        (bg_color.to_srgba().blue + 0.14).min(1.0),
        1.0,
    );
    parent
        .spawn((
            Button,
            btn,
            TouchPadStyle {
                normal: bg_color,
                pressed: pressed_color,
            },
            Node {
                min_width: Val::Px(width),
                min_height: Val::Px(height),
                padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(bg_color),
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
        (&mut Text, &mut TextColor),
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
            Without<HudWeatherText>,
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
    if let Ok((mut t, mut col)) = cd_q.single_mut() {
        if !race_clock.started {
            let n = race_clock.countdown.ceil().clamp(1.0, 3.0) as i32;
            **t = format!("{n}");
            col.0 = if n == 1 { SEMANTIC_AMBER } else { ACCENT_RED };
        } else if race_clock.race_time < 0.95 {
            **t = tr(lang, "START!", "MULAI!").to_string();
            col.0 = SEMANTIC_GREEN;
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
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    interaction_q: Query<(&Interaction, &HudBtn), (Changed<Interaction>, With<Button>)>,
    hud_roots: Query<Entity, With<HudRoot>>,
    mut settings: ResMut<RaceSettings>,
    custom: Res<CustomHumanConfig>,
    controls: Res<ControlSettings>,
    weather: Res<ActiveWeather>,
    wheel_tex: Res<TouchWheelTexture>,
    mut lan: ResMut<LanSession>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        lan.leave_room();
        next_state.set(AppState::MainMenu);
        return;
    }

    let mut rebuild_hud = false;

    for (interaction, btn) in &interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            HudBtn::ToggleCamera => {
                settings.camera_mode = settings.camera_mode.toggle();
            }
            HudBtn::ToggleTouchSide => {
                settings.touch_steer_right = !settings.touch_steer_right;
                save_profile(&settings, &custom, &controls);
                rebuild_hud = true;
            }
            HudBtn::ExitToMenu => {
                lan.leave_room();
                next_state.set(AppState::MainMenu);
            }
        }
    }

    if rebuild_hud {
        for e in &hud_roots {
            commands.entity(e).despawn();
        }
        spawn_hud_ui(&mut commands, &settings, &weather, &wheel_tex);
    }
}

pub fn update_touch_controls(
    time: Res<Time>,
    touches: Res<Touches>,
    mut touch: ResMut<TouchInputState>,
    mut touch_btns: Query<
        (
            &Interaction,
            &ComputedNode,
            &GlobalTransform,
            &TouchControlBtn,
            &TouchPadStyle,
            &mut BackgroundColor,
        ),
        With<Button>,
    >,
    mut wheel_vis_q: Query<&mut Transform, With<TouchSteeringWheelVisual>>,
) {
    touch.left = false;
    touch.right = false;
    touch.gas = false;
    touch.brake = false;
    touch.drift = false;

    for (interaction, computed, gtf, btn, pad_style, mut bg) in &mut touch_btns {
        let mut active = *interaction == Interaction::Pressed;
        let mut just_tapped = false;

        let scale = computed.inverse_scale_factor;
        let center = gtf.translation().truncate() * scale;
        let half = computed.size * scale * 0.5;
        if half.x > 1.0 && half.y > 1.0 {
            for t in touches.iter() {
                if (t.position() - center).abs().cmple(half).all() {
                    active = true;
                    break;
                }
            }
            for t in touches.iter_just_pressed() {
                if (t.position() - center).abs().cmple(half).all() {
                    active = true;
                    just_tapped = true;
                    break;
                }
            }
        }

        bg.0 = if active {
            pad_style.pressed
        } else {
            pad_style.normal
        };

        if !active {
            continue;
        }

        match btn {
            TouchControlBtn::Left => touch.left = true,
            TouchControlBtn::Right => touch.right = true,
            TouchControlBtn::Gas => touch.gas = true,
            TouchControlBtn::Brake => touch.brake = true,
            TouchControlBtn::Drift => touch.drift = true,
            TouchControlBtn::Item => {
                if *interaction == Interaction::Pressed || just_tapped {
                    touch.use_item_pressed = true;
                }
            }
        }
    }

    let target_angle = if touch.left && !touch.right {
        0.58_f32
    } else if touch.right && !touch.left {
        -0.58_f32
    } else {
        0.0_f32
    };
    let alpha = (time.delta_secs() * 14.0).min(1.0);
    for mut tf in &mut wheel_vis_q {
        let target_rot = Quat::from_rotation_z(target_angle);
        tf.rotation = tf.rotation.slerp(target_rot, alpha);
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
