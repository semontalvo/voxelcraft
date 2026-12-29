//! Almacenamiento optimizado de chunks (`16×384×16`) y subchunks (`16×16×16`).
//!
//! Los subchunks homogéneos (por ejemplo aire en el cielo o piedra maciza bajo tierra)
//! no reservan memoria en el heap: usan la variante `Uniform` de 2 bytes (bloques)
//! o 1 byte (iluminación), y se compactan automáticamente con [`Section::try_compact`].

use ahash::AHashMap;
use serde::{Deserialize, Serialize};

use crate::block::BlockId;
use crate::{
    CHUNK_SIZE, MAX_Y, MIN_Y, SECTIONS_PER_CHUNK, SECTION_SIZE, SECTION_VOLUME, column_index,
    local_index, world_to_chunk, world_to_local_xz, y_to_section,
};

/// Bioma del mundo estilo Minecraft.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum BiomeId {
    #[default]
    Plains = 0,
    Forest = 1,
    BirchForest = 2,
    Taiga = 3,
    Desert = 4,
    SnowyMountains = 5,
    Ocean = 6,
    River = 7,
    NetherWastes = 8,
    TheEnd = 9,
}

impl BiomeId {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Plains,
            1 => Self::Forest,
            2 => Self::BirchForest,
            3 => Self::Taiga,
            4 => Self::Desert,
            5 => Self::SnowyMountains,
            6 => Self::Ocean,
            7 => Self::River,
            8 => Self::NetherWastes,
            9 => Self::TheEnd,
            _ => Self::Plains,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Plains => "Llanura",
            Self::Forest => "Bosque",
            Self::BirchForest => "Bosque de abedules",
            Self::Taiga => "Taiga",
            Self::Desert => "Desierto",
            Self::SnowyMountains => "Montañas nevadas",
            Self::Ocean => "Océano",
            Self::River => "Río",
            Self::NetherWastes => "Yermos del Inframundo",
            Self::TheEnd => "Isla del Fin",
        }
    }

    /// Tinte RGB para hierba y bloques de césped.
    pub const fn grass_tint(self) -> [f32; 3] {
        match self {
            Self::Plains => [0.58, 0.80, 0.34],
            Self::Forest => [0.47, 0.74, 0.28],
            Self::BirchForest => [0.54, 0.77, 0.34],
            Self::Taiga => [0.43, 0.65, 0.42],
            Self::Desert => [0.76, 0.72, 0.34],
            Self::SnowyMountains => [0.68, 0.78, 0.68],
            Self::Ocean => [0.48, 0.72, 0.39],
            Self::River => [0.50, 0.75, 0.40],
            Self::NetherWastes => [0.62, 0.36, 0.28],
            Self::TheEnd => [0.62, 0.56, 0.68],
        }
    }

    /// Tinte RGB para follaje de roble.
    pub const fn foliage_tint(self) -> [f32; 3] {
        match self {
            Self::Plains => [0.46, 0.74, 0.24],
            Self::Forest => [0.36, 0.68, 0.19],
            Self::BirchForest => [0.42, 0.70, 0.25],
            Self::Taiga => [0.32, 0.56, 0.33],
            Self::Desert => [0.68, 0.66, 0.28],
            Self::SnowyMountains => [0.52, 0.68, 0.52],
            Self::Ocean => [0.40, 0.68, 0.30],
            Self::River => [0.42, 0.70, 0.31],
            Self::NetherWastes => [0.54, 0.28, 0.22],
            Self::TheEnd => [0.56, 0.46, 0.64],
        }
    }
}

/// Almacenamiento compacto de bloques dentro de un subchunk `16×16×16`.
#[derive(Clone, Debug)]
pub enum SectionStorage {
    Uniform(BlockId),
    Dense(Box<[BlockId; SECTION_VOLUME]>),
}

impl Default for SectionStorage {
    fn default() -> Self {
        Self::Uniform(BlockId::AIR)
    }
}

