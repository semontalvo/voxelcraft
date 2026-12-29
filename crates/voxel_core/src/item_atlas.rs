//! Hoja de íconos **32×32** para inventario, hotbar, crafteo, horno y HUD (`1024×1024` RGBA8, 32×32 celdas).
//!
//! - Índices `0..=199`: Bloques renderizados en **3D isométrico real** desde el atlas de bloques `32×32`
//!   (o sprite plano centrado para flores, antorcha, fuego, puertas, carteles y componentes planos).
//! - Índices `200..=499`: Sprites pixel-art `32×32` para materiales, comidas, cubos, herramientas, pociones y armaduras.
//! - Índices `600..=699`: Íconos HUD (corazones, muslos, armadura, burbujas, fuego, flecha, retrato, orbe XP).

use crate::atlas::AtlasBuildResult;
use crate::block::{BlockId, BlockShape, tiles};
use crate::inventory::ItemId;

pub const ITEM_ATLAS_COLS: u32 = 32;
pub const ITEM_TILE_PX: u32 = 32;
pub const ITEM_ATLAS_PX: u32 = ITEM_ATLAS_COLS * ITEM_TILE_PX;

/// Índices de íconos HUD/UI dentro del `item_atlas`.
pub mod hud_icons {
    pub const HEART_FULL: usize = 600;
    pub const HEART_HALF: usize = 601;
    pub const HEART_EMPTY: usize = 602;
    pub const FOOD_FULL: usize = 603;
    pub const FOOD_HALF: usize = 604;
    pub const FOOD_EMPTY: usize = 605;
    pub const BUBBLE_FULL: usize = 606;
    pub const BUBBLE_POP: usize = 607;
    pub const FLAME_EMPTY: usize = 608;
    pub const FLAME_FULL: usize = 609;
    pub const ARROW_EMPTY: usize = 610;
    pub const ARROW_FULL: usize = 611;
    pub const PLAYER_PORTRAIT: usize = 612;
    pub const ARMOR_FULL: usize = 613;
    pub const ARMOR_HALF: usize = 614;
    pub const ARMOR_EMPTY: usize = 615;
    pub const SHIELD_SLOT: usize = 616;
    pub const XP_ORB: usize = 617;
}

/// Índices de sprites para ítems no-bloque (`200..=499`).
pub mod item_sprites {
    pub const STICK: usize = 200;
    pub const COAL: usize = 201;
    pub const CHARCOAL: usize = 202;
    pub const RAW_IRON: usize = 203;
    pub const IRON_INGOT: usize = 204;
    pub const RAW_GOLD: usize = 205;
    pub const GOLD_INGOT: usize = 206;
    pub const DIAMOND: usize = 207;
    pub const REDSTONE: usize = 208;
    pub const BRICK: usize = 209;
    pub const APPLE: usize = 210;
    pub const BREAD: usize = 211;
    pub const RAW_BEEF: usize = 212;
    pub const COOKED_BEEF: usize = 213;
    pub const RAW_PORK: usize = 214;
    pub const COOKED_PORK: usize = 215;
    pub const BUCKET: usize = 216;
    pub const WATER_BUCKET: usize = 217;
    pub const LAVA_BUCKET: usize = 218;
    pub const FLINT: usize = 219;
    pub const FLINT_AND_STEEL: usize = 220;
    pub const VOID_PEARL: usize = 221;
    pub const BLAZE_ROD: usize = 222;
    pub const BLAZE_POWDER: usize = 223;
    pub const VOID_EYE: usize = 224;
    pub const BOW: usize = 225;
    pub const ARROW: usize = 226;

    pub const WOOD_PICKAXE: usize = 232;
    pub const WOOD_AXE: usize = 233;
    pub const WOOD_SHOVEL: usize = 234;
    pub const WOOD_SWORD: usize = 235;
    pub const STONE_PICKAXE: usize = 236;
    pub const STONE_AXE: usize = 237;
    pub const STONE_SHOVEL: usize = 238;
    pub const STONE_SWORD: usize = 239;
    pub const IRON_PICKAXE: usize = 240;
    pub const IRON_AXE: usize = 241;
    pub const IRON_SHOVEL: usize = 242;
    pub const IRON_SWORD: usize = 243;
    pub const DIAMOND_PICKAXE: usize = 244;
    pub const DIAMOND_AXE: usize = 245;
    pub const DIAMOND_SHOVEL: usize = 246;
    pub const DIAMOND_SWORD: usize = 247;

    // v2.0.0 sprites
    pub const WOOD_HOE: usize = 248;
    pub const STONE_HOE: usize = 249;
    pub const IRON_HOE: usize = 250;
    pub const DIAMOND_HOE: usize = 251;
    pub const GUNPOWDER: usize = 252;
    pub const STRING: usize = 253;
    pub const LEATHER: usize = 254;
    pub const BONE: usize = 255;
    pub const BONE_MEAL: usize = 256;
    pub const BOOK: usize = 257;
    pub const EMERALD: usize = 258;
    pub const WHEAT: usize = 259;
    pub const WHEAT_SEEDS: usize = 260;
    pub const CARROT: usize = 261;
    pub const GOLDEN_CARROT: usize = 262;
    pub const GOLDEN_APPLE: usize = 263;
    pub const RAW_MUTTON: usize = 264;
    pub const COOKED_MUTTON: usize = 265;
    pub const ROTTEN_FLESH: usize = 266;
    pub const GLASS_BOTTLE: usize = 267;
    pub const POTION_HEALING: usize = 268;
    pub const POTION_REGEN: usize = 269;
    pub const POTION_SPEED: usize = 270;
    pub const POTION_STRENGTH: usize = 271;
    pub const POTION_FIRE_RES: usize = 272;
    pub const POTION_NIGHT: usize = 273;
    pub const COMPASS: usize = 274;
    pub const SHIELD: usize = 275;
    pub const SHEARS: usize = 276;
    pub const LEATHER_HELMET: usize = 280;
    pub const LEATHER_CHESTPLATE: usize = 281;
    pub const LEATHER_LEGGINGS: usize = 282;
    pub const LEATHER_BOOTS: usize = 283;
    pub const IRON_HELMET: usize = 284;
    pub const IRON_CHESTPLATE: usize = 285;
    pub const IRON_LEGGINGS: usize = 286;
    pub const IRON_BOOTS: usize = 287;
    pub const DIAMOND_HELMET: usize = 288;
    pub const DIAMOND_CHESTPLATE: usize = 289;
    pub const DIAMOND_LEGGINGS: usize = 290;
    pub const DIAMOND_BOOTS: usize = 291;
}

