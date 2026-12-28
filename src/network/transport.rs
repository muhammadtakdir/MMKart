use std::io::ErrorKind;
use std::net::{SocketAddr, UdpSocket};

use socket2::{Domain, Protocol, Socket, Type};

use crate::network::protocol::{
    decode_beacon, decode_packet, encode_beacon, encode_packet, DiscoveryBeacon, NetPacket,
    DISCOVERY_PORT, GAME_PORT,
};

pub struct LanTransport {
    pub game_socket: UdpSocket,
    pub game_port: u16,
    pub discovery_socket: Option<UdpSocket>,
}

impl LanTransport {
    pub fn bind_host() -> Result<Self, String> {
        let game_socket = match UdpSocket::bind(("0.0.0.0", GAME_PORT)) {
            Ok(sock) => sock,
            Err(_) => UdpSocket::bind(("0.0.0.0", 0))
                .map_err(|e| format!("Failed binding game UDP socket: {e}"))?,
        };
        game_socket
            .set_nonblocking(true)
            .map_err(|e| format!("set_nonblocking failed: {e}"))?;
        let _ = game_socket.set_broadcast(true);
        let game_port = game_socket.local_addr().map(|a| a.port()).unwrap_or(GAME_PORT);

        Ok(Self {
            game_socket,
            game_port,
            discovery_socket: bind_discovery_socket(),
        })
    }

    pub fn bind_client() -> Result<Self, String> {
        let game_socket = UdpSocket::bind(("0.0.0.0", 0))
            .map_err(|e| format!("Failed binding client UDP socket: {e}"))?;
        game_socket
            .set_nonblocking(true)
            .map_err(|e| format!("set_nonblocking failed: {e}"))?;
        let game_port = game_socket.local_addr().map(|a| a.port()).unwrap_or(0);

        Ok(Self {
            game_socket,
            game_port,
            discovery_socket: bind_discovery_socket(),
        })
    }

    pub fn send_packet(&self, addr: SocketAddr, pkt: &NetPacket) {
        let bytes = encode_packet(pkt);
        let _ = self.game_socket.send_to(&bytes, addr);
    }

    pub fn broadcast_beacon(&self, beacon: &DiscoveryBeacon) {
        let bytes = encode_beacon(beacon);
        let _ = self
            .game_socket
            .send_to(&bytes, ("255.255.255.255", DISCOVERY_PORT));
    }

    pub fn recv_packets(&self) -> Vec<(SocketAddr, NetPacket)> {
        const MAX_PACKETS_PER_TICK: usize = 128;
        let mut out = Vec::new();
        let mut buf = [0u8; 4096];
        while out.len() < MAX_PACKETS_PER_TICK {
            match self.game_socket.recv_from(&mut buf) {
                Ok((len, addr)) => {
                    if let Some(pkt) = decode_packet(&buf[..len]) {
                        out.push((addr, pkt));
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
        out
    }

    pub fn recv_beacons(&self) -> Vec<(SocketAddr, DiscoveryBeacon)> {
        const MAX_BEACONS_PER_TICK: usize = 32;
        let mut out = Vec::new();
        let Some(ref sock) = self.discovery_socket else {
            return out;
        };
        let mut buf = [0u8; 2048];
        while out.len() < MAX_BEACONS_PER_TICK {
            match sock.recv_from(&mut buf) {
                Ok((len, addr)) => {
                    if let Some(beacon) = decode_beacon(&buf[..len]) {
                        out.push((addr, beacon));
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
        out
    }
}

pub fn bind_discovery_socket() -> Option<UdpSocket> {
    let sock = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).ok()?;
    let _ = sock.set_reuse_address(true);
    let _ = sock.set_broadcast(true);
    let addr: SocketAddr = format!("0.0.0.0:{DISCOVERY_PORT}").parse().ok()?;
    if sock.bind(&addr.into()).is_err() {
        return None;
    }
    let _ = sock.set_nonblocking(true);
    Some(sock.into())
}

pub fn detect_local_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_udp_send_and_recv() {
        let host = UdpSocket::bind("127.0.0.1:0").unwrap();
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        host.set_nonblocking(true).unwrap();
        client.set_nonblocking(true).unwrap();

        let host_addr = host.local_addr().unwrap();
        let pkt = NetPacket::Heartbeat { player_id: 42 };
        let bytes = encode_packet(&pkt);
        client.send_to(&bytes, host_addr).unwrap();

        let mut buf = [0u8; 512];
        let (len, _) = host.recv_from(&mut buf).unwrap();
        match decode_packet(&buf[..len]) {
            Some(NetPacket::Heartbeat { player_id }) => assert_eq!(player_id, 42),
            other => panic!("unexpected packet: {other:?}"),
        }
    }
}
