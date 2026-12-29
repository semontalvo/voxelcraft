//! Plugin de multijugador LAN UDP (`LanEndpoint`, descubrimiento, avatares remotos y sincronización).

use std::net::SocketAddr;

use ahash::AHashMap;
use bevy::prelude::*;
use voxel_core::DimensionId;
use voxel_core::block::BlockId;
use voxel_core::mob_skins::{SkinKind, SkinRegion};
use voxel_core::net_lan::{DEFAULT_LAN_PORT, LanEndpoint, LanPacket, LanRole};
use voxel_core::simulation::replace_block_and_light;

use crate::atlas_plugin::VoxelMaterials;
use crate::atmosphere_plugin::WorldClock;
use crate::mesh_helpers::build_uv_box_mesh;
use crate::state::{
    AppScreen, GameConfig, GameSession, LanBroadcastMessage, Player, UiMode, WorldProgress,
};
use crate::window_plugin::AppSettings;
use crate::world_plugin::WorldResource;

/// Entrada descubierta al buscar partidas LAN en la red local.
#[derive(Clone, Debug)]
pub struct DiscoveredLanServer {
    pub addr: SocketAddr,
    pub world_name: String,
    pub host_name: String,
    pub players: u8,
}

/// Estado global de red LAN en Bevy.
#[derive(Resource, Default)]
pub struct LanState {
    pub endpoint: Option<LanEndpoint>,
    pub discovery_socket: Option<std::net::UdpSocket>,
    pub discovered: Vec<DiscoveredLanServer>,
    pub remote_positions: AHashMap<u32, (String, [f32; 3], f32, DimensionId)>,
    pub send_accum: f32,
}

impl LanState {
    pub fn scan(&mut self, port: u16) -> Result<(), String> {
        let sock = std::net::UdpSocket::bind("0.0.0.0:0")
            .map_err(|e| format!("No se pudo crear socket UDP de búsqueda: {e}"))?;
        let _ = sock.set_broadcast(true);
        let _ = sock.set_nonblocking(true);
        let raw = voxel_core::net_lan::encode_lan_packet(&LanPacket::DiscoverPing);
        let _ = sock.send_to(&raw, ("255.255.255.255", port));
        let _ = sock.send_to(&raw, ("127.0.0.1", port));
        self.discovery_socket = Some(sock);
        Ok(())
    }

    pub fn status_text(&self) -> String {
        match &self.endpoint {
            None => "LAN desconectado".into(),
            Some(ep) => match ep.role {
                LanRole::Host => format!(
                    "Anfitrión LAN en puerto {} ({} invitados)",
                    ep.local_port,
                    ep.client_count()
                ),
                LanRole::Client => format!(
                    "Conectado como cliente a {:?}",
                    ep.remote_host
                ),
            },
        }
    }

    pub fn host(&mut self, port: u16, world_name: String, host_name: String) -> Result<u16, String> {
        let ep = LanEndpoint::host(port, world_name, host_name)
            .map_err(|e| format!("No se pudo abrir puerto UDP {port}: {e}"))?;
        let p = ep.local_port;
        self.endpoint = Some(ep);
        Ok(p)
    }

    pub fn join(&mut self, addr_str: &str, player_name: String) -> Result<(), String> {
        let normalized = if addr_str.contains(':') {
            addr_str.to_string()
        } else {
            format!("{addr_str}:{DEFAULT_LAN_PORT}")
        };
        let addr: SocketAddr = normalized
            .parse()
            .map_err(|_| format!("Dirección inválida: '{normalized}'"))?;
        let ep = LanEndpoint::join(addr, player_name)
            .map_err(|e| format!("Error conectando UDP: {e}"))?;
        self.endpoint = Some(ep);
        Ok(())
    }

    pub fn disconnect(&mut self) {
        if let Some(ep) = &self.endpoint {
            ep.broadcast(&LanPacket::Disconnect {
                id: ep.local_player_id,
            });
        }
        self.endpoint = None;
        self.remote_positions.clear();
    }
}

#[derive(Component)]
struct RemoteAvatar(u32);

pub struct LanPlugin;

impl Plugin for LanPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LanState>()
            .add_systems(Update, (poll_lan_and_sync, sync_remote_avatars));
    }
}

