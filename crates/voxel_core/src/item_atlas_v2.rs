//! Sprites pixel-art `32×32` e íconos HUD añadidos en v2.0.0 dentro del `item_atlas` `1024×1024`.

use crate::item_atlas::{
    draw_line, draw_tool, fill_ellipse, hud_icons, item_sprites, outline_cell, set_cell_px,
};

fn draw_potion(rgba: &mut [u8], cell: usize, liquid: Option<([u8; 4], [u8; 4])>) {
    // Cuello de cristal y corcho
    for y in 6..12 {
        for x in 13..19 {
            let c = if y < 8 {
                [146, 102, 54, 255]
            } else {
                [198, 226, 240, 220]
            };
            set_cell_px(rgba, cell, x, y, c);
        }
    }
    // Bulbo de vidrio
    fill_ellipse(
        rgba,
        cell,
        16.0,
        19.5,
        8.0,
        7.5,
        [232, 246, 255, 225],
        [182, 218, 236, 180],
        [124, 168, 198, 210],
    );
    if let Some((hi, lo)) = liquid {
        for y in 16..27 {
            for x in 8..24 {
                let nx = (x as f32 + 0.5 - 16.0) / 6.6;
                let ny = (y as f32 + 0.5 - 19.5) / 6.2;
                if nx * nx + ny * ny <= 1.0 {
                    let c = if y < 19 || (x < 14 && y < 22) { hi } else { lo };
                    set_cell_px(rgba, cell, x, y, c);
                }
            }
        }
        // Brillo especular
        set_cell_px(rgba, cell, 12, 18, [255, 255, 255, 240]);
        set_cell_px(rgba, cell, 12, 19, [255, 255, 255, 200]);
    }
    outline_cell(rgba, cell, [28, 30, 38, 240]);
}

fn draw_armor_piece(
    rgba: &mut [u8],
    cell: usize,
    slot: u8, // 0=helmet, 1=chestplate, 2=leggings, 3=boots
    hi: [u8; 4],
    mid: [u8; 4],
    lo: [u8; 4],
) {
    let shade = |x: u32, y: u32, x_mid: u32, y_lo: u32| -> [u8; 4] {
        if y < y_lo && x < x_mid {
            hi
        } else if x > x_mid + 3 || y > y_lo + 8 {
            lo
        } else {
            mid
        }
    };
    match slot {
        0 => {
            // Casco
            for y in 7..23 {
                for x in 7..25 {
                    let vis = y >= 15 && (11..21).contains(&x);
                    let corner = y < 9 && (x < 9 || x > 22);
                    if !vis && !corner {
                        set_cell_px(rgba, cell, x, y, shade(x, y, 14, 12));
                    }
                }
            }
        }
        1 => {
            // Peto
            for y in 6..26 {
                for x in 5..27 {
                    let sleeve = y < 14;
                    let torso = (9..23).contains(&x);
                    let neck = y < 10 && (12..20).contains(&x);
                    if (sleeve || torso) && !neck {
                        set_cell_px(rgba, cell, x, y, shade(x, y, 15, 13));
                    }
                }
            }
        }
        2 => {
            // Pantalones
            for y in 6..27 {
                for x in 8..24 {
                    let gap = y >= 13 && (14..18).contains(&x);
                    if !gap {
                        set_cell_px(rgba, cell, x, y, shade(x, y, 14, 12));
                    }
                }
            }
        }
        _ => {
            // Botas
            for y in 14..26 {
                for x in 5..14 {
                    if y >= 21 || x >= 8 {
                        set_cell_px(rgba, cell, x, y, shade(x, y, 9, 18));
                    }
                }
                for x in 18..27 {
                    if y >= 21 || x < 24 {
                        set_cell_px(rgba, cell, x, y, shade(x, y, 22, 18));
                    }
                }
            }
        }
    }
    outline_cell(rgba, cell, [22, 20, 26, 255]);
}

fn draw_armor_hud(rgba: &mut [u8], cell: usize, mode: u8) {
    // 0=full, 1=half, 2=empty (coraza estilizada)
    for y in 5..27 {
        for x in 5..27 {
            let sleeve = y >= 6 && y <= 14;
            let torso = x >= 8 && x <= 23;
            let neck = y <= 9 && x >= 12 && x <= 19;
            let hem = y >= 24 && (x < 9 || x > 22);
            if (sleeve || torso) && !neck && !hem {
                let filled = mode == 0 || (mode == 1 && x < 16);
                let c = if !filled {
                    [58, 60, 66, 215]
                } else if y <= 12 && x <= 14 {
                    [236, 240, 248, 255]
                } else if x >= 21 || y >= 22 {
                    [126, 134, 148, 255]
                } else {
                    [184, 192, 206, 255]
                };
                set_cell_px(rgba, cell, x, y, c);
            }
        }
    }
    outline_cell(rgba, cell, [20, 22, 28, 255]);
}

