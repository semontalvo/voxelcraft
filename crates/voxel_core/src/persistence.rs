//! Persistencia comprimida con LZ4 (`chunks/*.vcr`) y metadatos JSON (`world.json`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::block::BlockId;
use crate::chunk::{BiomeId, ChunkColumn, SectionStorage};
use crate::furnace::FurnaceState;
use crate::inventory::Inventory;
use crate::{CHUNK_SIZE, SECTIONS_PER_CHUNK, SECTION_VOLUME};

const MAGIC: &[u8; 4] = b"VCR1";
const FORMAT_VERSION: u8 = 1;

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
        }
    }
}

fn chunk_path(world_dir: &Path, cx: i32, cz: i32) -> PathBuf {
    world_dir.join("chunks").join(format!("c.{cx}.{cz}.vcr"))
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

pub fn save_chunk(world_dir: &Path, col: &ChunkColumn) -> io::Result<()> {
    let bytes = encode_chunk(col);
    atomic_write(&chunk_path(world_dir, col.pos.0, col.pos.1), &bytes)
}

pub fn load_chunk(world_dir: &Path, cx: i32, cz: i32) -> Option<ChunkColumn> {
    let bytes = fs::read(chunk_path(world_dir, cx, cz)).ok()?;
    decode_chunk(&bytes)
}