/// Almacenamiento compacto de luz (nibble alto = sky 0..15, nibble bajo = block 0..15).
#[derive(Clone, Debug)]
pub enum LightStorage {
    Uniform(u8),
    Dense(Box<[u8; SECTION_VOLUME]>),
}

impl Default for LightStorage {
    fn default() -> Self {
        // Por defecto luz de cielo máxima (15) y luz de bloque 0.
        Self::Uniform(0xF0)
    }
}

impl LightStorage {
    #[inline]
    pub fn get_raw(&self, idx: usize) -> u8 {
        match self {
            Self::Uniform(v) => *v,
            Self::Dense(arr) => arr[idx],
        }
    }

    #[inline]
    pub fn get(&self, idx: usize) -> (u8, u8) {
        let raw = self.get_raw(idx);
        (raw >> 4, raw & 0x0F)
    }

    #[inline]
    pub fn set_raw(&mut self, idx: usize, val: u8) -> bool {
        match self {
            Self::Uniform(existing) => {
                if *existing == val {
                    return false;
                }
                let mut arr = Box::new([*existing; SECTION_VOLUME]);
                arr[idx] = val;
                *self = Self::Dense(arr);
                true
            }
            Self::Dense(arr) => {
                if arr[idx] == val {
                    return false;
                }
                arr[idx] = val;
                true
            }
        }
    }

    #[inline]
    pub fn set(&mut self, idx: usize, sky: u8, block: u8) -> bool {
        let packed = ((sky & 0x0F) << 4) | (block & 0x0F);
        self.set_raw(idx, packed)
    }

    pub fn try_compact(&mut self) {
        if let Self::Dense(arr) = self {
            let first = arr[0];
            if arr.iter().all(|&v| v == first) {
                *self = Self::Uniform(first);
            }
        }
    }
}

/// Subchunk de `16×16×16` bloques.
#[derive(Clone, Debug)]
pub struct Section {
    pub blocks: SectionStorage,
    pub light: LightStorage,
    pub non_air_count: u16,
    /// Nivel de fluido por voxel (solo reservado cuando hay fluidos en el subchunk).
    /// `7` = fuente, `1..=6` = flujo horizontal, `8` = cayendo.
    pub fluid_levels: Option<Box<[u8; SECTION_VOLUME]>>,
}

impl Default for Section {
    fn default() -> Self {
        Self::new_uniform(BlockId::AIR)
    }
}