pub(crate) fn draw_v2_items_and_hud(rgba: &mut [u8]) {
    // Azadas (tool kind = 4)
    let hoe_tiers: [(usize, [u8; 4], [u8; 4], [u8; 4]); 4] = [
        (item_sprites::WOOD_HOE, [188, 146, 86, 255], [150, 110, 62, 255], [104, 72, 38, 255]),
        (item_sprites::STONE_HOE, [184, 186, 192, 255], [138, 140, 146, 255], [88, 90, 96, 255]),
        (item_sprites::IRON_HOE, [250, 252, 255, 255], [208, 214, 226, 255], [134, 142, 156, 255]),
        (item_sprites::DIAMOND_HOE, [188, 255, 250, 255], [76, 234, 228, 255], [26, 156, 168, 255]),
    ];
    for (cell, hi, mid, lo) in hoe_tiers {
        draw_tool(rgba, cell, 4, hi, mid, lo);
    }

    // Pólvora
    fill_ellipse(rgba, item_sprites::GUNPOWDER, 16.0, 19.0, 9.5, 6.5, [132, 134, 140, 255], [78, 80, 86, 255], [40, 42, 46, 255]);
    fill_ellipse(rgba, item_sprites::GUNPOWDER, 16.0, 14.0, 6.0, 5.0, [148, 150, 156, 255], [86, 88, 94, 255], [48, 50, 54, 255]);
    outline_cell(rgba, item_sprites::GUNPOWDER, [20, 20, 24, 255]);

    // Hilo
    draw_line(rgba, item_sprites::STRING, 7, 24, 17, 13, 1, [238, 240, 244, 255]);
    draw_line(rgba, item_sprites::STRING, 17, 13, 25, 9, 1, [220, 224, 232, 255]);
    draw_line(rgba, item_sprites::STRING, 12, 20, 22, 23, 0, [206, 210, 220, 255]);
    outline_cell(rgba, item_sprites::STRING, [54, 58, 66, 255]);

    // Cuero
    fill_ellipse(rgba, item_sprites::LEATHER, 16.0, 16.0, 10.0, 8.5, [196, 130, 74, 255], [150, 92, 48, 255], [98, 56, 28, 255]);
    outline_cell(rgba, item_sprites::LEATHER, [42, 22, 12, 255]);

    // Hueso
    draw_line(rgba, item_sprites::BONE, 8, 23, 23, 8, 2, [238, 236, 222, 255]);
    fill_ellipse(rgba, item_sprites::BONE, 8.0, 21.0, 3.0, 2.8, [252, 250, 242, 255], [230, 228, 212, 255], [186, 182, 166, 255]);
    fill_ellipse(rgba, item_sprites::BONE, 23.0, 10.0, 3.0, 2.8, [252, 250, 242, 255], [230, 228, 212, 255], [186, 182, 166, 255]);
    outline_cell(rgba, item_sprites::BONE, [52, 48, 42, 255]);

    // Polvo de hueso
    fill_ellipse(rgba, item_sprites::BONE_MEAL, 16.0, 19.0, 9.0, 6.0, [255, 255, 252, 255], [234, 232, 220, 255], [188, 184, 170, 255]);
    outline_cell(rgba, item_sprites::BONE_MEAL, [58, 54, 48, 255]);

    // Libro
    for y in 7..25 {
        for x in 8..24 {
            let c = if x < 11 {
                [110, 34, 28, 255]
            } else if y > 21 {
                [238, 232, 206, 255]
            } else {
                [168, 56, 44, 255]
            };
            set_cell_px(rgba, item_sprites::BOOK, x, y, c);
        }
    }
    draw_line(rgba, item_sprites::BOOK, 14, 13, 21, 13, 0, [238, 202, 86, 255]);
    outline_cell(rgba, item_sprites::BOOK, [34, 14, 12, 255]);

    // Esmeralda
    for y in 6..26 {
        for x in 8..24 {
            let dx = (x as i32 - 16).abs();
            let dy = (y as i32 - 16).abs();
            if dx <= 7 && dy <= 9 && dx + dy <= 13 {
                let c = if x < 15 && y < 15 {
                    [168, 255, 182, 255]
                } else if x > 18 || y > 19 {
                    [16, 132, 54, 255]
                } else {
                    [44, 212, 98, 255]
                };
                set_cell_px(rgba, item_sprites::EMERALD, x, y, c);
            }
        }
    }
    outline_cell(rgba, item_sprites::EMERALD, [10, 52, 22, 255]);

    // Trigo y semillas
    for i in 0..4 {
        let bx = 10 + i * 4;
        draw_line(rgba, item_sprites::WHEAT, bx - 2, 25, bx + 2, 7, 1, [224, 188, 72, 255]);
        draw_line(rgba, item_sprites::WHEAT, bx - 2, 25, bx, 17, 0, [176, 138, 44, 255]);
    }
    outline_cell(rgba, item_sprites::WHEAT, [58, 44, 12, 255]);

    for (sx, sy) in [(11, 20), (16, 15), (21, 21), (14, 24), (19, 13), (11, 13)] {
        fill_ellipse(rgba, item_sprites::WHEAT_SEEDS, sx as f32, sy as f32, 2.2, 3.0, [160, 216, 86, 255], [108, 166, 52, 255], [62, 102, 28, 255]);
    }
    outline_cell(rgba, item_sprites::WHEAT_SEEDS, [28, 44, 14, 255]);

    // Zanahoria y dorada
    draw_line(rgba, item_sprites::CARROT, 9, 25, 20, 12, 3, [242, 134, 28, 255]);
    draw_line(rgba, item_sprites::CARROT, 11, 22, 20, 12, 1, [255, 178, 72, 255]);
    draw_line(rgba, item_sprites::CARROT, 20, 12, 24, 7, 1, [66, 168, 52, 255]);
    draw_line(rgba, item_sprites::CARROT, 21, 10, 25, 11, 0, [48, 134, 38, 255]);
    outline_cell(rgba, item_sprites::CARROT, [56, 28, 8, 255]);

    draw_line(rgba, item_sprites::GOLDEN_CARROT, 9, 25, 20, 12, 3, [248, 204, 48, 255]);
    draw_line(rgba, item_sprites::GOLDEN_CARROT, 11, 22, 20, 12, 1, [255, 248, 152, 255]);
    draw_line(rgba, item_sprites::GOLDEN_CARROT, 20, 12, 24, 7, 1, [244, 184, 36, 255]);
    outline_cell(rgba, item_sprites::GOLDEN_CARROT, [74, 48, 8, 255]);

    // Manzana dorada
    fill_ellipse(rgba, item_sprites::GOLDEN_APPLE, 16.0, 18.0, 9.0, 8.8, [255, 248, 148, 255], [244, 198, 44, 255], [168, 114, 18, 255]);
    draw_line(rgba, item_sprites::GOLDEN_APPLE, 16, 9, 18, 5, 0, [118, 82, 32, 255]);
    draw_line(rgba, item_sprites::GOLDEN_APPLE, 18, 7, 22, 6, 1, [242, 210, 60, 255]);
    outline_cell(rgba, item_sprites::GOLDEN_APPLE, [64, 42, 10, 255]);

    // Cordero y carne podrida
    fill_ellipse(rgba, item_sprites::RAW_MUTTON, 16.0, 16.0, 9.5, 7.5, [238, 136, 132, 255], [198, 76, 76, 255], [142, 38, 42, 255]);
    outline_cell(rgba, item_sprites::RAW_MUTTON, [46, 14, 14, 255]);
    fill_ellipse(rgba, item_sprites::COOKED_MUTTON, 16.0, 16.0, 9.5, 7.5, [186, 120, 80, 255], [138, 82, 48, 255], [88, 48, 26, 255]);
    outline_cell(rgba, item_sprites::COOKED_MUTTON, [36, 18, 10, 255]);
    fill_ellipse(rgba, item_sprites::ROTTEN_FLESH, 16.0, 16.0, 10.0, 7.0, [156, 168, 92, 255], [108, 120, 64, 255], [68, 76, 40, 255]);
    outline_cell(rgba, item_sprites::ROTTEN_FLESH, [28, 32, 18, 255]);

    // Botella y 6 pociones
    draw_potion(rgba, item_sprites::GLASS_BOTTLE, None);
    draw_potion(rgba, item_sprites::POTION_HEALING, Some(([255, 118, 140, 255], [220, 38, 70, 255])));
    draw_potion(rgba, item_sprites::POTION_REGEN, Some(([255, 178, 232, 255], [220, 84, 180, 255])));
    draw_potion(rgba, item_sprites::POTION_SPEED, Some(([178, 236, 255, 255], [76, 178, 232, 255])));
    draw_potion(rgba, item_sprites::POTION_STRENGTH, Some(([232, 92, 82, 255], [150, 24, 24, 255])));
    draw_potion(rgba, item_sprites::POTION_FIRE_RES, Some(([255, 214, 108, 255], [238, 122, 22, 255])));
    draw_potion(rgba, item_sprites::POTION_NIGHT, Some(([134, 144, 255, 255], [46, 52, 178, 255])));

    // Brújula
    fill_ellipse(rgba, item_sprites::COMPASS, 16.0, 16.0, 10.0, 10.0, [224, 230, 238, 255], [146, 152, 164, 255], [82, 86, 98, 255]);
    fill_ellipse(rgba, item_sprites::COMPASS, 16.0, 16.0, 7.2, 7.2, [60, 62, 72, 255], [42, 44, 52, 255], [26, 28, 34, 255]);
    draw_line(rgba, item_sprites::COMPASS, 16, 16, 16, 9, 1, [242, 46, 46, 255]);
    draw_line(rgba, item_sprites::COMPASS, 16, 16, 16, 22, 0, [238, 240, 246, 255]);
    outline_cell(rgba, item_sprites::COMPASS, [22, 24, 30, 255]);

    // Escudo
    for y in 5..27 {
        let shrink = if y > 18 { y - 18 } else { 0 };
        for x in (7 + shrink)..(25 - shrink) {
            let rim = x <= 9 + shrink || x >= 22 - shrink || y <= 7 || y >= 24;
            let c = if rim {
                [198, 206, 218, 255]
            } else if x < 16 {
                [172, 124, 68, 255]
            } else {
                [134, 92, 48, 255]
            };
            set_cell_px(rgba, item_sprites::SHIELD, x, y, c);
        }
    }
    outline_cell(rgba, item_sprites::SHIELD, [28, 22, 16, 255]);

    // Tijeras
    draw_line(rgba, item_sprites::SHEARS, 9, 23, 21, 9, 1, [218, 224, 234, 255]);
    draw_line(rgba, item_sprites::SHEARS, 11, 21, 23, 15, 1, [186, 194, 208, 255]);
    fill_ellipse(rgba, item_sprites::SHEARS, 9.0, 23.0, 3.0, 3.0, [242, 82, 72, 255], [190, 46, 42, 255], [120, 24, 22, 255]);
    outline_cell(rgba, item_sprites::SHEARS, [28, 26, 32, 255]);

    // 12 piezas de armadura
    let armor_palettes: [(usize, [u8; 4], [u8; 4], [u8; 4]); 3] = [
        (item_sprites::LEATHER_HELMET, [196, 134, 78, 255], [154, 96, 52, 255], [98, 56, 28, 255]),
        (item_sprites::IRON_HELMET, [250, 252, 255, 255], [208, 214, 226, 255], [134, 142, 156, 255]),
        (item_sprites::DIAMOND_HELMET, [188, 255, 250, 255], [76, 234, 228, 255], [26, 156, 168, 255]),
    ];
    for (base, hi, mid, lo) in armor_palettes {
        for slot in 0..4u8 {
            draw_armor_piece(rgba, base + slot as usize, slot, hi, mid, lo);
        }
    }

    // Íconos HUD v2.0.0
    draw_armor_hud(rgba, hud_icons::ARMOR_FULL, 0);
    draw_armor_hud(rgba, hud_icons::ARMOR_HALF, 1);
    draw_armor_hud(rgba, hud_icons::ARMOR_EMPTY, 2);

    // Silueta de escudo vacío
    for y in 7..25 {
        let s = if y > 18 { y - 18 } else { 0 };
        for x in (9 + s)..(23 - s) {
            if x == 9 + s || x == 22 - s || y == 7 || y == 24 {
                set_cell_px(rgba, hud_icons::SHIELD_SLOT, x, y, [118, 122, 134, 220]);
            }
        }
    }

    // Orbe de XP
    fill_ellipse(
        rgba,
        hud_icons::XP_ORB,
        16.0,
        16.0,
        9.0,
        9.0,
        [224, 255, 132, 255],
        [108, 240, 62, 255],
        [36, 148, 30, 255],
    );
    outline_cell(rgba, hud_icons::XP_ORB, [16, 62, 14, 255]);
}
