//! Generador de atlas pixel-art procedural **32×32** (`512×512` RGBA8), cargador
//! de paquetes de texturas externos (`pack_dir/blocks/<nombre>.png`) y generador del ícono `.ico`.

use std::fs;
use std::io::{self, Cursor};
use std::path::Path;

use image::{ImageBuffer, ImageFormat, Rgba, imageops::FilterType};

use crate::block::tiles;

pub const ATLAS_TILES_PER_ROW: u32 = 16;
pub const TILE_PX: u32 = 32;
pub const ATLAS_PX: u32 = ATLAS_TILES_PER_ROW * TILE_PX;

/// Nombre de archivo asociado a cada tile (permite sobrescribir con `<pack>/blocks/<nombre>.png`).
pub const TILE_NAMES: &[(u16, &str)] = &[
    (tiles::GRASS_TOP, "grass_top"),
    (tiles::GRASS_SIDE, "grass_side"),
    (tiles::DIRT, "dirt"),
    (tiles::STONE, "stone"),
    (tiles::COBBLESTONE, "cobblestone"),
    (tiles::DEEPSLATE, "deepslate"),
    (tiles::BEDROCK, "bedrock"),
    (tiles::SAND, "sand"),
    (tiles::GRAVEL, "gravel"),
    (tiles::CLAY, "clay"),
    (tiles::OAK_LOG_SIDE, "oak_log_side"),
    (tiles::OAK_LOG_TOP, "oak_log_top"),
    (tiles::OAK_PLANKS, "oak_planks"),
    (tiles::OAK_LEAVES, "oak_leaves"),
    (tiles::BIRCH_LOG_SIDE, "birch_log_side"),
    (tiles::BIRCH_LOG_TOP, "birch_log_top"),
    (tiles::BIRCH_PLANKS, "birch_planks"),
    (tiles::BIRCH_LEAVES, "birch_leaves"),
    (tiles::SPRUCE_LOG_SIDE, "spruce_log_side"),
    (tiles::SPRUCE_LOG_TOP, "spruce_log_top"),
    (tiles::SPRUCE_LEAVES, "spruce_leaves"),
    (tiles::CACTUS_SIDE, "cactus_side"),
    (tiles::CACTUS_TOP, "cactus_top"),
    (tiles::WATER, "water"),
    (tiles::LAVA, "lava"),
    (tiles::COAL_ORE, "coal_ore"),
    (tiles::IRON_ORE, "iron_ore"),
    (tiles::GOLD_ORE, "gold_ore"),
    (tiles::DIAMOND_ORE, "diamond_ore"),
    (tiles::REDSTONE_ORE, "redstone_ore"),
    (tiles::GLASS, "glass"),
    (tiles::CRAFTING_TABLE_TOP, "crafting_table_top"),
    (tiles::CRAFTING_TABLE_SIDE, "crafting_table_side"),
    (tiles::FURNACE_FRONT, "furnace_front"),
    (tiles::FURNACE_SIDE, "furnace_side"),
    (tiles::FURNACE_TOP, "furnace_top"),
    (tiles::TORCH, "torch"),
    (tiles::GLOWSTONE, "glowstone"),
    (tiles::BRICKS, "bricks"),
    (tiles::STONE_BRICKS, "stone_bricks"),
    (tiles::SNOW, "snow"),
    (tiles::ICE, "ice"),
    (tiles::TALL_GRASS, "tall_grass"),
    (tiles::POPPY, "poppy"),
    (tiles::DANDELION, "dandelion"),
    (tiles::DEAD_BUSH, "dead_bush"),
    (tiles::OAK_SAPLING, "oak_sapling"),
    (tiles::OBSIDIAN, "obsidian"),
    (tiles::FURNACE_FRONT_LIT, "furnace_front_lit"),
    (tiles::NETHERRACK, "netherrack"),
    (tiles::NETHER_BRICKS, "nether_bricks"),
    (tiles::SOUL_SAND, "soul_sand"),
    (tiles::NETHER_PORTAL, "nether_portal"),
    (tiles::FIRE, "fire"),
    (tiles::END_STONE, "end_stone"),
    (tiles::END_PORTAL_FRAME_TOP, "end_portal_frame_top"),
    (tiles::END_PORTAL_FRAME_SIDE, "end_portal_frame_side"),
    (tiles::END_PORTAL_FRAME_LIT_TOP, "end_portal_frame_lit_top"),
    (tiles::END_PORTAL, "end_portal"),
    (tiles::DRAGON_EGG, "dragon_egg"),
    (tiles::MOSSY_STONE_BRICKS, "mossy_stone_bricks"),
    (tiles::MAGMA_BLOCK, "magma_block"),
    (tiles::CHEST_TOP, "chest_top"),
    (tiles::CHEST_SIDE, "chest_side"),
    (tiles::BED_TOP, "bed_top"),
    (tiles::BED_SIDE, "bed_side"),
    (tiles::DOOR, "door"),
    (tiles::LADDER, "ladder"),
    (tiles::SIGN, "sign"),
    (tiles::TNT_TOP, "tnt_top"),
    (tiles::TNT_SIDE, "tnt_side"),
    (tiles::BOOKSHELF, "bookshelf"),
    (tiles::WOOL, "wool"),
    (tiles::ENCH_TOP, "ench_top"),
    (tiles::ENCH_SIDE, "ench_side"),
    (tiles::ANVIL, "anvil"),
    (tiles::BREWING, "brewing"),
    (tiles::FARMLAND, "farmland"),
    (tiles::FARMLAND_WET, "farmland_wet"),
    (tiles::WHEAT_0, "wheat_0"),
    (tiles::WHEAT_1, "wheat_1"),
    (tiles::WHEAT_2, "wheat_2"),
    (tiles::CARROT_0, "carrot_0"),
    (tiles::CARROT_1, "carrot_1"),
    (tiles::EMERALD_ORE, "emerald_ore"),
    (tiles::SPAWNER, "spawner"),
    (tiles::WIRE_OFF, "wire_off"),
    (tiles::WIRE_ON, "wire_on"),
    (tiles::RS_TORCH, "rs_torch"),
    (tiles::LEVER_OFF, "lever_off"),
    (tiles::LEVER_ON, "lever_on"),
    (tiles::BUTTON, "button"),
    (tiles::PLATE, "plate"),
    (tiles::LAMP_OFF, "lamp_off"),
    (tiles::LAMP_ON, "lamp_on"),
    (tiles::PISTON_SIDE, "piston_side"),
    (tiles::PISTON_TOP, "piston_top"),
    (tiles::HOPPER, "hopper"),
];

/// Resultado de construir un atlas RGBA8.
#[derive(Clone, Debug)]
pub struct AtlasBuildResult {
    pub width: u32,
    pub height: u32,
    /// Píxeles en orden fila por fila RGBA8.
    pub rgba: Vec<u8>,
    pub overrides_loaded: usize,
}

impl AtlasBuildResult {
    /// Lee un píxel `(x, y)` de un tile `tile_id` (32×32).
    #[inline]
    pub fn sample_tile(&self, tile_id: u16, x: u32, y: u32) -> [u8; 4] {
        let tx = (tile_id as u32 % ATLAS_TILES_PER_ROW) * TILE_PX + x.min(TILE_PX - 1);
        let ty = (tile_id as u32 / ATLAS_TILES_PER_ROW) * TILE_PX + y.min(TILE_PX - 1);
        let idx = ((ty * self.width + tx) * 4) as usize;
        [
            self.rgba[idx],
            self.rgba[idx + 1],
            self.rgba[idx + 2],
            self.rgba[idx + 3],
        ]
    }
}