fn record_discovered(
    discovered: &mut Vec<DiscoveredLanServer>,
    src: SocketAddr,
    world_name: String,
    host_name: String,
    players: u8,
    port: u16,
) {
    let addr = SocketAddr::new(src.ip(), port);
    if let Some(existing) = discovered.iter_mut().find(|s| s.addr == addr) {
        existing.players = players;
        existing.world_name = world_name;
    } else {
        discovered.push(DiscoveredLanServer {
            addr,
            world_name,
            host_name,
            players,
        });
    }
}

fn poll_lan_and_sync(
    time: Res<Time>,
    mut lan: ResMut<LanState>,
    mut session: ResMut<GameSession>,
    mut progress: ResMut<WorldProgress>,
    mut clock: ResMut<WorldClock>,
    mut world: ResMut<WorldResource>,
    mut config: ResMut<GameConfig>,
    settings: Res<AppSettings>,
    player_q: Query<&Player>,
    mut out_reader: MessageReader<LanBroadcastMessage>,
) {
    let outgoing: Vec<LanPacket> = out_reader.read().map(|m| m.packet.clone()).collect();
    let lan_ref = &mut *lan;

    // Leer respuestas de descubrimiento incluso cuando aún no hay sesión LAN abierta.
    if let Some(dsock) = lan_ref.discovery_socket.as_ref() {
        let mut buf = [0u8; 4096];
        loop {
            match dsock.recv_from(&mut buf) {
                Ok((n, src)) => {
                    if let Some(LanPacket::DiscoverPong {
                        world_name,
                        host_name,
                        players,
                        port,
                    }) = voxel_core::net_lan::decode_lan_packet(&buf[..n])
                    {
                        record_discovered(
                            &mut lan_ref.discovered,
                            src,
                            world_name,
                            host_name,
                            players,
                            port,
                        );
                    }
                }
                Err(_) => break,
            }
        }
    }

    let Some(ep) = lan_ref.endpoint.as_mut() else {
        return;
    };

    for pkt in outgoing {
        ep.broadcast(&pkt);
    }

    // Enviar posición del jugador local a 20 Hz cuando se está jugando.
    lan_ref.send_accum += time.delta_secs();
    if session.screen == AppScreen::Playing && lan_ref.send_accum >= 0.05 {
        lan_ref.send_accum = 0.0;
        if let Ok(p) = player_q.single() {
            let held = p.inventory.selected_item().map(|i| i.0).unwrap_or(0);
            let armor = p.inventory.armor.map(|s| s.map(|x| x.item.0).unwrap_or(0));
            let pkt = LanPacket::PlayerState {
                id: ep.local_player_id,
                name: settings.0.player_name.clone(),
                pos: p.body.pos,
                yaw: p.yaw,
                pitch: p.pitch,
                held_item: held,
                armor,
                dimension: progress.dimension,
            };
            ep.broadcast(&pkt);
            if ep.role == LanRole::Host {
                ep.broadcast(&LanPacket::TimeWeather {
                    ticks: clock.ticks,
                    weather: session.weather,
                });
            }
        }
    }

    let (received, dropped) = ep.poll();
    for id in dropped {
        lan_ref.remote_positions.remove(&id);
    }
    let role = ep.role;
    for (src, pkt) in received {
        match pkt {
            LanPacket::DiscoverPong {
                world_name,
                host_name,
                players,
                port,
            } => {
                record_discovered(
                    &mut lan_ref.discovered,
                    src,
                    world_name,
                    host_name,
                    players,
                    port,
                );
            }
            LanPacket::Hello { player_name } if role == LanRole::Host => {
                let cid = ep.register_client(src, player_name.clone());
                let welcome = LanPacket::Welcome {
                    player_id: cid,
                    seed: config.seed,
                    ticks: clock.ticks,
                    dimension: progress.dimension,
                    weather: session.weather,
                    edits: progress.block_edit_log.clone(),
                };
                ep.send_to(src, &welcome);
                session.push_chat(format!("[LAN] {player_name} se unió a la partida."));
            }
            LanPacket::Welcome {
                player_id,
                seed,
                ticks,
                weather,
                edits,
                ..
            } => {
                ep.local_player_id = player_id;
                clock.ticks = ticks;
                session.weather = weather;
                if world.generator.seed != seed {
                    config.seed = seed;
                    world.generator = std::sync::Arc::new(voxel_core::worldgen::WorldGenerator::new(seed));
                    world.data.chunks.clear();
                }
                for (pos, bid) in edits {
                    progress.record_block_edit(pos, bid);
                    replace_block_and_light(&mut world.data, pos, BlockId(bid));
                }
                session.notify("Conectado a la partida LAN");
            }
            LanPacket::PlayerState {
                id,
                name,
                pos,
                yaw,
                dimension,
                ..
            } => {
                if role == LanRole::Host {
                    ep.relay_except(
                        src,
                        &LanPacket::PlayerState {
                            id,
                            name: name.clone(),
                            pos,
                            yaw,
                            pitch: 0.0,
                            held_item: 0,
                            armor: [0; 4],
                            dimension,
                        },
                    );
                }
                if id != ep.local_player_id {
                    lan_ref.remote_positions.insert(id, (name, pos, yaw, dimension));
                }
            }
            LanPacket::BlockEdit {
                pos,
                block_id,
                dimension,
            } => {
                if dimension == progress.dimension {
                    replace_block_and_light(&mut world.data, pos, BlockId(block_id));
                    progress.record_block_edit(pos, block_id);
                }
                if role == LanRole::Host {
                    ep.relay_except(
                        src,
                        &LanPacket::BlockEdit {
                            pos,
                            block_id,
                            dimension,
                        },
                    );
                }
            }
            LanPacket::Chat { sender, text } => {
                if role == LanRole::Host {
                    ep.relay_except(
                        src,
                        &LanPacket::Chat {
                            sender: sender.clone(),
                            text: text.clone(),
                        },
                    );
                }
                session.push_chat(format!("{sender}: {text}"));
            }
            LanPacket::TimeWeather { ticks, weather } if role == LanRole::Client => {
                clock.ticks = ticks;
                session.weather = weather;
            }
            LanPacket::Disconnect { id } => {
                lan_ref.remote_positions.remove(&id);
                if role == LanRole::Host {
                    ep.relay_except(src, &LanPacket::Disconnect { id });
                }
            }
            _ => {}
        }
    }
    let _ = UiMode::Playing;
}

