//! Multijugador LAN sobre UDP (`VCL2` + LZ4 + JSON) usando únicamente `std::net`.

use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::DimensionId;
use crate::commands::WeatherKind;

/// Puerto UDP predeterminado para partidas LAN de VoxelCraft.
pub const DEFAULT_LAN_PORT: u16 = 25566;
const LAN_MAGIC: &[u8; 4] = b"VCL2";
const MAX_PACKET_BYTES: usize = 65_000;

/// Paquete de red serializado con magic `VCL2` y compresión LZ4.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum LanPacket {
    DiscoverPing,
    DiscoverPong {
        world_name: String,
        host_name: String,
        players: u8,
        port: u16,
    },
    Hello {
        player_name: String,
    },
    Welcome {
        player_id: u32,
        seed: u64,
        ticks: u64,
        dimension: DimensionId,
        weather: WeatherKind,
        edits: Vec<([i32; 3], u16)>,
    },
    PlayerState {
        id: u32,
        name: String,
        pos: [f32; 3],
        yaw: f32,
        pitch: f32,
        held_item: u16,
        armor: [u16; 4],
        dimension: DimensionId,
    },
    BlockEdit {
        pos: [i32; 3],
        block_id: u16,
        dimension: DimensionId,
    },
    Chat {
        sender: String,
        text: String,
    },
    TimeWeather {
        ticks: u64,
        weather: WeatherKind,
    },
    Disconnect {
        id: u32,
    },
}

/// Codifica un paquete LAN (`VCL2` + LZ4(JSON)).
pub fn encode_lan_packet(pkt: &LanPacket) -> Vec<u8> {
    let json = serde_json::to_vec(pkt).unwrap_or_default();
    let comp = lz4_flex::block::compress_prepend_size(&json);
    let mut out = Vec::with_capacity(4 + comp.len());
    out.extend_from_slice(LAN_MAGIC);
    out.extend_from_slice(&comp);
    out
}

/// Decodifica un paquete LAN si coincide con `VCL2` y es válido.
pub fn decode_lan_packet(bytes: &[u8]) -> Option<LanPacket> {
    if bytes.len() < 5 || &bytes[0..4] != LAN_MAGIC {
        return None;
    }
    let json = lz4_flex::block::decompress_size_prepended(&bytes[4..]).ok()?;
    serde_json::from_slice(&json).ok()
}

/// Rol de un extremo UDP LAN.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum LanRole {
    Host,
    Client,
}

#[derive(Clone, Debug)]
struct ClientInfo {
    id: u32,
    name: String,
    last_seen: Instant,
}

/// Extremo UDP no bloqueante para anfitrión o cliente LAN.
pub struct LanEndpoint {
    pub role: LanRole,
    pub socket: UdpSocket,
    pub local_port: u16,
    pub remote_host: Option<SocketAddr>,
    pub local_player_id: u32,
    pub world_name: String,
    pub host_name: String,
    next_id: u32,
    clients: HashMap<SocketAddr, ClientInfo>,
}

impl LanEndpoint {
    /// Abre una partida como anfitrión en `0.0.0.0:<port>`.
    pub fn host(port: u16, world_name: String, host_name: String) -> io::Result<Self> {
        let socket = UdpSocket::bind(("0.0.0.0", port))?;
        socket.set_nonblocking(true)?;
        let _ = socket.set_broadcast(true);
        let local_port = socket.local_addr()?.port();
        Ok(Self {
            role: LanRole::Host,
            socket,
            local_port,
            remote_host: None,
            local_player_id: 1,
            world_name,
            host_name,
            next_id: 2,
            clients: HashMap::new(),
        })
    }