/// Coordenada UV origen `(u0, v0)` de un tile en la cuadrícula `16×16` (sin inset).
#[inline]
pub fn tile_origin_uv(tile: u16) -> [f32; 2] {
    let col = (tile as u32 % ATLAS_TILES_PER_ROW) as f32;
    let row = (tile as u32 / ATLAS_TILES_PER_ROW) as f32;
    let step = 1.0 / ATLAS_TILES_PER_ROW as f32;
    [col * step, row * step]
}

/// Rectángulo UV `(u0, v0, u1, v1)` de un tile con margen de medio texel (`0.5 / 512.0`).
#[inline]
pub fn tile_uv_rect(tile: u16) -> (f32, f32, f32, f32) {
    let col = (tile as u32 % ATLAS_TILES_PER_ROW) as f32;
    let row = (tile as u32 / ATLAS_TILES_PER_ROW) as f32;
    let step = 1.0 / ATLAS_TILES_PER_ROW as f32;
    let inset = 0.5 / ATLAS_PX as f32;
    (
        col * step + inset,
        row * step + inset,
        (col + 1.0) * step - inset,
        (row + 1.0) * step - inset,
    )
}

#[inline]
pub(crate) fn h2(seed: u32, x: u32, y: u32) -> u32 {
    let mut n = seed
        .wrapping_add(x.wrapping_mul(374_761_393))
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

#[inline]
pub(crate) fn noise_smooth(seed: u32, x: u32, y: u32, period: u32) -> i32 {
    // Ruido suave periódico en rango [-128, 128]
    let p = period.max(1);
    let gx = x / p;
    let gy = y / p;
    let tx = (x % p) as f32 / p as f32;
    let ty = (y % p) as f32 / p as f32;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);
    let cells = (TILE_PX / p).max(1);
    let s = |ix: u32, iy: u32| -> f32 {
        ((h2(seed, ix % cells, iy % cells) & 0xFF) as f32) - 128.0
    };
    let a = s(gx, gy);
    let b = s(gx + 1, gy);
    let c = s(gx, gy + 1);
    let d = s(gx + 1, gy + 1);
    let ab = a + (b - a) * sx;
    let cd = c + (d - c) * sx;
    (ab + (cd - ab) * sy).round() as i32
}

#[inline]
pub(crate) fn clamp_c(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}

#[inline]
pub(crate) fn shade_rgb(base: [u8; 3], delta: i32) -> [u8; 4] {
    [
        clamp_c(base[0] as i32 + delta),
        clamp_c(base[1] as i32 + delta),
        clamp_c(base[2] as i32 + delta),
        255,
    ]
}

#[inline]
pub(crate) fn tint_rgb(base: [u8; 3], dr: i32, dg: i32, db: i32) -> [u8; 4] {
    [
        clamp_c(base[0] as i32 + dr),
        clamp_c(base[1] as i32 + dg),
        clamp_c(base[2] as i32 + db),
        255,
    ]
}

#[inline]
pub(crate) fn fbm_delta(seed: u32, x: u32, y: u32, amp: i32) -> i32 {
    let macro_n = noise_smooth(seed, x, y, 8) as f32 / 128.0;
    let mid_n = noise_smooth(seed + 17, x, y, 4) as f32 / 128.0;
    let micro_n = (((h2(seed + 31, x, y) & 0xFF) as f32) / 127.5) - 1.0;
    ((macro_n * 0.55 + mid_n * 0.30 + micro_n * 0.15) * amp as f32).round() as i32
}

#[inline]
pub(crate) fn set_px(rgba: &mut [u8], tile: u16, x: u32, y: u32, c: [u8; 4]) {
    let ox = (tile as u32 % ATLAS_TILES_PER_ROW) * TILE_PX;
    let oy = (tile as u32 / ATLAS_TILES_PER_ROW) * TILE_PX;
    let idx = (((oy + y) * ATLAS_PX + (ox + x)) * 4) as usize;
    rgba[idx..idx + 4].copy_from_slice(&c);
}

pub(crate) fn fill_tile(rgba: &mut [u8], tile: u16, mut f: impl FnMut(u32, u32) -> [u8; 4]) {
    for y in 0..TILE_PX {
        for x in 0..TILE_PX {
            set_px(rgba, tile, x, y, f(x, y));
        }
    }
}

pub(crate) fn apply_bevel(c: [u8; 4], x: u32, y: u32, hi: i32, lo: i32) -> [u8; 4] {
    let d = if x == 0 || y == 0 {
        hi
    } else if x == 31 || y == 31 {
        lo
    } else {
        0
    };
    [
        clamp_c(c[0] as i32 + d),
        clamp_c(c[1] as i32 + d),
        clamp_c(c[2] as i32 + d),
        c[3],
    ]
}

pub(crate) fn draw_dirt_pixel(seed: u32, x: u32, y: u32) -> [u8; 4] {
    let d = fbm_delta(seed, x, y, 22);
    let speck = h2(seed + 7, x, y) % 41;
    if speck == 0 || (speck == 1 && h2(seed + 8, x / 2, y / 2).is_multiple_of(3)) {
        shade_rgb([116, 108, 104], d / 2) // piedrecita
    } else if speck == 2 {
        tint_rgb([102, 70, 46], d / 2, d / 3, d / 3) // raíz/sombra
    } else {
        tint_rgb([138, 96, 64], d, (d as f32 * 0.85) as i32, (d as f32 * 0.65) as i32)
    }
}

pub(crate) fn draw_stone_pixel(seed: u32, x: u32, y: u32, base: [u8; 3]) -> [u8; 4] {
    let d = fbm_delta(seed, x, y, 20);
    let strata = ((x as i32 + y as i32 * 3 + noise_smooth(seed + 5, x, y, 8) / 24) % 10 - 5).abs();
    let crack = (x + y * 2 + (noise_smooth(seed + 9, x, y, 4) / 36).unsigned_abs()) % 29 == 0
        && h2(seed + 11, x, y) % 3 == 0;
    let extra = if crack {
        -22
    } else if strata <= 1 {
        -5
    } else if strata >= 4 {
        6
    } else {
        0
    };
    shade_rgb(base, d + extra)
}

