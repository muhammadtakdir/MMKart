pub mod protocol;
pub mod transport;

use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;

use bevy::prelude::*;

use crate::character::custom::CustomHumanConfig;
use crate::character::face_texture::FaceTextureStore;
use crate::kart::{Kart, LocalPlayerKart, RaceClock, RemotePlayerKart};
use crate::network::protocol::{
    sanitize_profile, split_banner_chunks, split_face_chunks, DiscoveryBeacon, FaceReassembler,
    KartStatePacket, NetPacket, PlayerNetProfile, GAME_PORT, MAX_LAN_PLAYERS,
};
use crate::network::transport::{detect_local_lan_ip, LanTransport};
use crate::state::{AppState, CharacterId, RaceSettings, TrackId};
use crate::track::banners::{SponsorBannerStore, MAX_BANNERS};
use crate::track::osm_import::{sanitize_remote_custom_track, CustomTrackDef, CustomTrackStore};
use crate::track::preview::TrackPreviewStore;
use crate::track::ActiveTrack;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LanRole {
    #[default]
    Offline,
    Host,
    Client,
}

#[derive(Debug, Clone)]
pub struct DiscoveredRoom {
    pub addr: SocketAddr,
    pub beacon: DiscoveryBeacon,
    pub last_seen: f64,
}

#[derive(Resource)]
pub struct LanSession {
    pub role: LanRole,
    pub local_player_id: u32,
    pub local_ip: String,
    pub host_port: u16,
    pub host_addr: Option<SocketAddr>,
    pub status_text: String,
    pub lobby_players: Vec<PlayerNetProfile>,
    pub grid_players: Vec<PlayerNetProfile>,
    pub discovered_rooms: Vec<DiscoveredRoom>,
    pub manual_ip_input: String,
    pub ip_editing: bool,
    pub face_synced_ids: HashSet<u32>,
    transport: Option<LanTransport>,
    clients: HashMap<SocketAddr, u32>,
    next_client_id: u32,
    beacon_timer: f32,
    sync_timer: f32,
    snapshot_tick: u32,
    face_reassemblers: HashMap<u32, FaceReassembler>,
    raw_face_jpegs: HashMap<u32, Vec<u8>>,
    banner_reassemblers: HashMap<u8, FaceReassembler>,
    last_broadcast_banner_rev: u64,
}

impl Default for LanSession {
    fn default() -> Self {
        Self {
            role: LanRole::Offline,
            local_player_id: 1,
            local_ip: detect_local_lan_ip(),
            host_port: GAME_PORT,
            host_addr: None,
            status_text: "Ready to host or join a LAN room".to_string(),
            lobby_players: Vec::new(),
            grid_players: Vec::new(),
            discovered_rooms: Vec::new(),
            manual_ip_input: "127.0.0.1".to_string(),
            ip_editing: false,
            face_synced_ids: HashSet::new(),
            transport: None,
            clients: HashMap::new(),
            next_client_id: 2,
            beacon_timer: 0.0,
            sync_timer: 0.0,
            snapshot_tick: 0,
            face_reassemblers: HashMap::new(),
            raw_face_jpegs: HashMap::new(),
            banner_reassemblers: HashMap::new(),
            last_broadcast_banner_rev: 0,
        }
    }
}

impl LanSession {
    pub fn ensure_browser_socket(&mut self) {
        if self.transport.is_none() {
            if let Ok(t) = LanTransport::bind_client() {
                self.transport = Some(t);
            }
        }
    }

    pub fn host_room(
        &mut self,
        mut profile: PlayerNetProfile,
        face_jpeg: Option<&[u8]>,
    ) {
        self.leave_room();
        match LanTransport::bind_host() {
            Ok(transport) => {
                self.host_port = transport.game_port;
                self.role = LanRole::Host;
                self.local_player_id = 1;
                profile.player_id = 1;
                self.lobby_players = vec![profile];
                self.clients.clear();
                self.next_client_id = 2;
                self.face_synced_ids.clear();
                self.face_reassemblers.clear();
                self.raw_face_jpegs.clear();
                if let Some(bytes) = face_jpeg {
                    self.raw_face_jpegs.insert(1, bytes.to_vec());
                    self.face_synced_ids.insert(1);
                }
                self.status_text = format!(
                    "Hosting room at {}:{}",
                    self.local_ip, self.host_port
                );
                self.transport = Some(transport);
            }
            Err(err) => {
                self.status_text = err;
            }
        }
    }