impl Section {
    pub fn new_uniform(block: BlockId) -> Self {
        let non_air_count = if block.is_air() {
            0
        } else {
            SECTION_VOLUME as u16
        };
        Self {
            blocks: SectionStorage::Uniform(block),
            light: LightStorage::default(),
            non_air_count,
            fluid_levels: None,
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.non_air_count == 0
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize, z: usize) -> BlockId {
        match &self.blocks {
            SectionStorage::Uniform(b) => *b,
            SectionStorage::Dense(arr) => arr[local_index(x, y, z)],
        }
    }

    #[inline]
    pub fn get_idx(&self, idx: usize) -> BlockId {
        match &self.blocks {
            SectionStorage::Uniform(b) => *b,
            SectionStorage::Dense(arr) => arr[idx],
        }
    }

    /// Establece un bloque en `(x, y, z)` y devuelve el bloque anterior.
    pub fn set(&mut self, x: usize, y: usize, z: usize, block: BlockId) -> BlockId {
        let idx = local_index(x, y, z);
        let old = match &mut self.blocks {
            SectionStorage::Uniform(existing) => {
                if *existing == block {
                    return *existing;
                }
                let prev = *existing;
                let mut arr = Box::new([prev; SECTION_VOLUME]);
                arr[idx] = block;
                self.blocks = SectionStorage::Dense(arr);
                prev
            }
            SectionStorage::Dense(arr) => {
                let prev = arr[idx];
                if prev == block {
                    return prev;
                }
                arr[idx] = block;
                prev
            }
        };

        if old.is_air() && !block.is_air() {
            self.non_air_count += 1;
        } else if !old.is_air() && block.is_air() {
            self.non_air_count = self.non_air_count.saturating_sub(1);
        }

        if block.def().is_fluid {
            self.set_fluid_level(x, y, z, 7);
        } else if old.def().is_fluid
            && let Some(levels) = &mut self.fluid_levels
        {
            levels[idx] = 0;
        }

        old
    }

    #[inline]
    pub fn get_fluid_level(&self, x: usize, y: usize, z: usize) -> u8 {
        match &self.fluid_levels {
            Some(levels) => levels[local_index(x, y, z)],
            None => {
                if self.get(x, y, z).def().is_fluid {
                    7
                } else {
                    0
                }
            }
        }
    }

    #[inline]
    pub fn set_fluid_level(&mut self, x: usize, y: usize, z: usize, level: u8) {
        let idx = local_index(x, y, z);
        if level == 0 {
            if let Some(levels) = &mut self.fluid_levels {
                levels[idx] = 0;
            }
            return;
        }
        let levels = self
            .fluid_levels
            .get_or_insert_with(|| Box::new([0u8; SECTION_VOLUME]));
        levels[idx] = level;
    }

    /// Si todos los bloques o valores de luz son idénticos, vuelve a representación `Uniform`.
    pub fn try_compact(&mut self) {
        if let SectionStorage::Dense(arr) = &self.blocks {
            let first = arr[0];
            if arr.iter().all(|&b| b == first) {
                self.blocks = SectionStorage::Uniform(first);
                self.non_air_count = if first.is_air() {
                    0
                } else {
                    SECTION_VOLUME as u16
                };
            }
        }
        self.light.try_compact();
        if let Some(levels) = &self.fluid_levels
            && levels.iter().all(|&l| l == 0)
        {
            self.fluid_levels = None;
        }
    }
}

/// Columna completa de un chunk `16×384×16`.
#[derive(Clone, Debug)]
pub struct ChunkColumn {
    pub pos: (i32, i32),
    pub sections: [Section; SECTIONS_PER_CHUNK],
    pub biomes: [BiomeId; CHUNK_SIZE * CHUNK_SIZE],
    /// Altura `wy` más alta de un bloque que bloquea la luz solar en cada `(x, z)`.
    pub heightmap: [i16; CHUNK_SIZE * CHUNK_SIZE],
    /// Máscara de 24 bits con los subchunks pendientes de re-mallado.
    pub dirty_sections: u32,
    /// `true` si el chunk fue modificado por el jugador/simulación y debe guardarse.
    pub modified: bool,
}

impl ChunkColumn {
    pub fn new(cx: i32, cz: i32) -> Self {
        Self {
            pos: (cx, cz),
            sections: std::array::from_fn(|_| Section::default()),
            biomes: [BiomeId::Plains; CHUNK_SIZE * CHUNK_SIZE],
            heightmap: [(MIN_Y - 1) as i16; CHUNK_SIZE * CHUNK_SIZE],
            dirty_sections: 0,
            modified: false,
        }
    }

    #[inline]
    pub fn mark_section_dirty(&mut self, sy: usize) {
        if sy < SECTIONS_PER_CHUNK {
            self.dirty_sections |= 1u32 << sy;
        }
    }

    pub fn mark_all_non_empty_dirty(&mut self) {
        for sy in 0..SECTIONS_PER_CHUNK {
            if !self.sections[sy].is_empty() {
                self.dirty_sections |= 1u32 << sy;
            }
        }
    }

    #[inline]
    pub fn get_block(&self, lx: usize, wy: i32, lz: usize) -> BlockId {
        if let Some((sy, ly)) = y_to_section(wy) {
            self.sections[sy].get(lx, ly, lz)
        } else {
            BlockId::AIR
        }
    }