/// Devuelve el índice de celda (`0..1024`) en la hoja `item_atlas` para un `ItemId`.
pub fn item_sprite_index(item: ItemId) -> usize {
    if (item.0 as usize) < crate::block::BLOCK_COUNT && item.0 > 0 {
        return item.0 as usize;
    }
    match item {
        ItemId::STICK => item_sprites::STICK,
        ItemId::COAL => item_sprites::COAL,
        ItemId::CHARCOAL => item_sprites::CHARCOAL,
        ItemId::RAW_IRON => item_sprites::RAW_IRON,
        ItemId::IRON_INGOT => item_sprites::IRON_INGOT,
        ItemId::RAW_GOLD => item_sprites::RAW_GOLD,
        ItemId::GOLD_INGOT => item_sprites::GOLD_INGOT,
        ItemId::DIAMOND => item_sprites::DIAMOND,
        ItemId::REDSTONE => item_sprites::REDSTONE,
        ItemId::BRICK => item_sprites::BRICK,
        ItemId::APPLE => item_sprites::APPLE,
        ItemId::BREAD => item_sprites::BREAD,
        ItemId::RAW_BEEF => item_sprites::RAW_BEEF,
        ItemId::COOKED_BEEF => item_sprites::COOKED_BEEF,
        ItemId::RAW_PORK => item_sprites::RAW_PORK,
        ItemId::COOKED_PORK => item_sprites::COOKED_PORK,
        ItemId::BUCKET => item_sprites::BUCKET,
        ItemId::WATER_BUCKET => item_sprites::WATER_BUCKET,
        ItemId::LAVA_BUCKET => item_sprites::LAVA_BUCKET,
        ItemId::FLINT => item_sprites::FLINT,
        ItemId::FLINT_AND_STEEL => item_sprites::FLINT_AND_STEEL,
        ItemId::VOID_PEARL => item_sprites::VOID_PEARL,
        ItemId::BLAZE_ROD => item_sprites::BLAZE_ROD,
        ItemId::BLAZE_POWDER => item_sprites::BLAZE_POWDER,
        ItemId::VOID_EYE => item_sprites::VOID_EYE,
        ItemId::BOW => item_sprites::BOW,
        ItemId::ARROW => item_sprites::ARROW,
        ItemId::WOOD_PICKAXE => item_sprites::WOOD_PICKAXE,
        ItemId::WOOD_AXE => item_sprites::WOOD_AXE,
        ItemId::WOOD_SHOVEL => item_sprites::WOOD_SHOVEL,
        ItemId::WOOD_SWORD => item_sprites::WOOD_SWORD,
        ItemId::STONE_PICKAXE => item_sprites::STONE_PICKAXE,
        ItemId::STONE_AXE => item_sprites::STONE_AXE,
        ItemId::STONE_SHOVEL => item_sprites::STONE_SHOVEL,
        ItemId::STONE_SWORD => item_sprites::STONE_SWORD,
        ItemId::IRON_PICKAXE => item_sprites::IRON_PICKAXE,
        ItemId::IRON_AXE => item_sprites::IRON_AXE,
        ItemId::IRON_SHOVEL => item_sprites::IRON_SHOVEL,
        ItemId::IRON_SWORD => item_sprites::IRON_SWORD,
        ItemId::DIAMOND_PICKAXE => item_sprites::DIAMOND_PICKAXE,
        ItemId::DIAMOND_AXE => item_sprites::DIAMOND_AXE,
        ItemId::DIAMOND_SHOVEL => item_sprites::DIAMOND_SHOVEL,
        ItemId::DIAMOND_SWORD => item_sprites::DIAMOND_SWORD,
        ItemId::WOOD_HOE => item_sprites::WOOD_HOE,
        ItemId::STONE_HOE => item_sprites::STONE_HOE,
        ItemId::IRON_HOE => item_sprites::IRON_HOE,
        ItemId::DIAMOND_HOE => item_sprites::DIAMOND_HOE,
        ItemId::GUNPOWDER => item_sprites::GUNPOWDER,
        ItemId::STRING => item_sprites::STRING,
        ItemId::LEATHER => item_sprites::LEATHER,
        ItemId::BONE => item_sprites::BONE,
        ItemId::BONE_MEAL => item_sprites::BONE_MEAL,
        ItemId::BOOK => item_sprites::BOOK,
        ItemId::EMERALD => item_sprites::EMERALD,
        ItemId::WHEAT => item_sprites::WHEAT,
        ItemId::WHEAT_SEEDS => item_sprites::WHEAT_SEEDS,
        ItemId::CARROT => item_sprites::CARROT,
        ItemId::GOLDEN_CARROT => item_sprites::GOLDEN_CARROT,
        ItemId::GOLDEN_APPLE => item_sprites::GOLDEN_APPLE,
        ItemId::RAW_MUTTON => item_sprites::RAW_MUTTON,
        ItemId::COOKED_MUTTON => item_sprites::COOKED_MUTTON,
        ItemId::ROTTEN_FLESH => item_sprites::ROTTEN_FLESH,
        ItemId::GLASS_BOTTLE => item_sprites::GLASS_BOTTLE,
        ItemId::POTION_HEALING => item_sprites::POTION_HEALING,
        ItemId::POTION_REGEN => item_sprites::POTION_REGEN,
        ItemId::POTION_SPEED => item_sprites::POTION_SPEED,
        ItemId::POTION_STRENGTH => item_sprites::POTION_STRENGTH,
        ItemId::POTION_FIRE_RES => item_sprites::POTION_FIRE_RES,
        ItemId::POTION_NIGHT => item_sprites::POTION_NIGHT,
        ItemId::COMPASS => item_sprites::COMPASS,
        ItemId::SHIELD => item_sprites::SHIELD,
        ItemId::SHEARS => item_sprites::SHEARS,
        ItemId::LEATHER_HELMET => item_sprites::LEATHER_HELMET,
        ItemId::LEATHER_CHESTPLATE => item_sprites::LEATHER_CHESTPLATE,
        ItemId::LEATHER_LEGGINGS => item_sprites::LEATHER_LEGGINGS,
        ItemId::LEATHER_BOOTS => item_sprites::LEATHER_BOOTS,
        ItemId::IRON_HELMET => item_sprites::IRON_HELMET,
        ItemId::IRON_CHESTPLATE => item_sprites::IRON_CHESTPLATE,
        ItemId::IRON_LEGGINGS => item_sprites::IRON_LEGGINGS,
        ItemId::IRON_BOOTS => item_sprites::IRON_BOOTS,
        ItemId::DIAMOND_HELMET => item_sprites::DIAMOND_HELMET,
        ItemId::DIAMOND_CHESTPLATE => item_sprites::DIAMOND_CHESTPLATE,
        ItemId::DIAMOND_LEGGINGS => item_sprites::DIAMOND_LEGGINGS,
        ItemId::DIAMOND_BOOTS => item_sprites::DIAMOND_BOOTS,
        _ => 1,
    }
}

