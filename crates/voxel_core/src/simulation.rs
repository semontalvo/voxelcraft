//! Simulación por ticks (20 TPS) para gravedad (arena/grava), flujo de agua,
//! flujo de lava (más lento, alcance 3 en superficie) y reacciones agua + lava
//! (obsidiana, adoquín y piedra).

use std::collections::VecDeque;

use ahash::AHashSet;

use crate::block::BlockId;
use crate::chunk::VoxelWorldData;
use crate::lighting::update_light_at;
use crate::{MAX_Y, MIN_Y};

const NEIGHBORS: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

const HORIZ: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// Cola acotada de bloques pendientes de simulación física.
#[derive(Default)]
pub struct PendingUpdates {
    queue: VecDeque<[i32; 3]>,
    queued: AHashSet<[i32; 3]>,
    lava_queue: VecDeque<[i32; 3]>,
    lava_queued: AHashSet<[i32; 3]>,
    pub tick_counter: u64,
}

impl PendingUpdates {
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn push(&mut self, pos: [i32; 3]) {
        if (MIN_Y..=MAX_Y).contains(&pos[1]) && self.queued.insert(pos) {
            self.queue.push_back(pos);
        }
    }

    #[inline]
    pub fn push_lava(&mut self, pos: [i32; 3]) {
        if (MIN_Y..=MAX_Y).contains(&pos[1]) && self.lava_queued.insert(pos) {
            self.lava_queue.push_back(pos);
        }
    }

    pub fn push_with_neighbors(&mut self, pos: [i32; 3]) {
        self.push(pos);
        for d in NEIGHBORS {
            self.push([pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]]);
        }
    }

    pub fn pop(&mut self) -> Option<[i32; 3]> {
        let p = self.queue.pop_front()?;
        self.queued.remove(&p);
        Some(p)
    }

    pub fn pop_lava(&mut self) -> Option<[i32; 3]> {
        let p = self.lava_queue.pop_front()?;
        self.lava_queued.remove(&p);
        Some(p)
    }

    pub fn len(&self) -> usize {
        self.queue.len() + self.lava_queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty() && self.lava_queue.is_empty()
    }
}

pub fn replace_block_and_light(
    world: &mut VoxelWorldData,
    pos: [i32; 3],
    new_block: BlockId,
) {
    let [x, y, z] = pos;
    let old = world.set_block(x, y, z, new_block);
    if old != new_block {
        update_light_at(world, x, y, z, old, new_block);
    }
}