    #[inline]
    pub fn set_block(&mut self, lx: usize, wy: i32, lz: usize, block: BlockId) -> BlockId {
        let Some((sy, ly)) = y_to_section(wy) else {
            return BlockId::AIR;
        };
        let prev = self.sections[sy].set(lx, ly, lz, block);
        if prev != block {
            self.mark_section_dirty(sy);
            if ly == 0 && sy > 0 {
                self.mark_section_dirty(sy - 1);
            }
            if ly == SECTION_SIZE - 1 && sy + 1 < SECTIONS_PER_CHUNK {
                self.mark_section_dirty(sy + 1);
            }
            self.update_heightmap_at(lx, wy, lz, block);
        }
        prev
    }

    #[inline]
    pub fn get_light(&self, lx: usize, wy: i32, lz: usize) -> (u8, u8) {
        if let Some((sy, ly)) = y_to_section(wy) {
            self.sections[sy].light.get(local_index(lx, ly, lz))
        } else if wy > MAX_Y {
            (15, 0)
        } else {
            (0, 0)
        }
    }

    #[inline]
    pub fn get_light_raw(&self, lx: usize, wy: i32, lz: usize) -> u8 {
        if let Some((sy, ly)) = y_to_section(wy) {
            self.sections[sy].light.get_raw(local_index(lx, ly, lz))
        } else if wy > MAX_Y {
            0xF0
        } else {
            0
        }
    }

    #[inline]
    pub fn set_light(&mut self, lx: usize, wy: i32, lz: usize, sky: u8, block: u8) -> bool {
        let Some((sy, ly)) = y_to_section(wy) else {
            return false;
        };
        let changed = self.sections[sy]
            .light
            .set(local_index(lx, ly, lz), sky, block);
        if changed {
            self.mark_section_dirty(sy);
        }
        changed
    }

    #[inline]
    pub fn get_biome(&self, lx: usize, lz: usize) -> BiomeId {
        self.biomes[column_index(lx, lz)]
    }

    #[inline]
    pub fn set_biome(&mut self, lx: usize, lz: usize, biome: BiomeId) {
        self.biomes[column_index(lx, lz)] = biome;
    }

    /// Recalcula el heightmap completo y la luz solar vertical directa.
    pub fn recompute_heightmap_and_skylight(&mut self) {
        for lz in 0..CHUNK_SIZE {
            for lx in 0..CHUNK_SIZE {
                let mut highest = MIN_Y - 1;
                for sy in (0..SECTIONS_PER_CHUNK).rev() {
                    if self.sections[sy].is_empty() {
                        continue;
                    }
                    let mut found = false;
                    for ly in (0..SECTION_SIZE).rev() {
                        let b = self.sections[sy].get(lx, ly, lz);
                        if b.def().light_opacity >= 15 {
                            highest = MIN_Y + (sy * SECTION_SIZE + ly) as i32;
                            found = true;
                            break;
                        }
                    }
                    if found {
                        break;
                    }
                }
                self.heightmap[column_index(lx, lz)] = highest as i16;

                // Propaga luz de cielo vertical (atenuada ligeramente por hojas/agua).
                let mut sky: u8 = 15;
                for sy in (0..SECTIONS_PER_CHUNK).rev() {
                    let base_y = MIN_Y + (sy * SECTION_SIZE) as i32;
                    if base_y > highest && sky == 15 {
                        // Sección totalmente sobre el heightmap: comprueba rápidamente.
                        if self.sections[sy].is_empty() {
                            // Mantenemos Uniform(0xF0) sin asignar memoria si ya lo está.
                            if matches!(self.sections[sy].light, LightStorage::Dense(_)) {
                                for ly in 0..SECTION_SIZE {
                                    self.sections[sy]
                                        .light
                                        .set(local_index(lx, ly, lz), 15, 0);
                                }
                            }
                            continue;
                        }
                    }
                    for ly in (0..SECTION_SIZE).rev() {
                        let b = self.sections[sy].get(lx, ly, lz);
                        let def = b.def();
                        let emit = def.light_emission;
                        if def.light_opacity >= 15 {
                            sky = 0;
                        } else if def.light_opacity > 0 {
                            sky = sky.saturating_sub(def.light_opacity);
                        }
                        self.sections[sy]
                            .light
                            .set(local_index(lx, ly, lz), sky, emit);
                    }
                }
            }
        }
        self.try_compact_all();
    }