#[inline]
fn clamp_u8(v: f32) -> u8 {
    v.clamp(0.0, 255.0).round() as u8
}

#[inline]
pub(crate) fn set_cell_px(rgba: &mut [u8], cell: usize, x: u32, y: u32, c: [u8; 4]) {
    if x >= ITEM_TILE_PX || y >= ITEM_TILE_PX {
        return;
    }
    let ox = (cell as u32 % ITEM_ATLAS_COLS) * ITEM_TILE_PX;
    let oy = (cell as u32 / ITEM_ATLAS_COLS) * ITEM_TILE_PX;
    let idx = (((oy + y) * ITEM_ATLAS_PX + (ox + x)) * 4) as usize;
    rgba[idx..idx + 4].copy_from_slice(&c);
}

#[inline]
fn get_cell_px(rgba: &[u8], cell: usize, x: u32, y: u32) -> [u8; 4] {
    let ox = (cell as u32 % ITEM_ATLAS_COLS) * ITEM_TILE_PX;
    let oy = (cell as u32 / ITEM_ATLAS_COLS) * ITEM_TILE_PX;
    let idx = (((oy + y) * ITEM_ATLAS_PX + (ox + x)) * 4) as usize;
    [rgba[idx], rgba[idx + 1], rgba[idx + 2], rgba[idx + 3]]
}

pub(crate) fn outline_cell(rgba: &mut [u8], cell: usize, color: [u8; 4]) {
    let mut copy = [[0u8; 4]; 32 * 32];
    for y in 0..32 {
        for x in 0..32 {
            copy[(y * 32 + x) as usize] = get_cell_px(rgba, cell, x, y);
        }
    }
    for y in 1..31 {
        for x in 1..31 {
            if copy[(y * 32 + x) as usize][3] == 0 {
                let adj = copy[((y - 1) * 32 + x) as usize][3] > 20
                    || copy[((y + 1) * 32 + x) as usize][3] > 20
                    || copy[(y * 32 + x - 1) as usize][3] > 20
                    || copy[(y * 32 + x + 1) as usize][3] > 20;
                if adj {
                    set_cell_px(rgba, cell, x, y, color);
                }
            }
        }
    }
}