/// Avanza la simulación hasta `max_updates` bloques en este tick.
/// Devuelve la cantidad de actualizaciones procesadas.
pub fn tick_world_simulation(
    world: &mut VoxelWorldData,
    pending: &mut PendingUpdates,
    max_updates: usize,
) -> usize {
    pending.tick_counter = pending.tick_counter.wrapping_add(1);
    let lava_tick = pending.tick_counter.is_multiple_of(4);
    let mut processed = 0;

    while processed < max_updates {
        let Some([x, y, z]) = pending.pop() else {
            break;
        };
        let (cx, cz) = crate::world_to_chunk(x, z);
        if world.get_chunk(cx, cz).is_none() {
            continue;
        }
        processed += 1;

        let block = world.get_block(x, y, z);
        let def = block.def();

        // 1. Gravedad (arena y grava)
        if def.has_gravity && y > MIN_Y {
            let below = world.get_block(x, y - 1, z);
            if below.is_air() || below.def().is_fluid {
                replace_block_and_light(world, [x, y, z], BlockId::AIR);
                replace_block_and_light(world, [x, y - 1, z], block);
                pending.push_with_neighbors([x, y, z]);
                pending.push_with_neighbors([x, y - 1, z]);
                continue;
            }
        }

        // 2. Flujo de agua y reacción agua + lava
        if block == BlockId::WATER {
            let level = world.get_fluid_level(x, y, z);
            if level == 0 {
                continue;
            }

            // Reacción inmediata al tocar lava en cualquier dirección vecina.
            let mut reacted = false;
            for d in NEIGHBORS {
                let np = [x + d[0], y + d[1], z + d[2]];
                if world.get_block(np[0], np[1], np[2]) == BlockId::LAVA {
                    let ll = world.get_fluid_level(np[0], np[1], np[2]);
                    let formed = if ll == 7 {
                        BlockId::OBSIDIAN
                    } else {
                        BlockId::COBBLESTONE
                    };
                    replace_block_and_light(world, np, formed);
                    pending.push_with_neighbors(np);
                    reacted = true;
                }
            }
            if reacted && world.get_block(x, y, z) != BlockId::WATER {
                continue;
            }

            // Prioridad: caer hacia abajo
            if y > MIN_Y {
                let below = world.get_block(x, y - 1, z);
                if below == BlockId::LAVA {
                    let ll = world.get_fluid_level(x, y - 1, z);
                    let formed = if ll == 7 {
                        BlockId::OBSIDIAN
                    } else {
                        BlockId::COBBLESTONE
                    };
                    replace_block_and_light(world, [x, y - 1, z], formed);
                    pending.push_with_neighbors([x, y - 1, z]);
                    continue;
                }
                if below.is_air() || (below.def().is_replaceable && below != BlockId::WATER) {
                    replace_block_and_light(world, [x, y - 1, z], BlockId::WATER);
                    world.set_fluid_level(x, y - 1, z, 8);
                    pending.push([x, y - 1, z]);
                    continue;
                }
            }

            // Flujo horizontal (alcance 7 desde fuente 7)
            let spread_level = if level == 8 { 6 } else { level.saturating_sub(1) };
            if spread_level == 0 {
                continue;
            }

            for (dx, dz) in HORIZ {
                let (nx, nz) = (x + dx, z + dz);
                let (ncx, ncz) = crate::world_to_chunk(nx, nz);
                if world.get_chunk(ncx, ncz).is_none() {
                    continue;
                }
                let nb = world.get_block(nx, y, nz);
                if nb == BlockId::LAVA {
                    let ll = world.get_fluid_level(nx, y, nz);
                    let formed = if ll == 7 {
                        BlockId::OBSIDIAN
                    } else {
                        BlockId::COBBLESTONE
                    };
                    replace_block_and_light(world, [nx, y, nz], formed);
                    pending.push_with_neighbors([nx, y, nz]);
                } else if nb.is_air() || (nb.def().is_replaceable && nb != BlockId::WATER) {
                    replace_block_and_light(world, [nx, y, nz], BlockId::WATER);
                    world.set_fluid_level(nx, y, nz, spread_level);
                    pending.push([nx, y, nz]);
                } else if nb == BlockId::WATER {
                    let nl = world.get_fluid_level(nx, y, nz);
                    if nl != 7 && nl != 8 && nl < spread_level {
                        world.set_fluid_level(nx, y, nz, spread_level);
                        pending.push([nx, y, nz]);
                    }
                }
            }
            continue;
        }

        // 3. Lava en cola normal: reenvía a la cola lenta de lava (si es tick de lava, se procesa ahora mismo abajo).
        if block == BlockId::LAVA {
            pending.push_lava([x, y, z]);
        }
    }

    // Procesa la cola lenta de lava cada 4 ticks (alcance horizontal 3: 7 -> 5 -> 3 -> 1).
    if lava_tick {
        while processed < max_updates {
            let Some([x, y, z]) = pending.pop_lava() else {
                break;
            };
            let (cx, cz) = crate::world_to_chunk(x, z);
            if world.get_chunk(cx, cz).is_none() {
                continue;
            }
            let block = world.get_block(x, y, z);
            if block != BlockId::LAVA {
                continue;
            }
            processed += 1;

            let level = world.get_fluid_level(x, y, z);
            if level == 0 {
                continue;
            }

            // Lava cayendo hacia abajo
            if y > MIN_Y {
                let below = world.get_block(x, y - 1, z);
                if below == BlockId::WATER {
                    // Lava que cae sobre agua forma piedra lisa.
                    replace_block_and_light(world, [x, y - 1, z], BlockId::STONE);
                    pending.push_with_neighbors([x, y - 1, z]);
                    continue;
                }
                if below.is_air() || (below.def().is_replaceable && below != BlockId::LAVA) {
                    replace_block_and_light(world, [x, y - 1, z], BlockId::LAVA);
                    world.set_fluid_level(x, y - 1, z, 8);
                    pending.push_lava([x, y - 1, z]);
                    continue;
                }
            }

            // Lava horizontal: decremento de 2 por bloque (alcance máx 3 en Overworld).
            let spread_level = if level == 8 { 5 } else { level.saturating_sub(2) };
            if spread_level == 0 {
                continue;
            }

            for (dx, dz) in HORIZ {
                let (nx, nz) = (x + dx, z + dz);
                let (ncx, ncz) = crate::world_to_chunk(nx, nz);
                if world.get_chunk(ncx, ncz).is_none() {
                    continue;
                }
                let nb = world.get_block(nx, y, nz);
                if nb == BlockId::WATER {
                    replace_block_and_light(world, [nx, y, nz], BlockId::COBBLESTONE);
                    pending.push_with_neighbors([nx, y, nz]);
                } else if nb.is_air() || (nb.def().is_replaceable && nb != BlockId::LAVA) {
                    replace_block_and_light(world, [nx, y, nz], BlockId::LAVA);
                    world.set_fluid_level(nx, y, nz, spread_level);
                    pending.push_lava([nx, y, nz]);
                } else if nb == BlockId::LAVA {
                    let nl = world.get_fluid_level(nx, y, nz);
                    if nl != 7 && nl != 8 && nl < spread_level {
                        world.set_fluid_level(nx, y, nz, spread_level);
                        pending.push_lava([nx, y, nz]);
                    }
                }
            }
        }
    }

    processed
}