fn sync_remote_avatars(
    mut commands: Commands,
    lan: Res<LanState>,
    progress: Res<WorldProgress>,
    mats: Option<Res<VoxelMaterials>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut existing_q: Query<(Entity, &RemoteAvatar, &mut Transform, &mut Visibility)>,
) {
    let Some(mats) = mats else {
        return;
    };
    let mut seen: AHashMap<u32, bool> = AHashMap::new();
    for (entity, ra, mut tf, mut vis) in &mut existing_q {
        if let Some((_, pos, yaw, dim)) = lan.remote_positions.get(&ra.0) {
            seen.insert(ra.0, true);
            tf.translation = Vec3::new(pos[0], pos[1], pos[2]);
            tf.rotation = Quat::from_rotation_y(*yaw);
            *vis = if *dim == progress.dimension {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        } else {
            commands.entity(entity).despawn();
        }
    }
    for (&id, (_, pos, yaw, dim)) in &lan.remote_positions {
        if seen.contains_key(&id) {
            continue;
        }
        let Some(mat) = mats.skin_mats.get(&SkinKind::Player) else {
            continue;
        };
        let head = meshes.add(build_uv_box_mesh(
            Vec3::splat(0.5),
            SkinRegion::HeadFront,
            SkinRegion::HeadSide,
            SkinRegion::HeadSide,
        ));
        let body = meshes.add(build_uv_box_mesh(
            Vec3::new(0.5, 0.72, 0.25),
            SkinRegion::Body,
            SkinRegion::Body,
            SkinRegion::Body,
        ));
        let leg = meshes.add(build_uv_box_mesh(
            Vec3::new(0.22, 0.68, 0.22),
            SkinRegion::Limb,
            SkinRegion::Limb,
            SkinRegion::Limb,
        ));
        commands
            .spawn((
                Transform::from_xyz(pos[0], pos[1], pos[2]).with_rotation(Quat::from_rotation_y(*yaw)),
                if *dim == progress.dimension {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                },
                RemoteAvatar(id),
            ))
            .with_children(|p| {
                p.spawn((Mesh3d(head), MeshMaterial3d(mat.clone()), Transform::from_xyz(0.0, 1.56, 0.0)));
                p.spawn((Mesh3d(body), MeshMaterial3d(mat.clone()), Transform::from_xyz(0.0, 1.0, 0.0)));
                p.spawn((Mesh3d(leg.clone()), MeshMaterial3d(mat.clone()), Transform::from_xyz(-0.13, 0.34, 0.0)));
                p.spawn((Mesh3d(leg), MeshMaterial3d(mat.clone()), Transform::from_xyz(0.13, 0.34, 0.0)));
            });
    }
}