fn render_isometric_block(rgba: &mut [u8], cell: usize, block_atlas: &AtlasBuildResult, block: BlockId) {
    let def = block.def();
    if def.shape == BlockShape::Torch {
        // Antorcha delgada centrada con llama brillante
        for y in 12..29 {
            for x in 14..18 {
                let c = if x == 14 { [164, 118, 66, 255] } else if x == 17 { [102, 68, 34, 255] } else { [138, 94, 48, 255] };
                set_cell_px(rgba, cell, x, y, c);
            }
        }
        for y in 5..13 {
            for x in 12..20 {
                let dx = (x as f32 - 15.5).abs();
                let h = (12 - y) as f32 / 7.0;
                if dx <= (1.0 - h * 0.55) * 3.8 {
                    let c = if y >= 8 && dx <= 1.5 {
                        [255, 252, 186, 255]
                    } else if y >= 7 {
                        [255, 174, 38, 255]
                    } else {
                        [238, 96, 22, 255]
                    };
                    set_cell_px(rgba, cell, x, y, c);
                }
            }
        }
        outline_cell(rgba, cell, [28, 18, 12, 230]);
        return;
    }
    if def.shape == BlockShape::Cross
        || matches!(
            block,
            BlockId::LADDER
                | BlockId::OAK_DOOR_CLOSED
                | BlockId::SIGN
                | BlockId::REDSTONE_WIRE_OFF
                | BlockId::LEVER_OFF
                | BlockId::BREWING_STAND
                | BlockId::HOPPER
        )
    {
        // Sprite plano centrado
        for y in 0..32 {
            for x in 0..32 {
                let mut s = block_atlas.sample_tile(def.tiles.side, x, y);
                if def.tint_all && s[3] > 0 {
                    s[0] = clamp_u8(s[0] as f32 * 0.54);
                    s[1] = clamp_u8(s[1] as f32 * 0.85);
                    s[2] = clamp_u8(s[2] as f32 * 0.34);
                }
                if s[3] > 10 {
                    set_cell_px(rgba, cell, x, y, s);
                }
            }
        }
        return;
    }

    let cx = 16.0f32;
    let cy = 16.0f32;
    let scale = 13.0f32;

    for py in 0..32 {
        for px in 0..32 {
            let x = (px as f32 + 0.5 - cx) / scale;
            let y = (py as f32 + 0.5 - cy) / scale;
            let mut out: Option<[u8; 4]> = None;

            // Cara superior: vértices (0,-1), (1,-0.5), (0,0), (-1,-0.5)
            let yt = y + 1.0;
            let ut = 0.5 * (x + 2.0 * yt);
            let vt = 0.5 * (-x + 2.0 * yt);
            if (0.0..=1.0).contains(&ut) && (0.0..=1.0).contains(&vt) {
                let mut s = block_atlas.sample_tile(
                    def.tiles.top,
                    (ut * 31.0).round() as u32,
                    (vt * 31.0).round() as u32,
                );
                if def.tint_top || def.tint_all {
                    s[0] = clamp_u8(s[0] as f32 * 0.58);
                    s[1] = clamp_u8(s[1] as f32 * 0.84);
                    s[2] = clamp_u8(s[2] as f32 * 0.34);
                }
                if s[3] > 10 {
                    out = Some(s);
                }
            }

            // Cara izquierda (luz media 0.82)
            if out.is_none() && (-1.0..=0.0).contains(&x) {
                let u = x + 1.0;
                let v = y - 0.5 * x;
                if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                    let mut s = block_atlas.sample_tile(
                        def.tiles.side,
                        (u * 31.0).round() as u32,
                        (v * 31.0).round() as u32,
                    );
                    if def.tint_all {
                        s[0] = clamp_u8(s[0] as f32 * 0.58);
                        s[1] = clamp_u8(s[1] as f32 * 0.82);
                        s[2] = clamp_u8(s[2] as f32 * 0.34);
                    }
                    if s[3] > 10 {
                        s[0] = clamp_u8(s[0] as f32 * 0.82);
                        s[1] = clamp_u8(s[1] as f32 * 0.82);
                        s[2] = clamp_u8(s[2] as f32 * 0.82);
                        out = Some(s);
                    }
                }
            }

            // Cara derecha (sombra 0.62)
            if out.is_none() && (0.0..=1.0).contains(&x) {
                let u = x;
                let v = y + 0.5 * x;
                if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                    let mut s = block_atlas.sample_tile(
                        def.tiles.side,
                        (u * 31.0).round() as u32,
                        (v * 31.0).round() as u32,
                    );
                    if def.tint_all {
                        s[0] = clamp_u8(s[0] as f32 * 0.58);
                        s[1] = clamp_u8(s[1] as f32 * 0.82);
                        s[2] = clamp_u8(s[2] as f32 * 0.34);
                    }
                    if s[3] > 10 {
                        s[0] = clamp_u8(s[0] as f32 * 0.62);
                        s[1] = clamp_u8(s[1] as f32 * 0.62);
                        s[2] = clamp_u8(s[2] as f32 * 0.62);
                        out = Some(s);
                    }
                }
            }

            if let Some(c) = out {
                set_cell_px(rgba, cell, px, py, c);
            }
        }
    }
    outline_cell(rgba, cell, [22, 20, 26, 220]);
}

pub(crate) fn fill_ellipse(
    rgba: &mut [u8],
    cell: usize,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    hi: [u8; 4],
    mid: [u8; 4],
    lo: [u8; 4],
) {
    for y in 0..32 {
        for x in 0..32 {
            let nx = (x as f32 + 0.5 - cx) / rx;
            let ny = (y as f32 + 0.5 - cy) / ry;
            let d = nx * nx + ny * ny;
            if d <= 1.0 {
                let c = if nx + ny < -0.45 {
                    hi
                } else if nx + ny > 0.45 {
                    lo
                } else {
                    mid
                };
                set_cell_px(rgba, cell, x, y, c);
            }
        }
    }
}

pub(crate) fn draw_line(rgba: &mut [u8], cell: usize, x0: i32, y0: i32, x1: i32, y1: i32, thick: i32, c: [u8; 4]) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = (x0 as f32 + (x1 - x0) as f32 * t).round() as i32;
        let y = (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
        for dy in -thick..=thick {
            for dx in -thick..=thick {
                let px = x + dx;
                let py = y + dy;
                if (0..32).contains(&px) && (0..32).contains(&py) {
                    set_cell_px(rgba, cell, px as u32, py as u32, c);
                }
            }
        }
    }
}

fn draw_ingot(rgba: &mut [u8], cell: usize, hi: [u8; 4], mid: [u8; 4], lo: [u8; 4]) {
    for y in 11..22 {
        let inset = if y < 14 { 3 - (y - 11) } else { 0 };
        for x in (6 + inset)..(26 - inset) {
            let c = if y <= 13 || (y == 14 && x < 22) {
                hi
            } else if y >= 19 || x >= 23 {
                lo
            } else {
                mid
            };
            set_cell_px(rgba, cell, x, y, c);
        }
    }
    outline_cell(rgba, cell, [24, 22, 26, 255]);
}

