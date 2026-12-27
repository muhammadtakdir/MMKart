use bevy::prelude::*;

use crate::character::custom::{
    cycle_preset, preset_name, CustomHumanConfig, HAIR_PRESETS, KART_PRESETS, OUTFIT_PRESETS,
    SKIN_PRESETS,
};
use crate::character::face_texture::FaceTextureStore;
use crate::config::save_profile;
use crate::controls::ControlSettings;
use crate::i18n::tr;
use crate::state::{AppState, CharacterId, MenuEntity, RaceSettings};
use crate::ui::{
    spawn_compact_button, spawn_section_title, spawn_styled_button, ButtonTone, BG_CARD, BG_PANEL,
    BORDER_HAIRLINE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};

#[derive(Component)]
pub enum CustomizerBtn {
    UploadFace,
    ResetFace,
    ZoomIn,
    ZoomOut,
    OffsetUp,
    OffsetDown,
    ToggleCartoonize,
    CycleHair,
    CycleHairColor,
    CycleSkin,
    CycleOutfit,
    CycleAccessory,
    CycleKartColor,
    SaveAndRace,
    Back,
}

#[derive(Component)]
pub struct FacePreviewImage;

#[derive(Component)]
pub struct CustomizerStatusText;

pub fn setup_customizer(
    mut commands: Commands,
    custom: Res<CustomHumanConfig>,
    settings: Res<RaceSettings>,
    face_store: Res<FaceTextureStore>,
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
            root.spawn((
                Node {
                    width: Val::Px(464.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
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
                            Text::new(tr(lang, "Custom Cartoon Human", "Kartun Manusia Kustom")),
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
                            CustomizerBtn::Back,
                        );
                    });

                // Face photo card
                panel
                    .spawn((
                        Node {
                            padding: UiRect::all(Val::Px(12.0)),
                            column_gap: Val::Px(12.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(BG_CARD),
                        BorderColor(BORDER_HAIRLINE),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            FacePreviewImage,
                            ImageNode::new(face_store.local_texture.clone()),
                            Node {
                                width: Val::Px(84.0),
                                height: Val::Px(84.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(8.0)),
                        ));

                        row.spawn(Node {
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn((
                                CustomizerStatusText,
                                Text::new(if face_store.local_source_bytes.is_some() {
                                    tr(
                                        lang,
                                        "Custom face photo active",
                                        "Foto wajah kustom aktif",
                                    )
                                } else {
                                    tr(
                                        lang,
                                        "Drop PNG/JPG/WebP onto window or upload",
                                        "Seret PNG/JPG/WebP ke jendela atau unggah",
                                    )
                                }),
                                TextFont {
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(TEXT_SECONDARY),
                            ));
                            col.spawn(Node {
                                column_gap: Val::Px(8.0),
                                flex_direction: FlexDirection::Row,
                                ..default()
                            })
                            .with_children(|btns| {
                                spawn_compact_button(
                                    btns,
                                    tr(lang, "Upload Photo", "Unggah Foto"),
                                    ButtonTone::Primary,
                                    CustomizerBtn::UploadFace,
                                );
                                spawn_compact_button(
                                    btns,
                                    tr(lang, "Reset", "Reset"),
                                    ButtonTone::Secondary,
                                    CustomizerBtn::ResetFace,
                                );
                            });
                        });
                    });

                // Crop & Filter row
                spawn_section_title(panel, tr(lang, "Face Framing & Style", "Posisi & Gaya Wajah"));
                panel
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_compact_button(row, "Zoom -", ButtonTone::Secondary, CustomizerBtn::ZoomOut);
                        spawn_compact_button(row, "Zoom +", ButtonTone::Secondary, CustomizerBtn::ZoomIn);
                        spawn_compact_button(row, tr(lang, "Up", "Atas"), ButtonTone::Secondary, CustomizerBtn::OffsetUp);
                        spawn_compact_button(row, tr(lang, "Down", "Bawah"), ButtonTone::Secondary, CustomizerBtn::OffsetDown);
                        spawn_compact_button(
                            row,
                            if custom.cartoonize_face {
                                tr(lang, "Cartoon: On", "Kartun: Ya")
                            } else {
                                tr(lang, "Cartoon: Off", "Kartun: Tidak")
                            },
                            ButtonTone::Secondary,
                            CustomizerBtn::ToggleCartoonize,
                        );
                    });

                spawn_section_title(panel, tr(lang, "Character & Kart", "Karakter & Kart"));
                spawn_styled_button(
                    panel,
                    &format!("{}: {}", tr(lang, "Hair Style", "Gaya Rambut"), custom.hair_style.label()),
                    ButtonTone::Secondary,
                    CustomizerBtn::CycleHair,
                );
                spawn_styled_button(
                    panel,
                    &format!("{}: {}", tr(lang, "Hair Color", "Warna Rambut"), preset_name(custom.hair_color, HAIR_PRESETS)),
                    ButtonTone::Secondary,
                    CustomizerBtn::CycleHairColor,
                );
                spawn_styled_button(
                    panel,
                    &format!("{}: {}", tr(lang, "Skin Tone", "Warna Kulit"), preset_name(custom.skin_tone, SKIN_PRESETS)),
                    ButtonTone::Secondary,
                    CustomizerBtn::CycleSkin,
                );
                spawn_styled_button(
                    panel,
                    &format!("{}: {}", tr(lang, "Suit Color", "Warna Baju"), preset_name(custom.outfit_color, OUTFIT_PRESETS)),
                    ButtonTone::Secondary,
                    CustomizerBtn::CycleOutfit,
                );
                spawn_styled_button(
                    panel,
                    &format!("{}: {}", tr(lang, "Accessory", "Aksesoris"), custom.accessory.label()),
                    ButtonTone::Secondary,
                    CustomizerBtn::CycleAccessory,
                );
                spawn_styled_button(
                    panel,
                    &format!("{}: {}", tr(lang, "Kart Color", "Warna Kart"), preset_name(custom.kart_color, KART_PRESETS)),
                    ButtonTone::Secondary,
                    CustomizerBtn::CycleKartColor,
                );

                panel.spawn((
                    Text::new(tr(
                        lang,
                        "Photo is cropped into an oval mask and shared on LAN",
                        "Foto dipotong oval dan dibagikan otomatis di LAN",
                    )),
                    TextFont {
                        font_size: 11.5,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));

                panel.spawn((Node { flex_grow: 1.0, ..default() },));
                panel
                    .spawn(Node {
                        column_gap: Val::Px(8.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_compact_button(
                            row,
                            tr(lang, "Race Now", "Mulai Balapan"),
                            ButtonTone::Primary,
                            CustomizerBtn::SaveAndRace,
                        );
                        spawn_compact_button(
                            row,
                            tr(lang, "Back", "Kembali"),
                            ButtonTone::Secondary,
                            CustomizerBtn::Back,
                        );
                    });
            });
        });
}

