//! Generador de atlas pixel-art procedural `16×16` (`256×256` RGBA8) y cargador
//! de paquetes de texturas externos (`pack_dir/blocks/<nombre>.png`).

use std::fs;
use std::io;
use std::path::Path;

use image::{ImageBuffer, Rgba, imageops::FilterType};

use crate::block::tiles;

pub const ATLAS_TILES_PER_ROW: u32 = 16;
pub const TILE_PX: u32 = 16;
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
];

/// Resultado de construir el atlas RGBA8.
#[derive(Clone, Debug)]
pub struct AtlasBuildResult {
    pub width: u32,
    pub height: u32,
    /// Píxeles en orden fila por fila RGBA8 (`256 × 256 × 4` bytes).
    pub rgba: Vec<u8>,
    pub overrides_loaded: usize,
}

/// Coordenada UV origen `(u0, v0)` de un tile en la cuadrícula `16×16` (sin inset).
#[inline]
pub fn tile_origin_uv(tile: u16) -> [f32; 2] {
    let col = (tile as u32 % ATLAS_TILES_PER_ROW) as f32;
    let row = (tile as u32 / ATLAS_TILES_PER_ROW) as f32;
    let step = 1.0 / ATLAS_TILES_PER_ROW as f32;
    [col * step, row * step]
}

/// Rectángulo UV `(u0, v0, u1, v1)` de un tile con un pequeño margen interno para evitar sangrado.
#[inline]
pub fn tile_uv_rect(tile: u16) -> (f32, f32, f32, f32) {
    let col = (tile as u32 % ATLAS_TILES_PER_ROW) as f32;
    let row = (tile as u32 / ATLAS_TILES_PER_ROW) as f32;
    let step = 1.0 / ATLAS_TILES_PER_ROW as f32;
    let inset = 0.0008;
    let u0 = col * step + inset;
    let v0 = row * step + inset;
    let u1 = (col + 1.0) * step - inset;
    let v1 = (row + 1.0) * step - inset;
    (u0, v0, u1, v1)
}

