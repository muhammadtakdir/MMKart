use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonState;
use bevy::prelude::*;

use crate::character::custom::CustomHumanConfig;
use crate::character::face_texture::FaceTextureStore;
use crate::config::save_profile;
use crate::controls::ControlSettings;
use crate::i18n::{
    camera_label, character_desc, difficulty_label, graphics_quality_label, tr,
};
use crate::network::LanSession;
use crate::state::{
    AppState, BannerReturnState, CharacterId, ControlsReturnState, DifficultyLevel, MenuEntity,
    RaceSettings, TrackId,
};
use crate::track::osm_import::CustomTrackStore;
use crate::track::preview::TrackPreviewStore;
use crate::ui::{
    is_mobile_ui, spawn_compact_button, spawn_scrollable_panel, spawn_section_title,
    spawn_styled_button, ButtonTone, BG_CARD, BG_CONTROL, BG_PANEL, BORDER_HAIRLINE, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY,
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
    ToggleTouchSide,
    ToggleCockpitDefault,
    ToggleGraphicsQuality,
    ToggleAudio,
    ToggleLanguage,
    Quit,
}

#[derive(Component)]
pub struct TouchToggleLabel;

#[derive(Component)]
pub struct ViewToggleLabel;

#[derive(Component)]
pub enum CharSelectBtn {
    ToggleEditName,
    PickCharacter(CharacterId),
    UploadFacePhoto,
    OpenCustomizer,
    OpenControls,
    PickTrack(TrackId),
    ImportOsmTrack,
    SetLaps(u8),
    SetDifficulty(DifficultyLevel),
    StartRace,
    Back,
}

#[derive(Component)]
pub struct PlayerNameText;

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
    mut settings: ResMut<RaceSettings>,
    custom_tracks: Res<CustomTrackStore>,
    mut lan: ResMut<LanSession>,
) {
    lan.leave_room();
    settings.name_editing = false;
    spawn_main_menu_ui(&mut commands, &settings, &custom_tracks);
}

