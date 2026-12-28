//! Motor de iluminación voxel estilo Minecraft (luz solar y de bloque 0–15 con BFS).

use std::collections::VecDeque;

use crate::block::BlockId;
use crate::chunk::VoxelWorldData;
use crate::{CHUNK_SIZE, MAX_Y, MIN_Y};

const DIRS: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

/// Curva gamma no lineal inspirada en la tabla de brillo de Minecraft (0.05..=1.0).
#[inline]
pub fn light_level_to_brightness(level: u8) -> f32 {
    const TABLE: [f32; 16] = [
        0.050, 0.068, 0.089, 0.114, 0.144, 0.179, 0.221, 0.270,
        0.327, 0.394, 0.471, 0.560, 0.662, 0.779, 0.912, 1.000,
    ];
    TABLE[(level.min(15)) as usize]
}

/// Propaga luz de bloque emisiva (lava, antorchas, glowstone) y rellena sombras
/// laterales de luz solar dentro de un chunk recién cargado/generado.
pub fn propagate_chunk_lighting(world: &mut VoxelWorldData, cx: i32, cz: i32) {
    let base_wx = cx * CHUNK_SIZE as i32;
    let base_wz = cz * CHUNK_SIZE as i32;

    let mut block_queue: VecDeque<(i32, i32, i32, u8)> = VecDeque::new();
    let mut sky_queue: VecDeque<(i32, i32, i32, u8)> = VecDeque::new();

    if let Some(chunk) = world.get_chunk(cx, cz) {
        for sy in 0..crate::SECTIONS_PER_CHUNK {
            if chunk.sections[sy].is_empty() {
                continue;
            }
            for ly in 0..crate::SECTION_SIZE {
                let wy = crate::section_to_world_y(sy, ly);
                for lz in 0..CHUNK_SIZE {
                    for lx in 0..CHUNK_SIZE {
                        let b = chunk.sections[sy].get(lx, ly, lz);
                        let emit = b.def().light_emission;
                        if emit > 0 {
                            block_queue.push_back((
                                base_wx + lx as i32,
                                wy,
                                base_wz + lz as i32,
                                emit,
                            ));
                        }
                        let (sky, _) = chunk.sections[sy].light.get(crate::local_index(lx, ly, lz));
                        if sky == 15 && b.def().light_opacity < 15 {
                            // Solo encola columnas en el borde o junto a bloques que podrían ser cuevas/aleros.
                            if lx == 0 || lx == 15 || lz == 0 || lz == 15 || wy <= 130 {
                                let has_dark_neighbor =
                                    DIRS.iter().any(|d| {
                                        let nx = lx as i32 + d[0];
                                        let ny = wy + d[1];
                                        let nz = lz as i32 + d[2];
                                        if (0..16).contains(&nx) && (0..16).contains(&nz) && (MIN_Y..=MAX_Y).contains(&ny) {
                                            let nb = chunk.get_block(nx as usize, ny, nz as usize);
                                            let (ns, _) = chunk.get_light(nx as usize, ny, nz as usize);
                                            nb.def().light_opacity < 15 && ns < 14
                                        } else {
                                            false
                                        }
                                    });
                                if has_dark_neighbor {
                                    sky_queue.push_back((base_wx + lx as i32, wy, base_wz + lz as i32, 15));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    propagate_block_bfs(world, &mut block_queue);
    propagate_sky_bfs(world, &mut sky_queue);
}

/// Actualiza la iluminación solar y de bloque tras colocar o romper un bloque en `(wx, wy, wz)`.
/// Usa BFS dual (cola de borrado + cola de re-siembra) para que quitar una fuente de luz oscurezca correctamente.
pub fn update_light_at(
    world: &mut VoxelWorldData,
    wx: i32,
    wy: i32,
    wz: i32,
    old_block: BlockId,
    new_block: BlockId,
) {
    if !(MIN_Y..=MAX_Y).contains(&wy) {
        return;
    }

    let old_emit = old_block.def().light_emission;
    let new_emit = new_block.def().light_emission;
    let (cur_sky, cur_blk) = world.get_light(wx, wy, wz);

    // --- 1. Luz de bloque ---
    let mut blk_add = VecDeque::new();
    let mut blk_remove = VecDeque::new();

    if old_emit > 0 || new_block.def().light_opacity >= 15 {
        if cur_blk > 0 {
            world.set_light(wx, wy, wz, cur_sky, 0);
            blk_remove.push_back((wx, wy, wz, cur_blk));
        }
    }

    if new_emit > 0 {
        let (s, _) = world.get_light(wx, wy, wz);
        world.set_light(wx, wy, wz, s, new_emit);
        blk_add.push_back((wx, wy, wz, new_emit));
    }

    remove_block_bfs(world, &mut blk_remove, &mut blk_add);

    if new_block.def().light_opacity < 15 {
        // Permite que la luz de bloque vecina entre en el hueco recién abierto.
        for d in DIRS {
            let (nx, ny, nz) = (wx + d[0], wy + d[1], wz + d[2]);
            let (_, nb) = world.get_light(nx, ny, nz);
            if nb > 1 {
                blk_add.push_back((nx, ny, nz, nb));
            }
        }
    }
    propagate_block_bfs(world, &mut blk_add);

    // --- 2. Luz de cielo ---
    let mut sky_add = VecDeque::new();
    let mut sky_remove = VecDeque::new();
    let old_opacity = old_block.def().light_opacity;
    let new_opacity = new_block.def().light_opacity;

    if new_opacity > old_opacity {
        // Al colocar un bloque opaco, borra la columna de luz de cielo afectada hacia abajo.
        let (s, b) = world.get_light(wx, wy, wz);
        if s > 0 {
            world.set_light(wx, wy, wz, 0, b);
            sky_remove.push_back((wx, wy, wz, s));
        }
        // También invalida la luz solar directa vertical debajo si venía de arriba con valor 15.
        let mut cy = wy - 1;
        while cy >= MIN_Y {
            let block_below = world.get_block(wx, cy, wz);
            let (sb, bb) = world.get_light(wx, cy, wz);
            if sb == 15 {
                world.set_light(wx, cy, wz, 0, bb);
                sky_remove.push_back((wx, cy, wz, 15));
            } else {
                break;
            }
            if block_below.def().light_opacity >= 15 {
                break;
            }
            cy -= 1;
        }
    } else if new_opacity < old_opacity {
        // Al abrir un bloque, comprueba si el cielo ilumina directamente desde arriba.
        let (above_sky, _) = world.get_light(wx, wy + 1, wz);
        if above_sky == 15 && new_opacity == 0 {
            let mut cy = wy;
            while cy >= MIN_Y {
                let b_at = world.get_block(wx, cy, wz);
                if b_at.def().light_opacity >= 15 {
                    break;
                }
                let (_, bb) = world.get_light(wx, cy, wz);
                let val = 15u8.saturating_sub(b_at.def().light_opacity);
                world.set_light(wx, cy, wz, val, bb);
                sky_add.push_back((wx, cy, wz, val));
                if b_at.def().light_opacity > 0 {
                    break;
                }
                cy -= 1;
            }
        }
        for d in DIRS {
            let (nx, ny, nz) = (wx + d[0], wy + d[1], wz + d[2]);
            let (ns, _) = world.get_light(nx, ny, nz);
            if ns > 1 {
                sky_add.push_back((nx, ny, nz, ns));
            }
        }
    }

    remove_sky_bfs(world, &mut sky_remove, &mut sky_add);
    propagate_sky_bfs(world, &mut sky_add);
}

fn propagate_block_bfs(world: &mut VoxelWorldData, queue: &mut VecDeque<(i32, i32, i32, u8)>) {
    while let Some((x, y, z, level)) = queue.pop_front() {
        if level <= 1 {
            continue;
        }
        for d in DIRS {
            let (nx, ny, nz) = (x + d[0], y + d[1], z + d[2]);
            if !(MIN_Y..=MAX_Y).contains(&ny) {
                continue;
            }
            let (cx, cz) = crate::world_to_chunk(nx, nz);
            if world.get_chunk(cx, cz).is_none() {
                continue;
            }
            let nb = world.get_block(nx, ny, nz);
            let opacity = nb.def().light_opacity;
            if opacity >= 15 {
                continue;
            }
            let step = opacity.max(1);
            let candidate = level.saturating_sub(step);
            if candidate == 0 {
                continue;
            }
            let (ns, current_blk) = world.get_light(nx, ny, nz);
            if current_blk < candidate {
                world.set_light(nx, ny, nz, ns, candidate);
                queue.push_back((nx, ny, nz, candidate));
            }
        }
    }
}

fn remove_block_bfs(
    world: &mut VoxelWorldData,
    remove_queue: &mut VecDeque<(i32, i32, i32, u8)>,
    reseed_queue: &mut VecDeque<(i32, i32, i32, u8)>,
) {
    while let Some((x, y, z, old_level)) = remove_queue.pop_front() {
        for d in DIRS {
            let (nx, ny, nz) = (x + d[0], y + d[1], z + d[2]);
            if !(MIN_Y..=MAX_Y).contains(&ny) {
                continue;
            }
            let (cx, cz) = crate::world_to_chunk(nx, nz);
            if world.get_chunk(cx, cz).is_none() {
                continue;
            }
            let (ns, neighbor_blk) = world.get_light(nx, ny, nz);
            if neighbor_blk != 0 && neighbor_blk < old_level {
                world.set_light(nx, ny, nz, ns, 0);
                remove_queue.push_back((nx, ny, nz, neighbor_blk));
            } else if neighbor_blk >= old_level && neighbor_blk > 0 {
                reseed_queue.push_back((nx, ny, nz, neighbor_blk));
            }
        }
    }
}

fn propagate_sky_bfs(world: &mut VoxelWorldData, queue: &mut VecDeque<(i32, i32, i32, u8)>) {
    while let Some((x, y, z, level)) = queue.pop_front() {
        if level == 0 {
            continue;
        }
        for d in DIRS {
            let (nx, ny, nz) = (x + d[0], y + d[1], z + d[2]);
            if !(MIN_Y..=MAX_Y).contains(&ny) {
                continue;
            }
            let (cx, cz) = crate::world_to_chunk(nx, nz);
            if world.get_chunk(cx, cz).is_none() {
                continue;
            }
            let nb = world.get_block(nx, ny, nz);
            let opacity = nb.def().light_opacity;
            if opacity >= 15 {
                continue;
            }
            let candidate = if d[1] == -1 && level == 15 && opacity == 0 {
                15
            } else {
                level.saturating_sub(opacity.max(1))
            };
            if candidate == 0 {
                continue;
            }
            let (current_sky, nb_blk) = world.get_light(nx, ny, nz);
            if current_sky < candidate {
                world.set_light(nx, ny, nz, candidate, nb_blk);
                queue.push_back((nx, ny, nz, candidate));
            }
        }
    }
}

fn remove_sky_bfs(
    world: &mut VoxelWorldData,
    remove_queue: &mut VecDeque<(i32, i32, i32, u8)>,
    reseed_queue: &mut VecDeque<(i32, i32, i32, u8)>,
) {
    while let Some((x, y, z, old_level)) = remove_queue.pop_front() {
        for d in DIRS {
            let (nx, ny, nz) = (x + d[0], y + d[1], z + d[2]);
            if !(MIN_Y..=MAX_Y).contains(&ny) {
                continue;
            }
            let (cx, cz) = crate::world_to_chunk(nx, nz);
            if world.get_chunk(cx, cz).is_none() {
                continue;
            }
            let (neighbor_sky, nb_blk) = world.get_light(nx, ny, nz);
            let can_clear = neighbor_sky != 0
                && (neighbor_sky < old_level || (d[1] == -1 && old_level == 15 && neighbor_sky == 15));
            if can_clear {
                world.set_light(nx, ny, nz, 0, nb_blk);
                remove_queue.push_back((nx, ny, nz, neighbor_sky));
            } else if neighbor_sky >= old_level && neighbor_sky > 0 {
                reseed_queue.push_back((nx, ny, nz, neighbor_sky));
            }
        }
    }
}