#[inline]
fn rhash(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

fn has_nearby_water(world: &VoxelWorldData, x: i32, y: i32, z: i32) -> bool {
    for dz in -4..=4 {
        for dx in -4..=4 {
            for dy in 0..=1 {
                if world.get_block(x + dx, y + dy, z + dz) == BlockId::WATER {
                    return true;
                }
            }
        }
    }
    false
}

fn grow_small_oak(world: &mut VoxelWorldData, x: i32, y: i32, z: i32, seed: u64) -> bool {
    let h = 4 + (rhash(seed) % 2) as i32;
    for dy in 1..=h {
        let b = world.get_block(x, y + dy, z);
        if !b.is_air() && !b.def().is_replaceable {
            return false;
        }
    }
    for dy in 0..h {
        replace_block_and_light(world, [x, y + dy, z], BlockId::OAK_LOG);
    }
    for dy in -1i32..=2 {
        let r: i32 = if dy >= 1 { 1 } else { 2 };
        for dz in -r..=r {
            for dx in -r..=r {
                if dx.abs() == r && dz.abs() == r && dy >= 1 {
                    continue;
                }
                let p = [x + dx, y + h - 1 + dy, z + dz];
                if world.get_block(p[0], p[1], p[2]).is_air() {
                    replace_block_and_light(world, p, BlockId::OAK_LEAVES);
                }
            }
        }
    }
    true
}

/// Aplica polvo de hueso sobre un bloque (cultivos, brote de roble o césped).
pub fn apply_bone_meal(world: &mut VoxelWorldData, pos: [i32; 3], seed: u64) -> bool {
    let [x, y, z] = pos;
    match world.get_block(x, y, z) {
        BlockId::WHEAT_0 => {
            replace_block_and_light(world, pos, BlockId::WHEAT_1);
            true
        }
        BlockId::WHEAT_1 => {
            replace_block_and_light(world, pos, BlockId::WHEAT_2);
            true
        }
        BlockId::CARROT_0 => {
            replace_block_and_light(world, pos, BlockId::CARROT_1);
            true
        }
        BlockId::OAK_SAPLING => grow_small_oak(world, x, y, z, seed),
        BlockId::GRASS_BLOCK if world.get_block(x, y + 1, z).is_air() => {
            let plant = match rhash(seed) % 5 {
                0 => BlockId::POPPY,
                1 => BlockId::DANDELION,
                _ => BlockId::TALL_GRASS,
            };
            replace_block_and_light(world, [x, y + 1, z], plant);
            true
        }
        _ => false,
    }
}

/// Ejecuta ~24 ticks aleatorios en un chunk (hidratación de cultivo, crecimiento,
/// propagación de césped y brotes de roble). Devuelve las posiciones modificadas.
pub fn random_tick_chunk_blocks(
    world: &mut VoxelWorldData,
    cx: i32,
    cz: i32,
    rng_seed: u64,
) -> Vec<[i32; 3]> {
    let mut changed = Vec::new();
    let Some(chunk) = world.get_chunk(cx, cz) else {
        return changed;
    };
    let active_sections: Vec<usize> = chunk
        .sections
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.is_empty())
        .map(|(i, _)| i)
        .collect();
    if active_sections.is_empty() {
        return changed;
    }
    let base_wx = cx * crate::CHUNK_SIZE as i32;
    let base_wz = cz * crate::CHUNK_SIZE as i32;

    for i in 0..24u64 {
        let h = rhash(rng_seed.wrapping_add(i.wrapping_mul(0x9E37_79B9)));
        let sy = active_sections[(h as usize) % active_sections.len()];
        let lx = ((h >> 8) & 15) as i32;
        let ly = ((h >> 12) & 15) as i32;
        let lz = ((h >> 16) & 15) as i32;
        let wx = base_wx + lx;
        let wy = crate::section_to_world_y(sy, ly as usize);
        let wz = base_wz + lz;
        let b = world.get_block(wx, wy, wz);
        match b {
            BlockId::FARMLAND | BlockId::FARMLAND_WET => {
                let wet = has_nearby_water(world, wx, wy, wz);
                let above = world.get_block(wx, wy + 1, wz);
                let has_crop = matches!(
                    above,
                    BlockId::WHEAT_0
                        | BlockId::WHEAT_1
                        | BlockId::WHEAT_2
                        | BlockId::CARROT_0
                        | BlockId::CARROT_1
                );
                if wet && b == BlockId::FARMLAND {
                    replace_block_and_light(world, [wx, wy, wz], BlockId::FARMLAND_WET);
                    changed.push([wx, wy, wz]);
                } else if !wet && b == BlockId::FARMLAND_WET {
                    replace_block_and_light(world, [wx, wy, wz], BlockId::FARMLAND);
                    changed.push([wx, wy, wz]);
                } else if !wet && !has_crop && (h >> 24) % 4 == 0 {
                    replace_block_and_light(world, [wx, wy, wz], BlockId::DIRT);
                    changed.push([wx, wy, wz]);
                }
            }
            BlockId::WHEAT_0 | BlockId::WHEAT_1 | BlockId::CARROT_0 => {
                let below = world.get_block(wx, wy - 1, wz);
                let (sky, blk) = world.get_light(wx, wy, wz);
                let chance_ok = below == BlockId::FARMLAND_WET || (h >> 28) % 3 == 0;
                if chance_ok && sky.max(blk) >= 9 {
                    let next = match b {
                        BlockId::WHEAT_0 => BlockId::WHEAT_1,
                        BlockId::WHEAT_1 => BlockId::WHEAT_2,
                        _ => BlockId::CARROT_1,
                    };
                    replace_block_and_light(world, [wx, wy, wz], next);
                    changed.push([wx, wy, wz]);
                }
            }
            BlockId::DIRT if world.get_block(wx, wy + 1, wz).is_air() => {
                let adj_grass = HORIZ.iter().any(|(dx, dz)| {
                    (-1..=1).any(|dy| world.get_block(wx + dx, wy + dy, wz + dz) == BlockId::GRASS_BLOCK)
                });
                if adj_grass && (h >> 28) % 2 == 0 {
                    replace_block_and_light(world, [wx, wy, wz], BlockId::GRASS_BLOCK);
                    changed.push([wx, wy, wz]);
                }
            }
            BlockId::OAK_SAPLING => {
                let (sky, blk) = world.get_light(wx, wy, wz);
                if sky.max(blk) >= 9 && (h >> 24) % 4 == 0 && grow_small_oak(world, wx, wy, wz, h) {
                    changed.push([wx, wy, wz]);
                }
            }
            _ => {}
        }
    }
    changed
}