pub(crate) fn draw_ore(
    rgba: &mut [u8],
    tile: u16,
    seed: u32,
    stone_base: [u8; 3],
    ore_hi: [u8; 3],
    ore_mid: [u8; 3],
    ore_lo: [u8; 3],
) {
    let veins: [(i32, i32, i32); 7] = [
        (7, 7, 3),
        (22, 6, 3),
        (14, 15, 3),
        (25, 19, 3),
        (8, 23, 3),
        (17, 26, 2),
        (5, 15, 2),
    ];
    fill_tile(rgba, tile, |x, y| {
        let mut min_dist = 999i32;
        let mut best_center = (0, 0);
        for &(vx, vy, vr) in &veins {
            let jitter_x = ((h2(seed + 2, vx as u32, vy as u32) % 3) as i32) - 1;
            let jitter_y = ((h2(seed + 3, vy as u32, vx as u32) % 3) as i32) - 1;
            let dx = x as i32 - (vx + jitter_x);
            let dy = y as i32 - (vy + jitter_y);
            let dist = dx.abs() + dy.abs();
            if dist <= vr && dist < min_dist {
                min_dist = dist;
                best_center = (dx, dy);
            } else if dist == vr + 1 && min_dist > vr + 1 {
                min_dist = dist;
                best_center = (dx, dy);
            }
        }
        if min_dist <= 2 {
            // Faceta brillante arriba-izquierda, sombra abajo-derecha
            if best_center.0 <= 0 && best_center.1 <= 0 && h2(seed + 5, x, y) % 5 != 0 {
                shade_rgb(ore_hi, fbm_delta(seed + 10, x, y, 8))
            } else if best_center.0 >= 1 && best_center.1 >= 1 {
                shade_rgb(ore_lo, fbm_delta(seed + 11, x, y, 8))
            } else {
                shade_rgb(ore_mid, fbm_delta(seed + 12, x, y, 10))
            }
        } else if min_dist == 3 && h2(seed + 14, x, y) % 2 == 0 {
            // Borde/cavidad oscura de la roca alrededor del mineral
            shade_rgb(stone_base, -26 + fbm_delta(seed, x, y, 8))
        } else {
            draw_stone_pixel(seed, x, y, stone_base)
        }
    });
}

pub(crate) fn draw_planks(rgba: &mut [u8], tile: u16, seed: u32, base: [u8; 3]) {
    fill_tile(rgba, tile, |x, y| {
        let board = y / 8;
        let ly = y % 8;
        let seam_x = match board % 4 {
            0 => x == 16,
            1 => x == 6 || x == 26,
            2 => x == 14,
            _ => x == 4 || x == 22,
        };
        if ly == 0 || seam_x {
            tint_rgb(
                [
                    base[0].saturating_sub(48),
                    base[1].saturating_sub(40),
                    base[2].saturating_sub(28),
                ],
                fbm_delta(seed, x, y, 6),
                0,
                0,
            )
        } else {
            let plank_tone = ((h2(seed + 3, board, 0) % 15) as i32) - 7;
            let bevel = if ly == 1 { 10 } else if ly == 7 { -10 } else { 0 };
            let grain = (noise_smooth(seed + 6 + board, x / 2, y, 4) as f32 / 128.0 * 14.0) as i32;
            let micro = ((h2(seed + 12, x, y) % 7) as i32) - 3;
            let nail = (ly == 3 || ly == 5)
                && match board % 4 {
                    0 => x == 14 || x == 18,
                    1 => x == 4 || x == 8 || x == 24 || x == 28,
                    2 => x == 12 || x == 16,
                    _ => x == 2 || x == 6 || x == 20 || x == 24,
                };
            if nail {
                shade_rgb(
                    [
                        base[0].saturating_sub(58),
                        base[1].saturating_sub(48),
                        base[2].saturating_sub(36),
                    ],
                    0,
                )
            } else {
                let d = plank_tone + bevel + grain + micro;
                tint_rgb(base, d, (d as f32 * 0.9) as i32, (d as f32 * 0.7) as i32)
            }
        }
    });
}

fn draw_log_side(rgba: &mut [u8], tile: u16, seed: u32, bark_hi: [u8; 3], bark_lo: [u8; 3]) {
    fill_tile(rgba, tile, |x, y| {
        let ridge = noise_smooth(seed, x * 2, y / 2, 4);
        let groove = x % 6 == 0 || (ridge < -42 && y % 5 != 0) || (h2(seed + 5, x, y / 3) % 13 == 0);
        if groove {
            shade_rgb(bark_lo, fbm_delta(seed + 9, x, y, 10))
        } else {
            let hi = if x % 6 == 2 { 8 } else { 0 };
            shade_rgb(bark_hi, fbm_delta(seed + 10, x, y, 14) + hi)
        }
    });
}

fn draw_log_top(rgba: &mut [u8], tile: u16, seed: u32, bark: [u8; 3], wood: [u8; 3]) {
    fill_tile(rgba, tile, |x, y| {
        let edge = x < 3 || x > 28 || y < 3 || y > 28;
        if edge {
            let ring_b = if x == 0 || x == 31 || y == 0 || y == 31 { -18 } else { 0 };
            shade_rgb(bark, fbm_delta(seed, x, y, 14) + ring_b)
        } else {
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let dist = (dx * dx + dy * dy).sqrt() + (noise_smooth(seed + 4, x, y, 6) as f32 / 128.0) * 1.4;
            let ring = (dist / 2.2) as i32;
            let shade = if ring % 2 == 0 { -13 } else { 9 };
            let crack = (dx.abs() < 0.7 && dy > 2.0 && dy < 11.0)
                || (dy.abs() < 0.7 && dx < -2.0 && dx > -10.0);
            let crack_d = if crack { -24 } else { 0 };
            let d = fbm_delta(seed + 7, x, y, 9) + shade + crack_d;
            tint_rgb(wood, d, (d as f32 * 0.9) as i32, (d as f32 * 0.72) as i32)
        }
    });
}

fn draw_leaves(rgba: &mut [u8], tile: u16, seed: u32, base: [u8; 3], cut_prob: u32) {
    fill_tile(rgba, tile, |x, y| {
        // Clústeres de hojitas 2×2–3×3 para silueta frondosa
        let cluster = h2(seed, x / 2, y / 2) % 100;
        let fine = h2(seed + 2, x, y) % 100;
        if cluster < cut_prob && fine < 75 {
            [0, 0, 0, 0]
        } else if cluster > 74 {
            let hi = [
                base[0].saturating_add(28),
                base[1].saturating_add(30),
                base[2].saturating_add(16),
            ];
            shade_rgb(hi, fbm_delta(seed + 4, x, y, 12))
        } else if cluster < cut_prob + 22 {
            let lo = [
                base[0].saturating_sub(32),
                base[1].saturating_sub(28),
                base[2].saturating_sub(22),
            ];
            shade_rgb(lo, fbm_delta(seed + 5, x, y, 10))
        } else {
            shade_rgb(base, fbm_delta(seed + 6, x, y, 15))
        }
    });
}