    pub fn join_room(
        &mut self,
        addr: SocketAddr,
        profile: PlayerNetProfile,
        face_jpeg: Option<&[u8]>,
    ) {
        self.leave_room();
        match LanTransport::bind_client() {
            Ok(transport) => {
                self.role = LanRole::Client;
                self.host_addr = Some(addr);
                self.local_player_id = 0;
                self.lobby_players.clear();
                self.face_synced_ids.clear();
                self.face_reassemblers.clear();
                self.raw_face_jpegs.clear();
                if let Some(bytes) = face_jpeg {
                    self.raw_face_jpegs.insert(0, bytes.to_vec());
                }
                transport.send_packet(addr, &NetPacket::JoinRequest { profile });
                self.status_text = format!("Connecting to {addr}...");
                self.transport = Some(transport);
            }
            Err(err) => {
                self.status_text = err;
            }
        }
    }

    pub fn leave_room(&mut self) {
        if let Some(ref transport) = self.transport {
            match self.role {
                LanRole::Client => {
                    if let Some(addr) = self.host_addr {
                        transport.send_packet(
                            addr,
                            &NetPacket::Leave {
                                player_id: self.local_player_id,
                            },
                        );
                    }
                }
                LanRole::Host => {
                    for &addr in self.clients.keys() {
                        transport.send_packet(addr, &NetPacket::Leave { player_id: 1 });
                    }
                }
                LanRole::Offline => {}
            }
        }
        self.role = LanRole::Offline;
        self.host_addr = None;
        self.lobby_players.clear();
        self.grid_players.clear();
        self.clients.clear();
        self.transport = None;
        self.status_text = "Ready to host or join a LAN room".to_string();
    }

    pub fn start_lan_race(
        &mut self,
        track: TrackId,
        total_laps: u8,
        custom_track: Option<CustomTrackDef>,
    ) -> bool {
        if self.role != LanRole::Host || self.lobby_players.is_empty() {
            return false;
        }
        self.grid_players = self.lobby_players.clone();
        let pkt = NetPacket::StartRace {
            track,
            total_laps,
            grid: self.grid_players.clone(),
            custom_track,
        };
        if let Some(ref transport) = self.transport {
            for &addr in self.clients.keys() {
                transport.send_packet(addr, &pkt);
            }
        }
        true
    }
}

pub fn build_local_net_profile(
    player_id: u32,
    settings: &RaceSettings,
    custom: &CustomHumanConfig,
    face_store: &FaceTextureStore,
) -> PlayerNetProfile {
    let name = if settings.selected_character == CharacterId::CustomHuman {
        custom.name.clone()
    } else {
        settings.player_name.clone()
    };
    PlayerNetProfile {
        player_id,
        name,
        character: settings.selected_character,
        custom: custom.clone(),
        has_face_photo: face_store.local_lan_jpeg.is_some(),
    }
}

pub struct NetworkPlugin;

impl Plugin for NetworkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LanSession>()
            .add_systems(OnEnter(AppState::LanLobby), enter_lan_lobby)
            .add_systems(
                Update,
                poll_lan_discovery_and_packets.run_if(
                    in_state(AppState::LanLobby)
                        .or(in_state(AppState::LoadingTrack))
                        .or(in_state(AppState::Racing)),
                ),
            )
            .add_systems(
                Update,
                sync_race_karts_lan.run_if(in_state(AppState::Racing)),
            );
    }
}

fn enter_lan_lobby(mut lan: ResMut<LanSession>) {
    lan.ensure_browser_socket();
}

