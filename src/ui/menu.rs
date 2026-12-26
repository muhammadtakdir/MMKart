use bevy::prelude::*;

use crate::character::custom::CustomHumanConfig;
use crate::character::face_texture::FaceTextureStore;
use crate::config::save_profile;
use crate::controls::ControlSettings;
use crate::network::LanSession;
use crate::state::{
    AppState, BannerReturnState, CharacterId, ControlsReturnState, MenuEntity, RaceSettings,
    TrackId,
};
use crate::track::osm_import::CustomTrackStore;
use crate::track::preview::TrackPreviewStore;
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
    Controls,
    SponsorBanners,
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
    UploadFacePhoto,
    OpenCustomizer,
    OpenControls,
    PickTrack(TrackId),
    ImportOsmTrack,
    SetLaps(u8),
    StartRace,
    Back,
}

#[derive(Component)]
pub struct CharSummaryText;

#[derive(Component)]
pub struct CharSelectFacePreview;

#[derive(Component)]
pub struct TrackPreviewImage;

#[derive(Component)]
pub struct TrackPreviewTitleText;

#[derive(Component)]
pub struct TrackPreviewStatsText;

#[derive(Component)]
pub struct TrackButtonsContainer;

pub fn setup_main_menu(
    mut commands: Commands,
    settings: Res<RaceSettings>,
    custom_tracks: Res<CustomTrackStore>,
    mut lan: ResMut<LanSession>,
) {
    lan.leave_room();

    commands
        .spawn((
            MenuEntity,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(20.0)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Stretch,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(396.0),
                    padding: UiRect::all(Val::Px(20.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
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
                                custom_tracks.label_for(settings.selected_track)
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
                    "Controls & Gamepad",
                    ButtonTone::Secondary,
                    MainMenuBtn::Controls,
                );
                spawn_styled_button(
                    panel,
                    "Sponsor Banners (Host)",
                    ButtonTone::Secondary,
                    MainMenuBtn::SponsorBanners,
                );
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
    controls: Res<ControlSettings>,
    mut return_state: ResMut<ControlsReturnState>,
    mut banner_return: ResMut<BannerReturnState>,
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
            MainMenuBtn::Controls => {
                return_state.0 = AppState::MainMenu;
                next_state.set(AppState::ControlsSettings);
            }
            MainMenuBtn::SponsorBanners => {
                banner_return.0 = AppState::MainMenu;
                next_state.set(AppState::BannerManager);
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
                save_profile(&settings, &custom, &controls);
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

pub fn setup_character_select(
    mut commands: Commands,
    settings: Res<RaceSettings>,
    face_store: Res<FaceTextureStore>,
    custom_tracks: Res<CustomTrackStore>,
    track_previews: Res<TrackPreviewStore>,
) {
    commands
        .spawn((
            MenuEntity,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(20.0)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Stretch,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(460.0),
                    padding: UiRect::all(Val::Px(20.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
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
                        font_size: 22.0,
                        ..default()
                    },
                    TextColor(TEXT_PRIMARY),
                ));

                spawn_section_title(panel, "Select Character");
                panel
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        ..default()
                    })
                    .with_children(|grid| {
                        for &cid in CharacterId::all() {
                            let tone = if settings.selected_character == cid {
                                ButtonTone::Active
                            } else {
                                ButtonTone::Secondary
                            };
                            spawn_compact_button(
                                grid,
                                cid.label(),
                                tone,
                                CharSelectBtn::PickCharacter(cid),
                            );
                        }
                    });

                panel.spawn((
                    CharSummaryText,
                    Text::new(format!(
                        "{} - {}",
                        settings.selected_character.tagline(),
                        custom_tracks.subtitle_for(settings.selected_track)
                    )),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(TEXT_SECONDARY),
                ));

                // Direct Face Photo Upload + Customizer card
                panel
                    .spawn((
                        Node {
                            padding: UiRect::all(Val::Px(10.0)),
                            column_gap: Val::Px(10.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor(BORDER_HAIRLINE),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            CharSelectFacePreview,
                            ImageNode::new(face_store.local_texture.clone()),
                            Node {
                                width: Val::Px(48.0),
                                height: Val::Px(48.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(6.0)),
                        ));

                        card.spawn(Node {
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn((
                                Text::new("Custom Human Face Photo"),
                                TextFont {
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(TEXT_PRIMARY),
                            ));
                            col.spawn(Node {
                                column_gap: Val::Px(6.0),
                                flex_direction: FlexDirection::Row,
                                ..default()
                            })
                            .with_children(|btns| {
                                spawn_compact_button(
                                    btns,
                                    "Upload Photo",
                                    ButtonTone::Secondary,
                                    CharSelectBtn::UploadFacePhoto,
                                );
                                spawn_compact_button(
                                    btns,
                                    "Customize",
                                    ButtonTone::Secondary,
                                    CharSelectBtn::OpenCustomizer,
                                );
                            });
                        });
                    });

                spawn_section_title(panel, "Select Track (or import OpenStreetMap GPX / GeoJSON)");
                panel
                    .spawn((
                        TrackButtonsContainer,
                        Node {
                            column_gap: Val::Px(6.0),
                            row_gap: Val::Px(6.0),
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            ..default()
                        },
                    ))
                    .with_children(|row| {
                        for tid in custom_tracks.all_track_ids() {
                            let tone = if settings.selected_track == tid {
                                ButtonTone::Active
                            } else {
                                ButtonTone::Secondary
                            };
                            spawn_compact_button(
                                row,
                                &custom_tracks.label_for(tid),
                                tone,
                                CharSelectBtn::PickTrack(tid),
                            );
                        }
                        spawn_compact_button(
                            row,
                            "+ Import OSM / GPX",
                            ButtonTone::Secondary,
                            CharSelectBtn::ImportOsmTrack,
                        );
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
                panel
                    .spawn(Node {
                        column_gap: Val::Px(8.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_compact_button(
                            row,
                            "Controls & Gamepad",
                            ButtonTone::Secondary,
                            CharSelectBtn::OpenControls,
                        );
                        spawn_compact_button(
                            row,
                            "Back",
                            ButtonTone::Secondary,
                            CharSelectBtn::Back,
                        );
                    });
            });

            // Bottom-right Track Preview minimap card
            if let Some(entry) = track_previews.entries.get(&settings.selected_track) {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(24.0),
                        bottom: Val::Px(24.0),
                        width: Val::Px(296.0),
                        padding: UiRect::all(Val::Px(14.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BG_PANEL),
                    BorderColor(BORDER_HAIRLINE),
                    BorderRadius::all(Val::Px(12.0)),
                ))
                .with_children(|card| {
                    card.spawn((
                        TrackPreviewTitleText,
                        Text::new(format!(
                            "Track Preview - {}",
                            custom_tracks.label_for(settings.selected_track)
                        )),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(TEXT_PRIMARY),
                    ));
                    card.spawn((
                        TrackPreviewImage,
                        ImageNode::new(entry.texture.clone()),
                        Node {
                            width: Val::Px(264.0),
                            height: Val::Px(160.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(8.0)),
                    ));
                    card.spawn((
                        TrackPreviewStatsText,
                        Text::new(format!(
                            "Length: {:.0} m  |  Peak Elev: {:.1} m  |  Boosts: 4",
                            entry.length_m, entry.max_elevation_m
                        )),
                        TextFont {
                            font_size: 11.5,
                            ..default()
                        },
                        TextColor(TEXT_MUTED),
                    ));
                });
            }
        });
}

pub fn handle_character_select_actions(
    mut interaction_q: Query<(&Interaction, &CharSelectBtn), (Changed<Interaction>, With<Button>)>,
    mut settings: ResMut<RaceSettings>,
    mut custom: ResMut<CustomHumanConfig>,
    controls: Res<ControlSettings>,
    mut face_store: ResMut<FaceTextureStore>,
    mut custom_tracks: ResMut<CustomTrackStore>,
    mut track_previews: ResMut<TrackPreviewStore>,
    mut images: ResMut<Assets<Image>>,
    mut return_state: ResMut<ControlsReturnState>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, btn) in &mut interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            CharSelectBtn::PickCharacter(cid) => {
                settings.selected_character = *cid;
                save_profile(&settings, &custom, &controls);
            }
            CharSelectBtn::UploadFacePhoto => {
                #[cfg(not(target_os = "android"))]
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                    {
                        if let Ok(bytes) = std::fs::read(&path) {
                            match face_store.apply_photo_bytes(
                                &mut images,
                                bytes,
                                custom.face_zoom,
                                custom.face_offset_y,
                                custom.cartoonize_face,
                                custom.skin_tone,
                            ) {
                                Ok(()) => {
                                    custom.face_image_path =
                                        Some(path.to_string_lossy().to_string());
                                    settings.selected_character = CharacterId::CustomHuman;
                                    save_profile(&settings, &custom, &controls);
                                }
                                Err(err) => {
                                    face_store.last_error = Some(err);
                                }
                            }
                        }
                    }
                }
            }
            CharSelectBtn::OpenCustomizer => {
                settings.selected_character = CharacterId::CustomHuman;
                next_state.set(AppState::Customizer);
            }
            CharSelectBtn::OpenControls => {
                return_state.0 = AppState::CharacterSelect;
                next_state.set(AppState::ControlsSettings);
            }
            CharSelectBtn::PickTrack(tid) => {
                settings.selected_track = *tid;
                save_profile(&settings, &custom, &controls);
            }
            CharSelectBtn::ImportOsmTrack => {
                #[cfg(not(target_os = "android"))]
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("OSM Route (GPX / GeoJSON)", &["gpx", "geojson", "json"])
                        .pick_file()
                    {
                        match custom_tracks.import_from_path(&path) {
                            Ok(new_id) => {
                                let spline = custom_tracks.spline_for(new_id);
                                let theme = custom_tracks.theme_for(new_id);
                                track_previews.insert_or_update(&mut images, new_id, &spline, theme);
                                settings.selected_track = new_id;
                                save_profile(&settings, &custom, &controls);
                            }
                            Err(err) => {
                                custom_tracks.last_status = Some(err);
                            }
                        }
                    }
                }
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
    mut commands: Commands,
    settings: Res<RaceSettings>,
    face_store: Res<FaceTextureStore>,
    custom_tracks: Res<CustomTrackStore>,
    track_previews: Res<TrackPreviewStore>,
    mut btn_q: Query<(&CharSelectBtn, &mut ButtonTone, &mut BackgroundColor), With<Button>>,
    mut summary_q: Query<&mut Text, With<CharSummaryText>>,
    mut tp_title_q: Query<
        &mut Text,
        (With<TrackPreviewTitleText>, Without<CharSummaryText>),
    >,
    mut tp_stats_q: Query<
        &mut Text,
        (
            With<TrackPreviewStatsText>,
            Without<CharSummaryText>,
            Without<TrackPreviewTitleText>,
        ),
    >,
    mut face_q: Query<&mut ImageNode, With<CharSelectFacePreview>>,
    mut tp_img_q: Query<
        &mut ImageNode,
        (With<TrackPreviewImage>, Without<CharSelectFacePreview>),
    >,
    track_container_q: Query<Entity, With<TrackButtonsContainer>>,
    children_q: Query<&Children>,
) {
    if face_store.is_changed() {
        for mut img in &mut face_q {
            img.image = face_store.local_texture.clone();
        }
    }

    if custom_tracks.is_changed() {
        if let Ok(container) = track_container_q.single() {
            if let Ok(kids) = children_q.get(container) {
                for k in kids.iter() {
                    commands.entity(k).despawn();
                }
            }
            commands.entity(container).with_children(|row| {
                for tid in custom_tracks.all_track_ids() {
                    let tone = if settings.selected_track == tid {
                        ButtonTone::Active
                    } else {
                        ButtonTone::Secondary
                    };
                    spawn_compact_button(
                        row,
                        &custom_tracks.label_for(tid),
                        tone,
                        CharSelectBtn::PickTrack(tid),
                    );
                }
                spawn_compact_button(
                    row,
                    "+ Import OSM / GPX",
                    ButtonTone::Secondary,
                    CharSelectBtn::ImportOsmTrack,
                );
            });
        }
    }

    if !settings.is_changed() && !custom_tracks.is_changed() {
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
        if let Some(ref status) = custom_tracks.last_status {
            **text = format!("{status} - {}", custom_tracks.subtitle_for(settings.selected_track));
        } else {
            **text = format!(
                "{} - {}",
                settings.selected_character.tagline(),
                custom_tracks.subtitle_for(settings.selected_track)
            );
        }
    }

    if let Some(entry) = track_previews.entries.get(&settings.selected_track) {
        for mut img in &mut tp_img_q {
            img.image = entry.texture.clone();
        }
        if let Ok(mut t) = tp_title_q.single_mut() {
            **t = format!(
                "Track Preview - {}",
                custom_tracks.label_for(settings.selected_track)
            );
        }
        if let Ok(mut t) = tp_stats_q.single_mut() {
            **t = format!(
                "Length: {:.0} m  |  Peak Elev: {:.1} m  |  Boosts: 4",
                entry.length_m, entry.max_elevation_m
            );
        }
    }
}
