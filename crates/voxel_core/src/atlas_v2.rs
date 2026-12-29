//! Tiles pixel-art procedurales añadidos en v2.0.0 (bloques funcionales, cultivos y redstone).
//! Todo el arte es 100 % original y se genera en tiempo de ejecución.

use crate::atlas::{
    apply_bevel, clamp_c, draw_ore, draw_stone_pixel, fbm_delta, fill_tile, h2, shade_rgb,
    tint_rgb,
};
use crate::block::tiles;

const T: [u8; 4] = [0, 0, 0, 0];

#[inline]
fn rect(x: u32, y: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> bool {
    x >= x0 && x < x1 && y >= y0 && y < y1
}

fn wood(x: u32, y: u32, seed: u32, base: [u8; 3]) -> [u8; 4] {
    let grain = if (y + (h2(seed, x / 3, 0) % 3)) % 6 == 0 { -14 } else { 0 };
    shade_rgb(base, fbm_delta(seed + 1, x, y, 9) + grain)
}

fn metal(x: u32, y: u32, seed: u32, base: [u8; 3]) -> [u8; 4] {
    apply_bevel(shade_rgb(base, fbm_delta(seed, x, y, 8)), x, y, 18, -22)
}

pub(crate) fn draw_v2_tiles(rgba: &mut [u8]) {
    // Cofre
    fill_tile(rgba, tiles::CHEST_TOP, |x, y| {
        let c = wood(x, y, 300, [170, 118, 56]);
        apply_bevel(c, x, y, 16, -26)
    });
    fill_tile(rgba, tiles::CHEST_SIDE, |x, y| {
        if rect(x, y, 13, 11, 19, 19) {
            return metal(x, y, 303, [190, 190, 196]);
        }
        if y == 14 || y == 15 {
            return shade_rgb([88, 56, 24], fbm_delta(304, x, y, 6));
        }
        apply_bevel(wood(x, y, 301, [160, 108, 50]), x, y, 14, -28)
    });
    // Cama
    fill_tile(rgba, tiles::BED_TOP, |x, y| {
        if x < 11 {
            apply_bevel(shade_rgb([238, 238, 238], fbm_delta(310, x, y, 6)), x, y, 8, -20)
        } else if y == 15 || y == 16 || (x > 11 && x < 14) {
            shade_rgb([150, 24, 28], fbm_delta(311, x, y, 6))
        } else {
            apply_bevel(shade_rgb([190, 36, 40], fbm_delta(312, x, y, 10)), x, y, 8, -20)
        }
    });
    fill_tile(rgba, tiles::BED_SIDE, |x, y| {
        if y < 6 {
            shade_rgb([200, 40, 44], fbm_delta(313, x, y, 8))
        } else if y < 12 {
            shade_rgb([238, 238, 238], fbm_delta(314, x, y, 6))
        } else {
            wood(x, y, 315, [150, 104, 52])
        }
    });
    // Puerta de roble
    fill_tile(rgba, tiles::DOOR, |x, y| {
        let frame = x < 3 || x > 28 || y < 3 || y > 28 || (14..18).contains(&y);
        let knob = rect(x, y, 24, 15, 27, 18);
        if knob {
            return [236, 214, 96, 255];
        }
        let c = wood(x, y, 320, if frame { [150, 104, 50] } else { [172, 124, 62] });
        if frame && (x == 3 || x == 28 || y == 3 || y == 28) {
            return shade_rgb([84, 56, 24], 0);
        }
        c
    });
    // Escalera de mano
    fill_tile(rgba, tiles::LADDER, |x, y| {
        let rail = rect(x, y, 4, 0, 8, 32) || rect(x, y, 24, 0, 28, 32);
        let rung = x >= 8 && x < 24 && (y % 10 == 3 || y % 10 == 4);
        if rail || rung {
            wood(x, y, 325, [146, 100, 48])
        } else {
            T
        }
    });
    // Cartel
    fill_tile(rgba, tiles::SIGN, |x, y| {
        let c = wood(x, y, 330, [188, 142, 76]);
        let line = (y == 9 || y == 14 || y == 19 || y == 24) && x > 4 && x < 27 && h2(331, x / 2, y) % 4 != 0;
        if line { [48, 32, 16, 255] } else { apply_bevel(c, x, y, 12, -26) }
    });
    // TNT
    fill_tile(rgba, tiles::TNT_TOP, |x, y| {
        let d = ((x as i32 - 15).pow(2) + (y as i32 - 15).pow(2)) as u32;
        if d < 6 {
            [40, 40, 40, 255]
        } else if d < 14 {
            [230, 190, 60, 255]
        } else {
            apply_bevel(shade_rgb([176, 176, 176], fbm_delta(335, x, y, 8)), x, y, 10, -18)
        }
    });
    fill_tile(rgba, tiles::TNT_SIDE, |x, y| {
        if (11..21).contains(&y) {
            let letter = {
                let lx = (x + 1) % 8;
                (lx == 3 || lx == 4) && (12..20).contains(&y)
                    || (rect(x, y, 4, 12, 12, 14))
                    || (rect(x, y, 13, 12, 15, 20) && x < 15)
                    || (y == 12 || y == 13) && (x > 16 && x < 28)
            };
            if letter { [30, 30, 30, 255] } else { shade_rgb([236, 236, 230], fbm_delta(336, x, y, 6)) }
        } else {
            apply_bevel(shade_rgb([204, 40, 34], fbm_delta(337, x, y, 12)), x, y, 10, -22)
        }
    });
    // Estantería
    fill_tile(rgba, tiles::BOOKSHELF, |x, y| {
        let shelf = y < 3 || (14..18).contains(&y) || y > 28;
        if shelf {
            return wood(x, y, 340, [160, 112, 54]);
        }
        let rowoff = if y < 14 { 0 } else { 7 };
        let bi = (x + rowoff) / 4;
        let cols: [[u8; 3]; 6] = [[148, 40, 40], [40, 80, 150], [48, 130, 70], [190, 150, 50], [110, 60, 130], [90, 70, 50]];
        let col = cols[(h2(341, bi, y / 14) % 6) as usize];
        if (x + rowoff) % 4 == 3 {
            shade_rgb([30, 20, 12], 0)
        } else {
            shade_rgb(col, fbm_delta(342, x, y, 10) + if y % 14 == 3 { 14 } else { 0 })
        }
    });
    // Lana
    fill_tile(rgba, tiles::WOOL, |x, y| {
        let f = (h2(345, x / 2, y / 2) % 9) as i32 - 4;
        shade_rgb([234, 234, 230], f * 3 + fbm_delta(346, x, y, 5))
    });
    // Mesa de encantamientos
    fill_tile(rgba, tiles::ENCH_TOP, |x, y| {
        let border = x < 3 || x > 28 || y < 3 || y > 28;
        let rune = (x as i32 - 15).abs() + (y as i32 - 15).abs();
        if border {
            [140, 20, 36, 255]
        } else if rune == 9 || rune == 4 || (x == 15 || y == 15) && rune < 12 {
            [96, 232, 214, 255]
        } else {
            shade_rgb([52, 22, 78], fbm_delta(350, x, y, 8))
        }
    });
    fill_tile(rgba, tiles::ENCH_SIDE, |x, y| {
        if y < 5 {
            [140, 20, 36, 255]
        } else if (h2(351, x / 3, y / 3) % 11) == 0 && y > 8 && y < 22 {
            [96, 232, 214, 255]
        } else {
            apply_bevel(shade_rgb([30, 22, 44], fbm_delta(352, x, y, 8)), x, y, 10, -14)
        }
    });
    // Yunque
    fill_tile(rgba, tiles::ANVIL, |x, y| metal(x, y, 355, [72, 74, 80]));
    // Soporte para pociones
    fill_tile(rgba, tiles::BREWING, |x, y| {
        let c = metal(x, y, 358, [200, 168, 70]);
        if rect(x, y, 6, 12, 10, 24) || rect(x, y, 22, 12, 26, 24) {
            [120, 200, 230, 255]
        } else {
            c
        }
    });
    // Tierra de cultivo
    fill_tile(rgba, tiles::FARMLAND, |x, y| {
        let furrow = if x % 8 < 2 { -22 } else { 0 };
        shade_rgb([116, 80, 48], furrow + fbm_delta(360, x, y, 12))
    });
    fill_tile(rgba, tiles::FARMLAND_WET, |x, y| {
        let furrow = if x % 8 < 2 { -20 } else { 0 };
        shade_rgb([66, 44, 28], furrow + fbm_delta(361, x, y, 10))
    });
    // Trigo (3 etapas)
    for (stage, tile) in [tiles::WHEAT_0, tiles::WHEAT_1, tiles::WHEAT_2].into_iter().enumerate() {
        fill_tile(rgba, tile, |x, y| {
            let stalk = (x % 6 == 2 || x % 6 == 3) && h2(365, x / 6, 0) % 6 != 0;
            let height = [10u32, 20, 28][stage];
            if stalk && y >= 32 - height {
                if stage == 2 {
                    if y < 32 - height + 7 {
                        shade_rgb([226, 188, 72], fbm_delta(366, x, y, 8))
                    } else {
                        shade_rgb([190, 160, 70], fbm_delta(367, x, y, 8))
                    }
                } else {
                    shade_rgb([[96, 170, 52], [112, 184, 56]][stage], fbm_delta(368, x, y, 12))
                }
            } else {
                T
            }
        });
    }
    // Zanahorias
    for (stage, tile) in [tiles::CARROT_0, tiles::CARROT_1].into_iter().enumerate() {
        fill_tile(rgba, tile, |x, y| {
            let leaf_h = [12u32, 20][stage];
            let tuft = (x % 8 >= 2 && x % 8 <= 5) && y >= 32 - leaf_h && (x + y) % 3 != 0;
            let root = stage == 1 && (x % 8 == 3 || x % 8 == 4) && y >= 26 && y < 31;
            if root {
                [238, 134, 28, 255]
            } else if tuft && y < 28 {
                shade_rgb([70, 150, 50], fbm_delta(370, x, y, 14))
            } else {
                T
            }
        });
    }
    // Mena de esmeralda
    draw_ore(rgba, tiles::EMERALD_ORE, 372, [130, 132, 136], [140, 246, 160], [40, 200, 90], [18, 130, 56]);
    // Generador de criaturas (jaula de barrotes con interior oscuro)
    fill_tile(rgba, tiles::SPAWNER, |x, y| {
        let bars = x % 8 < 2 || y % 8 < 2;
        if bars {
            metal(x, y, 375, [38, 44, 60])
        } else {
            let glow = if h2(376, x / 2, y / 2) % 17 == 0 { 60 } else { 0 };
            [clamp_c(10 + glow), clamp_c(12 + glow), clamp_c(24 + glow * 2), 255]
        }
    });
    // Cable de redstone (apagado/activo)
    for (tile, bright) in [(tiles::WIRE_OFF, false), (tiles::WIRE_ON, true)] {
        fill_tile(rgba, tile, |x, y| {
            let line = rect(x, y, 14, 0, 18, 32) || rect(x, y, 0, 14, 32, 18);
            if line {
                if bright {
                    shade_rgb([255, 40, 30], fbm_delta(380, x, y, 14))
                } else {
                    shade_rgb([110, 12, 12], fbm_delta(381, x, y, 10))
                }
            } else {
                T
            }
        });
    }
    // Antorcha de redstone
    fill_tile(rgba, tiles::RS_TORCH, |x, y| {
        if y < 10 {
            let d = (x as i32 - 15).abs();
            if d < 7 {
                shade_rgb([255, 40, 30], fbm_delta(385, x, y, 16))
            } else {
                T
            }
        } else if (12..20).contains(&x) {
            wood(x, y, 386, [130, 90, 44])
        } else {
            T
        }
    });
    // Palancas, botón y placa
    for (tile, on) in [(tiles::LEVER_OFF, false), (tiles::LEVER_ON, true)] {
        fill_tile(rgba, tile, |x, y| {
            if (13..19).contains(&x) {
                if on { [255, 94, 60, 255] } else { wood(x, y, 390, [140, 96, 48]) }
            } else {
                draw_stone_pixel(391, x, y, [118, 120, 124])
            }
        });
    }
    fill_tile(rgba, tiles::BUTTON, |x, y| apply_bevel(draw_stone_pixel(395, x, y, [140, 142, 146]), x, y, 14, -20));
    fill_tile(rgba, tiles::PLATE, |x, y| apply_bevel(draw_stone_pixel(396, x, y, [150, 152, 156]), x, y, 12, -18));
    // Lámparas de redstone
    fill_tile(rgba, tiles::LAMP_OFF, |x, y| {
        let grid = x % 16 < 2 || y % 16 < 2;
        if grid {
            shade_rgb([70, 46, 30], fbm_delta(400, x, y, 6))
        } else {
            tint_rgb([138, 104, 70], fbm_delta(401, x, y, 10), fbm_delta(401, x, y, 8), 0)
        }
    });
    fill_tile(rgba, tiles::LAMP_ON, |x, y| {
        let grid = x % 16 < 2 || y % 16 < 2;
        if grid {
            [214, 150, 60, 255]
        } else {
            tint_rgb([255, 232, 140], fbm_delta(402, x, y, 12), fbm_delta(402, x, y, 12), 0)
        }
    });
    // Pistón
    fill_tile(rgba, tiles::PISTON_TOP, |x, y| {
        if x < 4 || x > 27 || y < 4 || y > 27 {
            apply_bevel(draw_stone_pixel(405, x, y, [124, 126, 130]), x, y, 12, -20)
        } else {
            wood(x, y, 406, [176, 128, 66])
        }
    });
    fill_tile(rgba, tiles::PISTON_SIDE, |x, y| {
        if y < 8 {
            wood(x, y, 407, [176, 128, 66])
        } else if y == 8 || y == 9 {
            [48, 50, 54, 255]
        } else {
            draw_stone_pixel(408, x, y, [124, 126, 130])
        }
    });
    // Tolva
    fill_tile(rgba, tiles::HOPPER, |x, y| {
        let c = metal(x, y, 410, [64, 66, 72]);
        if y > 4 && y < 10 && x > 6 && x < 25 { [18, 18, 22, 255] } else { c }
    });
}
