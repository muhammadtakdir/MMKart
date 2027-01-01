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
use crate::track::preview::TrackPreviewStore;
use crate::ui::{
    spawn_compact_button, ButtonTone, ACCENT_RED, BG_CARD, BG_CONTROL, BG_PANEL, BORDER_HAIRLINE,
    SEMANTIC_AMBER, SEMANTIC_GREEN, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};

#[derive(Resource, Default)]
pub struct HudTouchIcons {
    pub wheel: Handle<Image>,
    pub gas: Handle<Image>,
    pub brake: Handle<Image>,
    pub drift: Handle<Image>,
    pub item: Handle<Image>,
    pub camera: Handle<Image>,
    pub wheel_swap: Handle<Image>,
    pub map: Handle<Image>,
    pub menu: Handle<Image>,
}

fn rgba_icon_to_bevy(size: u32, data: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

fn put_px(buf: &mut [u8], size: u32, x: i32, y: i32, col: [u8; 4]) {
    if x < 0 || y < 0 || x >= size as i32 || y >= size as i32 {
        return;
    }
    let idx = ((y as u32 * size + x as u32) * 4) as usize;
    buf[idx..idx + 4].copy_from_slice(&col);
}

fn fill_rect(buf: &mut [u8], size: u32, x0: i32, y0: i32, x1: i32, y1: i32, col: [u8; 4]) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            put_px(buf, size, x, y, col);
        }
    }
}

fn fill_circle(buf: &mut [u8], size: u32, cx: f32, cy: f32, r: f32, col: [u8; 4]) {
    let r2 = r * r;
    for y in 0..size as i32 {
        for x in 0..size as i32 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            if dx * dx + dy * dy <= r2 {
                put_px(buf, size, x, y, col);
            }
        }
    }
}

fn draw_chevron_up(buf: &mut [u8], size: u32, tip_y: i32, half_w: i32, thick: i32, col: [u8; 4]) {
    let cx = size as i32 / 2;
    for row in 0..=half_w {
        for t in 0..thick {
            put_px(buf, size, cx - row, tip_y + row + t, col);
            put_px(buf, size, cx - row + 1, tip_y + row + t, col);
            put_px(buf, size, cx + row, tip_y + row + t, col);
            put_px(buf, size, cx + row - 1, tip_y + row + t, col);
        }
    }
}

fn build_pedal_icon(is_gas: bool) -> Image {
    let s = 96u32;
    let mut buf = vec![0u8; (s * s * 4) as usize];
    if is_gas {
        // Tall metallic accelerator pedal + bright upward speed chevrons
        fill_rect(&mut buf, s, 28, 16, 68, 82, [226, 232, 240, 245]);
        fill_rect(&mut buf, s, 32, 20, 64, 78, [30, 56, 40, 245]);
        for gy in [62, 70] {
            fill_rect(&mut buf, s, 38, gy, 58, gy + 3, [140, 235, 165, 245]);
        }
        draw_chevron_up(&mut buf, s, 24, 12, 5, [110, 255, 145, 255]);
        draw_chevron_up(&mut buf, s, 39, 12, 5, [225, 255, 230, 255]);
    } else {
        // Wide brake pedal pad + horizontal grip grooves + crisp STOP octagon/bar
        fill_rect(&mut buf, s, 18, 28, 78, 76, [238, 224, 224, 245]);
        fill_rect(&mut buf, s, 22, 32, 74, 72, [68, 24, 26, 245]);
        for gy in [38, 48, 58] {
            fill_rect(&mut buf, s, 28, gy, 68, gy + 4, [255, 130, 125, 245]);
        }
        // Bold brake warning bar above pedal
        fill_rect(&mut buf, s, 28, 14, 68, 22, [255, 92, 86, 255]);
    }
    rgba_icon_to_bevy(s, buf)
}