/// Genera el atlas procedural completo **512×512** (`16×16` tiles de **`32×32`** px RGBA8)
/// y sobrescribe cualquier tile presente en `pack_dir/blocks/<nombre>.png`.
pub fn load_atlas_with_pack(pack_dir: Option<&Path>) -> AtlasBuildResult {
    let mut rgba = vec![0u8; (ATLAS_PX * ATLAS_PX * 4) as usize];

    // 0. Grass top (escala de grises clara con relieve para teñido por bioma)
    fill_tile(&mut rgba, tiles::GRASS_TOP, |x, y| {
        let tuft = (h2(10, x / 2, y) % 7 == 0) as i32 * 14 - (h2(11, x, y / 2) % 9 == 0) as i32 * 12;
        shade_rgb([226, 226, 226], fbm_delta(12, x, y, 22) + tuft)
    });

    // 2. Dirt
    fill_tile(&mut rgba, tiles::DIRT, |x, y| draw_dirt_pixel(15, x, y));

    // 1. Grass side (franja frondosa de césped cayendo sobre tierra detallada)
    fill_tile(&mut rgba, tiles::GRASS_SIDE, |x, y| {
        let drip = 5 + (h2(17, x, 0) % 6) + (noise_smooth(18, x, 0, 4).unsigned_abs() % 3);
        if y < drip {
            let blade = if x % 3 == 0 { 10 } else if x % 3 == 1 { -6 } else { 2 };
            let edge_hi = if y == 0 { 14 } else { 0 };
            tint_rgb(
                [108, 174, 60],
                fbm_delta(19, x, y, 16) + blade + edge_hi,
                fbm_delta(20, x, y, 18) + blade + edge_hi,
                fbm_delta(21, x, y, 10),
            )
        } else if y == drip || y == drip + 1 && h2(22, x, y).is_multiple_of(2) {
            shade_rgb([74, 124, 38], fbm_delta(23, x, y, 10))
        } else if y == drip + 2 {
            // Sombra proyectada por el césped sobre la tierra
            let mut c = draw_dirt_pixel(15, x, y);
            c[0] = clamp_c(c[0] as i32 - 26);
            c[1] = clamp_c(c[1] as i32 - 26);
            c[2] = clamp_c(c[2] as i32 - 22);
            c
        } else {
            draw_dirt_pixel(15, x, y)
        }
    });

    // 3. Stone
    fill_tile(&mut rgba, tiles::STONE, |x, y| {
        draw_stone_pixel(30, x, y, [130, 132, 136])
    });

    // 4. Cobblestone (piedras redondeadas con mortero profundo y relieve)
    fill_tile(&mut rgba, tiles::COBBLESTONE, |x, y| {
        let row = y / 8;
        let ly = y % 8;
        let ox = if row % 2 == 0 { 0 } else { 5 };
        let col = (x + ox) / 10;
        let lx = (x + ox) % 10;
        let corner = (lx == 0 || lx == 9) && (ly == 0 || ly == 7);
        let mortar = ly == 0 || lx == 0 || corner;
        if mortar {
            shade_rgb([64, 64, 68], fbm_delta(35, x, y, 8))
        } else {
            let tone = ((h2(36, col, row) % 28) as i32) - 14;
            let bev = if ly == 1 || lx == 1 { 16 } else if ly == 7 || lx == 9 { -18 } else { 0 };
            shade_rgb([132, 132, 136], fbm_delta(37, x, y, 12) + tone + bev)
        }
    });

    // 5. Deepslate
    fill_tile(&mut rgba, tiles::DEEPSLATE, |x, y| {
        let strata = if y % 6 == 0 { -16 } else if y % 6 == 1 { 8 } else { 0 };
        shade_rgb([74, 76, 86], fbm_delta(40, x, y, 14) + strata)
    });

    // 6. Bedrock
    fill_tile(&mut rgba, tiles::BEDROCK, |x, y| {
        let c1 = h2(45, x / 2, y / 2) % 4;
        let d = fbm_delta(46, x, y, 12);
        match c1 {
            0 => shade_rgb([28, 28, 32], d),
            1 => shade_rgb([56, 56, 62], d),
            2 => shade_rgb([96, 96, 104], d),
            _ => shade_rgb([16, 16, 20], d),
        }
    });

    // 7. Sand (dunas suaves y granos dorados)
    fill_tile(&mut rgba, tiles::SAND, |x, y| {
        let wave = ((x as f32 * 0.35 + y as f32 * 0.55).sin() * 8.0) as i32;
        let grain = ((h2(50, x, y) % 9) as i32) - 4;
        tint_rgb([228, 210, 152], wave + grain, wave + grain, wave / 2 + grain)
    });

    // 8. Gravel (guijarros contrastados)
    fill_tile(&mut rgba, tiles::GRAVEL, |x, y| {
        let pebble = h2(55, x / 2, y / 2) % 5;
        let d = fbm_delta(56, x, y, 10);
        match pebble {
            0 => shade_rgb([92, 88, 86], d),
            1 => shade_rgb([168, 160, 152], d),
            2 => shade_rgb([126, 120, 118], d),
            3 => shade_rgb([146, 138, 130], d),
            _ => shade_rgb([110, 106, 104], d),
        }
    });

    // 9. Clay
    fill_tile(&mut rgba, tiles::CLAY, |x, y| {
        shade_rgb([158, 168, 186], fbm_delta(60, x, y, 14))
    });

    // 10-13. Oak
    draw_log_side(&mut rgba, tiles::OAK_LOG_SIDE, 70, [118, 88, 54], [70, 50, 28]);
    draw_log_top(&mut rgba, tiles::OAK_LOG_TOP, 71, [94, 68, 40], [180, 142, 88]);
    draw_planks(&mut rgba, tiles::OAK_PLANKS, 72, [172, 132, 78]);
    draw_leaves(&mut rgba, tiles::OAK_LEAVES, 73, [218, 218, 218], 20);

    // 14-17. Birch
    fill_tile(&mut rgba, tiles::BIRCH_LOG_SIDE, |x, y| {
        let knot = ((y >= 5 && y <= 7) && (3..12).contains(&x))
            || ((y >= 14 && y <= 15) && (18..28).contains(&x))
            || ((y >= 22 && y <= 24) && (8..19).contains(&x))
            || ((y >= 28 && y <= 29) && (22..29).contains(&x));
        if knot {
            shade_rgb([52, 50, 48], fbm_delta(80, x, y, 12))
        } else {
            shade_rgb([228, 224, 216], fbm_delta(81, x, y, 14))
        }
    });
    draw_log_top(&mut rgba, tiles::BIRCH_LOG_TOP, 82, [206, 200, 192], [202, 182, 130]);
    draw_planks(&mut rgba, tiles::BIRCH_PLANKS, 83, [206, 186, 132]);
    draw_leaves(&mut rgba, tiles::BIRCH_LEAVES, 84, [120, 174, 72], 20);

    // 18-20. Spruce
    draw_log_side(&mut rgba, tiles::SPRUCE_LOG_SIDE, 90, [74, 52, 30], [42, 28, 16]);
    draw_log_top(&mut rgba, tiles::SPRUCE_LOG_TOP, 91, [50, 34, 18], [136, 102, 62]);
    draw_leaves(&mut rgba, tiles::SPRUCE_LEAVES, 92, [62, 114, 70], 18);

    // 21-22. Cactus
    fill_tile(&mut rgba, tiles::CACTUS_SIDE, |x, y| {
        let rib = x <= 1 || x >= 30 || x == 8 || x == 9 || x == 22 || x == 23;
        let spine = (x == 1 || x == 8 || x == 23 || x == 30) && y % 8 == 3;
        if spine {
            [232, 226, 182, 255]
        } else if rib {
            shade_rgb([50, 100, 34], fbm_delta(100, x, y, 10))
        } else {
            shade_rgb([82, 150, 52], fbm_delta(101, x, y, 14))
        }
    });
    fill_tile(&mut rgba, tiles::CACTUS_TOP, |x, y| {
        if x < 2 || x > 29 || y < 2 || y > 29 {
            shade_rgb([50, 100, 34], 0)
        } else {
            shade_rgb([96, 164, 62], fbm_delta(102, x, y, 14))
        }
    });

    // 23. Water (semitransparente con cáusticas en capas)
    fill_tile(&mut rgba, tiles::WATER, |x, y| {
        let wave1 = ((x as f32 * 0.42 + y as f32 * 0.25).sin() * 14.0) as i32;
        let wave2 = ((x as f32 * 0.28 - y as f32 * 0.5).cos() * 12.0) as i32;
        let v = wave1 + wave2 + fbm_delta(110, x, y, 8);
        if v > 16 {
            [118, 190, 250, 215]
        } else if v > 6 {
            [68, 146, 236, 200]
        } else {
            [
                clamp_c(38 + v / 2),
                clamp_c(104 + v / 2),
                clamp_c(206 + v / 2),
                192,
            ]
        }
    });

    // 24. Lava (costra volcánica + ríos incandescentes)
    fill_tile(&mut rgba, tiles::LAVA, |x, y| {
        let n = noise_smooth(115, x, y, 8) + noise_smooth(116, x, y, 4) / 2;
        if n > 42 {
            [255, 244, 134, 255]
        } else if n > 8 {
            shade_rgb([250, 132, 24], fbm_delta(117, x, y, 16))
        } else if n > -32 {
            shade_rgb([214, 62, 16], fbm_delta(118, x, y, 14))
        } else {
            shade_rgb([138, 28, 10], fbm_delta(119, x, y, 10))
        }
    });

    // 25-29. Ores (con facetas cristalinas y cavidades)
    draw_ore(&mut rgba, tiles::COAL_ORE, 120, [130, 132, 136], [68, 70, 76], [36, 36, 40], [18, 18, 22]);
    draw_ore(&mut rgba, tiles::IRON_ORE, 121, [130, 132, 136], [242, 212, 184], [208, 168, 138], [148, 108, 82]);
    draw_ore(&mut rgba, tiles::GOLD_ORE, 122, [130, 132, 136], [255, 242, 118], [244, 198, 44], [182, 124, 20]);
    draw_ore(&mut rgba, tiles::DIAMOND_ORE, 123, [130, 132, 136], [174, 255, 250], [72, 224, 232], [28, 154, 174]);
    draw_ore(&mut rgba, tiles::REDSTONE_ORE, 124, [130, 132, 136], [255, 110, 86], [220, 34, 30], [134, 16, 16]);

    // 30. Glass (marco biselado con reflejos diagonales nítidos)
    fill_tile(&mut rgba, tiles::GLASS, |x, y| {
        if x == 0 || x == 31 || y == 0 || y == 31 {
            [184, 220, 238, 255]
        } else if x == 1 || x == 30 || y == 1 || y == 30 {
            [222, 242, 252, 240]
        } else if (x + y >= 9 && x + y <= 11 && y >= 4 && y <= 8)
            || (x + y >= 44 && x + y <= 46 && y >= 22 && y <= 26)
        {
            [248, 252, 255, 220]
        } else {
            [0, 0, 0, 0]
        }
    });

    // 31-32. Crafting table (cuadrícula 3×3 y herramientas laterales)
    fill_tile(&mut rgba, tiles::CRAFTING_TABLE_TOP, |x, y| {
        if x < 2 || x > 29 || y < 2 || y > 29 {
            shade_rgb([102, 62, 30], fbm_delta(130, x, y, 8))
        } else if x == 10 || x == 11 || x == 20 || x == 21 || y == 10 || y == 11 || y == 20 || y == 21 {
            [68, 42, 20, 255]
        } else {
            let grain = (noise_smooth(131, x / 2, y, 4) as f32 / 128.0 * 12.0) as i32;
            tint_rgb([178, 128, 72], grain, grain / 2, 0)
        }
    });
    fill_tile(&mut rgba, tiles::CRAFTING_TABLE_SIDE, |x, y| {
        if y < 4 {
            shade_rgb([138, 92, 48], fbm_delta(132, x, y, 10))
        } else if y == 4 || x == 0 || x == 31 || y == 31 {
            [78, 50, 26, 255]
        } else if (6..13).contains(&x) && (9..24).contains(&y) && (x >= 8 && x <= 10 || y <= 12) {
            // Martillo
            if y <= 12 {
                shade_rgb([162, 168, 178], fbm_delta(133, x, y, 12))
            } else {
                [112, 74, 38, 255]
            }
        } else if (19..27).contains(&x) && (10..24).contains(&y) && (x >= 21 || y <= 14) {
            // Sierra
            if y <= 13 {
                [118, 72, 34, 255]
            } else if x >= 22 && x <= 25 && (y % 2 == 0 || x < 25) {
                shade_rgb([188, 194, 204], 0)
            } else {
                shade_rgb([166, 128, 78], fbm_delta(134, x, y, 10))
            }
        } else {
            let g = (noise_smooth(135, x / 2, y, 4) as f32 / 128.0 * 12.0) as i32;
            tint_rgb([168, 130, 80], g, g / 2, 0)
        }
    });

    // 33-35. Furnace
    fill_tile(&mut rgba, tiles::FURNACE_TOP, |x, y| {
        let c = draw_stone_pixel(140, x, y, [122, 124, 128]);
        apply_bevel(c, x, y, 14, -22)
    });
    fill_tile(&mut rgba, tiles::FURNACE_SIDE, |x, y| {
        let band = if y == 10 || y == 22 { -24 } else { 0 };
        let c = shade_rgb([120, 122, 126], fbm_delta(141, x, y, 14) + band);
        apply_bevel(c, x, y, 12, -20)
    });
    let draw_furnace_front = |rgba: &mut [u8], tile: u16, lit: bool| {
        fill_tile(rgba, tile, |x, y| {
            // Boca superior
            if (7..25).contains(&x) && (5..15).contains(&y) {
                let rim = x == 7 || x == 24 || y == 5 || y == 14;
                if rim {
                    [72, 72, 76, 255]
                } else {
                    shade_rgb([22, 20, 22], fbm_delta(142, x, y, 6))
                }
            } else if (9..23).contains(&x) && (19..28).contains(&y) {
                // Fogón inferior
                let rim = x == 9 || x == 22 || y == 19 || y == 27;
                if rim {
                    [66, 66, 70, 255]
                } else if lit {
                    let dx = (x as i32 - 15).abs();
                    let fy = 27 - y as i32;
                    if fy + dx <= 6 {
                        [255, 248, 174, 255]
                    } else if fy + dx <= 9 {
                        [255, 164, 34, 255]
                    } else {
                        [212, 62, 18, 255]
                    }
                } else {
                    [20, 18, 22, 255]
                }
            } else {
                let c = shade_rgb([124, 126, 130], fbm_delta(143, x, y, 14));
                apply_bevel(c, x, y, 14, -22)
            }
        });
    };
    draw_furnace_front(&mut rgba, tiles::FURNACE_FRONT, false);
    draw_furnace_front(&mut rgba, tiles::FURNACE_FRONT_LIT, true);

    // 36. Torch (franja de llama brillante arriba + mango de madera detallado)
    fill_tile(&mut rgba, tiles::TORCH, |x, y| {
        if y <= 7 {
            if (6..26).contains(&x) && (2..6).contains(&y) {
                [255, 252, 196, 255]
            } else if y == 7 && (x < 4 || x > 27) {
                [214, 110, 24, 255]
            } else {
                [255, 166, 36, 255]
            }
        } else if y == 8 {
            [208, 102, 24, 255]
        } else {
            let grain = if x % 5 == 0 { -16 } else { 0 };
            shade_rgb([138, 94, 50], fbm_delta(150, x, y, 10) + grain)
        }
    });

    // 37. Glowstone
    fill_tile(&mut rgba, tiles::GLOWSTONE, |x, y| {
        let cell = h2(155, x / 3, y / 3) % 5;
        let d = fbm_delta(156, x, y, 12);
        match cell {
            0 => shade_rgb([255, 248, 196], d / 2),
            1 => shade_rgb([250, 212, 96], d),
            2 => shade_rgb([204, 142, 52], d),
            3 => shade_rgb([162, 102, 34], d),
            _ => shade_rgb([242, 194, 88], d),
        }
    });

    // 38. Bricks (arcilla terracota con mortero realista)
    fill_tile(&mut rgba, tiles::BRICKS, |x, y| {
        let row = y / 8;
        let ly = y % 8;
        let ox = if row % 2 == 0 { 0 } else { 8 };
        let lx = (x + ox) % 16;
        if ly == 0 || lx == 0 {
            shade_rgb([204, 196, 184], fbm_delta(160, x, y, 8))
        } else {
            let tone = ((h2(161, (x + ox) / 16, row) % 24) as i32) - 12;
            let bev = if ly == 1 || lx == 1 { 12 } else if ly == 7 || lx == 15 { -14 } else { 0 };
            shade_rgb([166, 76, 56], fbm_delta(162, x, y, 12) + tone + bev)
        }
    });

    // 39. Stone bricks
    let draw_stone_bricks = |rgba: &mut [u8], tile: u16, mossy: bool| {
        fill_tile(rgba, tile, |x, y| {
            let row = y / 16;
            let ly = y % 16;
            let ox = if row == 0 { 0 } else { 16 };
            let lx = (x + ox) % 32;
            let is_mortar = ly == 0 || lx == 0;
            let moss_n = noise_smooth(168, x, y, 4) + noise_smooth(169, x, y, 8) / 2;
            if mossy && (moss_n > 34 || (is_mortar && moss_n > -8)) {
                shade_rgb([74, 118, 52], fbm_delta(170, x, y, 18))
            } else if is_mortar {
                shade_rgb([68, 68, 72], fbm_delta(171, x, y, 8))
            } else {
                let bev = if ly == 1 || lx == 1 { 14 } else if ly == 15 || lx == 31 { -16 } else { 0 };
                shade_rgb([136, 138, 142], fbm_delta(172, x, y, 14) + bev)
            }
        });
    };
    draw_stone_bricks(&mut rgba, tiles::STONE_BRICKS, false);
    draw_stone_bricks(&mut rgba, tiles::MOSSY_STONE_BRICKS, true);

    // 40. Snow
    fill_tile(&mut rgba, tiles::SNOW, |x, y| {
        let d = fbm_delta(175, x, y, 10);
        tint_rgb([244, 248, 254], d, d, d / 2)
    });

    // 41. Ice
    fill_tile(&mut rgba, tiles::ICE, |x, y| {
        let glint = (x + y >= 13 && x + y <= 16) || (x + y >= 37 && x + y <= 39);
        if glint {
            [224, 244, 255, 228]
        } else {
            let mut c = shade_rgb([136, 194, 246], fbm_delta(180, x, y, 12));
            c[3] = 205;
            c
        }
    });

    // 42. Tall grass (cutout 32×32 frondoso)
    fill_tile(&mut rgba, tiles::TALL_GRASS, |x, y| {
        let blades: [(u32, u32, i32); 10] = [
            (4, 16, 0),
            (6, 10, 1),
            (9, 14, -1),
            (12, 6, 0),
            (15, 11, 1),
            (18, 5, -1),
            (21, 12, 0),
            (24, 8, 1),
            (27, 15, -1),
            (29, 19, 0),
        ];
        for &(bx, top, lean) in &blades {
            if y >= top {
                let offset = (((31 - y) as i32 * lean) / 14) + bx as i32;
                if (x as i32 - offset).abs() <= 1 && (x as i32 == offset || y > top + 4) {
                    let shade = if y < top + 6 { 22 } else if y > 25 { -28 } else { 0 };
                    return shade_rgb([214, 226, 206], shade + fbm_delta(185, x, y, 10));
                }
            }
        }
        [0, 0, 0, 0]
    });

    // 43. Poppy (cutout 32×32)
    fill_tile(&mut rgba, tiles::POPPY, |x, y| {
        let dx = x as i32 - 16;
        let dy = y as i32 - 11;
        let dist2 = dx * dx + dy * dy;
        if dist2 <= 30 {
            if dx * dx + dy * dy <= 5 {
                [56, 20, 16, 255]
            } else if dx < 0 && dy < 0 {
                [248, 86, 60, 255]
            } else {
                shade_rgb([210, 28, 28], fbm_delta(186, x, y, 10))
            }
        } else if (x == 15 || x == 16) && y >= 15 && y <= 31 {
            [48, 124, 38, 255]
        } else if (y >= 20 && y <= 25 && x >= 11 && x <= 14 && (y - 20) as i32 >= 14 - x as i32)
            || (y >= 22 && y <= 26 && x >= 17 && x <= 21 && (y - 22) as i32 >= x as i32 - 17)
        {
            [62, 148, 46, 255]
        } else {
            [0, 0, 0, 0]
        }
    });

    // 44. Dandelion (cutout 32×32)
    fill_tile(&mut rgba, tiles::DANDELION, |x, y| {
        let dx = x as i32 - 16;
        let dy = y as i32 - 13;
        if dx * dx + dy * dy <= 28 {
            if dx < 0 && dy < 0 {
                [255, 248, 140, 255]
            } else {
                shade_rgb([244, 208, 36], fbm_delta(187, x, y, 12))
            }
        } else if (x == 15 || x == 16) && y >= 17 && y <= 31 {
            [52, 134, 42, 255]
        } else {
            [0, 0, 0, 0]
        }
    });

    // 45. Dead bush
    fill_tile(&mut rgba, tiles::DEAD_BUSH, |x, y| {
        let stem = (x == 15 || x == 16) && y >= 14;
        let left = (x as i32 + y as i32 == 34 || x as i32 + y as i32 == 35) && y >= 10 && y <= 24;
        let right = (x as i32 - y as i32 == -1 || x as i32 - y as i32 == 0) && y >= 9 && y <= 24;
        let upper = (x as i32 + y as i32 == 27) && y >= 8 && y <= 16;
        if stem || left || right || upper {
            shade_rgb([126, 84, 46], fbm_delta(188, x, y, 12))
        } else {
            [0, 0, 0, 0]
        }
    });

    // 46. Oak sapling
    fill_tile(&mut rgba, tiles::OAK_SAPLING, |x, y| {
        if (14..18).contains(&x) && y >= 17 {
            shade_rgb([112, 76, 40], fbm_delta(189, x, y, 10))
        } else {
            let dx = x as i32 - 16;
            let dy = y as i32 - 12;
            if dx * dx + dy * dy <= 76 && h2(190, x / 2, y / 2) % 10 > 1 {
                shade_rgb([74, 152, 46], fbm_delta(191, x, y, 18))
            } else {
                [0, 0, 0, 0]
            }
        }
    });

    // 47. Obsidian
    fill_tile(&mut rgba, tiles::OBSIDIAN, |x, y| {
        let n = noise_smooth(195, x, y, 6);
        if n > 54 {
            [116, 70, 174, 255]
        } else if n > 20 {
            [64, 38, 98, 255]
        } else if n > -20 {
            shade_rgb([28, 18, 44], fbm_delta(196, x, y, 10))
        } else {
            shade_rgb([14, 10, 22], fbm_delta(197, x, y, 8))
        }
    });

    // 49. Netherrack (roca carmesí porosa del Inframundo)
    fill_tile(&mut rgba, tiles::NETHERRACK, |x, y| {
        let d = fbm_delta(200, x, y, 22);
        let speck = h2(201, x / 2, y / 2) % 7;
        if speck == 0 {
            shade_rgb([72, 22, 22], d / 2)
        } else if speck == 1 {
            shade_rgb([148, 56, 52], d / 2)
        } else {
            shade_rgb([112, 38, 36], d)
        }
    });

    // 50. Nether bricks
    fill_tile(&mut rgba, tiles::NETHER_BRICKS, |x, y| {
        let row = y / 8;
        let ly = y % 8;
        let ox = if row % 2 == 0 { 0 } else { 8 };
        let lx = (x + ox) % 16;
        if ly == 0 || lx == 0 {
            [24, 12, 16, 255]
        } else {
            let tone = ((h2(205, (x + ox) / 16, row) % 14) as i32) - 7;
            let bev = if ly == 1 || lx == 1 { 8 } else { 0 };
            shade_rgb([58, 26, 32], fbm_delta(206, x, y, 8) + tone + bev)
        }
    });

    // 51. Soul sand (arena marrón oscura con rostros espectrales)
    fill_tile(&mut rgba, tiles::SOUL_SAND, |x, y| {
        let face_a = ((x == 7 || x == 12) && y == 9) || (x >= 8 && x <= 11 && (y == 12 || y == 13));
        let face_b = ((x == 21 || x == 26) && y == 21) || (x >= 22 && x <= 25 && (y == 24 || y == 25));
        if face_a || face_b {
            [42, 30, 22, 255]
        } else {
            shade_rgb([92, 68, 52], fbm_delta(210, x, y, 16))
        }
    });

    // 52. Nether portal (remolino violeta-magenta translúcido)
    fill_tile(&mut rgba, tiles::NETHER_PORTAL, |x, y| {
        let dx = x as f32 - 15.5;
        let dy = y as f32 - 15.5;
        let r = (dx * dx + dy * dy).sqrt();
        let a = dy.atan2(dx);
        let swirl = (r * 0.65 + a * 2.0).sin() * 0.5 + 0.5;
        [
            clamp_c(126 + (swirl * 110.0) as i32),
            clamp_c(24 + (swirl * 48.0) as i32),
            clamp_c(210 + (swirl * 45.0) as i32),
            210,
        ]
    });

    // 53. Fire (llamas cutout 32×32)
    fill_tile(&mut rgba, tiles::FIRE, |x, y| {
        let h_norm = (31 - y) as f32 / 31.0;
        let wave = ((x as f32 * 0.55).sin() * 0.14 + (x as f32 * 0.25).cos() * 0.10).abs();
        let center = 1.0 - ((x as f32 - 15.5).abs() / 16.0);
        let heat = center * 0.85 + wave - h_norm * 0.95;
        if heat > 0.36 {
            [255, 250, 172, 255]
        } else if heat > 0.18 {
            [255, 164, 34, 255]
        } else if heat > 0.02 {
            [224, 62, 16, 255]
        } else {
            [0, 0, 0, 0]
        }
    });

    // 54. End stone (piedra pálida porosa color crema)
    fill_tile(&mut rgba, tiles::END_STONE, |x, y| {
        let d = fbm_delta(220, x, y, 18);
        let crater = noise_smooth(221, x, y, 6);
        let extra = if crater < -48 { -22 } else if crater > 48 { 14 } else { 0 };
        tint_rgb([224, 226, 168], d + extra, d + extra, (d + extra) / 2)
    });

    // 55. End portal frame top (verde-azulado con piedra del Fin en el centro)
    fill_tile(&mut rgba, tiles::END_PORTAL_FRAME_TOP, |x, y| {
        let border = x < 4 || x > 27 || y < 4 || y > 27;
        if border {
            let c = tint_rgb([74, 128, 114], fbm_delta(225, x, y, 12), fbm_delta(226, x, y, 12), 0);
            apply_bevel(c, x, y, 16, -20)
        } else if x < 6 || x > 25 || y < 6 || y > 25 {
            [42, 74, 66, 255]
        } else {
            tint_rgb([214, 218, 158], fbm_delta(227, x, y, 14), fbm_delta(227, x, y, 14), 0)
        }
    });

    // 56. End portal frame side
    fill_tile(&mut rgba, tiles::END_PORTAL_FRAME_SIDE, |x, y| {
        if y < 6 {
            tint_rgb([74, 128, 114], fbm_delta(228, x, y, 12), fbm_delta(228, x, y, 12), 0)
        } else if y == 6 {
            [42, 74, 66, 255]
        } else {
            tint_rgb([218, 222, 162], fbm_delta(229, x, y, 16), fbm_delta(229, x, y, 16), 0)
        }
    });

    // 57. End portal frame lit top (con Ojo del Vacío incrustado y brillante)
    fill_tile(&mut rgba, tiles::END_PORTAL_FRAME_LIT_TOP, |x, y| {
        let dx = x as i32 - 16;
        let dy = y as i32 - 16;
        let d2 = dx * dx + dy * dy;
        if d2 <= 58 {
            if dx.abs() <= 2 && dy.abs() <= 5 {
                [16, 10, 26, 255] // pupila vertical
            } else if d2 <= 24 {
                [92, 246, 206, 255] // iris luminoso
            } else {
                [28, 142, 128, 255]
            }
        } else if x < 4 || x > 27 || y < 4 || y > 27 {
            let c = tint_rgb([78, 136, 122], fbm_delta(230, x, y, 12), fbm_delta(230, x, y, 12), 0);
            apply_bevel(c, x, y, 16, -20)
        } else {
            tint_rgb([214, 218, 158], fbm_delta(231, x, y, 14), fbm_delta(231, x, y, 14), 0)
        }
    });

    // 58. End portal (vacío estelar cósmico)
    fill_tile(&mut rgba, tiles::END_PORTAL, |x, y| {
        let star = h2(235, x, y) % 53;
        if star == 0 {
            [218, 248, 255, 255]
        } else if star == 1 {
            [176, 98, 255, 255]
        } else if star == 2 {
            [72, 224, 214, 255]
        } else {
            let n = noise_smooth(236, x, y, 8) / 14;
            [clamp_c(10 + n), clamp_c(6 + n), clamp_c(24 + n * 2), 255]
        }
    });

    // 59. Dragon egg (escamas obsidiana con brillo violeta)
    fill_tile(&mut rgba, tiles::DRAGON_EGG, |x, y| {
        let scale = ((x / 4 + y / 4) % 2 == 0) && (x % 4 == 0 || y % 4 == 0);
        if scale {
            [154, 62, 210, 255]
        } else {
            shade_rgb([24, 16, 34], fbm_delta(240, x, y, 14))
        }
    });

    // 61. Magma block (roca volcánica oscura con grietas incandescentes)
    fill_tile(&mut rgba, tiles::MAGMA_BLOCK, |x, y| {
        let n = noise_smooth(245, x, y, 6).abs();
        if n < 12 {
            [255, 198, 62, 255]
        } else if n < 24 {
            [224, 92, 18, 255]
        } else {
            shade_rgb([58, 30, 26], fbm_delta(246, x, y, 14))
        }
    });

    // Tiles añadidos en v2.0.0 (cofres, redstone, cultivos, etc.)
    crate::atlas_v2::draw_v2_tiles(&mut rgba);

    // Sobrescritura opcional desde texture pack externo (`<pack_dir>/blocks/<nombre>.png`)
    let mut overrides_loaded = 0usize;
    if let Some(dir) = pack_dir {
        let blocks_dir = dir.join("blocks");
        for &(tile_id, name) in TILE_NAMES {
            let candidate = blocks_dir.join(format!("{name}.png"));
            if !candidate.exists() {
                continue;
            }
            if let Ok(img) = image::open(&candidate) {
                let resized = img.to_rgba8();
                let final_tile = if resized.width() == TILE_PX && resized.height() == TILE_PX {
                    resized
                } else {
                    image::imageops::resize(&resized, TILE_PX, TILE_PX, FilterType::Nearest)
                };
                for y in 0..TILE_PX {
                    for x in 0..TILE_PX {
                        let px = final_tile.get_pixel(x, y).0;
                        set_px(&mut rgba, tile_id, x, y, px);
                    }
                }
                overrides_loaded += 1;
            }
        }
    }

    AtlasBuildResult {
        width: ATLAS_PX,
        height: ATLAS_PX,
        rgba,
        overrides_loaded,
    }
}

