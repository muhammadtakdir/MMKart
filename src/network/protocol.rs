use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::character::custom::CustomHumanConfig;
use crate::state::{CharacterId, TrackId};
use crate::track::osm_import::CustomTrackDef;

pub const DISCOVERY_PORT: u16 = 37421;
pub const GAME_PORT: u16 = 37420;
pub const PROTOCOL_MAGIC: [u8; 4] = *b"MMK1";
pub const BEACON_MAGIC: [u8; 4] = *b"MMB1";
pub const FACE_CHUNK_SIZE: usize = 900;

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

pub fn encode_packet(pkt: &NetPacket) -> Vec<u8> {
    let mut out = Vec::with_capacity(64);
    out.extend_from_slice(&PROTOCOL_MAGIC);
    if let Ok(payload) = bincode::serialize(pkt) {
        out.extend_from_slice(&payload);
    }
    out
}

pub fn decode_packet(buf: &[u8]) -> Option<NetPacket> {
    if buf.len() <= 4 || buf[..4] != PROTOCOL_MAGIC {
        return None;
    }
    bincode::deserialize(&buf[4..]).ok()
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
    if buf.len() <= 4 || buf[..4] != BEACON_MAGIC {
        return None;
    }
    bincode::deserialize(&buf[4..]).ok()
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
        if total_chunks == 0 || chunk_idx >= total_chunks {
            return None;
        }
        if self.total_chunks != total_chunks {
            self.total_chunks = total_chunks;
            self.chunks.clear();
            self.completed_bytes = None;
        }
        self.chunks.insert(chunk_idx, data);
        if self.chunks.len() == total_chunks as usize {
            let mut full = Vec::new();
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
}