fn build_drift_icon() -> Image {
    let s = 96u32;
    let mut buf = vec![0u8; (s * s * 4) as usize];
    // Curved twin tire skid arcs + bright amber drift sparks
    for i in 0..56 {
        let t = i as f32 / 55.0;
        let x1 = 22.0 + t * 44.0 + (t * 2.6).sin() * 10.0;
        let y1 = 78.0 - t * 56.0;
        fill_circle(&mut buf, s, x1, y1, 4.0, [215, 222, 235, 235]);
        fill_circle(&mut buf, s, x1 + 14.0, y1 + 4.0, 4.0, [255, 186, 46, 245]);
    }
    fill_circle(&mut buf, s, 68.0, 22.0, 6.5, [255, 220, 90, 255]);
    rgba_icon_to_bevy(s, buf)
}

fn build_item_icon() -> Image {
    let s = 96u32;
    let mut buf = vec![0u8; (s * s * 4) as usize];
    // Red/blue/yellow wrapped gift box with bright pink ribbon
    fill_rect(&mut buf, s, 20, 26, 76, 76, [238, 66, 62, 255]);
    fill_rect(&mut buf, s, 48, 26, 76, 76, [52, 142, 244, 255]);
    fill_rect(&mut buf, s, 20, 26, 76, 40, [250, 212, 54, 255]);
    // Pink ribbon cross
    fill_rect(&mut buf, s, 44, 22, 52, 78, [255, 96, 178, 255]);
    fill_rect(&mut buf, s, 18, 46, 78, 54, [255, 96, 178, 255]);
    // Bow top
    fill_circle(&mut buf, s, 40.0, 20.0, 6.0, [255, 118, 192, 255]);
    fill_circle(&mut buf, s, 56.0, 20.0, 6.0, [255, 118, 192, 255]);
    rgba_icon_to_bevy(s, buf)
}

fn build_camera_icon() -> Image {
    let s = 64u32;
    let mut buf = vec![0u8; (s * s * 4) as usize];
    fill_rect(&mut buf, s, 22, 14, 42, 20, [230, 235, 242, 255]);
    fill_rect(&mut buf, s, 10, 20, 54, 50, [230, 235, 242, 255]);
    fill_circle(&mut buf, s, 32.0, 35.0, 10.0, [34, 40, 52, 255]);
    fill_circle(&mut buf, s, 32.0, 35.0, 6.0, [96, 195, 255, 255]);
    rgba_icon_to_bevy(s, buf)
}

fn build_wheel_swap_icon() -> Image {
    let s = 64u32;
    let mut buf = vec![0u8; (s * s * 4) as usize];
    for y in 0..s {
        for x in 0..s {
            let dx = x as f32 + 0.5 - 32.0;
            let dy = y as f32 + 0.5 - 32.0;
            let r = (dx * dx + dy * dy).sqrt();
            if (16.0..=23.0).contains(&r) {
                let col = if dy < -14.0 && dx.abs() < 4.0 {
                    [235, 62, 58, 255]
                } else {
                    [230, 235, 242, 255]
                };
                put_px(&mut buf, s, x as i32, y as i32, col);
            }
        }
    }
    fill_circle(&mut buf, s, 32.0, 32.0, 6.0, [235, 62, 58, 255]);
    fill_rect(&mut buf, s, 16, 30, 48, 34, [230, 235, 242, 255]);
    rgba_icon_to_bevy(s, buf)
}

fn build_menu_icon() -> Image {
    let s = 64u32;
    let mut buf = vec![0u8; (s * s * 4) as usize];
    for y in [17, 30, 43] {
        fill_rect(&mut buf, s, 12, y, 52, y + 5, [236, 240, 246, 255]);
    }
    rgba_icon_to_bevy(s, buf)
}

fn build_map_icon() -> Image {
    let s = 64u32;
    let mut buf = vec![0u8; (s * s * 4) as usize];
    // Rounded mini track loop outline + two colored racer dots
    fill_rect(&mut buf, s, 14, 16, 50, 48, [180, 200, 224, 255]);
    fill_rect(&mut buf, s, 20, 22, 44, 42, [28, 34, 44, 255]);
    fill_circle(&mut buf, s, 20.0, 44.0, 6.0, [52, 232, 92, 255]);
    fill_circle(&mut buf, s, 44.0, 20.0, 5.5, [242, 72, 68, 255]);
    rgba_icon_to_bevy(s, buf)
}

