use bevy::prelude::*;
use bevy::window::FileDragAndDrop;

use crate::i18n::tr;
use crate::state::{BannerReturnState, MenuEntity, RaceSettings};
use crate::track::banners::SponsorBannerStore;
use crate::ui::{
    spawn_compact_button, spawn_section_title, ButtonTone, BG_CARD, BG_PANEL, BORDER_HAIRLINE,
    SEMANTIC_GREEN, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};

#[derive(Component)]
pub enum BannerMgrBtn {
    UploadBanners,
    RotateDown,
    RotateUp,
    ResetDefaults,
    Remove(usize),
    Back,
}

#[derive(Component)]
pub struct BannerMgrStatusText;

#[derive(Component)]
pub struct BannerRotateText;

#[derive(Component)]
pub struct BannerMgrListContainer;

pub fn setup_banner_manager(
    mut commands: Commands,
    banner_store: Res<SponsorBannerStore>,
    settings: Res<RaceSettings>,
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
                    width: Val::Px(560.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(7.0),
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
                            Text::new(tr(lang, "Sponsor Banner Manager", "Manajer Banner Sponsor")),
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
                            BannerMgrBtn::Back,
                        );
                    });

                panel.spawn((
                    BannerMgrStatusText,
                    Text::new(format!(
                        "{}: {} | {}",
                        tr(lang, "Active", "Aktif"),
                        banner_store.source_label,
                        tr(
                            lang,
                            "Auto-synced to all LAN players when hosting",
                            "Otomatis tersinkron ke semua pemain LAN saat host",
                        )
                    )),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(SEMANTIC_GREEN),
                ));

                panel
                    .spawn(Node {
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(8.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_compact_button(
                            row,
                            tr(lang, "+ Upload Banner(s)", "+ Unggah Banner"),
                            ButtonTone::Primary,
                            BannerMgrBtn::UploadBanners,
                        );
                        spawn_compact_button(
                            row,
                            tr(lang, "Rotate -", "Rotasi -"),
                            ButtonTone::Secondary,
                            BannerMgrBtn::RotateDown,
                        );
                        spawn_compact_button(
                            row,
                            tr(lang, "Rotate +", "Rotasi +"),
                            ButtonTone::Secondary,
                            BannerMgrBtn::RotateUp,
                        );
                        spawn_compact_button(
                            row,
                            tr(lang, "Reset Defaults", "Reset Default"),
                            ButtonTone::Secondary,
                            BannerMgrBtn::ResetDefaults,
                        );
                    });

                panel.spawn((
                    BannerRotateText,
                    Text::new(format!(
                        "{}: {:.0}s  |  {}",
                        tr(lang, "Billboard rotation interval", "Interval rotasi papan iklan"),
                        banner_store.config.rotate_seconds,
                        tr(
                            lang,
                            "Drop PNG/JPG/WebP onto window (512x128 recommended)",
                            "Seret PNG/JPG/WebP ke jendela (disarankan 512x128)",
                        )
                    )),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));

                spawn_section_title(
                    panel,
                    tr(
                        lang,
                        "Active Trackside Billboards (Max 8)",
                        "Papan Iklan Sisi Lintasan Aktif (Maks 8)",
                    ),
                );
                panel.spawn((
                    BannerMgrListContainer,
                    Node {
                        padding: UiRect::all(Val::Px(10.0)),
                        min_height: Val::Px(240.0),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(1.0)),
                        overflow: Overflow::clip_y(),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor(BORDER_HAIRLINE),
                    BorderRadius::all(Val::Px(8.0)),
                ));

                spawn_compact_button(
                    panel,
                    tr(lang, "Back", "Kembali"),
                    ButtonTone::Secondary,
                    BannerMgrBtn::Back,
                );
            });
        });
}