fn poll_lan_discovery_and_packets(
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut lan: ResMut<LanSession>,
    mut settings: ResMut<RaceSettings>,
    mut face_store: ResMut<FaceTextureStore>,
    mut banner_store: ResMut<SponsorBannerStore>,
    mut custom_tracks: ResMut<CustomTrackStore>,
    mut track_previews: ResMut<TrackPreviewStore>,
    mut images: ResMut<Assets<Image>>,
    mut remote_karts: Query<(&mut Kart, &mut RemotePlayerKart)>,
    mut race_clock: ResMut<RaceClock>,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs_f64();

    let (beacons, packets) = {
        let Some(ref transport) = lan.transport else {
            return;
        };
        (transport.recv_beacons(), transport.recv_packets())
    };

    // Update discovered LAN rooms while in lobby
    if *state.get() == AppState::LanLobby {
        for (src_addr, beacon) in beacons {
            let game_addr = SocketAddr::new(src_addr.ip(), beacon.game_port);
            if let Some(existing) = lan
                .discovered_rooms
                .iter_mut()
                .find(|r| r.addr == game_addr)
            {
                existing.beacon = beacon;
                existing.last_seen = now;
            } else if lan.discovered_rooms.len() < 32 {
                lan.discovered_rooms.push(DiscoveredRoom {
                    addr: game_addr,
                    beacon,
                    last_seen: now,
                });
            }
        }
        lan.discovered_rooms.retain(|r| now - r.last_seen < 4.5);

        // Host broadcasts discovery beacon & lobby roster every 1.0s
        if lan.role == LanRole::Host {
            lan.beacon_timer += dt;
            if lan.beacon_timer >= 1.0 {
                lan.beacon_timer = 0.0;
                let host_name = lan
                    .lobby_players
                    .first()
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| "Host".into());
                let beacon = DiscoveryBeacon {
                    room_name: format!("{host_name}'s Room"),
                    host_name,
                    track: settings.selected_track,
                    player_count: lan.lobby_players.len() as u8,
                    max_players: settings.total_karts as u8,
                    game_port: lan.host_port,
                };
                let sync_pkt = NetPacket::LobbySync {
                    track: settings.selected_track,
                    players: lan.lobby_players.clone(),
                };
                let addrs: Vec<SocketAddr> = lan.clients.keys().copied().collect();
                if let Some(ref transport) = lan.transport {
                    transport.broadcast_beacon(&beacon);
                    for addr in addrs {
                        transport.send_packet(addr, &sync_pkt);
                    }
                }
            }
        }
    }

    // Handle incoming game packets
    for (src_addr, pkt) in packets {
        match pkt {
            NetPacket::JoinRequest { mut profile } if lan.role == LanRole::Host => {
                sanitize_profile(&mut profile);
                let assigned_id = if let Some(&existing_id) = lan.clients.get(&src_addr) {
                    existing_id
                } else {
                    if lan.lobby_players.len() >= MAX_LAN_PLAYERS {
                        continue;
                    }
                    let id = lan.next_client_id;
                    lan.next_client_id += 1;
                    lan.clients.insert(src_addr, id);
                    id
                };
                profile.player_id = assigned_id;

                if let Some(existing) = lan
                    .lobby_players
                    .iter_mut()
                    .find(|p| p.player_id == assigned_id)
                {
                    *existing = profile.clone();
                } else {
                    lan.lobby_players.push(profile.clone());
                }

                let accept = NetPacket::JoinAccept {
                    assigned_id,
                    track: settings.selected_track,
                    players: lan.lobby_players.clone(),
                };
                let sync = NetPacket::LobbySync {
                    track: settings.selected_track,
                    players: lan.lobby_players.clone(),
                };

                // Collect existing stored face JPEGs to send to the new joiner
                let stored_faces: Vec<(u32, Vec<u8>)> = lan
                    .raw_face_jpegs
                    .iter()
                    .filter(|(pid, _)| **pid != assigned_id)
                    .map(|(pid, b)| (*pid, b.clone()))
                    .collect();

                let other_clients: Vec<SocketAddr> = lan
                    .clients
                    .keys()
                    .copied()
                    .filter(|&a| a != src_addr)
                    .collect();

                if let Some(ref transport) = lan.transport {
                    transport.send_packet(src_addr, &accept);
                    for (pid, jpeg) in stored_faces {
                        for chunk in split_face_chunks(pid, &jpeg) {
                            transport.send_packet(src_addr, &chunk);
                        }
                    }
                    let total_banners = banner_store.lan_jpegs.len() as u8;
                    for (idx, b_jpeg) in banner_store.lan_jpegs.iter().enumerate() {
                        for chunk in split_banner_chunks(idx as u8, total_banners, b_jpeg) {
                            transport.send_packet(src_addr, &chunk);
                        }
                    }
                    for other in other_clients {
                        transport.send_packet(other, &sync);
                    }
                }
                lan.last_broadcast_banner_rev = banner_store.revision;
                lan.status_text = format!(
                    "Hosting ({} players) at {}:{}",
                    lan.lobby_players.len(),
                    lan.local_ip,
                    lan.host_port
                );
            }

            NetPacket::JoinAccept {
                assigned_id,
                track,
                mut players,
            } if lan.role == LanRole::Client && lan.host_addr == Some(src_addr) => {
                players.truncate(MAX_LAN_PLAYERS);
                for p in &mut players {
                    sanitize_profile(p);
                }
                lan.local_player_id = assigned_id;
                lan.lobby_players = players;
                settings.selected_track = track;
                lan.status_text = format!("Joined room as Player #{assigned_id}");

                // Upload local face photo chunks to Host if present
                if let Some(jpeg) = face_store.local_lan_jpeg.clone() {
                    lan.face_synced_ids.insert(assigned_id);
                    if let Some(ref transport) = lan.transport {
                        for chunk in split_face_chunks(assigned_id, &jpeg) {
                            transport.send_packet(src_addr, &chunk);
                        }
                    }
                }
            }

            NetPacket::LobbySync { track, mut players }
                if lan.role == LanRole::Client && lan.host_addr == Some(src_addr) =>
            {
                players.truncate(MAX_LAN_PLAYERS);
                for p in &mut players {
                    sanitize_profile(p);
                }
                settings.selected_track = track;
                lan.lobby_players = players;
            }

            NetPacket::FaceChunk {
                player_id,
                chunk_idx,
                total_chunks,
                data,
            } => {
                // Authenticate sender: Host verifies src_addr owns player_id; Client verifies packet came from Host
                let sender_authorized = match lan.role {
                    LanRole::Host => lan.clients.get(&src_addr) == Some(&player_id),
                    LanRole::Client => {
                        lan.host_addr == Some(src_addr)
                            && lan.lobby_players.iter().any(|p| p.player_id == player_id)
                    }
                    LanRole::Offline => false,
                };
                if !sender_authorized {
                    continue;
                }

                let completed = lan
                    .face_reassemblers
                    .entry(player_id)
                    .or_default()
                    .push_chunk(chunk_idx, total_chunks, data);

                if let Some(jpeg_bytes) = completed {
                    if face_store
                        .store_remote_jpeg(&mut images, player_id, &jpeg_bytes)
                        .is_ok()
                    {
                        lan.face_synced_ids.insert(player_id);
                    }
                    if lan.role == LanRole::Host {
                        lan.raw_face_jpegs.insert(player_id, jpeg_bytes.clone());
                        let relay_addrs: Vec<SocketAddr> = lan
                            .clients
                            .keys()
                            .copied()
                            .filter(|&a| a != src_addr)
                            .collect();
                        if let Some(ref transport) = lan.transport {
                            for addr in relay_addrs {
                                for chunk in split_face_chunks(player_id, &jpeg_bytes) {
                                    transport.send_packet(addr, &chunk);
                                }
                            }
                        }
                    }
                }
            }

            NetPacket::BannerChunk {
                banner_idx,
                total_banners,
                chunk_idx,
                total_chunks,
                data,
            } if lan.role == LanRole::Client && lan.host_addr == Some(src_addr) => {
                if banner_idx as usize >= MAX_BANNERS || total_banners as usize > MAX_BANNERS {
                    continue;
                }
                let completed = lan
                    .banner_reassemblers
                    .entry(banner_idx)
                    .or_default()
                    .push_chunk(chunk_idx, total_chunks, data);
                if let Some(jpeg_bytes) = completed {
                    let _ = banner_store.apply_remote_lan_banner(
                        &mut images,
                        banner_idx as usize,
                        total_banners as usize,
                        &jpeg_bytes,
                    );
                }
            }

            NetPacket::StartRace {
                track,
                total_laps,
                mut grid,
                custom_track,
            } if lan.role == LanRole::Client && lan.host_addr == Some(src_addr) => {
                grid.truncate(MAX_LAN_PLAYERS);
                for p in &mut grid {
                    sanitize_profile(p);
                }
                let effective_track = if let Some(mut def) = custom_track {
                    if sanitize_remote_custom_track(&mut def) {
                        let tid = custom_tracks.upsert_track(def);
                        let spline = custom_tracks.spline_for(tid);
                        let theme = custom_tracks.theme_for(tid);
                        track_previews.insert_or_update(&mut images, tid, &spline, theme);
                        tid
                    } else {
                        TrackId::MeadowCircuit
                    }
                } else {
                    track
                };
                settings.selected_track = effective_track;
                settings.total_laps = total_laps.clamp(1, 10);
                settings.is_lan_race = true;
                lan.grid_players = grid;
                next_state.set(AppState::LoadingTrack);
            }

            NetPacket::KartState(k_pkt) if lan.role == LanRole::Host => {
                if lan.clients.get(&src_addr) != Some(&k_pkt.player_id) {
                    continue;
                }
                for (mut kart, mut rk) in &mut remote_karts {
                    if rk.player_id == k_pkt.player_id {
                        apply_kart_packet(&mut kart, &mut rk, &k_pkt);
                    }
                }
            }

            NetPacket::WorldSnapshot {
                race_time,
                karts: snapshots,
                ..
            } if lan.role == LanRole::Client && lan.host_addr == Some(src_addr) => {
                if race_time > 0.0 && race_time.is_finite() && !race_clock.started {
                    race_clock.started = true;
                    race_clock.countdown = 0.0;
                }
                for snap in snapshots.into_iter().take(MAX_LAN_PLAYERS) {
                    if snap.player_id == lan.local_player_id {
                        continue;
                    }
                    for (mut kart, mut rk) in &mut remote_karts {
                        if rk.player_id == snap.player_id {
                            apply_kart_packet(&mut kart, &mut rk, &snap);
                        }
                    }
                }
            }

            NetPacket::Leave { player_id } => {
                if lan.role == LanRole::Host && lan.clients.get(&src_addr) == Some(&player_id) {
                    lan.clients.remove(&src_addr);
                    lan.lobby_players.retain(|p| p.player_id != player_id);
                    lan.face_reassemblers.remove(&player_id);
                } else if lan.role == LanRole::Client
                    && lan.host_addr == Some(src_addr)
                    && player_id == 1
                {
                    lan.leave_room();
                    lan.status_text = "Host closed the room".to_string();
                }
            }

            _ => {}
        }
    }

    // If Host reloads or downloads fresh network banners, push them to all connected clients
    if lan.role == LanRole::Host && lan.last_broadcast_banner_rev != banner_store.revision {
        lan.last_broadcast_banner_rev = banner_store.revision;
        let addrs: Vec<SocketAddr> = lan.clients.keys().copied().collect();
        if !addrs.is_empty() {
            if let Some(ref transport) = lan.transport {
                let total_banners = banner_store.lan_jpegs.len() as u8;
                for (idx, b_jpeg) in banner_store.lan_jpegs.iter().enumerate() {
                    for chunk in split_banner_chunks(idx as u8, total_banners, b_jpeg) {
                        for &addr in &addrs {
                            transport.send_packet(addr, &chunk);
                        }
                    }
                }
            }
        }
    }
}

