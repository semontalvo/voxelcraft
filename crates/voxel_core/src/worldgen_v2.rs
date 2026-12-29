//! Estructuras deterministas añadidas en v2.0.0: aldeas en superficie y mazmorras subterráneas.

use crate::{CHUNK_SIZE, SEA_LEVEL};
use crate::block::BlockId;
use crate::chunk::ChunkColumn;
use crate::worldgen::WorldGenerator;

#[inline]
fn s_hash(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

/// Centro determinista de una aldea dentro de una celda de `256×256` bloques.
/// La celda `(0, 0)` siempre contiene una aldea inicial cerca de `(96, 64)`.
pub fn village_center_in_cell(seed: u64, gx: i32, gz: i32) -> [i32; 2] {
    if gx == 0 && gz == 0 {
        return [96, 64];
    }
    let h = s_hash(
        seed ^ (gx as u64).wrapping_mul(0x9E37_79B9) ^ (gz as u64).wrapping_mul(0x85EB_CA6B),
    );
    let ox = 48 + (h % 160) as i32;
    let oz = 48 + ((h >> 16) % 160) as i32;
    [gx * 256 + ox, gz * 256 + oz]
}

/// Centro determinista de una mazmorra subterránea dentro de una celda de `128×128` bloques.
pub fn dungeon_center_in_cell(seed: u64, gx: i32, gz: i32) -> [i32; 3] {
    let h = s_hash(
        seed.wrapping_add(0xD00D)
            ^ (gx as u64).wrapping_mul(0xC2B2_AE35)
            ^ (gz as u64).wrapping_mul(0x27D4_EB2F),
    );
    let ox = 24 + (h % 80) as i32;
    let oz = 24 + ((h >> 16) % 80) as i32;
    let y = 22 + ((h >> 32) % 17) as i32; // Y = 22..=38
    [gx * 128 + ox, y, gz * 128 + oz]
}

/// Devuelve la aldea más cercana a `(wx, wz)` con su altura de superficie estimada.
pub fn nearest_village_center(seed: u64, wx: i32, wz: i32) -> [i32; 3] {
    let wgen = WorldGenerator::new(seed);
    let cgx = wx.div_euclid(256);
    let cgz = wz.div_euclid(256);
    let mut best = [96, 68, 64];
    let mut best_d2 = i64::MAX;
    for dz in -1..=1 {
        for dx in -1..=1 {
            let [vx, vz] = village_center_in_cell(seed, cgx + dx, cgz + dz);
            let d2 = ((vx - wx) as i64).pow(2) + ((vz - wz) as i64).pow(2);
            if d2 < best_d2 {
                best_d2 = d2;
                let vy = wgen.sample_column(vx, vz).1.max(SEA_LEVEL + 2);
                best = [vx, vy + 1, vz];
            }
        }
    }
    best
}

/// Devuelve la mazmorra subterránea más cercana a `(wx, wz)`.
pub fn nearest_dungeon_center(seed: u64, wx: i32, wz: i32) -> [i32; 3] {
    let cgx = wx.div_euclid(128);
    let cgz = wz.div_euclid(128);
    let mut best = dungeon_center_in_cell(seed, cgx, cgz);
    let mut best_d2 = i64::MAX;
    for dz in -1..=1 {
        for dx in -1..=1 {
            let c = dungeon_center_in_cell(seed, cgx + dx, cgz + dz);
            let d2 = ((c[0] - wx) as i64).pow(2) + ((c[2] - wz) as i64).pow(2);
            if d2 < best_d2 {
                best_d2 = d2;
                best = c;
            }
        }
    }
    best
}

#[inline]
fn try_set(col: &mut ChunkColumn, base_wx: i32, base_wz: i32, wx: i32, wy: i32, wz: i32, b: BlockId) {
    let lx = wx - base_wx;
    let lz = wz - base_wz;
    if (0..CHUNK_SIZE as i32).contains(&lx) && (0..CHUNK_SIZE as i32).contains(&lz) {
        col.set_block(lx as usize, wy, lz as usize, b);
    }
}

fn stamp_cottage(
    col: &mut ChunkColumn,
    base_wx: i32,
    base_wz: i32,
    cx: i32,
    fy: i32,
    cz: i32,
    with_loot: bool,
) {
    // Relleno de cimiento bajo la casa para que no flote en pendientes.
    for dz in -3..=3 {
        for dx in -3..=3 {
            for wy in (fy - 4)..fy {
                try_set(col, base_wx, base_wz, cx + dx, wy, cz + dz, BlockId::COBBLESTONE);
            }
            try_set(col, base_wx, base_wz, cx + dx, fy, cz + dz, BlockId::OAK_PLANKS);
        }
    }
    for dy in 1i32..=4 {
        for dz in -3i32..=3 {
            for dx in -3i32..=3 {
                let edge = dx.abs() == 3 || dz.abs() == 3;
                let corner = dx.abs() == 3 && dz.abs() == 3;
                let wy = fy + dy;
                if dy == 4 {
                    try_set(col, base_wx, base_wz, cx + dx, wy, cz + dz, BlockId::OAK_PLANKS);
                } else if edge {
                    let is_door = dz == 3 && dx == 0 && dy <= 2;
                    let is_window = dy == 2 && ((dx.abs() == 3 && dz == 0) || (dz == -3 && dx == 0));
                    let b = if is_door {
                        if dy == 1 { BlockId::OAK_DOOR_CLOSED } else { BlockId::AIR }
                    } else if is_window {
                        BlockId::GLASS
                    } else if corner {
                        BlockId::OAK_LOG
                    } else {
                        BlockId::OAK_PLANKS
                    };
                    try_set(col, base_wx, base_wz, cx + dx, wy, cz + dz, b);
                } else {
                    try_set(col, base_wx, base_wz, cx + dx, wy, cz + dz, BlockId::AIR);
                }
            }
        }
    }
    // Mobiliario interior
    try_set(col, base_wx, base_wz, cx - 2, fy + 1, cz - 2, BlockId::BED);
    try_set(col, base_wx, base_wz, cx + 2, fy + 1, cz - 2, BlockId::CRAFTING_TABLE);
    try_set(col, base_wx, base_wz, cx + 2, fy + 1, cz - 1, BlockId::BOOKSHELF);
    try_set(col, base_wx, base_wz, cx - 2, fy + 2, cz + 2, BlockId::TORCH);
    try_set(col, base_wx, base_wz, cx + 2, fy + 2, cz + 2, BlockId::TORCH);
    if with_loot {
        try_set(col, base_wx, base_wz, cx - 2, fy + 1, cz - 1, BlockId::CHEST);
    }
}

impl WorldGenerator {
    /// Esculpe una aldea completa (pozo, caminos, 3 casas con camas/cofres y huerto regado).
    pub(crate) fn place_village_if_intersects(
        &self,
        col: &mut ChunkColumn,
        base_wx: i32,
        base_wz: i32,
    ) {
        let cgx = (base_wx + 8).div_euclid(256);
        let cgz = (base_wz + 8).div_euclid(256);
        let [vx, vz] = village_center_in_cell(self.seed, cgx, cgz);
        if base_wx + 15 < vx - 18 || base_wx > vx + 18 || base_wz + 15 < vz - 18 || base_wz > vz + 18 {
            return;
        }
        let ground_y = self.sample_column(vx, vz).1.max(SEA_LEVEL + 2);

        // Caminos de grava en cruz y plaza central
        for dz in -14i32..=14 {
            for dx in -1i32..=1 {
                try_set(col, base_wx, base_wz, vx + dx, ground_y, vz + dz, BlockId::GRAVEL);
                for dy in 1i32..=4 {
                    try_set(col, base_wx, base_wz, vx + dx, ground_y + dy, vz + dz, BlockId::AIR);
                }
            }
        }
        for dx in -14i32..=14 {
            for dz in -1i32..=1 {
                try_set(col, base_wx, base_wz, vx + dx, ground_y, vz + dz, BlockId::GRAVEL);
                for dy in 1i32..=4 {
                    try_set(col, base_wx, base_wz, vx + dx, ground_y + dy, vz + dz, BlockId::AIR);
                }
            }
        }

        // Pozo de agua central (3×3)
        for dz in -2i32..=2 {
            for dx in -2i32..=2 {
                let border = dx.abs() == 2 || dz.abs() == 2;
                let b = if border { BlockId::COBBLESTONE } else { BlockId::WATER };
                try_set(col, base_wx, base_wz, vx + dx, ground_y, vz + dz, b);
                if border && dx.abs() == 2 && dz.abs() == 2 {
                    try_set(col, base_wx, base_wz, vx + dx, ground_y + 1, vz + dz, BlockId::TORCH);
                }
            }
        }

        // Tres casas alrededor de la plaza
        stamp_cottage(col, base_wx, base_wz, vx - 9, ground_y, vz - 9, true);
        stamp_cottage(col, base_wx, base_wz, vx + 9, ground_y, vz - 9, true);
        stamp_cottage(col, base_wx, base_wz, vx - 9, ground_y, vz + 9, false);

        // Huerto regado con trigo y zanahorias
        let fx = vx + 9;
        let fz = vz + 8;
        for dz in -3i32..=3 {
            for dx in -3i32..=3 {
                try_set(col, base_wx, base_wz, fx + dx, ground_y - 1, fz + dz, BlockId::DIRT);
                let border = dx.abs() == 3 || dz.abs() == 3;
                if border {
                    try_set(col, base_wx, base_wz, fx + dx, ground_y, fz + dz, BlockId::OAK_LOG);
                } else if dx == 0 {
                    try_set(col, base_wx, base_wz, fx + dx, ground_y, fz + dz, BlockId::WATER);
                } else {
                    try_set(col, base_wx, base_wz, fx + dx, ground_y, fz + dz, BlockId::FARMLAND_WET);
                    let crop = if dx < 0 {
                        if dz % 2 == 0 { BlockId::WHEAT_2 } else { BlockId::WHEAT_1 }
                    } else {
                        BlockId::CARROT_1
                    };
                    try_set(col, base_wx, base_wz, fx + dx, ground_y + 1, fz + dz, crop);
                }
            }
        }
    }

    /// Esculpe una mazmorra subterránea `7×5×7` con generador y cofres.
    pub(crate) fn place_dungeon_if_intersects(
        &self,
        col: &mut ChunkColumn,
        base_wx: i32,
        base_wz: i32,
    ) {
        let cgx = (base_wx + 8).div_euclid(128);
        let cgz = (base_wz + 8).div_euclid(128);
        let [dx0, dy0, dz0] = dungeon_center_in_cell(self.seed, cgx, cgz);
        if base_wx + 15 < dx0 - 4 || base_wx > dx0 + 4 || base_wz + 15 < dz0 - 4 || base_wz > dz0 + 4 {
            return;
        }
        for dy in -1i32..=4 {
            for dz in -3i32..=3 {
                for dx in -3i32..=3 {
                    let wall = dx.abs() == 3 || dz.abs() == 3 || dy == -1 || dy == 4;
                    let b = if wall {
                        if (dx + dy + dz).rem_euclid(2) == 0 {
                            BlockId::MOSSY_STONE_BRICKS
                        } else {
                            BlockId::COBBLESTONE
                        }
                    } else {
                        BlockId::AIR
                    };
                    try_set(col, base_wx, base_wz, dx0 + dx, dy0 + dy, dz0 + dz, b);
                }
            }
        }
        try_set(col, base_wx, base_wz, dx0, dy0, dz0, BlockId::MOB_SPAWNER);
        try_set(col, base_wx, base_wz, dx0 - 2, dy0, dz0 - 2, BlockId::CHEST);
        try_set(col, base_wx, base_wz, dx0 + 2, dy0, dz0 - 2, BlockId::CHEST);
        try_set(col, base_wx, base_wz, dx0 - 2, dy0 + 2, dz0 + 2, BlockId::TORCH);
        try_set(col, base_wx, base_wz, dx0 + 2, dy0 + 2, dz0 + 2, BlockId::TORCH);
    }
}
