use std::collections::HashMap;

use bincode::Options;
use serde::{Deserialize, Serialize};

use crate::character::custom::CustomHumanConfig;
use crate::state::{CharacterId, TrackId};
use crate::track::osm_import::CustomTrackDef;

pub const DISCOVERY_PORT: u16 = 37421;
pub const GAME_PORT: u16 = 37420;
pub const PROTOCOL_MAGIC: [u8; 4] = *b"MMK1";
pub const BEACON_MAGIC: [u8; 4] = *b"MMB1";
pub const FACE_CHUNK_SIZE: usize = 900;
pub const MAX_UDP_PACKET_BYTES: usize = 65_536;
pub const MAX_REASSEMBLY_CHUNKS: u16 = 128;
pub const MAX_CHUNK_DATA_BYTES: usize = 1024;
pub const MAX_REASSEMBLED_BYTES: usize = 96 * 1024;
pub const MAX_LAN_PLAYERS: usize = 8;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DiscoveryBeacon {
    pub room_name: String,
    pub host_name: String,
    pub track: TrackId,
    pub player_count: u8,
    pub max_players: u8,
    pub game_port: u16,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlayerNetProfile {
    pub player_id: u32,
    pub name: String,
    pub character: CharacterId,
    pub custom: CustomHumanConfig,
    pub has_face_photo: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct KartStatePacket {
    pub player_id: u32,
    pub pos: [f32; 3],
    pub yaw: f32,
    pub speed: f32,
    pub steer: f32,
    pub lap: u8,
    pub progress_s: f32,
    pub drift: f32,
    pub boost_timer: f32,
    pub shield_timer: f32,
    pub spin_timer: f32,
    pub finished: bool,
    pub finish_time: Option<f32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum NetPacket {
    JoinRequest {
        profile: PlayerNetProfile,
    },
    JoinAccept {
        assigned_id: u32,
        track: TrackId,
        players: Vec<PlayerNetProfile>,
    },
    LobbySync {
        track: TrackId,
        players: Vec<PlayerNetProfile>,
    },
    FaceChunk {
        player_id: u32,
        chunk_idx: u16,
        total_chunks: u16,
        data: Vec<u8>,
    },
    FaceAck {
        player_id: u32,
        chunk_idx: u16,
    },
    BannerChunk {
        banner_idx: u8,
        total_banners: u8,
        chunk_idx: u16,
        total_chunks: u16,
        data: Vec<u8>,
    },
    StartRace {
        track: TrackId,
        total_laps: u8,
        grid: Vec<PlayerNetProfile>,
        custom_track: Option<CustomTrackDef>,
    },
    KartState(KartStatePacket),
    WorldSnapshot {
        tick: u32,
        race_time: f32,
        karts: Vec<KartStatePacket>,
    },
    Heartbeat {
        player_id: u32,
    },
    Leave {
        player_id: u32,
    },
}

pub fn sanitize_net_label(s: &str, max_len: usize, fallback: &str) -> String {
    let clean: String = s
        .chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .take(max_len)
        .collect();
    let trimmed = clean.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn sanitize_profile(profile: &mut PlayerNetProfile) {
    profile.name = sanitize_net_label(&profile.name, 16, "Racer");
    profile.custom.name = profile.name.clone();
    // Never trust filesystem paths sent by remote LAN peers
    profile.custom.face_image_path = None;
    profile.custom.face_zoom = profile.custom.face_zoom.clamp(0.5, 3.0);
    if !profile.custom.face_zoom.is_finite() {
        profile.custom.face_zoom = 1.0;
    }
    profile.custom.face_offset_y = profile.custom.face_offset_y.clamp(-0.6, 0.6);
    if !profile.custom.face_offset_y.is_finite() {
        profile.custom.face_offset_y = 0.0;
    }
    for arr in [
        &mut profile.custom.skin_tone,
        &mut profile.custom.hair_color,
        &mut profile.custom.outfit_color,
        &mut profile.custom.kart_color,
    ] {
        for c in arr.iter_mut() {
            *c = if c.is_finite() { c.clamp(0.0, 1.0) } else { 0.5 };
        }
    }
}

pub fn encode_packet(pkt: &NetPacket) -> Vec<u8> {
    let mut out = Vec::with_capacity(64);
    out.extend_from_slice(&PROTOCOL_MAGIC);
    if let Ok(payload) = bincode::serialize(pkt) {
        out.extend_from_slice(&payload);
    }
    out
}

pub fn decode_packet(buf: &[u8]) -> Option<NetPacket> {
    if buf.len() <= 4 || buf.len() > MAX_UDP_PACKET_BYTES || buf[..4] != PROTOCOL_MAGIC {
        return None;
    }
    bincode::DefaultOptions::new()
        .with_fixint_encoding()
        .reject_trailing_bytes()
        .with_limit(MAX_UDP_PACKET_BYTES as u64)
        .deserialize(&buf[4..])
        .ok()
}

pub fn encode_beacon(beacon: &DiscoveryBeacon) -> Vec<u8> {
    let mut out = Vec::with_capacity(64);
    out.extend_from_slice(&BEACON_MAGIC);
    if let Ok(payload) = bincode::serialize(beacon) {
        out.extend_from_slice(&payload);
    }
    out
}

pub fn decode_beacon(buf: &[u8]) -> Option<DiscoveryBeacon> {
    if buf.len() <= 4 || buf.len() > MAX_UDP_PACKET_BYTES || buf[..4] != BEACON_MAGIC {
        return None;
    }
    let mut beacon: DiscoveryBeacon = bincode::DefaultOptions::new()
        .with_fixint_encoding()
        .reject_trailing_bytes()
        .with_limit(4096)
        .deserialize(&buf[4..])
        .ok()?;
    beacon.room_name = sanitize_net_label(&beacon.room_name, 32, "MMKart Room");
    beacon.host_name = sanitize_net_label(&beacon.host_name, 16, "Host");
    Some(beacon)
}

pub fn split_face_chunks(player_id: u32, data: &[u8]) -> Vec<NetPacket> {
    if data.is_empty() {
        return Vec::new();
    }
    let chunks: Vec<&[u8]> = data.chunks(FACE_CHUNK_SIZE).collect();
    let total = chunks.len() as u16;
    chunks
        .into_iter()
        .enumerate()
        .map(|(idx, slice)| NetPacket::FaceChunk {
            player_id,
            chunk_idx: idx as u16,
            total_chunks: total,
            data: slice.to_vec(),
        })
        .collect()
}

pub fn split_banner_chunks(banner_idx: u8, total_banners: u8, data: &[u8]) -> Vec<NetPacket> {
    if data.is_empty() {
        return Vec::new();
    }
    let chunks: Vec<&[u8]> = data.chunks(FACE_CHUNK_SIZE).collect();
    let total = chunks.len() as u16;
    chunks
        .into_iter()
        .enumerate()
        .map(|(idx, slice)| NetPacket::BannerChunk {
            banner_idx,
            total_banners,
            chunk_idx: idx as u16,
            total_chunks: total,
            data: slice.to_vec(),
        })
        .collect()
}

#[derive(Debug, Default)]
pub struct FaceReassembler {
    pub total_chunks: u16,
    pub chunks: HashMap<u16, Vec<u8>>,
    pub completed_bytes: Option<Vec<u8>>,
}

impl FaceReassembler {
    pub fn push_chunk(&mut self, chunk_idx: u16, total_chunks: u16, data: Vec<u8>) -> Option<Vec<u8>> {
        if total_chunks == 0
            || total_chunks > MAX_REASSEMBLY_CHUNKS
            || chunk_idx >= total_chunks
            || data.is_empty()
            || data.len() > MAX_CHUNK_DATA_BYTES
        {
            return None;
        }
        if self.total_chunks != total_chunks {
            self.total_chunks = total_chunks;
            self.chunks.clear();
            self.completed_bytes = None;
        }
        self.chunks.insert(chunk_idx, data);
        if self.chunks.len() == total_chunks as usize {
            let total_bytes: usize = self.chunks.values().map(|c| c.len()).sum();
            if total_bytes > MAX_REASSEMBLED_BYTES {
                self.chunks.clear();
                self.total_chunks = 0;
                return None;
            }
            let mut full = Vec::with_capacity(total_bytes);
            for i in 0..total_chunks {
                if let Some(part) = self.chunks.get(&i) {
                    full.extend_from_slice(part);
                } else {
                    return None;
                }
            }
            self.completed_bytes = Some(full.clone());
            return Some(full);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_roundtrip_and_face_chunk_reassembly() {
        let profile = PlayerNetProfile {
            player_id: 7,
            name: "Andi".into(),
            character: CharacterId::CustomHuman,
            custom: CustomHumanConfig::default(),
            has_face_photo: true,
        };
        let pkt = NetPacket::JoinRequest { profile };
        let encoded = encode_packet(&pkt);
        let decoded = decode_packet(&encoded).expect("decode join request");
        match decoded {
            NetPacket::JoinRequest { profile: p } => {
                assert_eq!(p.player_id, 7);
                assert_eq!(p.name, "Andi");
            }
            _ => panic!("wrong packet variant"),
        }

        let fake_jpeg: Vec<u8> = (0..3_250).map(|i| (i % 251) as u8).collect();
        let chunks = split_face_chunks(7, &fake_jpeg);
        assert_eq!(chunks.len(), 4);

        let mut reassembler = FaceReassembler::default();
        let mut finished = None;
        for c in chunks.into_iter().rev() {
            if let NetPacket::FaceChunk {
                chunk_idx,
                total_chunks,
                data,
                ..
            } = c
            {
                finished = reassembler.push_chunk(chunk_idx, total_chunks, data);
            }
        }
        assert_eq!(finished.as_deref(), Some(fake_jpeg.as_slice()));
    }

    #[test]
    fn banner_chunk_split_and_reassembly() {
        let fake_banner: Vec<u8> = (0..2_500).map(|i| ((i * 7) % 253) as u8).collect();
        let chunks = split_banner_chunks(1, 3, &fake_banner);
        assert_eq!(chunks.len(), 3);

        let mut reassembler = FaceReassembler::default();
        let mut out = None;
        for pkt in chunks {
            if let NetPacket::BannerChunk {
                banner_idx,
                total_banners,
                chunk_idx,
                total_chunks,
                data,
            } = pkt
            {
                assert_eq!(banner_idx, 1);
                assert_eq!(total_banners, 3);
                out = reassembler.push_chunk(chunk_idx, total_chunks, data);
            }
        }
        assert_eq!(out.as_deref(), Some(fake_banner.as_slice()));
    }

    #[test]
    fn decode_packet_rejects_oversized_length_prefix_without_oom() {
        let mut malicious = Vec::from(PROTOCOL_MAGIC);
        // Variant index 4 (FaceChunk) + fake u64 length = u64::MAX
        malicious.extend_from_slice(&4u32.to_le_bytes());
        malicious.extend_from_slice(&1u32.to_le_bytes());
        malicious.extend_from_slice(&0u16.to_le_bytes());
        malicious.extend_from_slice(&1u16.to_le_bytes());
        malicious.extend_from_slice(&u64::MAX.to_le_bytes());
        assert!(decode_packet(&malicious).is_none());
    }

    #[test]
    fn reassembler_rejects_excessive_chunks_and_oversized_payloads() {
        let mut reassembler = FaceReassembler::default();
        assert!(reassembler
            .push_chunk(0, MAX_REASSEMBLY_CHUNKS + 1, vec![1, 2, 3])
            .is_none());
        assert!(reassembler
            .push_chunk(0, 1, vec![0u8; MAX_CHUNK_DATA_BYTES + 1])
            .is_none());

        for idx in 0..MAX_REASSEMBLY_CHUNKS {
            let res = reassembler.push_chunk(idx, MAX_REASSEMBLY_CHUNKS, vec![7u8; MAX_CHUNK_DATA_BYTES]);
            assert!(res.is_none());
        }
    }
}