    fn update_heightmap_at(&mut self, lx: usize, wy: i32, lz: usize, block: BlockId) {
        let idx = column_index(lx, lz);
        let current = self.heightmap[idx] as i32;
        if block.def().light_opacity >= 15 {
            if wy > current {
                self.heightmap[idx] = wy as i16;
            }
        } else if wy == current {
            let mut new_h = MIN_Y - 1;
            for y in (MIN_Y..=wy - 1).rev() {
                if self.get_block(lx, y, lz).def().light_opacity >= 15 {
                    new_h = y;
                    break;
                }
            }
            self.heightmap[idx] = new_h as i16;
        }
    }

    pub fn try_compact_all(&mut self) {
        for section in &mut self.sections {
            section.try_compact();
        }
    }

    /// Devuelve el `wy` de superficie sólida más alto en `(lx, lz)` para spawn seguro.
    pub fn surface_solid_y(&self, lx: usize, lz: usize) -> i32 {
        for y in (MIN_Y..=MAX_Y).rev() {
            let b = self.get_block(lx, y, lz);
            if b.def().is_solid {
                return y;
            }
        }
        MIN_Y
    }
}

/// Mapa global de columnas cargadas en memoria.
#[derive(Default)]
pub struct VoxelWorldData {
    pub chunks: AHashMap<(i32, i32), ChunkColumn>,
}

impl VoxelWorldData {
    pub fn new() -> Self {
        Self {
            chunks: AHashMap::new(),
        }
    }

    #[inline]
    pub fn get_chunk(&self, cx: i32, cz: i32) -> Option<&ChunkColumn> {
        self.chunks.get(&(cx, cz))
    }

    #[inline]
    pub fn get_chunk_mut(&mut self, cx: i32, cz: i32) -> Option<&mut ChunkColumn> {
        self.chunks.get_mut(&(cx, cz))
    }

    #[inline]
    pub fn get_block(&self, wx: i32, wy: i32, wz: i32) -> BlockId {
        if !(MIN_Y..=MAX_Y).contains(&wy) {
            return BlockId::AIR;
        }
        let (cx, cz) = world_to_chunk(wx, wz);
        let (lx, lz) = world_to_local_xz(wx, wz);
        self.chunks
            .get(&(cx, cz))
            .map_or(BlockId::AIR, |c| c.get_block(lx, wy, lz))
    }

    /// Modifica un bloque, marca su subchunk y los bordes vecinos como sucios, y devuelve el bloque anterior.
    pub fn set_block(&mut self, wx: i32, wy: i32, wz: i32, block: BlockId) -> BlockId {
        if !(MIN_Y..=MAX_Y).contains(&wy) {
            return BlockId::AIR;
        }
        let (cx, cz) = world_to_chunk(wx, wz);
        let (lx, lz) = world_to_local_xz(wx, wz);
        let Some(chunk) = self.chunks.get_mut(&(cx, cz)) else {
            return BlockId::AIR;
        };
        let prev = chunk.set_block(lx, wy, lz, block);
        if prev != block {
            chunk.modified = true;
            if let Some((sy, _)) = y_to_section(wy) {
                self.mark_neighbor_borders_dirty(cx, cz, lx, sy, lz);
            }
        }
        prev
    }

    #[inline]
    pub fn get_fluid_level(&self, wx: i32, wy: i32, wz: i32) -> u8 {
        let Some((sy, ly)) = y_to_section(wy) else {
            return 0;
        };
        let (cx, cz) = world_to_chunk(wx, wz);
        let (lx, lz) = world_to_local_xz(wx, wz);
        self.chunks
            .get(&(cx, cz))
            .map_or(0, |c| c.sections[sy].get_fluid_level(lx, ly, lz))
    }

