use bevy::prelude::*;

use crate::i18n::{tr, weather_label};
use crate::state::{ActiveWeather, LoadingEntity, RaceSettings};
use crate::track::osm_import::CustomTrackStore;
use crate::track::TrackLoadState;
use crate::ui::{
    ACCENT_RED, BG_CARD, BG_PANEL, BORDER_HAIRLINE, SEMANTIC_GREEN, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
};

#[derive(Component)]
pub struct LoadingStatusText;

#[derive(Component)]
pub struct LoadingPercentText;

#[derive(Component)]
pub struct LoadingAnimText;

#[derive(Component)]
pub struct LoadingBarFill;

pub fn setup_loading_screen(
    mut commands: Commands,
    settings: Res<RaceSettings>,
    weather: Res<ActiveWeather>,
    custom_tracks: Res<CustomTrackStore>,
    load_state: Res<TrackLoadState>,
) {
    let lang = settings.language;
    let track_name = custom_tracks.label_for(settings.selected_track);
    let title_colors: [(&str, Color); 6] = [
        ("M", Color::srgb(1.00, 0.28, 0.28)),
        ("M", Color::srgb(1.00, 0.86, 0.16)),
        ("K", Color::srgb(0.18, 0.90, 1.00)),
        ("a", Color::srgb(0.32, 0.94, 0.38)),
        ("r", Color::srgb(1.00, 0.56, 0.14)),
        ("t", Color::srgb(1.00, 0.36, 0.72)),
    ];

    commands
        .spawn((
            LoadingEntity,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.97)),
            ZIndex(50),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(480.0),
                    padding: UiRect::all(Val::Px(24.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(12.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor(BORDER_HAIRLINE),
                BorderRadius::all(Val::Px(14.0)),
            ))
            .with_children(|card| {
                // Colorful MM Kart header
                card.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|row| {
                    for (idx, (ch, col)) in title_colors.iter().enumerate() {
                        if idx == 2 {
                            row.spawn(Node {
                                width: Val::Px(10.0),
                                ..default()
                            });
                        }
                        row.spawn((
                            Text::new(*ch),
                            TextFont {
                                font_size: 34.0,
                                ..default()
                            },
                            TextColor(*col),
                        ));
                    }
                });

                card.spawn((
                    Text::new(format!(
                        "{}: {}  |  {}: {}",
                        tr(lang, "Loading Track", "Memuat Lintasan"),
                        track_name,
                        tr(lang, "Weather", "Cuaca"),
                        weather_label(lang, weather.0)
                    )),
                    TextFont {
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(TEXT_PRIMARY),
                ));

                // Animated >>> track runner line
                card.spawn((
                    LoadingAnimText,
                    Text::new(">>>"),
                    TextFont {
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.18, 0.90, 1.00)),
                ));

                // Progress bar track
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(14.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor(BORDER_HAIRLINE),
                    BorderRadius::all(Val::Px(7.0)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        LoadingBarFill,
                        Node {
                            width: Val::Percent((load_state.progress * 100.0).clamp(4.0, 100.0)),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(ACCENT_RED),
                        BorderRadius::all(Val::Px(6.0)),
                    ));
                });

                card.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        LoadingStatusText,
                        Text::new(tr(
                            lang,
                            load_state.stage_label_en,
                            load_state.stage_label_id,
                        )),
                        TextFont {
                            font_size: 12.5,
                            ..default()
                        },
                        TextColor(TEXT_SECONDARY),
                    ));
                    row.spawn((
                        LoadingPercentText,
                        Text::new(format!("{}%", (load_state.progress * 100.0).round() as u32)),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(TEXT_PRIMARY),
                    ));
                });

                card.spawn((
                    Text::new(tr(
                        lang,
                        "Tip: Hit >>> pads for speed boosts and watch out for yellow banana peels",
                        "Tips: Injak simbol >>> untuk turbo dan hindari kulit pisang kuning",
                    )),
                    TextFont {
                        font_size: 11.5,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));
            });
        });
}

pub fn update_loading_screen_ui(
    time: Res<Time>,
    settings: Res<RaceSettings>,
    load_state: Res<TrackLoadState>,
    mut anim_q: Query<&mut Text, With<LoadingAnimText>>,
    mut status_q: Query<&mut Text, (With<LoadingStatusText>, Without<LoadingAnimText>)>,
    mut pct_q: Query<
        &mut Text,
        (
            With<LoadingPercentText>,
            Without<LoadingAnimText>,
            Without<LoadingStatusText>,
        ),
    >,
    mut bar_q: Query<(&mut Node, &mut BackgroundColor), With<LoadingBarFill>>,
) {
    let lang = settings.language;
    let step = ((time.elapsed_secs() * 8.0) as usize) % 10;

    if let Ok(mut t) = anim_q.single_mut() {
        let mut runner = String::with_capacity(14);
        for i in 0..10 {
            if i == step || i == (step + 1) % 10 || i == (step + 2) % 10 {
                runner.push('>');
            } else {
                runner.push('.');
            }
        }
        **t = runner;
    }

    if let Ok(mut t) = status_q.single_mut() {
        **t = tr(lang, load_state.stage_label_en, load_state.stage_label_id).to_string();
    }

    let pct = (load_state.progress * 100.0).clamp(0.0, 100.0);
    if let Ok(mut t) = pct_q.single_mut() {
        **t = format!("{}%", pct.round() as u32);
    }

    if let Ok((mut node, mut bg)) = bar_q.single_mut() {
        node.width = Val::Percent(pct.max(4.0));
        *bg = BackgroundColor(if pct >= 98.0 {
            SEMANTIC_GREEN
        } else {
            ACCENT_RED
        });
    }
}

pub fn cleanup_loading_screen(mut commands: Commands, query: Query<Entity, With<LoadingEntity>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
