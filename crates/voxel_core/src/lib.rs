//! Núcleo puro en Rust del motor VoxelCraft (sin dependencias de GPU).
//!
//! Implementa las constantes de mundo inspiradas en Minecraft (`16×384×16`,
//! subchunks `16×16×16`, rango vertical `-64..=319`), registro de bloques,
//! almacenamiento comprimido de subchunks, generación procedural, iluminación BFS
//! 0–15, mallado con ambient occlusion suave, física AABB, raycasting DDA,
//! inventario/crafteo, simulación de fluidos/gravedad, persistencia LZ4 y atlas 16×16.

pub mod addons;
pub mod atlas;
mod atlas_v2;
pub mod audio_synth;
pub mod block;
pub mod chunk;
pub mod commands;
pub mod containers;
pub mod entities;
pub mod furnace;
pub mod inventory;
mod items_v2;
pub mod rpg;
pub mod item_atlas;
mod item_atlas_v2;
pub mod lighting;
pub mod meshing;
pub mod mob_skins;
pub mod net_lan;
pub mod persistence;
pub mod physics;
pub mod portal;
pub mod redstone;
pub mod simulation;
pub mod worldgen;
mod worldgen_v2;

use serde::{Deserialize, Serialize};

/// Dimensión activa del mundo.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum DimensionId {
    #[default]
    Overworld = 0,
    Nether = 1,
    End = 2,
}

impl DimensionId {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Overworld => "Mundo Principal",
            Self::Nether => "El Inframundo",
            Self::End => "El Fin",
        }
    }

    pub const fn subdir(self) -> &'static str {
        match self {
            Self::Overworld => "",
            Self::Nether => "dim_nether",
            Self::End => "dim_end",
        }
    }
}

/// Ancho y largo de un chunk/subchunk en bloques.
pub const CHUNK_SIZE: usize = 16;
/// Tamaño vertical de cada subchunk en bloques.
pub const SECTION_SIZE: usize = 16;
/// Volumen total de un subchunk (`16 × 16 × 16 = 4096`).
pub const SECTION_VOLUME: usize = CHUNK_SIZE * SECTION_SIZE * CHUNK_SIZE;
/// Altura mínima del mundo (incluida).
pub const MIN_Y: i32 = -64;
/// Altura máxima del mundo (incluida).
pub const MAX_Y: i32 = 319;
/// Altura total del mundo en bloques (`384`).
pub const WORLD_HEIGHT: usize = (MAX_Y - MIN_Y + 1) as usize;
/// Número de subchunks verticales por columna (`24`).
pub const SECTIONS_PER_CHUNK: usize = WORLD_HEIGHT / SECTION_SIZE;
/// Nivel del mar estándar estilo Minecraft.
pub const SEA_LEVEL: i32 = 62;

/// Convierte coordenadas de mundo `(wx, wz)` a coordenadas de chunk `(cx, cz)`
/// usando división euclidiana para manejar correctamente coordenadas negativas.
#[inline]
pub const fn world_to_chunk(wx: i32, wz: i32) -> (i32, i32) {
    (
        wx.div_euclid(CHUNK_SIZE as i32),
        wz.div_euclid(CHUNK_SIZE as i32),
    )
}

/// Convierte coordenadas de mundo `(wx, wz)` a coordenadas locales `0..16` dentro del chunk.
#[inline]
pub const fn world_to_local_xz(wx: i32, wz: i32) -> (usize, usize) {
    (
        wx.rem_euclid(CHUNK_SIZE as i32) as usize,
        wz.rem_euclid(CHUNK_SIZE as i32) as usize,
    )
}

/// Convierte una altura de mundo `wy` en `(section_idx, local_y)`.
/// Devuelve `None` si está fuera de `[MIN_Y, MAX_Y]`.
#[inline]
pub const fn y_to_section(wy: i32) -> Option<(usize, usize)> {
    if wy < MIN_Y || wy > MAX_Y {
        return None;
    }
    let rel = (wy - MIN_Y) as usize;
    Some((rel / SECTION_SIZE, rel % SECTION_SIZE))
}

/// Convierte `(section_idx, local_y)` de vuelta a coordenada `wy` de mundo.
#[inline]
pub const fn section_to_world_y(section_idx: usize, local_y: usize) -> i32 {
    MIN_Y + (section_idx * SECTION_SIZE + local_y) as i32
}

/// Índice lineal Y-major dentro de un subchunk `16×16×16`: `(y << 8) | (z << 4) | x`.
#[inline]
pub const fn local_index(x: usize, y: usize, z: usize) -> usize {
    (y << 8) | (z << 4) | x
}

/// Índice lineal dentro de un mapa 2D `16×16` de chunk (biomas o heightmap).
#[inline]
pub const fn column_index(x: usize, z: usize) -> usize {
    (z << 4) | x
}