fn spawn_main_menu_ui(
    commands: &mut Commands,
    settings: &RaceSettings,
    custom_tracks: &CustomTrackStore,
) {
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
            let mobile = is_mobile_ui(settings);
            // Centered colorful "MM Kart" marquee over the open 3D preview area on desktop
            let title_letters: [(&str, Color); 6] = [
                ("M", Color::srgb(1.00, 0.28, 0.28)),
                ("M", Color::srgb(1.00, 0.86, 0.16)),
                ("K", Color::srgb(0.18, 0.90, 1.00)),
                ("a", Color::srgb(0.32, 0.94, 0.38)),
                ("r", Color::srgb(1.00, 0.56, 0.14)),
                ("t", Color::srgb(1.00, 0.36, 0.72)),
            ];
            if !mobile {
                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(58.0),
                    right: Val::Px(14.0),
                    top: Val::Px(14.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|banner| {
                    banner
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(22.0), Val::Px(6.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(2.0),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.08, 0.09, 0.12, 0.82)),
                            BorderColor(Color::srgba(0.96, 0.96, 0.97, 0.10)),
                            BorderRadius::all(Val::Px(14.0)),
                        ))
                        .with_children(|plaque| {
                            for (idx, (ch, col)) in title_letters.iter().enumerate() {
                                if idx == 2 {
                                    plaque.spawn(Node {
                                        width: Val::Px(12.0),
                                        ..default()
                                    });
                                }
                                plaque.spawn((
                                    Text::new(*ch),
                                    TextFont {
                                        font_size: 50.0,
                                        ..default()
                                    },
                                    TextColor(*col),
                                ));
                            }
                        });
                });
            }

            spawn_scrollable_panel(
                root,
                Val::Px(416.0),
                Val::Percent(56.0),
                14.0,
                6.0,
                mobile,
                mobile,
                |panel| {
                if mobile {
                    panel
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(2.0),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.06, 0.07, 0.10, 0.92)),
                            BorderColor(BORDER_HAIRLINE),
                            BorderRadius::all(Val::Px(10.0)),
                        ))
                        .with_children(|plaque| {
                            for (idx, (ch, col)) in title_letters.iter().enumerate() {
                                if idx == 2 {
                                    plaque.spawn(Node {
                                        width: Val::Px(10.0),
                                        ..default()
                                    });
                                }
                                plaque.spawn((
                                    Text::new(*ch),
                                    TextFont {
                                        font_size: 32.0,
                                        ..default()
                                    },
                                    TextColor(*col),
                                ));
                            }
                        });
                }
                panel.spawn((
                    Text::new(tr(lang, "Main Menu", "Menu Utama")),
                    TextFont {
                        font_size: 22.0,
                        ..default()
                    },
                    TextColor(TEXT_PRIMARY),
                ));
                panel.spawn((
                    Text::new(tr(
                        lang,
                        "Cross-platform arcade kart racing in Rust",
                        "Game balap kart arkade lintas platform",
                    )),
                    TextFont {
                        font_size: 13.0,
                        ..default()
                    },
                    TextColor(TEXT_SECONDARY),
                    Node {
                        margin: UiRect::bottom(Val::Px(4.0)),
                        ..default()
                    },
                ));

                // Active setup card
                panel
                    .spawn((
                        Node {
                            padding: UiRect::all(Val::Px(10.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor(Color::srgba(0.96, 0.96, 0.97, 0.10)),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            Text::new(format!(
                                "{}: {} ({})  |  {}: {}",
                                tr(lang, "Driver", "Pembalap"),
                                settings.player_name,
                                settings.selected_character.label(),
                                tr(lang, "Track", "Lintasan"),
                                custom_tracks.label_for(settings.selected_track)
                            )),
                            TextFont {
                                font_size: 12.5,
                                ..default()
                            },
                            TextColor(TEXT_PRIMARY),
                        ));
                        card.spawn((
                            Text::new(format!(
                                "{}  |  {} {}  |  {}  |  {}: {}",
                                camera_label(lang, settings.camera_mode),
                                settings.total_laps,
                                tr(lang, "Laps", "Putaran"),
                                difficulty_label(lang, settings.difficulty),
                                tr(lang, "Graphics", "Grafis"),
                                graphics_quality_label(lang, settings.graphics_quality)
                            )),
                            TextFont {
                                font_size: 11.5,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                        ));
                    });

                spawn_section_title(panel, tr(lang, "Play", "Mulai"));
                spawn_styled_button(
                    panel,
                    tr(lang, "Quick Race", "Balapan Cepat"),
                    ButtonTone::Primary,
                    MainMenuBtn::QuickRace,
                );
                spawn_styled_button(
                    panel,
                    tr(lang, "Select Racer & Track", "Pilih Pembalap & Lintasan"),
                    ButtonTone::Secondary,
                    MainMenuBtn::CharacterSelect,
                );
                spawn_styled_button(
                    panel,
                    tr(
                        lang,
                        "Customize Human & Face Photo",
                        "Kustomisasi Manusia & Foto Wajah",
                    ),
                    ButtonTone::Secondary,
                    MainMenuBtn::Customizer,
                );
                spawn_styled_button(
                    panel,
                    tr(lang, "LAN Multiplayer", "Multiplayer LAN"),
                    ButtonTone::Secondary,
                    MainMenuBtn::LanLobby,
                );

                spawn_section_title(panel, tr(lang, "Preferences", "Pengaturan"));
                spawn_styled_button(
                    panel,
                    tr(lang, "Controls & Gamepad", "Kontrol & Gamepad"),
                    ButtonTone::Secondary,
                    MainMenuBtn::Controls,
                );
                spawn_styled_button(
                    panel,
                    tr(lang, "Sponsor Banners (Host)", "Banner Sponsor (Host)"),
                    ButtonTone::Secondary,
                    MainMenuBtn::SponsorBanners,
                );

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
                            &format!(
                                "{}: {}",
                                tr(lang, "Camera", "Kamera"),
                                camera_label(lang, settings.camera_mode)
                            ),
                            ButtonTone::Secondary,
                            MainMenuBtn::ToggleCockpitDefault,
                        );
                        spawn_compact_button(
                            row,
                            if settings.touch_controls {
                                tr(lang, "Touch: On", "Sentuh: Aktif")
                            } else {
                                tr(lang, "Touch: Off", "Sentuh: Mati")
                            },
                            ButtonTone::Secondary,
                            MainMenuBtn::ToggleTouch,
                        );
                        spawn_compact_button(
                            row,
                            if settings.touch_steer_right {
                                tr(lang, "Wheel: Right", "Setir: Kanan")
                            } else {
                                tr(lang, "Wheel: Left", "Setir: Kiri")
                            },
                            ButtonTone::Secondary,
                            MainMenuBtn::ToggleTouchSide,
                        );
                        spawn_compact_button(
                            row,
                            &format!(
                                "{}: {}",
                                tr(lang, "Graphics", "Grafis"),
                                graphics_quality_label(lang, settings.graphics_quality)
                            ),
                            ButtonTone::Secondary,
                            MainMenuBtn::ToggleGraphicsQuality,
                        );
                        spawn_compact_button(
                            row,
                            if settings.audio_enabled {
                                tr(lang, "Audio: On", "Audio: Aktif")
                            } else {
                                tr(lang, "Audio: Off", "Audio: Mati")
                            },
                            ButtonTone::Secondary,
                            MainMenuBtn::ToggleAudio,
                        );
                        spawn_compact_button(
                            row,
                            &format!(
                                "{}: {}",
                                tr(lang, "Lang", "Bahasa"),
                                lang.display_name()
                            ),
                            ButtonTone::Secondary,
                            MainMenuBtn::ToggleLanguage,
                        );
                    });

                panel.spawn(Node {
                    height: Val::Px(6.0),
                    ..default()
                });
                spawn_styled_button(
                    panel,
                    tr(lang, "Quit", "Keluar"),
                    ButtonTone::Secondary,
                    MainMenuBtn::Quit,
                );

                panel.spawn((
                    Text::new(tr(
                        lang,
                        "Drive: WASD / Arrows  |  Drift: Shift  |  Cockpit: V",
                        "Setir: WASD / Panah  |  Drift: Shift  |  Kokpit: V",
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

pub fn handle_main_menu_actions(
    mut commands: Commands,
    interaction_q: Query<(&Interaction, &MainMenuBtn, &Children), (Changed<Interaction>, With<Button>)>,
    menu_entities: Query<Entity, With<MenuEntity>>,
    mut text_q: Query<&mut Text>,
    mut settings: ResMut<RaceSettings>,
    custom: Res<CustomHumanConfig>,
    controls: Res<ControlSettings>,
    custom_tracks: Res<CustomTrackStore>,
    mut return_state: ResMut<ControlsReturnState>,
    mut banner_return: ResMut<BannerReturnState>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: EventWriter<AppExit>,
) {
    let mut rebuild_menu = false;

    for (interaction, btn, children) in &interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            MainMenuBtn::QuickRace => {
                settings.is_lan_race = false;
                next_state.set(AppState::LoadingTrack);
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
                let lang = settings.language;
                for child in children.iter() {
                    if let Ok(mut t) = text_q.get_mut(child) {
                        **t = format!(
                            "{}: {}",
                            tr(lang, "Camera", "Kamera"),
                            camera_label(lang, settings.camera_mode)
                        );
                    }
                }
            }
            MainMenuBtn::ToggleGraphicsQuality => {
                settings.graphics_quality = settings.graphics_quality.cycle();
                save_profile(&settings, &custom, &controls);
                rebuild_menu = true;
            }
            MainMenuBtn::ToggleTouch => {
                settings.touch_controls = !settings.touch_controls;
                save_profile(&settings, &custom, &controls);
                rebuild_menu = true;
            }
            MainMenuBtn::ToggleTouchSide => {
                settings.touch_steer_right = !settings.touch_steer_right;
                save_profile(&settings, &custom, &controls);
                let lang = settings.language;
                for child in children.iter() {
                    if let Ok(mut t) = text_q.get_mut(child) {
                        **t = if settings.touch_steer_right {
                            tr(lang, "Wheel: Right", "Setir: Kanan")
                        } else {
                            tr(lang, "Wheel: Left", "Setir: Kiri")
                        }
                        .to_string();
                    }
                }
            }
            MainMenuBtn::ToggleAudio => {
                settings.audio_enabled = !settings.audio_enabled;
                save_profile(&settings, &custom, &controls);
                let lang = settings.language;
                for child in children.iter() {
                    if let Ok(mut t) = text_q.get_mut(child) {
                        **t = if settings.audio_enabled {
                            tr(lang, "Audio: On", "Audio: Aktif")
                        } else {
                            tr(lang, "Audio: Off", "Audio: Mati")
                        }
                        .to_string();
                    }
                }
            }
            MainMenuBtn::ToggleLanguage => {
                settings.language = settings.language.toggle();
                save_profile(&settings, &custom, &controls);
                rebuild_menu = true;
            }
            MainMenuBtn::Quit => {
                save_profile(&settings, &custom, &controls);
                #[cfg(target_os = "android")]
                {
                    let _ = &mut exit;
                    std::process::exit(0);
                }
                #[cfg(not(target_os = "android"))]
                exit.write(AppExit::Success);
            }
        }
    }

    if rebuild_menu {
        for e in &menu_entities {
            commands.entity(e).despawn();
        }
        spawn_main_menu_ui(&mut commands, &settings, &custom_tracks);
    }
}

pub fn setup_character_select(
    mut commands: Commands,
    mut settings: ResMut<RaceSettings>,
    face_store: Res<FaceTextureStore>,
    custom_tracks: Res<CustomTrackStore>,
    track_previews: Res<TrackPreviewStore>,
) {
    settings.name_editing = false;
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
            let mobile = is_mobile_ui(&settings);
            // Keep CharacterSelect side-aligned so the live 3D racer stays visible on the right
            spawn_scrollable_panel(
                root,
                Val::Px(476.0),
                Val::Percent(60.0),
                14.0,
                5.0,
                false,
                mobile,
                |panel| {
                panel
                    .spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(6.0),
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new(tr(lang, "Racer & Track", "Pembalap & Lintasan")),
                            TextFont {
                                font_size: 20.0,
                                ..default()
                            },
                            TextColor(TEXT_PRIMARY),
                        ));
                        hdr.spawn(Node {
                            column_gap: Val::Px(6.0),
                            flex_direction: FlexDirection::Row,
                            ..default()
                        })
                        .with_children(|btns| {
                            spawn_compact_button(
                                btns,
                                tr(lang, "Start Race", "Mulai Balapan"),
                                ButtonTone::Primary,
                                CharSelectBtn::StartRace,
                            );
                            spawn_compact_button(
                                btns,
                                tr(lang, "Back", "Kembali"),
                                ButtonTone::Secondary,
                                CharSelectBtn::Back,
                            );
                        });
                    });

                // Player name input row
                panel
                    .spawn(Node {
                        column_gap: Val::Px(8.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        margin: UiRect::top(Val::Px(2.0)),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Text::new(tr(lang, "Player Name:", "Nama Pemain:")),
                            TextFont {
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(TEXT_SECONDARY),
                        ));
                        row.spawn((
                            Button,
                            ButtonTone::Secondary,
                            CharSelectBtn::ToggleEditName,
                            Node {
                                flex_grow: 1.0,
                                min_height: Val::Px(32.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(BG_CONTROL),
                            BorderColor(Color::srgba(0.96, 0.96, 0.97, 0.10)),
                            BorderRadius::all(Val::Px(8.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                PlayerNameText,
                                Text::new(settings.player_name.clone()),
                                TextFont {
                                    font_size: 13.5,
                                    ..default()
                                },
                                TextColor(TEXT_PRIMARY),
                            ));
                        });
                    });

                spawn_section_title(panel, tr(lang, "Select Character", "Pilih Karakter"));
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
                        character_desc(lang, settings.selected_character),
                        custom_tracks.subtitle_for(settings.selected_track)
                    )),
                    TextFont {
                        font_size: 11.5,
                        ..default()
                    },
                    TextColor(TEXT_SECONDARY),
                ));

                // Direct Face Photo Upload + Customizer card
                panel
                    .spawn((
                        Node {
                            padding: UiRect::all(Val::Px(8.0)),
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
                                width: Val::Px(44.0),
                                height: Val::Px(44.0),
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
                                Text::new(tr(
                                    lang,
                                    "Custom Human Face Photo",
                                    "Foto Wajah Manusia Kustom",
                                )),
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
                                    tr(lang, "Upload Photo", "Unggah Foto"),
                                    ButtonTone::Secondary,
                                    CharSelectBtn::UploadFacePhoto,
                                );
                                spawn_compact_button(
                                    btns,
                                    tr(lang, "Customize", "Kustomisasi"),
                                    ButtonTone::Secondary,
                                    CharSelectBtn::OpenCustomizer,
                                );
                            });
                        });
                    });

                spawn_section_title(
                    panel,
                    tr(
                        lang,
                        "Select Track (or import OpenStreetMap GPX / GeoJSON)",
                        "Pilih Lintasan (atau impor OpenStreetMap GPX / GeoJSON)",
                    ),
                );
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
                            tr(lang, "+ Import OSM / GPX", "+ Impor OSM / GPX"),
                            ButtonTone::Secondary,
                            CharSelectBtn::ImportOsmTrack,
                        );
                    });

                // Laps row
                panel
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        align_items: AlignItems::Center,
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Text::new(tr(lang, "Laps:", "Putaran:")),
                            TextFont {
                                font_size: 12.5,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                            Node {
                                width: Val::Px(72.0),
                                ..default()
                            },
                        ));
                        for laps in [2u8, 3, 5] {
                            let tone = if settings.total_laps == laps {
                                ButtonTone::Active
                            } else {
                                ButtonTone::Secondary
                            };
                            spawn_compact_button(
                                row,
                                &format!("{laps} {}", tr(lang, "Laps", "Lap")),
                                tone,
                                CharSelectBtn::SetLaps(laps),
                            );
                        }
                    });

                // Difficulty row
                panel
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        align_items: AlignItems::Center,
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Text::new(tr(lang, "Level:", "Kesulitan:")),
                            TextFont {
                                font_size: 12.5,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                            Node {
                                width: Val::Px(72.0),
                                ..default()
                            },
                        ));
                        for &diff in DifficultyLevel::all() {
                            let tone = if settings.difficulty == diff {
                                ButtonTone::Active
                            } else {
                                ButtonTone::Secondary
                            };
                            spawn_compact_button(
                                row,
                                difficulty_label(lang, diff),
                                tone,
                                CharSelectBtn::SetDifficulty(diff),
                            );
                        }
                    });

                panel.spawn(Node {
                    height: Val::Px(6.0),
                    ..default()
                });

                spawn_styled_button(
                    panel,
                    tr(lang, "Start Race", "Mulai Balapan"),
                    ButtonTone::Primary,
                    CharSelectBtn::StartRace,
                );
                panel
                    .spawn(Node {
                        column_gap: Val::Px(8.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_compact_button(
                            row,
                            tr(lang, "Controls & Gamepad", "Kontrol & Gamepad"),
                            ButtonTone::Secondary,
                            CharSelectBtn::OpenControls,
                        );
                        spawn_compact_button(
                            row,
                            tr(lang, "Back", "Kembali"),
                            ButtonTone::Secondary,
                            CharSelectBtn::Back,
                        );
                    });

                if mobile {
                    if let Some(entry) = track_previews.entries.get(&settings.selected_track) {
                        panel
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::all(Val::Px(10.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(6.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(BG_CARD),
                                BorderColor(BORDER_HAIRLINE),
                                BorderRadius::all(Val::Px(10.0)),
                            ))
                            .with_children(|card| {
                                card.spawn((
                                    TrackPreviewTitleText,
                                    Text::new(format!(
                                        "{} - {}",
                                        tr(lang, "Track Preview", "Pratinjau Lintasan"),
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
                                        width: Val::Px(240.0),
                                        height: Val::Px(140.0),
                                        ..default()
                                    },
                                    BorderRadius::all(Val::Px(8.0)),
                                ));
                                card.spawn((
                                    TrackPreviewStatsText,
                                    Text::new(format!(
                                        "{}: {:.0} m  |  {}: {:.1} m  |  Boosts: 4",
                                        tr(lang, "Length", "Panjang"),
                                        entry.length_m,
                                        tr(lang, "Peak Elev", "Elevasi"),
                                        entry.max_elevation_m
                                    )),
                                    TextFont {
                                        font_size: 11.5,
                                        ..default()
                                    },
                                    TextColor(TEXT_MUTED),
                                ));
                            });
                    }
                }
            });

            // Bottom-right Track Preview minimap card on desktop
            if !mobile {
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
                                "{} - {}",
                                tr(lang, "Track Preview", "Pratinjau Lintasan"),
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
                                "{}: {:.0} m  |  {}: {:.1} m  |  Boosts: 4",
                                tr(lang, "Length", "Panjang"),
                                entry.length_m,
                                tr(lang, "Peak Elev", "Elevasi"),
                                entry.max_elevation_m
                            )),
                            TextFont {
                                font_size: 11.5,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                        ));
                    });
                }
            }
        });
}