pub fn init_hud_touch_icons(
    mut images: ResMut<Assets<Image>>,
    mut store: ResMut<HudTouchIcons>,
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

    store.wheel = images.add(rgba_icon_to_bevy(size, data));
    store.gas = images.add(build_pedal_icon(true));
    store.brake = images.add(build_pedal_icon(false));
    store.drift = images.add(build_drift_icon());
    store.item = images.add(build_item_icon());
    store.camera = images.add(build_camera_icon());
    store.wheel_swap = images.add(build_wheel_swap_icon());
    store.map = images.add(build_map_icon());
    store.menu = images.add(build_menu_icon());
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

#[derive(Component, Clone, Copy)]
pub struct HudSpeedStreak {
    pub phase: f32,
}

#[derive(Component, Clone, Copy)]
pub struct HudMinimapRoot {
    pub width: f32,
    pub height: f32,
}

#[derive(Component, Clone, Copy)]
pub struct MinimapDot {
    pub slot: usize,
}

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
    ToggleMinimap,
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
    icons: Res<HudTouchIcons>,
    previews: Res<TrackPreviewStore>,
) {
    spawn_hud_ui(&mut commands, &settings, &weather, &icons, &previews);
}

fn spawn_hud_ui(
    commands: &mut Commands,
    settings: &RaceSettings,
    weather: &ActiveWeather,
    icons: &HudTouchIcons,
    previews: &TrackPreviewStore,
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
            // Subtle peripheral speed-streak lines (Skill 11) visible at high velocity / Turbo boost
            let streak_specs: [(f32, f32, f32, f32); 10] = [
                (1.5, 14.0, 96.0, 3.0),
                (1.8, 32.0, 128.0, 2.5),
                (1.4, 52.0, 110.0, 3.0),
                (2.0, 74.0, 120.0, 2.5),
                (1.6, 86.0, 86.0, 2.5),
                (89.5, 16.0, 108.0, 3.0),
                (88.0, 38.0, 126.0, 2.5),
                (90.0, 58.0, 112.0, 3.0),
                (88.5, 76.0, 122.0, 2.5),
                (91.0, 88.0, 88.0, 2.5),
            ];
            for (idx, (left_pct, top_pct, w_px, h_px)) in streak_specs.into_iter().enumerate() {
                root.spawn((
                    HudSpeedStreak {
                        phase: idx as f32 * 0.7,
                    },
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(left_pct),
                        top: Val::Percent(top_pct),
                        width: Val::Px(w_px),
                        height: Val::Px(h_px),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    Visibility::Hidden,
                ));
            }

            // Top bar
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                ..default()
            })
            .with_children(|top| {
                // Top-left column: Position/Lap/Time card + Toggleable Live Track Minimap
                top.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexStart,
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|left_col| {
                    left_col
                        .spawn((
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
                                Text::new(format!(
                                    "{} 1 / {}",
                                    tr(lang, "Lap", "Putaran"),
                                    settings.total_laps
                                )),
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

                    if let Some(entry) = previews.entries.get(&settings.selected_track) {
                        let (map_w, map_h) = if settings.touch_controls {
                            (154.0_f32, 94.0_f32)
                        } else {
                            (198.0_f32, 120.0_f32)
                        };
                        let vis = if settings.show_minimap {
                            Visibility::Visible
                        } else {
                            Visibility::Hidden
                        };
                        left_col
                            .spawn((
                                HudMinimapRoot {
                                    width: map_w,
                                    height: map_h,
                                },
                                vis,
                                Node {
                                    width: Val::Px(map_w + 8.0),
                                    height: Val::Px(map_h + 8.0),
                                    padding: UiRect::all(Val::Px(4.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(BG_PANEL),
                                BorderColor(BORDER_HAIRLINE),
                                BorderRadius::all(Val::Px(10.0)),
                            ))
                            .with_children(|wrap| {
                                wrap.spawn((
                                    ImageNode::new(entry.texture.clone()),
                                    Node {
                                        width: Val::Px(map_w),
                                        height: Val::Px(map_h),
                                        position_type: PositionType::Relative,
                                        ..default()
                                    },
                                    BorderRadius::all(Val::Px(6.0)),
                                ))
                                .with_children(|map| {
                                    for slot in 0..8usize {
                                        map.spawn((
                                            MinimapDot { slot },
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(0.0),
                                                top: Val::Px(0.0),
                                                width: Val::Px(8.0),
                                                height: Val::Px(8.0),
                                                border: UiRect::all(Val::Px(1.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::WHITE),
                                            BorderColor(Color::srgb(0.08, 0.09, 0.12)),
                                            BorderRadius::all(Val::Percent(50.0)),
                                            Visibility::Hidden,
                                            ZIndex(2),
                                        ));
                                    }
                                });
                            });
                    }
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
                            spawn_hud_icon_button(
                                btns,
                                &icons.camera,
                                tr(lang, "View", "Kamera"),
                                HudBtn::ToggleCamera,
                            );
                            if settings.touch_controls {
                                spawn_hud_icon_button(
                                    btns,
                                    &icons.wheel_swap,
                                    if settings.touch_steer_right {
                                        tr(lang, "R", "Ka")
                                    } else {
                                        tr(lang, "L", "Ki")
                                    },
                                    HudBtn::ToggleTouchSide,
                                );
                            }
                            spawn_hud_icon_button(
                                btns,
                                &icons.map,
                                tr(lang, "Map", "Peta"),
                                HudBtn::ToggleMinimap,
                            );
                            spawn_hud_icon_button(
                                btns,
                                &icons.menu,
                                "Menu",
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
                        spawn_pedals_cluster(bottom, lang, icons);
                        spawn_speed_card(bottom);
                        spawn_steering_wheel_widget(bottom, &icons.wheel);
                    } else {
                        spawn_steering_wheel_widget(bottom, &icons.wheel);
                        spawn_speed_card(bottom);
                        spawn_pedals_cluster(bottom, lang, icons);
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

fn spawn_pedals_cluster(
    parent: &mut ChildSpawnerCommands,
    lang: crate::state::Language,
    icons: &HudTouchIcons,
) {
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
                spawn_touch_pad(row, "ITEM", Some(&icons.item), 24.0, TouchControlBtn::Item, 74.0, 48.0, BG_CONTROL);
                spawn_touch_pad(row, "DRIFT", Some(&icons.drift), 24.0, TouchControlBtn::Drift, 74.0, 48.0, BG_CONTROL);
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
                    Some(&icons.brake),
                    42.0,
                    TouchControlBtn::Brake,
                    76.0,
                    86.0,
                    Color::srgba(0.78, 0.20, 0.18, 0.92),
                );
                spawn_touch_pad(
                    pedals,
                    "GAS",
                    Some(&icons.gas),
                    46.0,
                    TouchControlBtn::Gas,
                    76.0,
                    96.0,
                    Color::srgba(0.14, 0.62, 0.30, 0.94),
                );
            });
        });
}

fn spawn_hud_icon_button(
    parent: &mut ChildSpawnerCommands,
    icon: &Handle<Image>,
    label: &str,
    btn: HudBtn,
) {
    parent
        .spawn((
            Button,
            ButtonTone::Secondary,
            btn,
            Node {
                min_height: Val::Px(36.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(5.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(BG_CONTROL),
            BorderColor(BORDER_HAIRLINE),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .with_children(|b| {
            b.spawn((
                ImageNode::new(icon.clone()),
                Node {
                    width: Val::Px(18.0),
                    height: Val::Px(18.0),
                    ..default()
                },
            ));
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

fn spawn_touch_pad(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    icon: Option<&Handle<Image>>,
    icon_size: f32,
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
                padding: UiRect::axes(Val::Px(6.0), Val::Px(6.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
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
            if let Some(img) = icon {
                b.spawn((
                    ImageNode::new(img.clone()),
                    Node {
                        width: Val::Px(icon_size),
                        height: Val::Px(icon_size),
                        ..default()
                    },
                ));
            }
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 11.5,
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
    time: Res<Time>,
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
    mut streaks_q: Query<
        (&HudSpeedStreak, &mut BackgroundColor, &mut Visibility),
        (
            Without<HudDriftFill>,
            Without<HudMinimapRoot>,
            Without<MinimapDot>,
        ),
    >,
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

    let elapsed = time.elapsed_secs();
    let speed_excess = ((kart.speed.abs() - 25.0) / 19.0).clamp(0.0, 1.0);
    let boost_on = kart.boost_timer > 0.0;
    for (streak, mut bg, mut vis) in &mut streaks_q {
        if boost_on || speed_excess > 0.15 {
            *vis = Visibility::Visible;
            let pulse = (elapsed * if boost_on { 22.0 } else { 12.0 } + streak.phase)
                .sin()
                * 0.5
                + 0.5;
            let alpha = if boost_on {
                0.16 + pulse * 0.24
            } else {
                speed_excess * (0.06 + pulse * 0.12)
            };
            bg.0 = if boost_on {
                Color::srgba(0.65, 0.92, 1.0, alpha)
            } else {
                Color::srgba(0.95, 0.97, 1.0, alpha)
            };
        } else {
            *vis = Visibility::Hidden;
        }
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
    icons: Res<HudTouchIcons>,
    previews: Res<TrackPreviewStore>,
    mut lan: ResMut<LanSession>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        lan.leave_room();
        next_state.set(AppState::MainMenu);
        return;
    }

    if keys.just_pressed(KeyCode::KeyM) {
        settings.show_minimap = !settings.show_minimap;
        save_profile(&settings, &custom, &controls);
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
            HudBtn::ToggleMinimap => {
                settings.show_minimap = !settings.show_minimap;
                save_profile(&settings, &custom, &controls);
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
        spawn_hud_ui(&mut commands, &settings, &weather, &icons, &previews);
    }
}

pub fn update_race_minimap(
    settings: Res<RaceSettings>,
    previews: Res<TrackPreviewStore>,
    karts: Query<(&Kart, &Transform)>,
    mut minimap_q: Query<(&HudMinimapRoot, &mut Visibility)>,
    mut dots_q: Query<
        (
            &MinimapDot,
            &mut Node,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut Visibility,
            &mut ZIndex,
        ),
        (Without<HudMinimapRoot>, Without<HudDriftFill>),
    >,
) {
    let Ok((minimap, mut map_vis)) = minimap_q.single_mut() else {
        return;
    };

    if !settings.show_minimap {
        *map_vis = Visibility::Hidden;
        for (_, _, _, _, mut dot_vis, _) in &mut dots_q {
            *dot_vis = Visibility::Hidden;
        }
        return;
    }

    *map_vis = Visibility::Visible;
    let Some(entry) = previews.entries.get(&settings.selected_track) else {
        return;
    };

    let mut sorted: Vec<(u32, bool, Vec3)> =
        karts.iter().map(|(k, tf)| (k.kart_id, k.is_local, tf.translation)).collect();
    sorted.sort_by_key(|(id, is_local, _)| (!*is_local, *id));

    let opponent_colors = [
        Color::srgb(0.95, 0.25, 0.24),
        Color::srgb(0.98, 0.78, 0.16),
        Color::srgb(0.18, 0.85, 0.98),
        Color::srgb(0.96, 0.48, 0.14),
        Color::srgb(0.92, 0.36, 0.88),
        Color::srgb(0.56, 0.68, 0.98),
        Color::srgb(0.96, 0.96, 0.96),
    ];

    for (dot, mut node, mut bg, mut border, mut vis, mut z) in &mut dots_q {
        if let Some((_, is_local, pos)) = sorted.get(dot.slot) {
            let p = entry
                .projection
                .world_to_widget_px(*pos, minimap.width, minimap.height);
            let sz = if *is_local { 10.0 } else { 7.5 };
            node.width = Val::Px(sz);
            node.height = Val::Px(sz);
            node.left = Val::Px(p.x - sz * 0.5);
            node.top = Val::Px(p.y - sz * 0.5);
            if *is_local {
                bg.0 = Color::srgb(0.20, 0.94, 0.42);
                border.0 = Color::WHITE;
                z.0 = 5;
            } else {
                bg.0 = opponent_colors[dot.slot % opponent_colors.len()];
                border.0 = Color::srgb(0.08, 0.09, 0.12);
                z.0 = 2;
            }
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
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