/// Genera un ícono isométrico nítido del bloque de césped `VoxelCraft` en RGBA8 (`size × size`).
/// Se usa tanto en runtime para la barra de tareas (`winit`) como para escribir `voxelcraft.ico`.
pub fn generate_app_icon_rgba(size: u32) -> Vec<u8> {
    let base_atlas = load_atlas_with_pack(None);
    let mut buf = vec![0u8; (size * size * 4) as usize];
    let cx = size as f32 * 0.5;
    let cy = size as f32 * 0.52;
    let scale = size as f32 * 0.42;

    for py in 0..size {
        for px in 0..size {
            let x = (px as f32 + 0.5 - cx) / scale;
            let y = (py as f32 + 0.5 - cy) / scale;

            // Tres caras de un cubo isométrico centradas en (0, 0).
            let mut color: Option<[u8; 4]> = None;

            // Cara superior (rombo): vértices (0,-1), (1,-0.5), (0,0), (-1,-0.5)
            let yt = y + 1.0;
            let ut = 0.5 * (x + 2.0 * yt);
            let vt = 0.5 * (-x + 2.0 * yt);
            if (0.0..=1.0).contains(&ut) && (0.0..=1.0).contains(&vt) {
                let tx = (ut * 31.0).round() as u32;
                let ty = (vt * 31.0).round() as u32;
                let s = base_atlas.sample_tile(tiles::GRASS_TOP, tx, ty);
                // Teñido verde vibrante de pradera
                color = Some([
                    clamp_c((s[0] as f32 * 0.56) as i32),
                    clamp_c((s[1] as f32 * 0.88) as i32),
                    clamp_c((s[2] as f32 * 0.34) as i32),
                    255,
                ]);
            }

            // Cara izquierda: vértices (-1,-0.5), (0,0), (0,1), (-1,0.5)
            if color.is_none() && (-1.0..=0.0).contains(&x) {
                let u = x + 1.0;
                let v = y - 0.5 * x;
                if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                    let s = base_atlas.sample_tile(
                        tiles::GRASS_SIDE,
                        (u * 31.0).round() as u32,
                        (v * 31.0).round() as u32,
                    );
                    color = Some([
                        clamp_c((s[0] as f32 * 0.84) as i32),
                        clamp_c((s[1] as f32 * 0.84) as i32),
                        clamp_c((s[2] as f32 * 0.84) as i32),
                        255,
                    ]);
                }
            }

            // Cara derecha: vértices (0,0), (1,-0.5), (1,0.5), (0,1)
            if color.is_none() && (0.0..=1.0).contains(&x) {
                let u = x;
                let v = y + 0.5 * x;
                if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                    let s = base_atlas.sample_tile(
                        tiles::GRASS_SIDE,
                        (u * 31.0).round() as u32,
                        (v * 31.0).round() as u32,
                    );
                    color = Some([
                        clamp_c((s[0] as f32 * 0.62) as i32),
                        clamp_c((s[1] as f32 * 0.62) as i32),
                        clamp_c((s[2] as f32 * 0.62) as i32),
                        255,
                    ]);
                }
            }

            if let Some(c) = color {
                let idx = ((py * size + px) * 4) as usize;
                buf[idx..idx + 4].copy_from_slice(&c);
            }
        }
    }

    // Contorno oscuro nítido de 1px alrededor del cubo
    let src = buf.clone();
    for py in 1..(size.saturating_sub(1)) {
        for px in 1..(size.saturating_sub(1)) {
            let idx = ((py * size + px) * 4) as usize;
            if src[idx + 3] == 0 {
                let mut near = false;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let ni = ((((py as i32 + dy) as u32) * size + (px as i32 + dx) as u32) * 4)
                            as usize;
                        if src[ni + 3] > 0 {
                            near = true;
                        }
                    }
                }
                if near {
                    buf[idx..idx + 4].copy_from_slice(&[24, 34, 18, 255]);
                }
            }
        }
    }
    buf
}