pub(crate) fn draw_tool(
    rgba: &mut [u8],
    cell: usize,
    kind: u8, // 0=pickaxe, 1=axe, 2=shovel, 3=sword, 4=hoe
    hi: [u8; 4],
    mid: [u8; 4],
    lo: [u8; 4],
) {
    let wood_hi = [166, 118, 66, 255];
    let wood_lo = [104, 68, 34, 255];

    // Mango diagonal
    draw_line(rgba, cell, 6, 25, 21, 10, 1, wood_lo);
    draw_line(rgba, cell, 6, 24, 20, 10, 0, wood_hi);

    match kind {
        0 => {
            // Pico curvado arriba-derecha
            for x in 9..26 {
                for y in 5..21 {
                    let arc = ((x as f32 - 12.0).powi(2) + (y as f32 - 19.0).powi(2)).sqrt();
                    if (11.2..=15.0).contains(&arc) && x >= y + 2 && x + y >= 22 && x + y <= 38 {
                        let c = if arc > 13.7 { hi } else if arc < 12.2 { lo } else { mid };
                        set_cell_px(rgba, cell, x, y, c);
                    }
                }
            }
        }
        1 => {
            // Hacha con hoja ancha
            for y in 5..17 {
                for x in 14..26 {
                    let dx = x as i32 - 19;
                    let dy = y as i32 - 11;
                    if dx * dx + dy * dy <= 34 && (x >= 16 || y <= 12) && x + y <= 35 {
                        let c = if y <= 7 || x >= 23 { hi } else if y >= 14 { lo } else { mid };
                        set_cell_px(rgba, cell, x, y, c);
                    }
                }
            }
        }
        2 => {
            // Pala ovalada
            fill_ellipse(rgba, cell, 22.0, 9.0, 5.2, 5.8, hi, mid, lo);
        }
        4 => {
            // Azada: hoja curvada hacia un solo lado
            draw_line(rgba, cell, 14, 7, 23, 10, 2, mid);
            draw_line(rgba, cell, 13, 6, 22, 9, 0, hi);
            draw_line(rgba, cell, 19, 10, 24, 15, 1, lo);
        }
        _ => {
            // Espada: hoja brillante + guarda cruzada + pomo
            draw_line(rgba, cell, 11, 20, 26, 5, 2, mid);
            draw_line(rgba, cell, 12, 18, 26, 4, 1, hi);
            draw_line(rgba, cell, 13, 21, 25, 9, 0, lo);
            // Guarda
            draw_line(rgba, cell, 8, 16, 15, 23, 1, [122, 86, 44, 255]);
            draw_line(rgba, cell, 5, 26, 7, 24, 1, [158, 162, 172, 255]);
        }
    }
    outline_cell(rgba, cell, [24, 20, 26, 255]);
}

fn draw_bucket(rgba: &mut [u8], cell: usize, liquid: Option<([u8; 4], [u8; 4])>) {
    // Cuerpo metálico trapezoidal
    for y in 11..27 {
        let shrink = (y - 11) / 4;
        for x in (8 + shrink)..(24 - shrink) {
            let shade = if x < 13 {
                [214, 220, 230, 255]
            } else if x > 18 {
                [128, 134, 146, 255]
            } else {
                [172, 178, 188, 255]
            };
            set_cell_px(rgba, cell, x, y, shade);
        }
    }
    // Interior o líquido
    for y in 9..14 {
        for x in 9..23 {
            let nx = (x as f32 - 15.5) / 6.8;
            let ny = (y as f32 - 11.2) / 2.6;
            if nx * nx + ny * ny <= 1.0 {
                let c = if let Some((hi, lo)) = liquid {
                    if ny < -0.1 { hi } else { lo }
                } else {
                    [58, 62, 70, 255]
                };
                set_cell_px(rgba, cell, x, y, c);
            }
        }
    }
    // Asa
    draw_line(rgba, cell, 9, 10, 12, 6, 0, [110, 114, 126, 255]);
    draw_line(rgba, cell, 22, 10, 19, 6, 0, [110, 114, 126, 255]);
    draw_line(rgba, cell, 12, 6, 19, 6, 0, [148, 154, 166, 255]);
    outline_cell(rgba, cell, [26, 26, 30, 255]);
}

fn draw_heart(rgba: &mut [u8], cell: usize, mode: u8) {
    // mode: 0=full, 1=half, 2=empty
    for y in 0..32 {
        for x in 0..32 {
            let lx = (x as f32 + 0.5 - 10.5) / 6.2;
            let rx = (x as f32 + 0.5 - 21.5) / 6.2;
            let ly = (y as f32 + 0.5 - 12.0) / 6.2;
            let in_lobe = (lx * lx + ly * ly <= 1.0) || (rx * rx + ly * ly <= 1.0);
            let in_bridge = y >= 9 && y <= 15 && x >= 11 && x <= 20;
            let in_tip = y >= 13 && y <= 27 && (x as f32 + 0.5 - 16.0).abs() <= (27.2 - y as f32) * 0.88;
            if in_lobe || in_bridge || in_tip {
                let filled = mode == 0 || (mode == 1 && x < 16);
                let c = if !filled {
                    [56, 48, 52, 215]
                } else if (y == 9 || y == 10) && (x >= 7 && x <= 11 || x >= 18 && x <= 21) {
                    [255, 198, 204, 255] // brillo especular clásico
                } else if y <= 14 && x <= 15 {
                    [255, 84, 92, 255]
                } else if y >= 22 || x >= 22 {
                    [162, 18, 28, 255]
                } else {
                    [228, 32, 42, 255]
                };
                set_cell_px(rgba, cell, x, y, c);
            }
        }
    }
    outline_cell(rgba, cell, [22, 10, 14, 255]);
}