pub fn handle_customizer_actions(
    keys: Res<ButtonInput<KeyCode>>,
    interaction_q: Query<(&Interaction, &CustomizerBtn), (Changed<Interaction>, With<Button>)>,
    mut custom: ResMut<CustomHumanConfig>,
    mut settings: ResMut<RaceSettings>,
    controls: Res<ControlSettings>,
    mut face_store: ResMut<FaceTextureStore>,
    mut images: ResMut<Assets<Image>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        save_profile(&settings, &custom, &controls);
        next_state.set(AppState::MainMenu);
        return;
    }

    let mut needs_face_reprocess = false;

    for (interaction, btn) in &interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            CustomizerBtn::UploadFace => {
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
                                }
                                Err(err) => {
                                    face_store.last_error = Some(err);
                                }
                            }
                        }
                    }
                }
                #[cfg(target_os = "android")]
                {
                    face_store.last_error = Some(
                        "On Android, place image in app storage or use drag/drop bridge".into(),
                    );
                }
            }
            CustomizerBtn::ResetFace => {
                custom.face_image_path = None;
                custom.face_zoom = 1.25;
                custom.face_offset_y = 0.0;
                face_store.set_default_face(&mut images, custom.skin_tone);
            }
            CustomizerBtn::ZoomIn => {
                custom.face_zoom = (custom.face_zoom + 0.15).min(2.2);
                needs_face_reprocess = true;
            }
            CustomizerBtn::ZoomOut => {
                custom.face_zoom = (custom.face_zoom - 0.15).max(1.0);
                needs_face_reprocess = true;
            }
            CustomizerBtn::OffsetUp => {
                custom.face_offset_y = (custom.face_offset_y - 0.08).max(-0.35);
                needs_face_reprocess = true;
            }
            CustomizerBtn::OffsetDown => {
                custom.face_offset_y = (custom.face_offset_y + 0.08).min(0.35);
                needs_face_reprocess = true;
            }
            CustomizerBtn::ToggleCartoonize => {
                custom.cartoonize_face = !custom.cartoonize_face;
                needs_face_reprocess = true;
            }
            CustomizerBtn::CycleHair => {
                custom.hair_style = custom.hair_style.next();
            }
            CustomizerBtn::CycleHairColor => {
                custom.hair_color = cycle_preset(custom.hair_color, HAIR_PRESETS);
            }
            CustomizerBtn::CycleSkin => {
                custom.skin_tone = cycle_preset(custom.skin_tone, SKIN_PRESETS);
                needs_face_reprocess = true;
            }
            CustomizerBtn::CycleOutfit => {
                custom.outfit_color = cycle_preset(custom.outfit_color, OUTFIT_PRESETS);
            }
            CustomizerBtn::CycleAccessory => {
                custom.accessory = custom.accessory.next();
            }
            CustomizerBtn::CycleKartColor => {
                custom.kart_color = cycle_preset(custom.kart_color, KART_PRESETS);
            }
            CustomizerBtn::SaveAndRace => {
                settings.selected_character = CharacterId::CustomHuman;
                settings.is_lan_race = false;
                save_profile(&settings, &custom, &controls);
                next_state.set(AppState::LoadingTrack);
            }
            CustomizerBtn::Back => {
                save_profile(&settings, &custom, &controls);
                next_state.set(AppState::MainMenu);
            }
        }
    }

    if needs_face_reprocess {
        face_store.reprocess_local(
            &mut images,
            custom.face_zoom,
            custom.face_offset_y,
            custom.cartoonize_face,
            custom.skin_tone,
        );
    }
    if custom.is_changed() {
        save_profile(&settings, &custom, &controls);
    }
}