#[inline]
fn h2(seed: u32, x: u32, y: u32) -> u32 {
    let mut n = seed
        .wrapping_add(x.wrapping_mul(374_761_393))
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

#[inline]
fn clamp_c(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}

#[inline]
fn jitter_rgb(base: [u8; 3], seed: u32, x: u32, y: u32, amt: i32) -> [u8; 4] {
    let r = (h2(seed, x, y) % ((amt * 2 + 1) as u32)) as i32 - amt;
    [
        clamp_c(base[0] as i32 + r),
        clamp_c(base[1] as i32 + r),
        clamp_c(base[2] as i32 + r),
        255,
    ]
}

fn set_px(rgba: &mut [u8], tile: u16, x: u32, y: u32, color: [u8; 4]) {
    let tx = (tile as u32 % ATLAS_TILES_PER_ROW) * TILE_PX + x;
    let ty = (tile as u32 / ATLAS_TILES_PER_ROW) * TILE_PX + y;
    let idx = ((ty * ATLAS_PX + tx) * 4) as usize;
    rgba[idx..idx + 4].copy_from_slice(&color);
}

fn fill_tile(rgba: &mut [u8], tile: u16, mut f: impl FnMut(u32, u32) -> [u8; 4]) {
    for y in 0..TILE_PX {
        for x in 0..TILE_PX {
            set_px(rgba, tile, x, y, f(x, y));
        }
    }
}

fn draw_ore(rgba: &mut [u8], tile: u16, seed: u32, stone_base: [u8; 3], ore_hi: [u8; 3], ore_lo: [u8; 3]) {
    fill_tile(rgba, tile, |x, y| {
        let mut c = jitter_rgb(stone_base, seed, x, y, 14);
        let cluster = (x == 3 && y == 4)
            || (x == 4 && y == 4)
            || (x == 4 && y == 5)
            || (x == 11 && y == 3)
            || (x == 12 && y == 3)
            || (x == 11 && y == 4)
            || (x == 6 && y == 11)
            || (x == 7 && y == 11)
            || (x == 7 && y == 12)
            || (x == 12 && y == 10)
            || (x == 13 && y == 11);
        let jitter_spot = h2(seed + 9, x, y) % 37 == 0 && (1..15).contains(&x) && (1..15).contains(&y);
        if cluster || jitter_spot {
            let bright = h2(seed + 3, x, y).is_multiple_of(2);
            let oc = if bright { ore_hi } else { ore_lo };
            c = [oc[0], oc[1], oc[2], 255];
        }
        c
    });
}

fn draw_planks(rgba: &mut [u8], tile: u16, seed: u32, base: [u8; 3]) {
    fill_tile(rgba, tile, |x, y| {
        let seam_h = y % 4 == 0;
        let seam_v = ((y / 4) % 2 == 0 && x == 8) || ((y / 4) % 2 == 1 && (x == 3 || x == 12));
        if seam_h || seam_v {
            jitter_rgb([base[0].saturating_sub(42), base[1].saturating_sub(36), base[2].saturating_sub(26)], seed, x, y, 6)
        } else {
            let grain = ((h2(seed, x / 2, y) % 15) as i32) - 7;
            [
                clamp_c(base[0] as i32 + grain),
                clamp_c(base[1] as i32 + grain),
                clamp_c(base[2] as i32 + grain / 2),
                255,
            ]
        }
    });
}

fn draw_log_top(rgba: &mut [u8], tile: u16, seed: u32, bark: [u8; 3], wood: [u8; 3]) {
    fill_tile(rgba, tile, |x, y| {
        if x == 0 || x == 15 || y == 0 || y == 15 {
            jitter_rgb(bark, seed, x, y, 10)
        } else {
            let dx = (x as i32 - 7).abs().max((y as i32 - 8).abs());
            let dx2 = (x as i32 - 8).abs().max((y as i32 - 7).abs());
            let ring = dx.min(dx2);
            let shade = if ring % 2 == 0 { -12 } else { 8 };
            let mut c = jitter_rgb(wood, seed + 1, x, y, 7);
            c[0] = clamp_c(c[0] as i32 + shade);
            c[1] = clamp_c(c[1] as i32 + shade);
            c[2] = clamp_c(c[2] as i32 + shade / 2);
            c
        }
    });
}

fn draw_leaves(rgba: &mut [u8], tile: u16, seed: u32, base: [u8; 3], cut_prob: u32) {
    fill_tile(rgba, tile, |x, y| {
        let r = h2(seed, x, y) % 100;
        if r < cut_prob {
            [0, 0, 0, 0]
        } else if r > 78 {
            jitter_rgb(
                [base[0].saturating_add(28), base[1].saturating_add(30), base[2].saturating_add(16)],
                seed + 2,
                x,
                y,
                10,
            )
        } else if r < cut_prob + 22 {
            jitter_rgb(
                [base[0].saturating_sub(26), base[1].saturating_sub(24), base[2].saturating_sub(18)],
                seed + 3,
                x,
                y,
                8,
            )
        } else {
            jitter_rgb(base, seed + 4, x, y, 12)
        }
    });
}

/// Genera el atlas procedural completo `256×256` RGBA8 y sobrescribe cualquier
/// tile presente en `pack_dir/blocks/<nombre>.png`.
pub fn load_atlas_with_pack(pack_dir: Option<&Path>) -> AtlasBuildResult {
    let mut rgba = vec![0u8; (ATLAS_PX * ATLAS_PX * 4) as usize];

    // 0. Grass top (escala de grises verdosa clara para teñido por bioma)
    fill_tile(&mut rgba, tiles::GRASS_TOP, |x, y| jitter_rgb([228, 228, 228], 10, x, y, 18));

    // 2. Dirt
    fill_tile(&mut rgba, tiles::DIRT, |x, y| {
        let mut c = jitter_rgb([134, 96, 67], 12, x, y, 16);
        if h2(13, x, y).is_multiple_of(19) {
            c = [108, 102, 98, 255]; // pequeñas piedras
        }
        c
    });

    // 1. Grass side (franja superior verde sobre tierra)
    fill_tile(&mut rgba, tiles::GRASS_SIDE, |x, y| {
        let drip = 3 + (h2(11, x, 0) % 3);
        if y < drip {
            jitter_rgb([116, 174, 68], 14, x, y, 16)
        } else if y == drip {
            jitter_rgb([84, 134, 48], 15, x, y, 12)
        } else {
            let mut c = jitter_rgb([134, 96, 67], 12, x, y, 15);
            if h2(13, x, y).is_multiple_of(23) {
                c = [108, 102, 98, 255];
            }
            c
        }
    });

    // 3. Stone
    fill_tile(&mut rgba, tiles::STONE, |x, y| {
        let band = if (x + y * 3) % 7 == 0 { -6 } else { 0 };
        let mut c = jitter_rgb([128, 128, 132], 20, x, y, 13);
        c[0] = clamp_c(c[0] as i32 + band);
        c[1] = clamp_c(c[1] as i32 + band);
        c[2] = clamp_c(c[2] as i32 + band);
        c
    });

    // 4. Cobblestone
    fill_tile(&mut rgba, tiles::COBBLESTONE, |x, y| {
        let mortar = (y % 4 == 0)
            || ((y / 4) % 2 == 0 && x % 6 == 0)
            || ((y / 4) % 2 == 1 && (x + 3) % 6 == 0);
        if mortar {
            jitter_rgb([74, 74, 78], 21, x, y, 8)
        } else {
            jitter_rgb([132, 132, 136], 22, x, y, 22)
        }
    });

    // 5. Deepslate
    fill_tile(&mut rgba, tiles::DEEPSLATE, |x, y| {
        let strata = if y % 3 == 0 { -10 } else { 4 };
        let mut c = jitter_rgb([76, 78, 86], 25, x, y, 11);
        c[0] = clamp_c(c[0] as i32 + strata);
        c[1] = clamp_c(c[1] as i32 + strata);
        c[2] = clamp_c(c[2] as i32 + strata);
        c
    });

    // 6. Bedrock
    fill_tile(&mut rgba, tiles::BEDROCK, |x, y| {
        let r = h2(30, x, y) % 4;
        match r {
            0 => [34, 34, 36, 255],
            1 => [58, 58, 62, 255],
            2 => [96, 96, 102, 255],
            _ => [18, 18, 20, 255],
        }
    });

    // 7. Sand
    fill_tile(&mut rgba, tiles::SAND, |x, y| {
        let wave = ((x as i32 + y as i32 * 2) % 8 - 4).abs() * 2;
        let mut c = jitter_rgb([222, 208, 152], 31, x, y, 11);
        c[0] = clamp_c(c[0] as i32 - wave);
        c[1] = clamp_c(c[1] as i32 - wave);
        c[2] = clamp_c(c[2] as i32 - wave / 2);
        c
    });

    // 8. Gravel
    fill_tile(&mut rgba, tiles::GRAVEL, |x, y| {
        let r = h2(32, x, y) % 5;
        match r {
            0 => [102, 98, 96, 255],
            1 => [164, 156, 150, 255],
            2 => [128, 122, 118, 255],
            _ => jitter_rgb([138, 134, 132], 33, x, y, 14),
        }
    });

    // 9. Clay
    fill_tile(&mut rgba, tiles::CLAY, |x, y| jitter_rgb([156, 166, 182], 34, x, y, 10));

    // 10-13. Oak
    fill_tile(&mut rgba, tiles::OAK_LOG_SIDE, |x, y| {
        let groove = x % 4 == 0 || (h2(40, x, y / 2) % 9 == 0);
        if groove {
            jitter_rgb([82, 60, 36], 41, x, y, 9)
        } else {
            jitter_rgb([118, 90, 56], 42, x, y, 11)
        }
    });
    draw_log_top(&mut rgba, tiles::OAK_LOG_TOP, 43, [96, 70, 42], [176, 140, 88]);
    draw_planks(&mut rgba, tiles::OAK_PLANKS, 44, [168, 132, 82]);
    draw_leaves(&mut rgba, tiles::OAK_LEAVES, 45, [214, 214, 214], 22);

    // 14-17. Birch
    fill_tile(&mut rgba, tiles::BIRCH_LOG_SIDE, |x, y| {
        let knot = ((y == 3 || y == 11) && (2..6).contains(&x))
            || ((y == 7) && (9..14).contains(&x))
            || ((y == 14) && (6..10).contains(&x));
        if knot {
            jitter_rgb([56, 54, 52], 50, x, y, 10)
        } else {
            jitter_rgb([222, 218, 210], 51, x, y, 11)
        }
    });
    draw_log_top(&mut rgba, tiles::BIRCH_LOG_TOP, 52, [202, 198, 190], [198, 178, 128]);
    draw_planks(&mut rgba, tiles::BIRCH_PLANKS, 53, [200, 184, 132]);
    draw_leaves(&mut rgba, tiles::BIRCH_LEAVES, 54, [122, 168, 74], 22);

    // 18-20. Spruce
    fill_tile(&mut rgba, tiles::SPRUCE_LOG_SIDE, |x, y| {
        if x % 3 == 0 {
            jitter_rgb([46, 32, 18], 60, x, y, 6)
        } else {
            jitter_rgb([68, 48, 28], 61, x, y, 8)
        }
    });
    draw_log_top(&mut rgba, tiles::SPRUCE_LOG_TOP, 62, [50, 34, 20], [134, 102, 62]);
    draw_leaves(&mut rgba, tiles::SPRUCE_LEAVES, 63, [64, 108, 68], 20);

    // 21-22. Cactus
    fill_tile(&mut rgba, tiles::CACTUS_SIDE, |x, y| {
        let rib = x == 0 || x == 15 || x == 4 || x == 11;
        let spine = rib && y % 4 == 2;
        if spine {
            [218, 214, 172, 255]
        } else if rib {
            jitter_rgb([56, 106, 38], 70, x, y, 8)
        } else {
            jitter_rgb([82, 144, 54], 71, x, y, 10)
        }
    });
    fill_tile(&mut rgba, tiles::CACTUS_TOP, |x, y| {
        if x == 0 || x == 15 || y == 0 || y == 15 {
            [56, 106, 38, 255]
        } else {
            jitter_rgb([96, 158, 64], 72, x, y, 10)
        }
    });

    // 23. Water (semitransparente)
    fill_tile(&mut rgba, tiles::WATER, |x, y| {
        let shimmer = ((x * 2 + y) % 8 == 0) || ((x + y * 3) % 13 == 0);
        if shimmer {
            [92, 162, 238, 210]
        } else {
            let mut c = jitter_rgb([46, 114, 214], 80, x, y, 12);
            c[3] = 195;
            c
        }
    });

    // 24. Lava
    fill_tile(&mut rgba, tiles::LAVA, |x, y| {
        let r = h2(81, x / 2, y / 2) % 10;
        if r < 2 {
            [255, 232, 110, 255]
        } else if r < 6 {
            jitter_rgb([244, 118, 24], 82, x, y, 18)
        } else {
            jitter_rgb([204, 56, 16], 83, x, y, 14)
        }
    });

    // 25-29. Ores
    draw_ore(&mut rgba, tiles::COAL_ORE, 90, [128, 128, 132], [44, 44, 48], [22, 22, 26]);
    draw_ore(&mut rgba, tiles::IRON_ORE, 91, [128, 128, 132], [224, 192, 166], [174, 134, 108]);
    draw_ore(&mut rgba, tiles::GOLD_ORE, 92, [128, 128, 132], [255, 228, 76], [218, 166, 36]);
    draw_ore(&mut rgba, tiles::DIAMOND_ORE, 93, [128, 128, 132], [116, 250, 240], [52, 198, 206]);
    draw_ore(&mut rgba, tiles::REDSTONE_ORE, 94, [128, 128, 132], [255, 62, 48], [178, 24, 24]);

    // 30. Glass
    fill_tile(&mut rgba, tiles::GLASS, |x, y| {
        if x == 0 || x == 15 || y == 0 || y == 15 {
            [204, 232, 244, 255]
        } else if (x == 3 && y == 3) || (x == 4 && y == 2) || (x == 12 && y == 11) || (x == 11 && y == 12) {
            [242, 250, 255, 235]
        } else {
            [0, 0, 0, 0]
        }
    });

    // 31-32. Crafting table
    fill_tile(&mut rgba, tiles::CRAFTING_TABLE_TOP, |x, y| {
        if x == 0 || x == 15 || y == 0 || y == 15 {
            [114, 72, 36, 255]
        } else if x == 5 || x == 10 || y == 5 || y == 10 {
            [72, 46, 24, 255]
        } else {
            jitter_rgb([168, 122, 70], 100, x, y, 12)
        }
    });
    fill_tile(&mut rgba, tiles::CRAFTING_TABLE_SIDE, |x, y| {
        if y < 3 {
            jitter_rgb([150, 102, 54], 101, x, y, 10)
        } else if (4..12).contains(&x) && (5..12).contains(&y) && (x == 6 || x == 7 || y == 6) {
            jitter_rgb([128, 132, 138], 102, x, y, 10)
        } else {
            jitter_rgb([164, 128, 78], 103, x, y, 10)
        }
    });

    // 33-35. Furnace
    fill_tile(&mut rgba, tiles::FURNACE_TOP, |x, y| {
        if x == 0 || x == 15 || y == 0 || y == 15 {
            [86, 86, 90, 255]
        } else {
            jitter_rgb([126, 126, 130], 110, x, y, 12)
        }
    });
    fill_tile(&mut rgba, tiles::FURNACE_SIDE, |x, y| {
        if y == 0 || y == 15 || x == 0 || x == 15 {
            [86, 86, 90, 255]
        } else {
            jitter_rgb([124, 124, 128], 111, x, y, 16)
        }
    });
    fill_tile(&mut rgba, tiles::FURNACE_FRONT, |x, y| {
        if (4..12).contains(&x) && (3..8).contains(&y) {
            [28, 26, 26, 255] // boca superior
        } else if (5..11).contains(&x) && (10..14).contains(&y) {
            [24, 22, 24, 255] // fogón inferior
        } else if y == 0 || y == 15 || x == 0 || x == 15 {
            [86, 86, 90, 255]
        } else {
            jitter_rgb([126, 126, 130], 112, x, y, 16)
        }
    });

    // 36. Torch (franja superior completa de llama para cubrir todo el extremo 3D del poste)
    fill_tile(&mut rgba, tiles::TORCH, |x, y| {
        if y <= 3 {
            if (4..12).contains(&x) && (1..3).contains(&y) {
                [255, 250, 182, 255]
            } else {
                [255, 168, 42, 255]
            }
        } else if y == 4 {
            [218, 118, 30, 255]
        } else {
            jitter_rgb([138, 96, 52], 120, x, y, 10)
        }
    });

    // 37. Glowstone
    fill_tile(&mut rgba, tiles::GLOWSTONE, |x, y| {
        let r = h2(121, x, y) % 5;
        match r {
            0 => [255, 246, 186, 255],
            1 => [246, 206, 96, 255],
            2 => [206, 152, 62, 255],
            _ => jitter_rgb([238, 198, 104], 122, x, y, 18),
        }
    });

    // 38. Bricks
    fill_tile(&mut rgba, tiles::BRICKS, |x, y| {
        let mortar = y % 4 == 0
            || ((y / 4) % 2 == 0 && x % 8 == 0)
            || ((y / 4) % 2 == 1 && (x + 4) % 8 == 0);
        if mortar {
            jitter_rgb([204, 196, 186], 130, x, y, 8)
        } else {
            jitter_rgb([166, 78, 60], 131, x, y, 18)
        }
    });

    // 39. Stone bricks
    fill_tile(&mut rgba, tiles::STONE_BRICKS, |x, y| {
        let mortar = y == 0 || y == 8
            || (y < 8 && x == 0)
            || (y >= 8 && x == 8);
        if mortar {
            jitter_rgb([84, 84, 88], 132, x, y, 8)
        } else {
            jitter_rgb([134, 134, 138], 133, x, y, 12)
        }
    });

    // 40. Snow
    fill_tile(&mut rgba, tiles::SNOW, |x, y| jitter_rgb([244, 248, 252], 140, x, y, 8));

    // 41. Ice
    fill_tile(&mut rgba, tiles::ICE, |x, y| {
        let glint = (x + y == 7) || (x + y == 18) || (x + y == 8 && x > 3 && x < 9);
        if glint {
            [218, 240, 255, 225]
        } else {
            let mut c = jitter_rgb([146, 198, 246], 141, x, y, 10);
            c[3] = 205;
            c
        }
    });

    // 42. Tall grass (cutout)
    fill_tile(&mut rgba, tiles::TALL_GRASS, |x, y| {
        let blade = (x == 2 && y > 7)
            || (x == 3 && y > 5)
            || (x == 5 && y > 8)
            || (x == 6 && y > 3)
            || (x == 7 && y > 6)
            || (x == 9 && y > 2)
            || (x == 10 && y > 6)
            || (x == 12 && y > 4)
            || (x == 13 && y > 8);
        if blade {
            jitter_rgb([214, 226, 206], 150, x, y, 16)
        } else {
            [0, 0, 0, 0]
        }
    });

    // 43. Poppy (cutout)
    fill_tile(&mut rgba, tiles::POPPY, |x, y| {
        if (6..10).contains(&x) && (4..8).contains(&y) {
            if x == 7 && y == 5 {
                [250, 96, 68, 255]
            } else {
                [214, 34, 34, 255]
            }
        } else if (x == 7 || x == 8) && y >= 8 {
            [52, 128, 42, 255]
        } else if (x == 6 && y == 11) || (x == 9 && y == 12) {
            [62, 146, 48, 255]
        } else {
            [0, 0, 0, 0]
        }
    });

    // 44. Dandelion (cutout)
    fill_tile(&mut rgba, tiles::DANDELION, |x, y| {
        if (6..10).contains(&x) && (5..9).contains(&y) {
            if x == 7 && y == 6 {
                [255, 244, 126, 255]
            } else {
                [246, 214, 42, 255]
            }
        } else if (x == 7 || x == 8) && y >= 9 {
            [52, 134, 42, 255]
        } else {
            [0, 0, 0, 0]
        }
    });

    // 45. Dead bush (cutout)
    fill_tile(&mut rgba, tiles::DEAD_BUSH, |x, y| {
        let twig = ((x == 7 || x == 8) && y > 6)
            || (x + y == 17 && y > 5 && y < 12)
            || (x.abs_diff(7) == 12u32.saturating_sub(y) && y > 4 && y < 12);
        if twig {
            jitter_rgb([128, 86, 48], 151, x, y, 10)
        } else {
            [0, 0, 0, 0]
        }
    });

    // 46. Oak sapling (cutout)
    fill_tile(&mut rgba, tiles::OAK_SAPLING, |x, y| {
        if (7..9).contains(&x) && y >= 9 {
            [114, 78, 42, 255]
        } else if (4..12).contains(&x) && (3..10).contains(&y) && h2(152, x, y) % 10 > 2 {
            jitter_rgb([74, 146, 46], 153, x, y, 18)
        } else {
            [0, 0, 0, 0]
        }
    });

    // 47. Obsidian (roca volcánica negro-púrpura con destellos amatista)
    fill_tile(&mut rgba, tiles::OBSIDIAN, |x, y| {
        let r = h2(160, x, y) % 16;
        if r == 0 || (x.wrapping_add(y * 3) % 19 == 0 && r < 4) {
            [86, 52, 128, 255]
        } else if r < 3 {
            [52, 34, 78, 255]
        } else if r < 7 {
            jitter_rgb([28, 18, 42], 161, x, y, 8)
        } else {
            jitter_rgb([16, 12, 24], 162, x, y, 6)
        }
    });

    // 48. Furnace front lit (horno encendido con fuego naranja/amarillo en el fogón)
    fill_tile(&mut rgba, tiles::FURNACE_FRONT_LIT, |x, y| {
        if (4..12).contains(&x) && (3..8).contains(&y) {
            [28, 26, 26, 255] // boca superior
        } else if (5..11).contains(&x) && (10..14).contains(&y) {
            if (6..10).contains(&x) && (11..14).contains(&y) {
                if (7..9).contains(&x) && y >= 12 {
                    [255, 246, 168, 255]
                } else {
                    [255, 168, 36, 255]
                }
            } else {
                [214, 72, 20, 255]
            }
        } else if y == 0 || y == 15 || x == 0 || x == 15 {
            [86, 86, 90, 255]
        } else {
            jitter_rgb([126, 126, 130], 112, x, y, 16)
        }
    });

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
                let resized = img
                    .to_rgba8();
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

/// Exporta el atlas completo a un archivo PNG.
pub fn export_atlas_png(atlas: &AtlasBuildResult, path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let img: ImageBuffer<Rgba<u8>, Vec<u8>> =
        ImageBuffer::from_raw(atlas.width, atlas.height, atlas.rgba.clone())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "tamaño de atlas inválido"))?;
    img.save(path)
        .map_err(io::Error::other)
}

/// Exporta cada tile como PNG individual `16×16` en `dir/blocks/<nombre>.png`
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
