use std::net::SocketAddr;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonState;
use bevy::prelude::*;

use crate::character::custom::CustomHumanConfig;
use crate::character::face_texture::FaceTextureStore;
use crate::config::save_profile;
use crate::controls::ControlSettings;
use crate::i18n::tr;
use crate::network::protocol::GAME_PORT;
use crate::network::{build_local_net_profile, LanRole, LanSession};
use crate::state::{AppState, BannerReturnState, MenuEntity, RaceSettings};
use crate::track::banners::{BannerConfig, SponsorBannerStore};
use crate::track::osm_import::CustomTrackStore;
use crate::ui::{
    spawn_compact_button, spawn_section_title, spawn_styled_button, ButtonTone, BG_CARD,
    BG_CONTROL, BG_PANEL, BORDER_HAIRLINE, SEMANTIC_GREEN, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
};

#[derive(Component)]
pub enum LobbyBtn {
    ToggleEditName,
    HostRoom,
    LeaveRoom,
    StartLanRace,
    CycleTrack,
    ReloadBanners,
    OpenBannerManager,
    ToggleEditIp,
    JoinManualIp,
    JoinDiscovered(SocketAddr),
    Back,
}

#[derive(Component)]
pub struct LobbyStatusText;

#[derive(Component)]
pub struct LobbyBannerStatusText;

#[derive(Component)]
pub struct LobbyNameText;

#[derive(Component)]
pub struct LobbyIpText;

#[derive(Component)]
pub struct LobbyTrackBtnText;

#[derive(Component)]
pub struct DiscoveredRoomsContainer;

#[derive(Component)]
pub struct PlayersRosterContainer;

pub fn setup_lobby(
    mut commands: Commands,
    mut settings: ResMut<RaceSettings>,
    mut lan: ResMut<LanSession>,
    banner_store: Res<SponsorBannerStore>,
    custom_tracks: Res<CustomTrackStore>,
) {
    settings.name_editing = false;
    lan.ip_editing = false;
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
                    width: Val::Px(510.0),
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
                            Text::new(tr(lang, "LAN Multiplayer", "Multiplayer LAN")),
                            TextFont {
                                font_size: 21.0,
                                ..default()
                            },
                            TextColor(TEXT_PRIMARY),
                        ));
                        spawn_compact_button(
                            hdr,
                            tr(lang, "Back (Esc)", "Kembali (Esc)"),
                            ButtonTone::Primary,
                            LobbyBtn::Back,
                        );
                    });

                // Driver name inline editor
                panel
                    .spawn(Node {
                        column_gap: Val::Px(8.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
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
                            LobbyBtn::ToggleEditName,
                            Node {
                                flex_grow: 1.0,
                                min_height: Val::Px(32.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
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
                                LobbyNameText,
                                Text::new(settings.player_name.clone()),
                                TextFont {
                                    font_size: 13.5,
                                    ..default()
                                },
                                TextColor(TEXT_PRIMARY),
                            ));
                        });
                    });

                panel.spawn((
                    LobbyStatusText,
                    Text::new(lan.status_text.clone()),
                    TextFont {
                        font_size: 12.5,
                        ..default()
                    },
                    TextColor(SEMANTIC_GREEN),
                ));
                panel.spawn((
                    LobbyBannerStatusText,
                    Text::new(format!(
                        "{}: {}",
                        tr(lang, "Track banners", "Banner lintasan"),
                        banner_store.source_label
                    )),
                    TextFont {
                        font_size: 11.5,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));

                panel
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_compact_button(
                            row,
                            tr(lang, "Host LAN Room", "Buat Room LAN"),
                            ButtonTone::Primary,
                            LobbyBtn::HostRoom,
                        );
                        spawn_compact_button(
                            row,
                            tr(lang, "Leave", "Keluar"),
                            ButtonTone::Secondary,
                            LobbyBtn::LeaveRoom,
                        );
                        spawn_compact_button(
                            row,
                            &format!(
                                "{}: {}",
                                tr(lang, "Track", "Lintasan"),
                                custom_tracks.label_for(settings.selected_track)
                            ),
                            ButtonTone::Secondary,
                            LobbyBtn::CycleTrack,
                        );
                        spawn_compact_button(
                            row,
                            tr(lang, "Manage Banners", "Atur Banner"),
                            ButtonTone::Primary,
                            LobbyBtn::OpenBannerManager,
                        );
                        spawn_compact_button(
                            row,
                            tr(lang, "Reload", "Muat Ulang"),
                            ButtonTone::Secondary,
                            LobbyBtn::ReloadBanners,
                        );
                    });

                spawn_section_title(panel, tr(lang, "Discovered LAN Rooms", "Room LAN Ditemukan"));
                panel.spawn((
                    DiscoveredRoomsContainer,
                    Node {
                        padding: UiRect::all(Val::Px(8.0)),
                        min_height: Val::Px(54.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor(BORDER_HAIRLINE),
                    BorderRadius::all(Val::Px(8.0)),
                ));

                spawn_section_title(
                    panel,
                    tr(
                        lang,
                        "Direct Connect (Click IP box to type)",
                        "Koneksi Langsung (Klik kotak IP untuk ketik)",
                    ),
                );
                panel
                    .spawn(Node {
                        column_gap: Val::Px(8.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Button,
                            ButtonTone::Secondary,
                            LobbyBtn::ToggleEditIp,
                            Node {
                                flex_grow: 1.0,
                                min_height: Val::Px(32.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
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
                                LobbyIpText,
                                Text::new(lan.manual_ip_input.clone()),
                                TextFont {
                                    font_size: 13.5,
                                    ..default()
                                },
                                TextColor(TEXT_PRIMARY),
                            ));
                        });

                        spawn_compact_button(
                            row,
                            tr(lang, "Join IP", "Gabung IP"),
                            ButtonTone::Primary,
                            LobbyBtn::JoinManualIp,
                        );
                    });

                spawn_section_title(panel, tr(lang, "Players in Room", "Pemain di Room"));
                panel.spawn((
                    PlayersRosterContainer,
                    Node {
                        padding: UiRect::all(Val::Px(8.0)),
                        min_height: Val::Px(72.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BG_CARD),
                    BorderColor(BORDER_HAIRLINE),
                    BorderRadius::all(Val::Px(8.0)),
                ));

                panel.spawn((Node { flex_grow: 1.0, ..default() },));

                spawn_styled_button(
                    panel,
                    tr(lang, "Start LAN Race (Host)", "Mulai Balap LAN (Host)"),
                    ButtonTone::Primary,
                    LobbyBtn::StartLanRace,
                );
                spawn_styled_button(
                    panel,
                    tr(lang, "Back", "Kembali"),
                    ButtonTone::Secondary,
                    LobbyBtn::Back,
                );
            });
        });
}

