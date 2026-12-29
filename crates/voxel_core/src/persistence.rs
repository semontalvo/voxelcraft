//! Persistencia comprimida con LZ4 (`chunks/*.vcr`) y metadatos JSON (`world.json`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::block::BlockId;
use crate::chunk::{BiomeId, ChunkColumn, SectionStorage};
use crate::furnace::FurnaceState;
use crate::inventory::Inventory;
use crate::{CHUNK_SIZE, DimensionId, SECTIONS_PER_CHUNK, SECTION_VOLUME};

const MAGIC: &[u8; 4] = b"VCR1";
const FORMAT_VERSION: u8 = 1;

/// Configuración persistente del usuario (`settings.json`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserSettings {
    #[serde(default)]
    pub fullscreen: bool,
    #[serde(default = "default_render_distance")]
    pub render_distance: i32,
    #[serde(default = "default_fov")]
    pub fov_deg: f32,
    #[serde(default = "default_sensitivity")]
    pub mouse_sensitivity: f32,
    #[serde(default)]
    pub camera_mode: u8,
    #[serde(default = "default_master_volume")]
    pub master_volume: f32,
    #[serde(default = "default_music_volume")]
    pub music_volume: f32,
    #[serde(default = "default_player_name")]
    pub player_name: String,
    #[serde(default = "default_true")]
    pub show_locator_bar: bool,
}

fn default_render_distance() -> i32 {
    8
}
fn default_fov() -> f32 {
    75.0
}
fn default_sensitivity() -> f32 {
    0.0022
}
fn default_master_volume() -> f32 {
    0.85
}
fn default_music_volume() -> f32 {
    0.55
}
fn default_player_name() -> String {
    "Explorador".into()
}
fn default_true() -> bool {
    true
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            fullscreen: false,
            render_distance: default_render_distance(),
            fov_deg: default_fov(),
            mouse_sensitivity: default_sensitivity(),
            camera_mode: 0,
            master_volume: default_master_volume(),
            music_volume: default_music_volume(),
            player_name: default_player_name(),
            show_locator_bar: true,
        }
    }
}

pub fn load_user_settings(data_root: &Path) -> UserSettings {
    fs::read(data_root.join("settings.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save_user_settings(data_root: &Path, settings: &UserSettings) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(settings)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    atomic_write(&data_root.join("settings.json"), &json)
}

/// Resumen de un mundo guardado para mostrar en el selector del Menú Principal.
#[derive(Clone, Debug)]
pub struct WorldSummary {
    pub folder_name: String,
    pub display_name: String,
    pub seed: u64,
    pub creative_mode: bool,
    pub dimension: DimensionId,
    pub dragon_defeated: bool,
    pub play_time_secs: f64,
}

/// Lista todos los mundos válidos en `saves_dir`.
pub fn list_saved_worlds(saves_dir: &Path) -> Vec<WorldSummary> {
    let Ok(entries) = fs::read_dir(saves_dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(folder_name) = path.file_name().and_then(|n| n.to_str()).map(String::from) else {
            continue;
        };
        if let Some(meta) = load_world_meta(&path) {
            out.push(WorldSummary {
                folder_name,
                display_name: meta.world_name,
                seed: meta.seed,
                creative_mode: meta.creative_mode,
                dimension: meta.dimension,
                dragon_defeated: meta.dragon_defeated,
                play_time_secs: meta.play_time_secs,
            });
        }
    }
    out.sort_by(|a, b| a.folder_name.cmp(&b.folder_name));
    out
}

/// Metadatos serializados del mundo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldMeta {
    pub world_name: String,
    pub seed: u64,
    pub ticks: u64,
    pub creative_mode: bool,
    pub player_pos: [f32; 3],
    pub player_yaw: f32,
    pub player_pitch: f32,
    pub health: f32,
    pub hunger: f32,
    pub inventory: Inventory,
    #[serde(default)]
    pub furnaces: Vec<([i32; 3], FurnaceState)>,
    #[serde(default)]
    pub dimension: DimensionId,
    #[serde(default = "default_return_pos")]
    pub overworld_return_pos: [f32; 3],
    #[serde(default)]
    pub stronghold_pos: [i32; 3],
    #[serde(default)]
    pub dragon_defeated: bool,
    #[serde(default)]
    pub end_crystals_alive: Vec<[i32; 3]>,
    #[serde(default)]
    pub blocks_mined: u64,
    #[serde(default)]
    pub mobs_defeated: u64,
    #[serde(default)]
    pub play_time_secs: f64,
    #[serde(default)]
    pub visited_nether: bool,
    #[serde(default)]
    pub visited_end: bool,
    #[serde(default)]
    pub chests: Vec<([i32; 3], crate::containers::ChestState)>,
    #[serde(default)]
    pub signs: Vec<([i32; 3], String)>,
    #[serde(default)]
    pub respawn_pos: Option<[f32; 3]>,
    #[serde(default)]
    pub last_death_pos: Option<([f32; 3], DimensionId)>,
    #[serde(default)]
    pub xp_level: u32,
    #[serde(default)]
    pub xp_points: u32,
    #[serde(default)]
    pub unlocked_advancements: Vec<u8>,
    #[serde(default)]
    pub weather: crate::commands::WeatherKind,
    #[serde(default)]
    pub block_edit_log: Vec<([i32; 3], u16)>,
}

fn default_return_pos() -> [f32; 3] {
    [8.5, 90.0, 8.5]
}

impl WorldMeta {
    pub fn new(world_name: String, seed: u64) -> Self {
        Self {
            world_name,
            seed,
            ticks: 1000,
            creative_mode: false,
            player_pos: [8.5, 90.0, 8.5],
            player_yaw: 0.0,
            player_pitch: -0.15,
            health: 20.0,
            hunger: 20.0,
            inventory: Inventory::new_starter(),
            furnaces: Vec::new(),
            dimension: DimensionId::Overworld,
            overworld_return_pos: [8.5, 90.0, 8.5],
            stronghold_pos: [0, 42, 0],
            dragon_defeated: false,
            end_crystals_alive: Vec::new(),
            blocks_mined: 0,
            mobs_defeated: 0,
            play_time_secs: 0.0,
            visited_nether: false,
            visited_end: false,
            chests: Vec::new(),
            signs: Vec::new(),
            respawn_pos: None,
            last_death_pos: None,
            xp_level: 0,
            xp_points: 0,
            unlocked_advancements: Vec::new(),
            weather: crate::commands::WeatherKind::Clear,
            block_edit_log: Vec::new(),
        }
    }
}

fn chunk_path_dim(world_dir: &Path, dim: DimensionId, cx: i32, cz: i32) -> PathBuf {
    let base = match dim {
        DimensionId::Overworld => world_dir.to_path_buf(),
        other => world_dir.join(other.subdir()),
    };
    base.join("chunks").join(format!("c.{cx}.{cz}.vcr"))
}

fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn save_world_meta(world_dir: &Path, meta: &WorldMeta) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(meta)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    atomic_write(&world_dir.join("world.json"), &json)
}