fn draw_drumstick(rgba: &mut [u8], cell: usize, mode: u8) {
    // Hueso
    draw_line(rgba, cell, 6, 25, 15, 16, 1, [238, 232, 216, 255]);
    fill_ellipse(
        rgba,
        cell,
        6.0,
        24.0,
        2.6,
        2.6,
        [250, 246, 236, 255],
        [232, 226, 208, 255],
        [188, 180, 162, 255],
    );
    let (hi, mid, lo) = match mode {
        0 => ([224, 146, 74, 255], [184, 98, 42, 255], [126, 58, 24, 255]),
        1 => ([224, 146, 74, 255], [184, 98, 42, 255], [126, 58, 24, 255]),
        _ => ([74, 62, 56, 210], [58, 48, 44, 210], [42, 36, 32, 210]),
    };
    fill_ellipse(rgba, cell, 19.0, 12.0, 8.2, 6.8, hi, mid, lo);
    if mode == 1 {
        for y in 4..20 {
            for x in 19..29 {
                let c = get_cell_px(rgba, cell, x, y);
                if c[3] > 0 {
                    set_cell_px(rgba, cell, x, y, [58, 48, 44, 210]);
                }
            }
        }
    }
    outline_cell(rgba, cell, [24, 16, 14, 255]);
}