    #[inline]
    pub fn set_fluid_level(&mut self, wx: i32, wy: i32, wz: i32, level: u8) {
        let Some((sy, ly)) = y_to_section(wy) else {
            return;
        };
        let (cx, cz) = world_to_chunk(wx, wz);
        let (lx, lz) = world_to_local_xz(wx, wz);
        if let Some(chunk) = self.chunks.get_mut(&(cx, cz)) {
            chunk.sections[sy].set_fluid_level(lx, ly, lz, level);
            chunk.mark_section_dirty(sy);
            chunk.modified = true;
        }
    }

    #[inline]
    pub fn get_light(&self, wx: i32, wy: i32, wz: i32) -> (u8, u8) {
        if wy > MAX_Y {
            return (15, 0);
        }
        if wy < MIN_Y {
            return (0, 0);
        }
        let (cx, cz) = world_to_chunk(wx, wz);
        let (lx, lz) = world_to_local_xz(wx, wz);
        self.chunks
            .get(&(cx, cz))
            .map_or((15, 0), |c| c.get_light(lx, wy, lz))
    }

    #[inline]
    pub fn set_light(&mut self, wx: i32, wy: i32, wz: i32, sky: u8, block: u8) -> bool {
        if !(MIN_Y..=MAX_Y).contains(&wy) {
            return false;
        }
        let (cx, cz) = world_to_chunk(wx, wz);
        let (lx, lz) = world_to_local_xz(wx, wz);
        let Some(chunk) = self.chunks.get_mut(&(cx, cz)) else {
            return false;
        };
        let changed = chunk.set_light(lx, wy, lz, sky, block);
        if changed && let Some((sy, ly)) = y_to_section(wy) {
            if ly == 0 && sy > 0 {
                chunk.mark_section_dirty(sy - 1);
            }
            if ly == SECTION_SIZE - 1 && sy + 1 < SECTIONS_PER_CHUNK {
                chunk.mark_section_dirty(sy + 1);
            }
            self.mark_neighbor_borders_dirty(cx, cz, lx, sy, lz);
        }
        changed
    }

    #[inline]
    pub fn get_biome(&self, wx: i32, wz: i32) -> BiomeId {
        let (cx, cz) = world_to_chunk(wx, wz);
        let (lx, lz) = world_to_local_xz(wx, wz);
        self.chunks
            .get(&(cx, cz))
            .map_or(BiomeId::Plains, |c| c.get_biome(lx, lz))
    }

    pub fn insert_chunk(&mut self, column: ChunkColumn) {
        let (cx, cz) = column.pos;
        self.chunks.insert((cx, cz), column);
        // Al cargar un chunk, marcamos los vecinos adyacentes para actualizar AO/caras de borde.
        for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            if let Some(neighbor) = self.chunks.get_mut(&(cx + dx, cz + dz)) {
                neighbor.mark_all_non_empty_dirty();
            }
        }
    }

    pub fn mark_neighbor_borders_dirty(&mut self, cx: i32, cz: i32, lx: usize, sy: usize, lz: usize) {
        if lx == 0
            && let Some(c) = self.chunks.get_mut(&(cx - 1, cz))
        {
            c.mark_section_dirty(sy);
        }
        if lx == CHUNK_SIZE - 1
            && let Some(c) = self.chunks.get_mut(&(cx + 1, cz))
        {
            c.mark_section_dirty(sy);
        }
        if lz == 0
            && let Some(c) = self.chunks.get_mut(&(cx, cz - 1))
        {
            c.mark_section_dirty(sy);
        }
        if lz == CHUNK_SIZE - 1
            && let Some(c) = self.chunks.get_mut(&(cx, cz + 1))
        {
            c.mark_section_dirty(sy);
        }
    }
}