pub fn handle_lobby_actions(
    interaction_q: Query<(&Interaction, &LobbyBtn), (Changed<Interaction>, With<Button>)>,
    mut lan: ResMut<LanSession>,
    mut settings: ResMut<RaceSettings>,
    mut custom: ResMut<CustomHumanConfig>,
    controls: Res<ControlSettings>,
    face_store: Res<FaceTextureStore>,
    custom_tracks: Res<CustomTrackStore>,
    mut banner_store: ResMut<SponsorBannerStore>,
    mut banner_return: ResMut<BannerReturnState>,
    mut images: ResMut<Assets<Image>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let lang = settings.language;

    for (interaction, btn) in &interaction_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match btn {
            LobbyBtn::ToggleEditName => {
                lan.ip_editing = false;
                settings.name_editing = !settings.name_editing;
                if !settings.name_editing {
                    finalize_player_name(&mut settings, &mut custom, &controls);
                }
            }
            LobbyBtn::HostRoom => {
                lan.ip_editing = false;
                if settings.name_editing {
                    settings.name_editing = false;
                    finalize_player_name(&mut settings, &mut custom, &controls);
                }
                let profile = build_local_net_profile(1, &settings, &custom, &face_store);
                lan.host_room(profile, face_store.local_lan_jpeg.as_deref());
            }
            LobbyBtn::LeaveRoom => {
                lan.ip_editing = false;
                settings.name_editing = false;
                lan.leave_room();
                lan.ensure_browser_socket();
            }
            LobbyBtn::CycleTrack => {
                if lan.role != LanRole::Client {
                    settings.selected_track = custom_tracks.next_track(settings.selected_track);
                }
            }
            LobbyBtn::OpenBannerManager => {
                settings.name_editing = false;
                banner_return.0 = AppState::LanLobby;
                next_state.set(AppState::BannerManager);
            }
            LobbyBtn::ReloadBanners => {
                banner_store.config = BannerConfig::load();
                banner_store.load_local_and_trigger_network(&mut images);
            }
            LobbyBtn::ToggleEditIp => {
                if settings.name_editing {
                    settings.name_editing = false;
                    finalize_player_name(&mut settings, &mut custom, &controls);
                }
                lan.ip_editing = !lan.ip_editing;
            }
            LobbyBtn::JoinManualIp => {
                lan.ip_editing = false;
                if settings.name_editing {
                    settings.name_editing = false;
                    finalize_player_name(&mut settings, &mut custom, &controls);
                }
                let trimmed = lan.manual_ip_input.trim();
                let addr_res: Result<SocketAddr, _> = if trimmed.contains(':') {
                    trimmed.parse()
                } else {
                    format!("{trimmed}:{GAME_PORT}").parse()
                };
                match addr_res {
                    Ok(addr) => {
                        let profile =
                            build_local_net_profile(0, &settings, &custom, &face_store);
                        lan.join_room(addr, profile, face_store.local_lan_jpeg.as_deref());
                    }
                    Err(_) => {
                        lan.status_text = tr(
                            lang,
                            "Invalid IPv4 address format",
                            "Format alamat IPv4 tidak valid",
                        )
                        .to_string();
                    }
                }
            }
            LobbyBtn::JoinDiscovered(addr) => {
                lan.ip_editing = false;
                if settings.name_editing {
                    settings.name_editing = false;
                    finalize_player_name(&mut settings, &mut custom, &controls);
                }
                let profile = build_local_net_profile(0, &settings, &custom, &face_store);
                lan.join_room(*addr, profile, face_store.local_lan_jpeg.as_deref());
            }
            LobbyBtn::StartLanRace => {
                if settings.name_editing {
                    settings.name_editing = false;
                    finalize_player_name(&mut settings, &mut custom, &controls);
                }
                let custom_def = custom_tracks.get(settings.selected_track).cloned();
                if lan.start_lan_race(settings.selected_track, settings.total_laps, custom_def) {
                    settings.is_lan_race = true;
                    next_state.set(AppState::LoadingTrack);
                } else {
                    lan.status_text = tr(
                        lang,
                        "Host a room first before starting a LAN race",
                        "Buat room host dulu sebelum mulai balapan LAN",
                    )
                    .to_string();
                }
            }
            LobbyBtn::Back => {
                if settings.name_editing {
                    settings.name_editing = false;
                    finalize_player_name(&mut settings, &mut custom, &controls);
                }
                lan.ip_editing = false;
                lan.leave_room();
                next_state.set(AppState::MainMenu);
            }
        }
    }
}

