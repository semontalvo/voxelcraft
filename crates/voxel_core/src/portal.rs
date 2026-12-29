//! Lógica pura de encendido y activación de portales (Inframundo y El Fin).

use crate::block::BlockId;
use crate::chunk::VoxelWorldData;
use crate::lighting::update_light_at;

fn set_and_relight(world: &mut VoxelWorldData, x: i32, y: i32, z: i32, block: BlockId) {
    let prev = world.get_block(x, y, z);
    if prev != block {
        world.set_block(x, y, z, block);
        update_light_at(world, x, y, z, prev, block);
    }
}

/// Intenta detectar un marco rectangular cerrado de `OBSIDIAN` en el plano XY (`axis = 0`)
/// o ZY (`axis = 1`) que contenga `pos` en su interior de aire, y lo rellena con `NETHER_PORTAL`.
pub fn try_ignite_nether_portal(world: &mut VoxelWorldData, pos: [i32; 3]) -> Option<Vec<[i32; 3]>> {
    if !world.get_block(pos[0], pos[1], pos[2]).is_air()
        && world.get_block(pos[0], pos[1], pos[2]) != BlockId::FIRE
    {
        return None;
    }

    for axis in 0..2 {
        let dir = if axis == 0 { [1i32, 0] } else { [0i32, 1] };
        let coord = |u: i32, v: i32| -> [i32; 3] {
            [pos[0] + dir[0] * u, pos[1] + v, pos[2] + dir[1] * u]
        };

        let mut min_u = 0i32;
        let mut ok = true;
        for u in -1..=-9 {
            let p = coord(u, 0);
            let b = world.get_block(p[0], p[1], p[2]);
            if b == BlockId::OBSIDIAN {
                min_u = u + 1;
                break;
            }
            if !b.is_air() && b != BlockId::FIRE {
                ok = false;
                break;
            }
            if u == -9 {
                ok = false;
            }
        }
        if !ok {
            continue;
        }

        let mut max_u = 0i32;
        for u in 1..=9 {
            let p = coord(u, 0);
            let b = world.get_block(p[0], p[1], p[2]);
            if b == BlockId::OBSIDIAN {
                max_u = u - 1;
                break;
            }
            if !b.is_air() && b != BlockId::FIRE {
                ok = false;
                break;
            }
            if u == 9 {
                ok = false;
            }
        }
        let width = max_u - min_u + 1;
        if !ok || !(2..=8).contains(&width) {
            continue;
        }

        let mut min_v = 0i32;
        for v in -1..=-9 {
            let p = coord(0, v);
            let b = world.get_block(p[0], p[1], p[2]);
            if b == BlockId::OBSIDIAN {
                min_v = v + 1;
                break;
            }
            if !b.is_air() && b != BlockId::FIRE {
                ok = false;
                break;
            }
            if v == -9 {
                ok = false;
            }
        }
        if !ok {
            continue;
        }

        let mut max_v = 0i32;
        for v in 1..=9 {
            let p = coord(0, v);
            let b = world.get_block(p[0], p[1], p[2]);
            if b == BlockId::OBSIDIAN {
                max_v = v - 1;
                break;
            }
            if !b.is_air() && b != BlockId::FIRE {
                ok = false;
                break;
            }
            if v == 9 {
                ok = false;
            }
        }
        let height = max_v - min_v + 1;
        if !ok || !(3..=8).contains(&height) {
            continue;
        }

        // Validar todo el interior (aire/fuego) y los 4 lados del marco (obsidiana).
        for v in min_v..=max_v {
            let left = coord(min_u - 1, v);
            let right = coord(max_u + 1, v);
            if world.get_block(left[0], left[1], left[2]) != BlockId::OBSIDIAN
                || world.get_block(right[0], right[1], right[2]) != BlockId::OBSIDIAN
            {
                ok = false;
                break;
            }
            for u in min_u..=max_u {
                let p = coord(u, v);
                let b = world.get_block(p[0], p[1], p[2]);
                if !b.is_air() && b != BlockId::FIRE {
                    ok = false;
                    break;
                }
            }
            if !ok {
                break;
            }
        }
        if !ok {
            continue;
        }

        for u in min_u..=max_u {
            let bot = coord(u, min_v - 1);
            let top = coord(u, max_v + 1);
            if world.get_block(bot[0], bot[1], bot[2]) != BlockId::OBSIDIAN
                || world.get_block(top[0], top[1], top[2]) != BlockId::OBSIDIAN
            {
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }

        let mut filled = Vec::with_capacity((width * height) as usize);
        for v in min_v..=max_v {
            for u in min_u..=max_u {
                let p = coord(u, v);
                set_and_relight(world, p[0], p[1], p[2], BlockId::NETHER_PORTAL);
                filled.push(p);
            }
        }
        return Some(filled);
    }

    None
}

/// Construye una plataforma sólida de obsidiana `5×5` y un portal encendido `4×5`
/// al llegar al Inframundo o regresar al Mundo Principal.
pub fn build_arrival_nether_portal(world: &mut VoxelWorldData, center: [i32; 3]) {
    let [cx, cy, cz] = center;
    // Plataforma y despeje interior
    for dz in -2..=2 {
        for dx in -2..=2 {
            set_and_relight(world, cx + dx, cy - 1, cz + dz, BlockId::OBSIDIAN);
            for dy in 0..=4 {
                set_and_relight(world, cx + dx, cy + dy, cz + dz, BlockId::AIR);
            }
        }
    }
    // Marco 4×5 en plano XY centrado en (cx, cy, cz)
    for dy in -1..=3 {
        for dx in -1..=2 {
            let edge = dy == -1 || dy == 3 || dx == -1 || dx == 2;
            let b = if edge {
                BlockId::OBSIDIAN
            } else {
                BlockId::NETHER_PORTAL
            };
            set_and_relight(world, cx + dx, cy + dy, cz, b);
        }
    }
}

/// Verifica si `frame_pos` pertenece a un anillo `5×5` de 12 marcos `END_PORTAL_FRAME_LIT`.
/// Si todos están encendidos, activa el interior `3×3` con `BlockId::END_PORTAL`.
pub fn try_activate_end_portal(
    world: &mut VoxelWorldData,
    frame_pos: [i32; 3],
) -> Option<Vec<[i32; 3]>> {
    let fy = frame_pos[1];
    // El centro del portal 3×3 puede estar a offset (-2..=2, -2..=2) de cualquier bloque del anillo 5×5.
    for oz in -2..=2 {
        for ox in -2..=2 {
            let cx = frame_pos[0] + ox;
            let cz = frame_pos[2] + oz;
            let mut all_lit = true;
            for dz in -2i32..=2 {
                for dx in -2i32..=2 {
                    let on_ring = dx.abs() == 2 || dz.abs() == 2;
                    let is_corner = dx.abs() == 2 && dz.abs() == 2;
                    if !on_ring || is_corner {
                        continue;
                    }
                    if world.get_block(cx + dx, fy, cz + dz) != BlockId::END_PORTAL_FRAME_LIT {
                        all_lit = false;
                        break;
                    }
                }
                if !all_lit {
                    break;
                }
            }
            if all_lit {
                let mut filled = Vec::with_capacity(9);
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        set_and_relight(world, cx + dx, fy, cz + dz, BlockId::END_PORTAL);
                        filled.push([cx + dx, fy, cz + dz]);
                    }
                }
                return Some(filled);
            }
        }
    }
    None
}

/// Activa el Portal de Retorno en el pedestal central de El Fin `(0, 64, 0)`
/// y coloca el Huevo del Dragón en la cima del pilar central `(0, 68, 0)`.
pub fn activate_end_return_portal(world: &mut VoxelWorldData) {
    for dy in 0..=3 {
        set_and_relight(world, 0, 64 + dy, 0, BlockId::BEDROCK);
    }
    set_and_relight(world, 0, 68, 0, BlockId::DRAGON_EGG);
    for dz in -2i32..=2 {
        for dx in -2i32..=2 {
            if dx == 0 && dz == 0 {
                continue;
            }
            let on_rim = dx.abs() == 2 || dz.abs() == 2;
            if on_rim {
                if !(dx.abs() == 2 && dz.abs() == 2) {
                    set_and_relight(world, dx, 64, dz, BlockId::BEDROCK);
                }
            } else {
                set_and_relight(world, dx, 64, dz, BlockId::END_PORTAL);
            }
        }
    }
}