fn commit_player_name(
    settings: &mut RaceSettings,
    custom: &mut CustomHumanConfig,
    controls: &ControlSettings,
) {
    settings.name_editing = false;
    let trimmed = settings.player_name.trim();
    if trimmed.is_empty() {
        settings.player_name = "Driver".to_string();
    } else {
        settings.player_name = trimmed.to_string();
    }
    custom.name = settings.player_name.clone();
    save_profile(settings, custom, controls);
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
            CharSelectBtn::ToggleEditName => {
                settings.name_editing = !settings.name_editing;
                if !settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
            }
            CharSelectBtn::PickCharacter(cid) => {
                if settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
                settings.selected_character = *cid;
                save_profile(&settings, &custom, &controls);
            }
            CharSelectBtn::UploadFacePhoto => {
                if settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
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
                if settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
                settings.selected_character = CharacterId::CustomHuman;
                next_state.set(AppState::Customizer);
            }
            CharSelectBtn::OpenControls => {
                if settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
                return_state.0 = AppState::CharacterSelect;
                next_state.set(AppState::ControlsSettings);
            }
            CharSelectBtn::PickTrack(tid) => {
                if settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
                settings.selected_track = *tid;
                save_profile(&settings, &custom, &controls);
            }
            CharSelectBtn::ImportOsmTrack => {
                if settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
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
                if settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
                settings.total_laps = *laps;
            }
            CharSelectBtn::SetDifficulty(diff) => {
                if settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
                settings.difficulty = *diff;
                save_profile(&settings, &custom, &controls);
            }
            CharSelectBtn::StartRace => {
                if settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
                settings.is_lan_race = false;
                next_state.set(AppState::LoadingTrack);
            }
            CharSelectBtn::Back => {
                if settings.name_editing {
                    commit_player_name(&mut settings, &mut custom, &controls);
                }
                next_state.set(AppState::MainMenu);
            }
        }
    }
}

