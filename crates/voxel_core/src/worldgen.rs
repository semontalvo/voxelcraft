//! Generador procedural determinista de terreno, biomas, cuevas, menas y árboles.

use noise::{NoiseFn, Perlin};

use crate::block::BlockId;
use crate::chunk::{BiomeId, ChunkColumn};
use crate::{CHUNK_SIZE, MIN_Y, SEA_LEVEL};

/// Generador determinista y seguro entre hilos (`Send + Sync`).
pub struct WorldGenerator {
    pub seed: u64,
    continental: Perlin,
    erosion: Perlin,
    peaks: Perlin,
    temperature: Perlin,
    humidity: Perlin,
    river: Perlin,
    detail: Perlin,
    cave_a: Perlin,
    cave_b: Perlin,
    cave_cheese: Perlin,
}

impl WorldGenerator {
    pub fn new(seed: u64) -> Self {
        let s = |offset: u64| -> u32 {
            let mut x = seed.wrapping_add(offset.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            (x ^ (x >> 31)) as u32
        };
        Self {
            seed,
            continental: Perlin::new(s(1)),
            erosion: Perlin::new(s(2)),
            peaks: Perlin::new(s(3)),
            temperature: Perlin::new(s(4)),
            humidity: Perlin::new(s(5)),
            river: Perlin::new(s(6)),
            detail: Perlin::new(s(7)),
            cave_a: Perlin::new(s(8)),
            cave_b: Perlin::new(s(9)),
            cave_cheese: Perlin::new(s(10)),
        }
    }

    #[inline]
    fn fbm2(noise: &Perlin, x: f64, z: f64, octaves: u32, freq: f64, lac: f64, gain: f64) -> f64 {
        let mut sum = 0.0;
        let mut amp = 1.0;
        let mut norm = 0.0;
        let mut f = freq;
        for _ in 0..octaves {
            sum += noise.get([x * f, z * f]) * amp;
            norm += amp;
            amp *= gain;
            f *= lac;
        }
        sum / norm
    }

    #[inline]
    fn hash3(seed: u64, x: i32, y: i32, z: i32) -> u64 {
        let mut h = seed
            ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (y as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
            ^ (z as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
        h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^ (h >> 31)
    }

    /// Calcula el bioma y la altura base de superficie para `(wx, wz)`.
    pub fn sample_column(&self, wx: i32, wz: i32) -> (BiomeId, i32) {
        let x = wx as f64;
        let z = wz as f64;

        let cont = Self::fbm2(&self.continental, x, z, 4, 0.0028, 2.0, 0.5);
        let ero = Self::fbm2(&self.erosion, x, z, 3, 0.0045, 2.0, 0.5);
        let pv = Self::fbm2(&self.peaks, x, z, 4, 0.0085, 2.0, 0.5);
        let temp = Self::fbm2(&self.temperature, x, z, 3, 0.0022, 2.0, 0.5);
        let hum = Self::fbm2(&self.humidity, x, z, 3, 0.0024, 2.0, 0.5);
        let riv = self.river.get([x * 0.0035, z * 0.0035]).abs();
        let fine = Self::fbm2(&self.detail, x, z, 2, 0.032, 2.0, 0.45);

        // Curva continental: océanos (< -0.28), costa/llanuras, colinas y picos alpinos.
        let base_height = if cont < -0.28 {
            42.0 + (cont + 1.0) / 0.72 * 18.0
        } else if cont < 0.15 {
            64.0 + (cont + 0.28) / 0.43 * 12.0 + pv * (10.0 - ero * 5.0)
        } else {
            76.0 + (cont - 0.15) * 38.0 + pv.abs() * (34.0 - ero * 16.0).max(6.0)
        };

        let mut height = (base_height + fine * 3.5).round() as i32;

        let biome = if cont < -0.32 {
            BiomeId::Ocean
        } else if riv < 0.038 && cont > -0.20 && height < 92 {
            let river_depth = (1.0 - riv / 0.038) * 9.0;
            height = height.min(SEA_LEVEL - 2 - river_depth.round() as i32 + 4);
            BiomeId::River
        } else if height >= 106 || (temp < -0.28 && height >= 84) {
            BiomeId::SnowyMountains
        } else if temp > 0.30 && hum < 0.05 {
            BiomeId::Desert
        } else if temp < -0.22 {
            BiomeId::Taiga
        } else if hum > 0.22 {
            if temp > 0.05 {
                BiomeId::BirchForest
            } else {
                BiomeId::Forest
            }
        } else {
            BiomeId::Plains
        };

        height = height.clamp(MIN_Y + 20, 165);
        (biome, height)
    }

    #[inline]
    fn is_cave(&self, wx: i32, wy: i32, wz: i32, surface_y: i32) -> bool {
        if wy <= MIN_Y + 4 || wy >= surface_y - 3 {
            return false;
        }
        let x = wx as f64;
        let y = wy as f64;
        let z = wz as f64;

        // Cuevas tipo "queso" (cavernas amplias).
        let cheese = self.cave_cheese.get([x * 0.022, y * 0.030, z * 0.022]);
        if cheese > 0.56 {
            return true;
        }

        // Cuevas de túnel ("spaghetti"): intersección de dos campos Perlin cercanos a 0.
        let a = self.cave_a.get([x * 0.038, y * 0.048, z * 0.038]);
        let b = self.cave_b.get([x * 0.038, y * 0.048, z * 0.038]);
        a * a + b * b < 0.011
    }

    #[inline]
    fn pick_ore(&self, wx: i32, wy: i32, wz: i32, default_rock: BlockId) -> BlockId {
        let h = Self::hash3(self.seed.wrapping_add(77), wx >> 1, wy >> 1, wz >> 1);
        let fine = Self::hash3(self.seed.wrapping_add(133), wx, wy, wz);
        let cluster = (h & 0xFF) as u32;
        let roll = (fine & 0xFF) as u32;

        // Bandas de altura estilo Minecraft 1.18+
        if (-58..=-8).contains(&wy) && cluster < 6 && roll < 130 {
            return BlockId::DIAMOND_ORE;
        }
        if (-58..=15).contains(&wy) && cluster >= 6 && cluster < 18 && roll < 140 {
            return BlockId::REDSTONE_ORE;
        }
        if (-58..=32).contains(&wy) && cluster >= 18 && cluster < 29 && roll < 135 {
            return BlockId::GOLD_ORE;
        }
        if (-24..=120).contains(&wy) && cluster >= 29 && cluster < 52 && roll < 155 {
            return BlockId::IRON_ORE;
        }
        if (0..=145).contains(&wy) && cluster >= 52 && cluster < 82 && roll < 165 {
            return BlockId::COAL_ORE;
        }
        if (-40..=55).contains(&wy) && cluster >= 82 && cluster < 92 && roll < 140 {
            return BlockId::GRAVEL;
        }
        default_rock
    }

    /// Genera una columna completa `16×384×16` con terreno, cuevas, menas, agua, árboles y luz inicial.
    pub fn generate_chunk(&self, cx: i32, cz: i32) -> ChunkColumn {
        let mut col = ChunkColumn::new(cx, cz);
        let base_wx = cx * CHUNK_SIZE as i32;
        let base_wz = cz * CHUNK_SIZE as i32;

        let mut surface_heights = [[0i32; CHUNK_SIZE]; CHUNK_SIZE];
        let mut biomes = [[BiomeId::Plains; CHUNK_SIZE]; CHUNK_SIZE];

        for lz in 0..CHUNK_SIZE {
            for lx in 0..CHUNK_SIZE {
                let wx = base_wx + lx as i32;
                let wz = base_wz + lz as i32;
                let (biome, sy) = self.sample_column(wx, wz);
                surface_heights[lz][lx] = sy;
                biomes[lz][lx] = biome;
                col.set_biome(lx, lz, biome);

                let top_fill = sy.max(SEA_LEVEL);
                for wy in MIN_Y..=top_fill {
                    // Capa de roca madre (bedrock) con transición irregular en Y = -64..-60
                    if wy == MIN_Y {
                        col.set_block(lx, wy, lz, BlockId::BEDROCK);
                        continue;
                    }
                    if wy <= MIN_Y + 4 {
                        let bh = Self::hash3(self.seed, wx, wy, wz) % 5;
                        if (wy - MIN_Y) as u64 <= bh {
                            col.set_block(lx, wy, lz, BlockId::BEDROCK);
                            continue;
                        }
                    }

                    // Sobre la superficie: llena con agua hasta nivel del mar.
                    if wy > sy {
                        if wy <= SEA_LEVEL {
                            col.set_block(lx, wy, lz, BlockId::WATER);
                        }
                        continue;
                    }

                    // Cuevas subterráneas (inundadas de lava debajo de Y = -52)
                    if self.is_cave(wx, wy, wz, sy) {
                        if wy <= -52 {
                            col.set_block(lx, wy, lz, BlockId::LAVA);
                        }
                        continue;
                    }

                    let depth = sy - wy;
                    let block = if depth == 0 {
                        if wy < SEA_LEVEL - 1 {
                            if (wx + wz).rem_euclid(7) == 0 && biome == BiomeId::River {
                                BlockId::CLAY
                            } else if biome == BiomeId::Ocean {
                                BlockId::GRAVEL
                            } else {
                                BlockId::SAND
                            }
                        } else if wy <= SEA_LEVEL + 2 && biome != BiomeId::SnowyMountains {
                            BlockId::SAND
                        } else {
                            match biome {
                                BiomeId::Desert => BlockId::SAND,
                                BiomeId::SnowyMountains => {
                                    if wy >= 96 {
                                        BlockId::SNOW_BLOCK
                                    } else {
                                        BlockId::GRASS_BLOCK
                                    }
                                }
                                _ => BlockId::GRASS_BLOCK,
                            }
                        }
                    } else if depth <= 3 {
                        match biome {
                            BiomeId::Desert => BlockId::SAND,
                            _ if wy <= SEA_LEVEL + 1 => BlockId::SAND,
                            BiomeId::SnowyMountains if wy >= 102 => BlockId::SNOW_BLOCK,
                            _ => BlockId::DIRT,
                        }
                    } else {
                        // Transición de piedra a pizarra profunda entre Y = 0..8
                        let ds_roll = (Self::hash3(self.seed.wrapping_add(5), wx, wy, wz) & 7) as i32;
                        let rock = if wy < ds_roll {
                            BlockId::DEEPSLATE
                        } else {
                            BlockId::STONE
                        };
                        self.pick_ore(wx, wy, wz, rock)
                    };

                    col.set_block(lx, wy, lz, block);
                }

                // Hielo superficial en montañas muy frías sobre agua
                if biome == BiomeId::Taiga && sy < SEA_LEVEL - 1 && (wx ^ wz) & 3 == 0 {
                    col.set_block(lx, SEA_LEVEL, lz, BlockId::ICE);
                }
            }
        }

        // Decoración superficial: árboles en margen seguro (2..14) para no cortar copas.
        for lz in 2..(CHUNK_SIZE - 2) {
            for lx in 2..(CHUNK_SIZE - 2) {
                let wx = base_wx + lx as i32;
                let wz = base_wz + lz as i32;
                let sy = surface_heights[lz][lx];
                let biome = biomes[lz][lx];
                if sy <= SEA_LEVEL + 1 {
                    continue;
                }
                let surface_block = col.get_block(lx, sy, lz);
                let h = Self::hash3(self.seed.wrapping_add(999), wx, sy, wz);

                if biome == BiomeId::Desert {
                    if surface_block == BlockId::SAND && h.is_multiple_of(110) {
                        let cactus_h = 2 + (h % 2) as i32;
                        for dy in 1..=cactus_h {
                            col.set_block(lx, sy + dy, lz, BlockId::CACTUS);
                        }
                    } else if surface_block == BlockId::SAND && h.is_multiple_of(67) {
                        col.set_block(lx, sy + 1, lz, BlockId::DEAD_BUSH);
                    }
                    continue;
                }

                if surface_block != BlockId::GRASS_BLOCK {
                    continue;
                }

                let tree_chance = match biome {
                    BiomeId::Forest => 24,
                    BiomeId::BirchForest => 26,
                    BiomeId::Taiga => 30,
                    BiomeId::Plains => 140,
                    BiomeId::SnowyMountains => 160,
                    _ => 0,
                };

                if tree_chance > 0 && h.is_multiple_of(tree_chance) {
                    // Evita troncos demasiado juntos
                    let near_tree = (-2i32..=2).any(|dx| {
                        (-2i32..=2).any(|dz| {
                            if dx == 0 && dz == 0 {
                                return false;
                            }
                            let nx = lx as i32 + dx;
                            let nz = lz as i32 + dz;
                            if (0..CHUNK_SIZE as i32).contains(&nx)
                                && (0..CHUNK_SIZE as i32).contains(&nz)
                            {
                                let b = col.get_block(nx as usize, sy + 1, nz as usize);
                                matches!(
                                    b,
                                    BlockId::OAK_LOG | BlockId::BIRCH_LOG | BlockId::SPRUCE_LOG
                                )
                            } else {
                                false
                            }
                        })
                    });
                    if !near_tree {
                        match biome {
                            BiomeId::BirchForest => Self::place_birch_tree(&mut col, lx, sy + 1, lz, h),
                            BiomeId::Taiga | BiomeId::SnowyMountains => {
                                Self::place_spruce_tree(&mut col, lx, sy + 1, lz, h)
                            }
                            _ => Self::place_oak_tree(&mut col, lx, sy + 1, lz, h),
                        }
                        continue;
                    }
                }

                // Vegetación menor
                if h.is_multiple_of(9) {
                    col.set_block(lx, sy + 1, lz, BlockId::TALL_GRASS);
                } else if h.is_multiple_of(53) {
                    col.set_block(lx, sy + 1, lz, BlockId::POPPY);
                } else if h.is_multiple_of(59) {
                    col.set_block(lx, sy + 1, lz, BlockId::DANDELION);
                }
            }
        }

        // Flores / hierba extra en los bordes 0..2 y 14..16
        for lz in 0..CHUNK_SIZE {
            for lx in 0..CHUNK_SIZE {
                if (2..(CHUNK_SIZE - 2)).contains(&lx) && (2..(CHUNK_SIZE - 2)).contains(&lz) {
                    continue;
                }
                let sy = surface_heights[lz][lx];
                if sy <= SEA_LEVEL + 1 || col.get_block(lx, sy, lz) != BlockId::GRASS_BLOCK {
                    continue;
                }
                let h = Self::hash3(self.seed.wrapping_add(444), base_wx + lx as i32, sy, base_wz + lz as i32);
                if h.is_multiple_of(11) {
                    col.set_block(lx, sy + 1, lz, BlockId::TALL_GRASS);
                }
            }
        }

        col.recompute_heightmap_and_skylight();
        col.mark_all_non_empty_dirty();
        col.modified = false;
        col
    }

    fn place_oak_tree(col: &mut ChunkColumn, lx: usize, base_y: i32, lz: usize, hash: u64) {
        let height = 4 + (hash % 3) as i32;
        for dy in 0..height {
            col.set_block(lx, base_y + dy, lz, BlockId::OAK_LOG);
        }
        let top = base_y + height;
        for dy in -2i32..=1 {
            let radius: i32 = if dy >= 0 { 1 } else { 2 };
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs() == radius && dz.abs() == radius && dy >= 0 {
                        continue;
                    }
                    let nx = lx as i32 + dx;
                    let nz = lz as i32 + dz;
                    if (0..CHUNK_SIZE as i32).contains(&nx) && (0..CHUNK_SIZE as i32).contains(&nz) {
                        let wy = top + dy;
                        if col.get_block(nx as usize, wy, nz as usize).is_air() {
                            col.set_block(nx as usize, wy, nz as usize, BlockId::OAK_LEAVES);
                        }
                    }
                }
            }
        }
    }

    fn place_birch_tree(col: &mut ChunkColumn, lx: usize, base_y: i32, lz: usize, hash: u64) {
        let height = 5 + (hash % 3) as i32;
        for dy in 0..height {
            col.set_block(lx, base_y + dy, lz, BlockId::BIRCH_LOG);
        }
        let top = base_y + height;
        for dy in -2i32..=1 {
            let radius: i32 = if dy == 1 { 1 } else { 2 };
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs() == 2 && dz.abs() == 2 && dy >= -1 && (hash & 1 == 0) {
                        continue;
                    }
                    let nx = lx as i32 + dx;
                    let nz = lz as i32 + dz;
                    if (0..CHUNK_SIZE as i32).contains(&nx) && (0..CHUNK_SIZE as i32).contains(&nz) {
                        let wy = top + dy;
                        if col.get_block(nx as usize, wy, nz as usize).is_air() {
                            col.set_block(nx as usize, wy, nz as usize, BlockId::BIRCH_LEAVES);
                        }
                    }
                }
            }
        }
    }

    fn place_spruce_tree(col: &mut ChunkColumn, lx: usize, base_y: i32, lz: usize, hash: u64) {
        let height = 6 + (hash % 3) as i32;
        for dy in 0..height {
            col.set_block(lx, base_y + dy, lz, BlockId::SPRUCE_LOG);
        }
        for layer in 2..=height + 1 {
            let wy = base_y + layer;
            let radius: i32 = if layer >= height {
                0
            } else if (layer % 2) == 0 {
                2
            } else {
                1
            };
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs() == radius && dz.abs() == radius && radius > 0 {
                        continue;
                    }
                    let nx = lx as i32 + dx;
                    let nz = lz as i32 + dz;
                    if (0..CHUNK_SIZE as i32).contains(&nx) && (0..CHUNK_SIZE as i32).contains(&nz)
                        && col.get_block(nx as usize, wy, nz as usize).is_air()
                    {
                        col.set_block(nx as usize, wy, nz as usize, BlockId::SPRUCE_LEAVES);
                    }
                }
            }
        }
    }
}