pub fn update_customizer_labels(
    custom: Res<CustomHumanConfig>,
    settings: Res<RaceSettings>,
    face_store: Res<FaceTextureStore>,
    btn_q: Query<(&CustomizerBtn, &Children), With<Button>>,
    mut text_q: Query<&mut Text, Without<CustomizerStatusText>>,
    mut preview_q: Query<&mut ImageNode, With<FacePreviewImage>>,
    mut status_q: Query<&mut Text, With<CustomizerStatusText>>,
) {
    if !custom.is_changed() && !face_store.is_changed() && !settings.is_changed() {
        return;
    }
    let lang = settings.language;

    for mut img in &mut preview_q {
        img.image = face_store.local_texture.clone();
    }

    if let Ok(mut status) = status_q.single_mut() {
        if let Some(ref err) = face_store.last_error {
            **status = err.clone();
        } else if face_store.local_source_bytes.is_some() {
            **status = format!(
                "{} (zoom {:.2}x)",
                tr(lang, "Custom face active", "Foto wajah aktif"),
                custom.face_zoom
            );
        } else {
            **status = tr(
                lang,
                "Drop PNG/JPG/WebP onto window or upload",
                "Seret PNG/JPG/WebP ke jendela atau unggah",
            )
            .to_string();
        }
    }

    for (btn, children) in &btn_q {
        let new_label = match btn {
            CustomizerBtn::ToggleCartoonize => Some(
                if custom.cartoonize_face {
                    tr(lang, "Cartoon: On", "Kartun: Ya")
                } else {
                    tr(lang, "Cartoon: Off", "Kartun: Tidak")
                }
                .to_string(),
            ),
            CustomizerBtn::CycleHair => Some(format!(
                "{}: {}",
                tr(lang, "Hair Style", "Gaya Rambut"),
                custom.hair_style.label()
            )),
            CustomizerBtn::CycleHairColor => Some(format!(
                "{}: {}",
                tr(lang, "Hair Color", "Warna Rambut"),
                preset_name(custom.hair_color, HAIR_PRESETS)
            )),
            CustomizerBtn::CycleSkin => Some(format!(
                "{}: {}",
                tr(lang, "Skin Tone", "Warna Kulit"),
                preset_name(custom.skin_tone, SKIN_PRESETS)
            )),
            CustomizerBtn::CycleOutfit => Some(format!(
                "{}: {}",
                tr(lang, "Suit Color", "Warna Baju"),
                preset_name(custom.outfit_color, OUTFIT_PRESETS)
            )),
            CustomizerBtn::CycleAccessory => Some(format!(
                "{}: {}",
                tr(lang, "Accessory", "Aksesoris"),
                custom.accessory.label()
            )),
            CustomizerBtn::CycleKartColor => Some(format!(
                "{}: {}",
                tr(lang, "Kart Color", "Warna Kart"),
                preset_name(custom.kart_color, KART_PRESETS)
            )),
            _ => None,
        };
        if let Some(lbl) = new_label {
            for child in children.iter() {
                if let Ok(mut t) = text_q.get_mut(child) {
                    **t = lbl.clone();
                }
            }
        }
    }
}