pub fn handle_banner_manager_actions(
    keys: Res<ButtonInput<KeyCode>>,
    interaction_q: Query<(&Interaction, &BannerMgrBtn), (Changed<Interaction>, With<Button>)>,
    mut banner_store: ResMut<SponsorBannerStore>,
    mut images: ResMut<Assets<Image>>,
    return_state: Res<BannerReturnState>,
    mut next_state: ResMut<NextState<crate::state::AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(return_state.0);
        return;
    }
    for (interaction, btn) in &interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            BannerMgrBtn::UploadBanners => {
                #[cfg(not(target_os = "android"))]
                {
                    if let Some(paths) = rfd::FileDialog::new()
                        .add_filter("Banner Images", &["png", "jpg", "jpeg", "webp"])
                        .pick_files()
                    {
                        banner_store.add_banner_files(&mut images, &paths);
                    }
                }
            }
            BannerMgrBtn::RotateDown => {
                let next = banner_store.config.rotate_seconds - 5.0;
                banner_store.set_rotate_seconds(next);
            }
            BannerMgrBtn::RotateUp => {
                let next = banner_store.config.rotate_seconds + 5.0;
                banner_store.set_rotate_seconds(next);
            }
            BannerMgrBtn::ResetDefaults => {
                banner_store.clear_custom_banners(&mut images);
            }
            BannerMgrBtn::Remove(idx) => {
                banner_store.remove_banner(&mut images, *idx);
            }
            BannerMgrBtn::Back => {
                next_state.set(return_state.0);
            }
        }
    }
}

pub fn handle_banner_drag_and_drop(
    mut events: EventReader<FileDragAndDrop>,
    mut banner_store: ResMut<SponsorBannerStore>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut dropped = Vec::new();
    for ev in events.read() {
        if let FileDragAndDrop::DroppedFile { path_buf, .. } = ev {
            dropped.push(path_buf.clone());
        }
    }
    if !dropped.is_empty() {
        banner_store.add_banner_files(&mut images, &dropped);
    }
}

pub fn refresh_banner_manager_ui(
    mut commands: Commands,
    banner_store: Res<SponsorBannerStore>,
    settings: Res<RaceSettings>,
    mut status_q: Query<&mut Text, With<BannerMgrStatusText>>,
    mut rot_q: Query<&mut Text, (With<BannerRotateText>, Without<BannerMgrStatusText>)>,
    list_q: Query<Entity, With<BannerMgrListContainer>>,
    children_q: Query<&Children>,
    mut last_rev: Local<u64>,
) {
    let lang = settings.language;
    if let Ok(mut t) = status_q.single_mut() {
        **t = format!(
            "{}: {} | {}",
            tr(lang, "Active", "Aktif"),
            banner_store.source_label,
            tr(
                lang,
                "Auto-synced to all LAN players when hosting",
                "Otomatis tersinkron ke semua pemain LAN saat host",
            )
        );
    }
    if let Ok(mut t) = rot_q.single_mut() {
        **t = format!(
            "{}: {:.0}s  |  {}",
            tr(lang, "Billboard rotation interval", "Interval rotasi papan iklan"),
            banner_store.config.rotate_seconds,
            tr(
                lang,
                "Drop PNG/JPG/WebP onto window (512x128 recommended)",
                "Seret PNG/JPG/WebP ke jendela (disarankan 512x128)",
            )
        );
    }

    let Ok(container) = list_q.single() else {
        *last_rev = u64::MAX;
        return;
    };

    let needs_rebuild = *last_rev != banner_store.revision
        || children_q.get(container).map(|c| c.is_empty()).unwrap_or(true);
    if !needs_rebuild {
        return;
    }
    *last_rev = banner_store.revision;

    if let Ok(kids) = children_q.get(container) {
        for k in kids.iter() {
            commands.entity(k).despawn();
        }
    }

    commands.entity(container).with_children(|parent| {
        for (idx, tex) in banner_store.textures.iter().enumerate() {
            let title = banner_store
                .titles
                .get(idx)
                .cloned()
                .unwrap_or_else(|| format!("Banner #{}", idx + 1));
            parent
                .spawn((
                    Node {
                        padding: UiRect::all(Val::Px(6.0)),
                        column_gap: Val::Px(10.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BG_PANEL),
                    BorderColor(BORDER_HAIRLINE),
                    BorderRadius::all(Val::Px(6.0)),
                ))
                .with_children(|row| {
                    row.spawn((
                        ImageNode::new(tex.clone()),
                        Node {
                            width: Val::Px(160.0),
                            height: Val::Px(40.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(4.0)),
                    ));
                    row.spawn((
                        Text::new(format!("#{}  {}", idx + 1, title)),
                        TextFont {
                            font_size: 12.0,
                            ..default()
                        },
                        TextColor(TEXT_SECONDARY),
                        Node {
                            flex_grow: 1.0,
                            ..default()
                        },
                    ));
                    if !banner_store.is_default {
                        spawn_compact_button(
                            row,
                            tr(lang, "Remove", "Hapus"),
                            ButtonTone::Secondary,
                            BannerMgrBtn::Remove(idx),
                        );
                    }
                });
        }
    });
}