pub fn handle_player_name_typing(
    mut key_events: EventReader<KeyboardInput>,
    mut settings: ResMut<RaceSettings>,
    mut custom: ResMut<CustomHumanConfig>,
    controls: Res<ControlSettings>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if !settings.name_editing {
        for ev in key_events.read() {
            if ev.state == ButtonState::Pressed && ev.key_code == KeyCode::Escape {
                next_state.set(AppState::MainMenu);
                return;
            }
        }
        return;
    }

    for ev in key_events.read() {
        if ev.state != ButtonState::Pressed {
            continue;
        }
        match &ev.logical_key {
            Key::Backspace => {
                settings.player_name.pop();
            }
            Key::Enter | Key::Escape => {
                commit_player_name(&mut settings, &mut custom, &controls);
            }
            Key::Space => {
                if settings.player_name.len() < 16 && !settings.player_name.is_empty() {
                    settings.player_name.push(' ');
                }
            }
            Key::Character(s) => {
                for ch in s.chars() {
                    if (ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == ' ')
                        && settings.player_name.len() < 16
                    {
                        settings.player_name.push(ch);
                    }
                }
            }
            _ => {}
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
    mut name_q: Query<
        &mut Text,
        (
            With<PlayerNameText>,
            Without<CharSummaryText>,
            Without<TrackPreviewTitleText>,
            Without<TrackPreviewStatsText>,
        ),
    >,
    mut tp_title_q: Query<
        &mut Text,
        (
            With<TrackPreviewTitleText>,
            Without<CharSummaryText>,
            Without<PlayerNameText>,
        ),
    >,
    mut tp_stats_q: Query<
        &mut Text,
        (
            With<TrackPreviewStatsText>,
            Without<CharSummaryText>,
            Without<PlayerNameText>,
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
    let lang = settings.language;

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
                    tr(lang, "+ Import OSM / GPX", "+ Impor OSM / GPX"),
                    ButtonTone::Secondary,
                    CharSelectBtn::ImportOsmTrack,
                );
            });
        }
    }

    if !settings.is_changed() && !custom_tracks.is_changed() {
        return;
    }

    if let Ok(mut t) = name_q.single_mut() {
        **t = if settings.name_editing {
            format!("{}|", settings.player_name)
        } else {
            settings.player_name.clone()
        };
    }

    for (btn, mut tone, mut bg) in &mut btn_q {
        let active = match btn {
            CharSelectBtn::PickCharacter(c) => *c == settings.selected_character,
            CharSelectBtn::PickTrack(t) => *t == settings.selected_track,
            CharSelectBtn::SetLaps(l) => *l == settings.total_laps,
            CharSelectBtn::SetDifficulty(d) => *d == settings.difficulty,
            CharSelectBtn::ToggleEditName => settings.name_editing,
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
                character_desc(lang, settings.selected_character),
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
                "{} - {}",
                tr(lang, "Track Preview", "Pratinjau Lintasan"),
                custom_tracks.label_for(settings.selected_track)
            );
        }
        if let Ok(mut t) = tp_stats_q.single_mut() {
            **t = format!(
                "{}: {:.0} m  |  {}: {:.1} m  |  Boosts: 4",
                tr(lang, "Length", "Panjang"),
                entry.length_m,
                tr(lang, "Peak Elev", "Elevasi"),
                entry.max_elevation_m
            );
        }
    }
}