pub fn load_world_meta(world_dir: &Path) -> Option<WorldMeta> {
    let bytes = fs::read(world_dir.join("world.json")).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Codifica un chunk en formato binario compacto y lo comprime con LZ4.
pub fn encode_chunk(col: &ChunkColumn) -> Vec<u8> {
    let mut raw = Vec::with_capacity(4 + 1 + 8 + 256 + SECTIONS_PER_CHUNK * 3);
    raw.extend_from_slice(MAGIC);
    raw.push(FORMAT_VERSION);
    raw.extend_from_slice(&col.pos.0.to_le_bytes());
    raw.extend_from_slice(&col.pos.1.to_le_bytes());
    for b in col.biomes {
        raw.push(b as u8);
    }
    for sec in &col.sections {
        match &sec.blocks {
            SectionStorage::Uniform(b) => {
                raw.push(0u8);
                raw.extend_from_slice(&b.0.to_le_bytes());
            }
            SectionStorage::Dense(arr) => {
                raw.push(1u8);
                for b in arr.iter() {
                    raw.extend_from_slice(&b.0.to_le_bytes());
                }
            }
        }
    }
    lz4_flex::block::compress_prepend_size(&raw)
}

/// Descomprime y decodifica un chunk guardado con [`encode_chunk`].
pub fn decode_chunk(compressed: &[u8]) -> Option<ChunkColumn> {
    let raw = lz4_flex::block::decompress_size_prepended(compressed).ok()?;
    if raw.len() < 4 + 1 + 8 + CHUNK_SIZE * CHUNK_SIZE {
        return None;
    }
    if &raw[0..4] != MAGIC || raw[4] != FORMAT_VERSION {
        return None;
    }
    let cx = i32::from_le_bytes(raw[5..9].try_into().ok()?);
    let cz = i32::from_le_bytes(raw[9..13].try_into().ok()?);
    let mut col = ChunkColumn::new(cx, cz);

    let mut off = 13;
    for i in 0..(CHUNK_SIZE * CHUNK_SIZE) {
        col.biomes[i] = BiomeId::from_u8(raw[off]);
        off += 1;
    }

    for sy in 0..SECTIONS_PER_CHUNK {
        if off >= raw.len() {
            return None;
        }
        let tag = raw[off];
        off += 1;
        match tag {
            0 => {
                if off + 2 > raw.len() {
                    return None;
                }
                let id = BlockId(u16::from_le_bytes(raw[off..off + 2].try_into().ok()?));
                off += 2;
                col.sections[sy] = crate::chunk::Section::new_uniform(id);
            }
            1 => {
                let needed = SECTION_VOLUME * 2;
                if off + needed > raw.len() {
                    return None;
                }
                let mut arr = Box::new([BlockId::AIR; SECTION_VOLUME]);
                let mut non_air = 0u16;
                for item in arr.iter_mut() {
                    let id = BlockId(u16::from_le_bytes(raw[off..off + 2].try_into().ok()?));
                    off += 2;
                    if !id.is_air() {
                        non_air += 1;
                    }
                    *item = id;
                }
                col.sections[sy].blocks = SectionStorage::Dense(arr);
                col.sections[sy].non_air_count = non_air;
            }
            _ => return None,
        }
    }

    col.recompute_heightmap_and_skylight();
    col.mark_all_non_empty_dirty();
    col.modified = false;
    Some(col)
}

pub fn save_chunk_dim(world_dir: &Path, dim: DimensionId, col: &ChunkColumn) -> io::Result<()> {
    let bytes = encode_chunk(col);
    atomic_write(&chunk_path_dim(world_dir, dim, col.pos.0, col.pos.1), &bytes)
}

pub fn load_chunk_dim(world_dir: &Path, dim: DimensionId, cx: i32, cz: i32) -> Option<ChunkColumn> {
    let bytes = fs::read(chunk_path_dim(world_dir, dim, cx, cz)).ok()?;
    decode_chunk(&bytes)
}

pub fn save_chunk(world_dir: &Path, col: &ChunkColumn) -> io::Result<()> {
    save_chunk_dim(world_dir, DimensionId::Overworld, col)
}

pub fn load_chunk(world_dir: &Path, cx: i32, cz: i32) -> Option<ChunkColumn> {
    load_chunk_dim(world_dir, DimensionId::Overworld, cx, cz)
}