    /// Se conecta como cliente a `host_addr` (ej. `192.168.1.10:25566`).
    pub fn join(host_addr: SocketAddr, player_name: String) -> io::Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.set_nonblocking(true)?;
        let _ = socket.set_broadcast(true);
        let local_port = socket.local_addr()?.port();
        let ep = Self {
            role: LanRole::Client,
            socket,
            local_port,
            remote_host: Some(host_addr),
            local_player_id: 0,
            world_name: String::new(),
            host_name: String::new(),
            next_id: 0,
            clients: HashMap::new(),
        };
        ep.send_to(host_addr, &LanPacket::Hello { player_name });
        Ok(ep)
    }

    /// Envía un paquete de descubrimiento broadcast en la red local.
    pub fn send_discovery_ping(port: u16) -> io::Result<()> {
        let sock = UdpSocket::bind("0.0.0.0:0")?;
        let _ = sock.set_broadcast(true);
        let raw = encode_lan_packet(&LanPacket::DiscoverPing);
        let _ = sock.send_to(&raw, ("255.255.255.255", port));
        let _ = sock.send_to(&raw, ("127.0.0.1", port));
        Ok(())
    }

    pub fn client_count(&self) -> usize {
        self.clients.len()
    }

    pub fn send_to(&self, addr: SocketAddr, pkt: &LanPacket) {
        let raw = encode_lan_packet(pkt);
        if raw.len() <= MAX_PACKET_BYTES {
            let _ = self.socket.send_to(&raw, addr);
        }
    }

    /// Envía un paquete a todos los pares conectados (o al host si es cliente).
    pub fn broadcast(&self, pkt: &LanPacket) {
        let raw = encode_lan_packet(pkt);
        if raw.len() > MAX_PACKET_BYTES {
            return;
        }
        match self.role {
            LanRole::Host => {
                for addr in self.clients.keys() {
                    let _ = self.socket.send_to(&raw, addr);
                }
            }
            LanRole::Client => {
                if let Some(addr) = self.remote_host {
                    let _ = self.socket.send_to(&raw, addr);
                }
            }
        }
    }

    /// Reenvía un paquete recibido por el host a todos excepto el emisor `exclude`.
    pub fn relay_except(&self, exclude: SocketAddr, pkt: &LanPacket) {
        if self.role != LanRole::Host {
            return;
        }
        let raw = encode_lan_packet(pkt);
        for addr in self.clients.keys() {
            if *addr != exclude {
                let _ = self.socket.send_to(&raw, addr);
            }
        }
    }

    /// Registra o renueva un cliente al recibir `Hello`; devuelve su ID asignado.
    pub fn register_client(&mut self, addr: SocketAddr, name: String) -> u32 {
        if let Some(info) = self.clients.get_mut(&addr) {
            info.last_seen = Instant::now();
            info.name = name;
            return info.id;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.clients.insert(
            addr,
            ClientInfo {
                id,
                name,
                last_seen: Instant::now(),
            },
        );
        id
    }

    /// Recoge todos los paquetes pendientes en el socket sin bloquear y purga clientes inactivos.
    pub fn poll(&mut self) -> (Vec<(SocketAddr, LanPacket)>, Vec<u32>) {
        let mut received = Vec::new();
        let mut buf = vec![0u8; MAX_PACKET_BYTES];
        while let Ok((n, src)) = self.socket.recv_from(&mut buf) {
            if let Some(pkt) = decode_lan_packet(&buf[..n]) {
                if let Some(info) = self.clients.get_mut(&src) {
                    info.last_seen = Instant::now();
                }
                if matches!(pkt, LanPacket::DiscoverPing) && self.role == LanRole::Host {
                    let pong = LanPacket::DiscoverPong {
                        world_name: self.world_name.clone(),
                        host_name: self.host_name.clone(),
                        players: (1 + self.clients.len()).min(255) as u8,
                        port: self.local_port,
                    };
                    self.send_to(src, &pong);
                    continue;
                }
                received.push((src, pkt));
            }
        }
        let mut dropped = Vec::new();
        if self.role == LanRole::Host {
            let cutoff = Duration::from_secs(15);
            self.clients.retain(|_, info| {
                if info.last_seen.elapsed() > cutoff {
                    dropped.push(info.id);
                    false
                } else {
                    true
                }
            });
        }
        (received, dropped)
    }
}