fn apply_kart_packet(kart: &mut Kart, rk: &mut RemotePlayerKart, pkt: &KartStatePacket) {
    if !pkt.pos.iter().all(|v| v.is_finite() && v.abs() <= 50_000.0)
        || !pkt.yaw.is_finite()
        || !pkt.speed.is_finite()
        || !pkt.steer.is_finite()
        || !pkt.progress_s.is_finite()
        || !pkt.drift.is_finite()
    {
        return;
    }
    let prev_speed = kart.speed;
    let clamped_speed = pkt.speed.clamp(-15.0, 55.0);
    rk.target_pos = Vec3::from_array(pkt.pos);
    rk.target_yaw = pkt.yaw.rem_euclid(std::f32::consts::TAU);
    rk.target_speed = clamped_speed;
    rk.initialized = true;
    kart.speed = clamped_speed;
    kart.yaw = rk.target_yaw;
    kart.steer_visual = pkt.steer.clamp(-1.5, 1.5);
    kart.reversing = clamped_speed < -0.25;
    kart.braking = clamped_speed < prev_speed - 0.35 || kart.reversing;
    kart.lap = pkt.lap.clamp(1, 20);
    kart.progress_s = pkt.progress_s.clamp(0.0, 500_000.0);
    kart.drift_dir = pkt.drift.clamp(-1.5, 1.5);
    kart.boost_timer = if pkt.boost_timer.is_finite() {
        pkt.boost_timer.clamp(0.0, 15.0)
    } else {
        0.0
    };
    kart.shield_timer = if pkt.shield_timer.is_finite() {
        pkt.shield_timer.clamp(0.0, 15.0)
    } else {
        0.0
    };
    kart.spin_timer = if pkt.spin_timer.is_finite() {
        pkt.spin_timer.clamp(0.0, 15.0)
    } else {
        0.0
    };
    kart.finished = pkt.finished;
    kart.finish_time = pkt.finish_time.filter(|t| t.is_finite() && *t >= 0.0);
}