/// Escribe un archivo Windows `.ico` multi-resolución (PNG-in-ICO: 16, 32, 48, 64, 256 px).
pub fn write_ico_file(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let sizes: [u32; 5] = [16, 32, 48, 64, 256];
    let mut pngs = Vec::with_capacity(sizes.len());
    for s in sizes {
        let rgba = generate_app_icon_rgba(s);
        let img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::from_raw(s, s, rgba)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "buffer icono inválido"))?;
        let mut cur = Cursor::new(Vec::new());
        img.write_to(&mut cur, ImageFormat::Png)
            .map_err(io::Error::other)?;
        pngs.push((s, cur.into_inner()));
    }

    let mut out = Vec::new();
    // ICONDIR header
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type = icon
    out.extend_from_slice(&(pngs.len() as u16).to_le_bytes());

    let mut offset = 6u32 + (pngs.len() as u32) * 16;
    for (s, data) in &pngs {
        let dim = if *s >= 256 { 0u8 } else { *s as u8 };
        out.push(dim); // width
        out.push(dim); // height
        out.push(0); // colors
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bpp
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in pngs {
        out.extend_from_slice(&data);
    }
    fs::write(path, out)
}

/// Exporta cualquier `AtlasBuildResult` a un archivo PNG.
pub fn export_atlas_png(atlas: &AtlasBuildResult, path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let img: ImageBuffer<Rgba<u8>, Vec<u8>> =
        ImageBuffer::from_raw(atlas.width, atlas.height, atlas.rgba.clone())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "tamaño de atlas inválido"))?;
    img.save(path).map_err(io::Error::other)
}

/// Exporta cada tile como PNG individual `32×32` en `dir/blocks/<nombre>.png`
/// para facilitar la creación de texture packs personalizados.
pub fn export_template_pack(atlas: &AtlasBuildResult, dir: &Path) -> io::Result<()> {
    let blocks_dir = dir.join("blocks");
    fs::create_dir_all(&blocks_dir)?;
    let full = ImageBuffer::<Rgba<u8>, _>::from_raw(atlas.width, atlas.height, atlas.rgba.clone())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "atlas inválido"))?;
    for &(tile_id, name) in TILE_NAMES {
        let ox = (tile_id as u32 % ATLAS_TILES_PER_ROW) * TILE_PX;
        let oy = (tile_id as u32 / ATLAS_TILES_PER_ROW) * TILE_PX;
        let mut tile_img = ImageBuffer::new(TILE_PX, TILE_PX);
        for y in 0..TILE_PX {
            for x in 0..TILE_PX {
                tile_img.put_pixel(x, y, *full.get_pixel(ox + x, oy + y));
            }
        }
        tile_img
            .save(blocks_dir.join(format!("{name}.png")))
            .map_err(io::Error::other)?;
    }
    Ok(())
}