fn finalize_player_name(
    settings: &mut RaceSettings,
    custom: &mut CustomHumanConfig,
    controls: &ControlSettings,
) {
    let trimmed = settings.player_name.trim();
    if trimmed.is_empty() {
        settings.player_name = "Driver".to_string();
    } else {
        settings.player_name = trimmed.to_string();
    }
    custom.name = settings.player_name.clone();
    save_profile(settings, custom, controls);
}

pub fn handle_lobby_ip_typing(
    mut key_events: EventReader<KeyboardInput>,
    mut lan: ResMut<LanSession>,
    mut settings: ResMut<RaceSettings>,
    mut custom: ResMut<CustomHumanConfig>,
    controls: Res<ControlSettings>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if !lan.ip_editing && !settings.name_editing {
        for ev in key_events.read() {
            if ev.state == ButtonState::Pressed && ev.key_code == KeyCode::Escape {
                lan.leave_room();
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
        if settings.name_editing {
            match &ev.logical_key {
                Key::Backspace => {
                    settings.player_name.pop();
                }
                Key::Enter | Key::Escape => {
                    settings.name_editing = false;
                    finalize_player_name(&mut settings, &mut custom, &controls);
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
        } else if lan.ip_editing {
            match &ev.logical_key {
                Key::Backspace => {
                    lan.manual_ip_input.pop();
                }
                Key::Enter | Key::Escape => {
                    lan.ip_editing = false;
                }
                Key::Character(s) => {
                    for ch in s.chars() {
                        if (ch.is_ascii_digit() || ch == '.' || ch == ':')
                            && lan.manual_ip_input.len() < 24
                        {
                            lan.manual_ip_input.push(ch);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

pub fn refresh_lobby_dynamic_lists(
    mut commands: Commands,
    lan: Res<LanSession>,
    settings: Res<RaceSettings>,
    banner_store: Res<SponsorBannerStore>,
    custom_tracks: Res<CustomTrackStore>,
    mut status_q: Query<&mut Text, With<LobbyStatusText>>,
    mut banner_q: Query<
        &mut Text,
        (With<LobbyBannerStatusText>, Without<LobbyStatusText>),
    >,
    mut name_q: Query<
        &mut Text,
        (
            With<LobbyNameText>,
            Without<LobbyStatusText>,
            Without<LobbyBannerStatusText>,
        ),
    >,
    mut ip_q: Query<
        &mut Text,
        (
            With<LobbyIpText>,
            Without<LobbyStatusText>,
            Without<LobbyBannerStatusText>,
            Without<LobbyNameText>,
        ),
    >,
    btn_q: Query<(&LobbyBtn, &Children), With<Button>>,
    mut any_text: Query<
        &mut Text,
        (
            Without<LobbyStatusText>,
            Without<LobbyBannerStatusText>,
            Without<LobbyNameText>,
            Without<LobbyIpText>,
        ),
    >,
    rooms_container: Query<Entity, With<DiscoveredRoomsContainer>>,
    roster_container: Query<Entity, With<PlayersRosterContainer>>,
    children_q: Query<&Children>,
) {
    let lang = settings.language;

    if let Ok(mut t) = status_q.single_mut() {
        **t = lan.status_text.clone();
    }
    if let Ok(mut t) = banner_q.single_mut() {
        **t = format!(
            "{}: {}",
            tr(lang, "Track banners", "Banner lintasan"),
            banner_store.source_label
        );
    }
    if let Ok(mut t) = name_q.single_mut() {
        **t = if settings.name_editing {
            format!("{}|", settings.player_name)
        } else {
            settings.player_name.clone()
        };
    }
    if let Ok(mut t) = ip_q.single_mut() {
        **t = if lan.ip_editing {
            format!("{}|", lan.manual_ip_input)
        } else {
            lan.manual_ip_input.clone()
        };
    }

    if settings.is_changed() {
        for (btn, children) in &btn_q {
            if matches!(btn, LobbyBtn::CycleTrack) {
                for child in children.iter() {
                    if let Ok(mut t) = any_text.get_mut(child) {
                        **t = format!(
                            "{}: {}",
                            tr(lang, "Track", "Lintasan"),
                            custom_tracks.label_for(settings.selected_track)
                        );
                    }
                }
            }
        }
    }

    if !lan.is_changed() {
        return;
    }

    // Rebuild discovered rooms list
    if let Ok(container) = rooms_container.single() {
        if let Ok(kids) = children_q.get(container) {
            for k in kids.iter() {
                commands.entity(k).despawn();
            }
        }
        commands.entity(container).with_children(|parent| {
            if lan.discovered_rooms.is_empty() {
                parent.spawn((
                    Text::new(tr(
                        lang,
                        "Scanning local network on UDP 37421...",
                        "Memindai jaringan lokal di UDP 37421...",
                    )),
                    TextFont {
                        font_size: 12.5,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));
            } else {
                for room in &lan.discovered_rooms {
                    let label = format!(
                        "{}  |  {}  ({}/{})",
                        room.beacon.room_name,
                        room.beacon.track.label(),
                        room.beacon.player_count,
                        room.beacon.max_players
                    );
                    spawn_styled_button(
                        parent,
                        &label,
                        ButtonTone::Secondary,
                        LobbyBtn::JoinDiscovered(room.addr),
                    );
                }
            }
        });
    }

    // Rebuild player roster
    if let Ok(container) = roster_container.single() {
        if let Ok(kids) = children_q.get(container) {
            for k in kids.iter() {
                commands.entity(k).despawn();
            }
        }
        commands.entity(container).with_children(|parent| {
            if lan.lobby_players.is_empty() {
                parent.spawn((
                    Text::new(tr(
                        lang,
                        "No players connected yet",
                        "Belum ada pemain terhubung",
                    )),
                    TextFont {
                        font_size: 12.5,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));
            } else {
                for p in &lan.lobby_players {
                    let face_tag = if p.has_face_photo {
                        if lan.face_synced_ids.contains(&p.player_id) {
                            tr(lang, " | Face ready", " | Wajah siap")
                        } else {
                            tr(lang, " | Syncing face...", " | Sinkron wajah...")
                        }
                    } else {
                        ""
                    };
                    parent.spawn((
                        Text::new(format!(
                            "#{}  {}  ({}){}",
                            p.player_id,
                            p.name,
                            p.character.label(),
                            face_tag
                        )),
                        TextFont {
                            font_size: 12.5,
                            ..default()
                        },
                        TextColor(TEXT_SECONDARY),
                    ));
                }
            }
        });
    }
}