fn sync_race_karts_lan(
    time: Res<Time>,
    settings: Res<RaceSettings>,
    active_track: Res<ActiveTrack>,
    race_clock: Res<RaceClock>,
    mut lan: ResMut<LanSession>,
    local_q: Query<(&Kart, &Transform), With<LocalPlayerKart>>,
    mut remote_q: Query<(&mut Kart, &RemotePlayerKart, &mut Transform), Without<LocalPlayerKart>>,
) {
    if !settings.is_lan_race || lan.role == LanRole::Offline {
        return;
    }

    let dt = time.delta_secs().clamp(0.0, 0.05);

    // Smoothly interpolate remote human karts toward latest network target
    for (mut kart, rk, mut tf) in &mut remote_q {
        if !rk.initialized {
            continue;
        }
        let alpha = (14.0 * dt).min(1.0);
        if tf.translation.distance(rk.target_pos) > 18.0 {
            tf.translation = rk.target_pos;
        } else {
            tf.translation = tf.translation.lerp(rk.target_pos, alpha);
        }
        let proj = active_track.spline.project_point(tf.translation);
        let fwd_xz = Vec3::new(-rk.target_yaw.sin(), 0.0, -rk.target_yaw.cos());
        let fwd = (fwd_xz - proj.normal * proj.normal.dot(fwd_xz)).normalize_or(proj.forward);
        let right = fwd.cross(proj.normal).normalize_or(proj.right);
        let up = right.cross(fwd).normalize_or(Vec3::Y);
        let target_rot = Quat::from_mat3(&Mat3::from_cols(right, up, -fwd));
        tf.rotation = tf.rotation.slerp(target_rot, alpha);
        kart.wheel_spin += rk.target_speed * dt * 3.4;
    }

    lan.sync_timer += dt;
    if lan.sync_timer < 1.0 / 30.0 {
        return;
    }
    lan.sync_timer = 0.0;

    let Ok((local_kart, local_tf)) = local_q.single() else {
        return;
    };
    let local_pkt = KartStatePacket {
        player_id: lan.local_player_id,
        pos: local_tf.translation.to_array(),
        yaw: local_kart.yaw,
        speed: local_kart.speed,
        steer: local_kart.steer_visual,
        lap: local_kart.lap,
        progress_s: local_kart.progress_s,
        drift: local_kart.drift_dir,
        boost_timer: local_kart.boost_timer,
        shield_timer: local_kart.shield_timer,
        spin_timer: local_kart.spin_timer,
        finished: local_kart.finished,
        finish_time: local_kart.finish_time,
    };

    match lan.role {
        LanRole::Client => {
            if let (Some(addr), Some(transport)) = (lan.host_addr, &lan.transport) {
                transport.send_packet(addr, &NetPacket::KartState(local_pkt));
            }
        }
        LanRole::Host => {
            lan.snapshot_tick = lan.snapshot_tick.wrapping_add(1);
            let mut all_karts = vec![local_pkt];
            for (rk_kart, rk, rk_tf) in &remote_q {
                all_karts.push(KartStatePacket {
                    player_id: rk.player_id,
                    pos: rk_tf.translation.to_array(),
                    yaw: rk_kart.yaw,
                    speed: rk_kart.speed,
                    steer: rk_kart.steer_visual,
                    lap: rk_kart.lap,
                    progress_s: rk_kart.progress_s,
                    drift: rk_kart.drift_dir,
                    boost_timer: rk_kart.boost_timer,
                    shield_timer: rk_kart.shield_timer,
                    spin_timer: rk_kart.spin_timer,
                    finished: rk_kart.finished,
                    finish_time: rk_kart.finish_time,
                });
            }
            let snapshot = NetPacket::WorldSnapshot {
                tick: lan.snapshot_tick,
                race_time: race_clock.race_time,
                karts: all_karts,
            };
            let addrs: Vec<SocketAddr> = lan.clients.keys().copied().collect();
            if let Some(ref transport) = lan.transport {
                for addr in addrs {
                    transport.send_packet(addr, &snapshot);
                }
            }
        }
        LanRole::Offline => {}
    }
}