/// Construye la hoja `512×512` RGBA8 de ítems (`32×32` por celda) e íconos HUD.
pub fn build_item_ui_atlas(block_atlas: &AtlasBuildResult) -> AtlasBuildResult {
    let mut rgba = vec![0u8; (ITEM_ATLAS_PX * ITEM_ATLAS_PX * 4) as usize];

    // 1. Renderizar todos los bloques registrados en 3D isométrico (o sprite plano)
    for id in 1..crate::block::BLOCK_COUNT {
        let block = BlockId(id as u16);
        if block == BlockId::AIR {
            continue;
        }
        render_isometric_block(&mut rgba, id, block_atlas, block);
    }

    // 2. Materiales y objetos
    // Stick
    draw_line(&mut rgba, item_sprites::STICK, 8, 24, 23, 8, 1, [118, 80, 42, 255]);
    draw_line(&mut rgba, item_sprites::STICK, 8, 23, 22, 8, 0, [172, 126, 72, 255]);
    outline_cell(&mut rgba, item_sprites::STICK, [34, 22, 12, 255]);

    // Coal & Charcoal
    fill_ellipse(&mut rgba, item_sprites::COAL, 16.0, 16.0, 8.5, 9.0, [86, 86, 94, 255], [46, 46, 52, 255], [22, 22, 26, 255]);
    outline_cell(&mut rgba, item_sprites::COAL, [12, 12, 14, 255]);
    fill_ellipse(&mut rgba, item_sprites::CHARCOAL, 16.0, 16.0, 8.0, 8.8, [96, 84, 72, 255], [52, 44, 38, 255], [26, 22, 20, 255]);
    outline_cell(&mut rgba, item_sprites::CHARCOAL, [16, 12, 10, 255]);

    // Raw iron / gold
    fill_ellipse(&mut rgba, item_sprites::RAW_IRON, 16.0, 16.0, 9.0, 7.5, [242, 214, 188, 255], [206, 164, 134, 255], [142, 104, 78, 255]);
    outline_cell(&mut rgba, item_sprites::RAW_IRON, [36, 24, 18, 255]);
    fill_ellipse(&mut rgba, item_sprites::RAW_GOLD, 16.0, 16.0, 9.0, 7.5, [255, 242, 124, 255], [238, 190, 46, 255], [166, 114, 20, 255]);
    outline_cell(&mut rgba, item_sprites::RAW_GOLD, [44, 30, 10, 255]);

    // Ingots
    draw_ingot(&mut rgba, item_sprites::IRON_INGOT, [250, 252, 255, 255], [212, 218, 228, 255], [142, 150, 164, 255]);
    draw_ingot(&mut rgba, item_sprites::GOLD_INGOT, [255, 248, 148, 255], [244, 204, 52, 255], [176, 122, 22, 255]);

    // Diamond (rombo brillante)
    for y in 5..27 {
        for x in 5..27 {
            let d = (x as i32 - 16).abs() + (y as i32 - 16).abs();
            if d <= 10 {
                let c = if x < 16 && y < 16 {
                    [196, 255, 252, 255]
                } else if x > 17 && y > 17 {
                    [34, 168, 184, 255]
                } else {
                    [86, 236, 232, 255]
                };
                set_cell_px(&mut rgba, item_sprites::DIAMOND, x, y, c);
            }
        }
    }
    outline_cell(&mut rgba, item_sprites::DIAMOND, [16, 48, 56, 255]);

    // Redstone dust
    fill_ellipse(&mut rgba, item_sprites::REDSTONE, 16.0, 19.0, 9.5, 6.5, [255, 110, 90, 255], [220, 34, 28, 255], [142, 16, 16, 255]);
    fill_ellipse(&mut rgba, item_sprites::REDSTONE, 16.0, 14.0, 6.0, 5.0, [255, 134, 110, 255], [228, 42, 34, 255], [164, 20, 20, 255]);
    outline_cell(&mut rgba, item_sprites::REDSTONE, [48, 8, 8, 255]);

    // Brick
    draw_ingot(&mut rgba, item_sprites::BRICK, [212, 114, 88, 255], [174, 78, 56, 255], [116, 46, 32, 255]);

    // Apple
    fill_ellipse(&mut rgba, item_sprites::APPLE, 16.0, 18.0, 9.0, 8.8, [255, 96, 84, 255], [218, 36, 36, 255], [142, 18, 20, 255]);
    draw_line(&mut rgba, item_sprites::APPLE, 16, 9, 18, 5, 0, [104, 68, 34, 255]);
    draw_line(&mut rgba, item_sprites::APPLE, 18, 7, 22, 6, 1, [82, 178, 54, 255]);
    outline_cell(&mut rgba, item_sprites::APPLE, [40, 10, 10, 255]);

    // Bread
    fill_ellipse(&mut rgba, item_sprites::BREAD, 16.0, 17.0, 11.0, 6.5, [238, 194, 106, 255], [202, 144, 58, 255], [136, 88, 28, 255]);
    draw_line(&mut rgba, item_sprites::BREAD, 12, 12, 10, 16, 0, [154, 100, 34, 255]);
    draw_line(&mut rgba, item_sprites::BREAD, 17, 12, 15, 16, 0, [154, 100, 34, 255]);
    draw_line(&mut rgba, item_sprites::BREAD, 22, 13, 20, 17, 0, [154, 100, 34, 255]);
    outline_cell(&mut rgba, item_sprites::BREAD, [52, 32, 12, 255]);

    // Meats
    fill_ellipse(&mut rgba, item_sprites::RAW_BEEF, 16.0, 16.0, 10.5, 7.2, [236, 124, 122, 255], [198, 66, 68, 255], [138, 34, 36, 255]);
    outline_cell(&mut rgba, item_sprites::RAW_BEEF, [44, 12, 12, 255]);
    fill_ellipse(&mut rgba, item_sprites::COOKED_BEEF, 16.0, 16.0, 10.5, 7.2, [168, 108, 72, 255], [122, 72, 42, 255], [76, 40, 22, 255]);
    outline_cell(&mut rgba, item_sprites::COOKED_BEEF, [30, 16, 10, 255]);
    fill_ellipse(&mut rgba, item_sprites::RAW_PORK, 16.0, 16.0, 10.0, 7.0, [252, 194, 196, 255], [234, 134, 140, 255], [186, 86, 94, 255]);
    outline_cell(&mut rgba, item_sprites::RAW_PORK, [54, 22, 24, 255]);
    fill_ellipse(&mut rgba, item_sprites::COOKED_PORK, 16.0, 16.0, 10.0, 7.0, [224, 178, 124, 255], [188, 132, 78, 255], [130, 82, 42, 255]);
    outline_cell(&mut rgba, item_sprites::COOKED_PORK, [44, 26, 14, 255]);

    // Buckets
    draw_bucket(&mut rgba, item_sprites::BUCKET, None);
    draw_bucket(&mut rgba, item_sprites::WATER_BUCKET, Some(([116, 190, 255, 255], [46, 118, 224, 255])));
    draw_bucket(&mut rgba, item_sprites::LAVA_BUCKET, Some(([255, 232, 92, 255], [242, 96, 22, 255])));

    // Flint & Flint and Steel
    fill_ellipse(&mut rgba, item_sprites::FLINT, 16.0, 17.0, 7.5, 8.5, [118, 120, 126, 255], [64, 66, 72, 255], [30, 30, 34, 255]);
    outline_cell(&mut rgba, item_sprites::FLINT, [14, 14, 18, 255]);
    draw_line(&mut rgba, item_sprites::FLINT_AND_STEEL, 8, 20, 15, 11, 2, [210, 214, 224, 255]);
    fill_ellipse(&mut rgba, item_sprites::FLINT_AND_STEEL, 22.0, 20.0, 4.5, 5.2, [110, 112, 118, 255], [58, 60, 66, 255], [26, 26, 30, 255]);
    draw_line(&mut rgba, item_sprites::FLINT_AND_STEEL, 16, 9, 19, 6, 1, [255, 196, 52, 255]);
    outline_cell(&mut rgba, item_sprites::FLINT_AND_STEEL, [20, 20, 24, 255]);

    // Void Pearl, Blaze Rod, Blaze Powder, Void Eye
    fill_ellipse(&mut rgba, item_sprites::VOID_PEARL, 16.0, 16.0, 9.0, 9.0, [132, 252, 224, 255], [34, 148, 134, 255], [14, 68, 68, 255]);
    outline_cell(&mut rgba, item_sprites::VOID_PEARL, [8, 32, 32, 255]);

    draw_line(&mut rgba, item_sprites::BLAZE_ROD, 9, 24, 22, 7, 2, [255, 184, 34, 255]);
    draw_line(&mut rgba, item_sprites::BLAZE_ROD, 10, 22, 22, 6, 1, [255, 248, 146, 255]);
    outline_cell(&mut rgba, item_sprites::BLAZE_ROD, [96, 36, 10, 255]);

    fill_ellipse(&mut rgba, item_sprites::BLAZE_POWDER, 16.0, 19.0, 9.0, 6.2, [255, 242, 110, 255], [250, 152, 28, 255], [192, 68, 14, 255]);
    fill_ellipse(&mut rgba, item_sprites::BLAZE_POWDER, 16.0, 13.0, 5.2, 5.0, [255, 252, 178, 255], [255, 176, 38, 255], [218, 92, 18, 255]);
    outline_cell(&mut rgba, item_sprites::BLAZE_POWDER, [96, 32, 8, 255]);

    fill_ellipse(&mut rgba, item_sprites::VOID_EYE, 16.0, 16.0, 9.5, 9.5, [152, 255, 220, 255], [44, 188, 148, 255], [18, 86, 72, 255]);
    fill_ellipse(&mut rgba, item_sprites::VOID_EYE, 16.0, 16.0, 2.2, 5.6, [34, 16, 48, 255], [18, 8, 26, 255], [8, 4, 14, 255]);
    outline_cell(&mut rgba, item_sprites::VOID_EYE, [12, 34, 28, 255]);

    // Bow & Arrow
    for i in 0..=20 {
        let t = i as f32 / 20.0;
        let angle = -1.1 + t * 2.2;
        let px = (10.0 + angle.cos() * 14.0).round() as i32;
        let py = (16.0 + angle.sin() * 12.0).round() as i32;
        draw_line(&mut rgba, item_sprites::BOW, px, py, px, py, 1, [148, 98, 50, 255]);
    }
    draw_line(&mut rgba, item_sprites::BOW, 16, 6, 16, 26, 0, [224, 226, 232, 255]);
    outline_cell(&mut rgba, item_sprites::BOW, [34, 22, 12, 255]);

    draw_line(&mut rgba, item_sprites::ARROW, 7, 25, 23, 9, 0, [146, 102, 56, 255]);
    draw_line(&mut rgba, item_sprites::ARROW, 20, 9, 25, 7, 1, [202, 210, 220, 255]);
    draw_line(&mut rgba, item_sprites::ARROW, 5, 22, 9, 26, 1, [242, 242, 246, 255]);
    outline_cell(&mut rgba, item_sprites::ARROW, [28, 24, 24, 255]);

    // 3. Herramientas por material
    let tiers: [(usize, [u8; 4], [u8; 4], [u8; 4]); 4] = [
        (232, [188, 146, 86, 255], [150, 110, 62, 255], [104, 72, 38, 255]), // Madera
        (236, [184, 186, 192, 255], [138, 140, 146, 255], [88, 90, 96, 255]), // Piedra
        (240, [250, 252, 255, 255], [208, 214, 226, 255], [134, 142, 156, 255]), // Hierro
        (244, [188, 255, 250, 255], [76, 234, 228, 255], [26, 156, 168, 255]), // Diamante
    ];
    for (base, hi, mid, lo) in tiers {
        for kind in 0..4u8 {
            draw_tool(&mut rgba, base + kind as usize, kind, hi, mid, lo);
        }
    }

    // 4. Íconos HUD
    draw_heart(&mut rgba, hud_icons::HEART_FULL, 0);
    draw_heart(&mut rgba, hud_icons::HEART_HALF, 1);
    draw_heart(&mut rgba, hud_icons::HEART_EMPTY, 2);
    draw_drumstick(&mut rgba, hud_icons::FOOD_FULL, 0);
    draw_drumstick(&mut rgba, hud_icons::FOOD_HALF, 1);
    draw_drumstick(&mut rgba, hud_icons::FOOD_EMPTY, 2);

    // Burbuja de aire
    fill_ellipse(&mut rgba, hud_icons::BUBBLE_FULL, 16.0, 16.0, 10.0, 10.0, [212, 246, 255, 240], [92, 196, 252, 210], [34, 128, 220, 220]);
    fill_ellipse(&mut rgba, hud_icons::BUBBLE_FULL, 12.0, 12.0, 3.0, 3.0, [255, 255, 255, 255], [240, 252, 255, 255], [220, 244, 255, 255]);
    outline_cell(&mut rgba, hud_icons::BUBBLE_FULL, [20, 68, 128, 230]);
    draw_line(&mut rgba, hud_icons::BUBBLE_POP, 10, 10, 22, 22, 1, [160, 226, 255, 190]);
    draw_line(&mut rgba, hud_icons::BUBBLE_POP, 22, 10, 10, 22, 1, [160, 226, 255, 190]);

    // Llama de horno (vacía y llena)
    for (cell, lit) in [(hud_icons::FLAME_EMPTY, false), (hud_icons::FLAME_FULL, true)] {
        for y in 4..28 {
            for x in 6..26 {
                let h = (27 - y) as f32 / 23.0;
                let w = (1.0 - h * 0.72) * 9.0;
                let dx = (x as f32 - 15.5).abs();
                if dx <= w {
                    let c = if !lit {
                        [62, 58, 56, 220]
                    } else if h < 0.35 && dx < w * 0.5 {
                        [255, 250, 168, 255]
                    } else if h < 0.68 {
                        [255, 162, 30, 255]
                    } else {
                        [224, 62, 18, 255]
                    };
                    set_cell_px(&mut rgba, cell, x, y, c);
                }
            }
        }
        outline_cell(&mut rgba, cell, [24, 18, 16, 240]);
    }

    // Flecha de progreso de horno/crafteo
    for (cell, filled) in [(hud_icons::ARROW_EMPTY, false), (hud_icons::ARROW_FULL, true)] {
        let c = if filled { [255, 214, 72, 255] } else { [92, 94, 102, 220] };
        for y in 12..20 {
            for x in 4..20 {
                set_cell_px(&mut rgba, cell, x, y, c);
            }
        }
        for y in 7..25 {
            let dist = (y as i32 - 16).abs();
            for x in 18..(28 - dist) {
                set_cell_px(&mut rgba, cell, x as u32, y, c);
            }
        }
        outline_cell(&mut rgba, cell, [28, 28, 34, 240]);
    }

    // Retrato del personaje (para la pantalla de inventario)
    for y in 4..28 {
        for x in 4..28 {
            let skin = if y < 10 || ((y < 14) && (x < 7 || x > 24)) {
                [88, 56, 36, 255] // cabello castaño
            } else if (y >= 14 && y <= 17) && ((x >= 8 && x <= 12) || (x >= 19 && x <= 23)) {
                if x == 10 || x == 11 || x == 21 || x == 22 {
                    [44, 110, 178, 255] // pupilas
                } else {
                    [246, 246, 250, 255]
                }
            } else if y >= 21 && y <= 23 && x >= 11 && x <= 20 {
                [142, 82, 62, 255] // sonrisa
            } else if y >= 18 && y <= 20 && x >= 14 && x <= 17 {
                [198, 138, 104, 255] // nariz
            } else {
                [232, 178, 140, 255] // piel
            };
            set_cell_px(&mut rgba, hud_icons::PLAYER_PORTRAIT, x, y, skin);
        }
    }
    outline_cell(&mut rgba, hud_icons::PLAYER_PORTRAIT, [26, 20, 18, 255]);

    // 5. Sprites e íconos HUD de v2.0.0
    crate::item_atlas_v2::draw_v2_items_and_hud(&mut rgba);

    let _ = tiles::GRASS_TOP;
    AtlasBuildResult {
        width: ITEM_ATLAS_PX,
        height: ITEM_ATLAS_PX,
        rgba,
        overrides_loaded: 0,
    }
}
