//! Simulación de redstone y automatización (cables, antorchas, palancas, botones,
//! placas de presión, lámparas, puertas, pistones, tolvas y detonación de TNT).

use std::collections::{HashMap, HashSet, VecDeque};

use crate::block::BlockId;
use crate::chunk::VoxelWorldData;
use crate::containers::ChestState;
use crate::furnace::FurnaceState;
use crate::simulation::replace_block_and_light;

/// Resultado de propagar una red de redstone alrededor de un cambio.
#[derive(Clone, Debug, Default)]
pub struct RedstoneUpdateResult {
    pub changed_positions: Vec<[i32; 3]>,
    pub ignited_tnt: Vec<[i32; 3]>,
    pub activated_mechanism: bool,
}

const DIRS6: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

const HORIZ4: [[i32; 3]; 4] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];

#[inline]
fn is_power_source(id: BlockId) -> bool {
    matches!(
        id,
        BlockId::REDSTONE_TORCH
            | BlockId::LEVER_ON
            | BlockId::STONE_BUTTON_ON
            | BlockId::PRESSURE_PLATE_ON
    )
}

#[inline]
fn is_wire(id: BlockId) -> bool {
    id == BlockId::REDSTONE_WIRE_OFF || id == BlockId::REDSTONE_WIRE_ON
}

fn can_piston_push(id: BlockId) -> bool {
    !id.is_air()
        && !id.def().is_fluid
        && id.def().hardness >= 0.0
        && !matches!(
            id,
            BlockId::BEDROCK
                | BlockId::OBSIDIAN
                | BlockId::CHEST
                | BlockId::FURNACE
                | BlockId::FURNACE_LIT
                | BlockId::ENCHANTING_TABLE
                | BlockId::ANVIL
                | BlockId::PISTON
                | BlockId::PISTON_EXTENDED
                | BlockId::PISTON_HEAD
                | BlockId::MOB_SPAWNER
                | BlockId::END_PORTAL
                | BlockId::END_PORTAL_FRAME
                | BlockId::END_PORTAL_FRAME_LIT
                | BlockId::NETHER_PORTAL
        )
}

/// Recalcula la energía redstone en un cubo alrededor de `origin` con BFS de alcance 15.
pub fn update_redstone_network(
    world: &mut VoxelWorldData,
    origin: [i32; 3],
    radius: i32,
) -> RedstoneUpdateResult {
    let r = radius.clamp(2, 20);
    let mut powered_wire: HashMap<[i32; 3], u8> = HashMap::new();
    let mut powered_blocks: HashSet<[i32; 3]> = HashSet::new();
    let mut queue: VecDeque<([i32; 3], u8)> = VecDeque::new();

    // 1. Reunir fuentes activas dentro del área.
    for dy in -r..=r {
        let y = origin[1] + dy;
        if y <= crate::MIN_Y || y >= crate::MAX_Y {
            continue;
        }
        for dz in -r..=r {
            for dx in -r..=r {
                let p = [origin[0] + dx, y, origin[2] + dz];
                let b = world.get_block(p[0], p[1], p[2]);
                if is_power_source(b) {
                    powered_blocks.insert(p);
                    for d in DIRS6 {
                        let np = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
                        powered_blocks.insert(np);
                        let nb = world.get_block(np[0], np[1], np[2]);
                        if is_wire(nb) {
                            powered_wire.insert(np, 15);
                            queue.push_back((np, 15));
                        }
                    }
                }
            }
        }
    }

    // 2. BFS de atenuación 15 -> 0 por cables adyacentes (incluye escalón vertical ±1).
    while let Some((p, sig)) = queue.pop_front() {
        for d in DIRS6 {
            let np = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
            powered_blocks.insert(np);
        }
        if sig <= 1 {
            continue;
        }
        let next_sig = sig - 1;
        for h in HORIZ4 {
            for dy in -1..=1 {
                let np = [p[0] + h[0], p[1] + dy, p[2] + h[2]];
                if (np[0] - origin[0]).abs() > r + 4
                    || (np[1] - origin[1]).abs() > r + 4
                    || (np[2] - origin[2]).abs() > r + 4
                {
                    continue;
                }
                let nb = world.get_block(np[0], np[1], np[2]);
                if is_wire(nb) {
                    let prev = powered_wire.get(&np).copied().unwrap_or(0);
                    if next_sig > prev {
                        powered_wire.insert(np, next_sig);
                        queue.push_back((np, next_sig));
                    }
                }
            }
        }
    }

    // 3. Aplicar cambios a cables, lámparas, puertas, pistones y TNT.
    let mut res = RedstoneUpdateResult::default();
    let mut piston_ops: Vec<([i32; 3], bool)> = Vec::new();

    for dy in -r..=r {
        let y = origin[1] + dy;
        if y <= crate::MIN_Y || y >= crate::MAX_Y {
            continue;
        }
        for dz in -r..=r {
            for dx in -r..=r {
                let p = [origin[0] + dx, y, origin[2] + dz];
                let b = world.get_block(p[0], p[1], p[2]);
                let is_pow = powered_blocks.contains(&p) || powered_wire.contains_key(&p);

                match b {
                    BlockId::REDSTONE_WIRE_OFF if powered_wire.contains_key(&p) => {
                        replace_block_and_light(world, p, BlockId::REDSTONE_WIRE_ON);
                        res.changed_positions.push(p);
                    }
                    BlockId::REDSTONE_WIRE_ON if !powered_wire.contains_key(&p) => {
                        replace_block_and_light(world, p, BlockId::REDSTONE_WIRE_OFF);
                        res.changed_positions.push(p);
                    }
                    BlockId::REDSTONE_LAMP_OFF if is_pow => {
                        replace_block_and_light(world, p, BlockId::REDSTONE_LAMP_ON);
                        res.changed_positions.push(p);
                        res.activated_mechanism = true;
                    }
                    BlockId::REDSTONE_LAMP_ON if !is_pow => {
                        replace_block_and_light(world, p, BlockId::REDSTONE_LAMP_OFF);
                        res.changed_positions.push(p);
                    }
                    BlockId::OAK_DOOR_CLOSED if is_pow => {
                        replace_block_and_light(world, p, BlockId::OAK_DOOR_OPEN);
                        res.changed_positions.push(p);
                        res.activated_mechanism = true;
                    }
                    BlockId::OAK_DOOR_OPEN if !is_pow => {
                        // Solo cierra si hay un componente de redstone adyacente (evita cerrar puertas manuales).
                        let near_rs = DIRS6.iter().any(|d| {
                            let nb = world.get_block(p[0] + d[0], p[1] + d[1], p[2] + d[2]);
                            is_wire(nb) || is_power_source(nb) || matches!(nb, BlockId::LEVER_OFF | BlockId::STONE_BUTTON | BlockId::PRESSURE_PLATE)
                        });
                        if near_rs {
                            replace_block_and_light(world, p, BlockId::OAK_DOOR_CLOSED);
                            res.changed_positions.push(p);
                        }
                    }
                    BlockId::PISTON if is_pow => piston_ops.push((p, true)),
                    BlockId::PISTON_EXTENDED if !is_pow => piston_ops.push((p, false)),
                    BlockId::TNT if is_pow => {
                        replace_block_and_light(world, p, BlockId::AIR);
                        res.ignited_tnt.push(p);
                        res.changed_positions.push(p);
                        res.activated_mechanism = true;
                    }
                    _ => {}
                }
            }
        }
    }

    // 4. Extender o retraer pistones verticalmente (+Y).
    for (p, extend) in piston_ops {
        if extend {
            let mut chain: Vec<([i32; 3], BlockId)> = Vec::new();
            let mut blocked = false;
            for step in 1..=12 {
                let cp = [p[0], p[1] + step, p[2]];
                if cp[1] >= crate::MAX_Y {
                    blocked = true;
                    break;
                }
                let cb = world.get_block(cp[0], cp[1], cp[2]);
                if cb.is_air() || cb.def().is_replaceable {
                    break;
                }
                if !can_piston_push(cb) || step == 12 {
                    blocked = true;
                    break;
                }
                chain.push((cp, cb));
            }
            if !blocked {
                for (cp, cb) in chain.into_iter().rev() {
                    let dst = [cp[0], cp[1] + 1, cp[2]];
                    replace_block_and_light(world, dst, cb);
                    res.changed_positions.push(dst);
                }
                let head_pos = [p[0], p[1] + 1, p[2]];
                replace_block_and_light(world, p, BlockId::PISTON_EXTENDED);
                replace_block_and_light(world, head_pos, BlockId::PISTON_HEAD);
                res.changed_positions.push(p);
                res.changed_positions.push(head_pos);
                res.activated_mechanism = true;
            }
        } else {
            let head_pos = [p[0], p[1] + 1, p[2]];
            if world.get_block(head_pos[0], head_pos[1], head_pos[2]) == BlockId::PISTON_HEAD {
                replace_block_and_light(world, head_pos, BlockId::AIR);
                res.changed_positions.push(head_pos);
            }
            replace_block_and_light(world, p, BlockId::PISTON);
            res.changed_positions.push(p);
        }
    }

    res
}

/// Transfiere hasta 1 ítem desde un cofre/horno encima (`y+1`) hacia un cofre/horno debajo (`y-1`).
pub fn tick_hopper(
    pos: [i32; 3],
    chests: &mut [([i32; 3], ChestState)],
    furnaces: &mut [([i32; 3], FurnaceState)],
) -> bool {
    let above = [pos[0], pos[1] + 1, pos[2]];
    let below = [pos[0], pos[1] - 1, pos[2]];

    // Primero extraer 1 ítem si existe arriba y comprobar si cabe abajo.
    let pulled = if let Some((_, chest)) = chests.iter_mut().find(|(p, _)| *p == above) {
        chest.take_one()
    } else if let Some((_, furn)) = furnaces.iter_mut().find(|(p, _)| *p == above) {
        if let Some(out) = furn.output.as_mut() {
            let mut one = *out;
            one.count = 1;
            if out.count <= 1 {
                furn.output = None;
            } else {
                out.count -= 1;
            }
            Some(one)
        } else {
            None
        }
    } else {
        None
    };

    let Some(item) = pulled else {
        return false;
    };

    // Intentar insertar abajo.
    let leftover = if let Some((_, chest)) = chests.iter_mut().find(|(p, _)| *p == below) {
        chest.try_insert(item)
    } else if let Some((_, furn)) = furnaces.iter_mut().find(|(p, _)| *p == below) {
        match furn.input.as_mut() {
            None => {
                furn.input = Some(item);
                None
            }
            Some(inp)
                if inp.item == item.item
                    && inp.count < item.item.def().max_stack
                    && inp.enchants == item.enchants =>
            {
                inp.count += 1;
                None
            }
            Some(_) => Some(item),
        }
    } else {
        Some(item)
    };

    // Si no cupo abajo, devolverlo al contenedor de origen.
    if let Some(back) = leftover {
        if let Some((_, chest)) = chests.iter_mut().find(|(p, _)| *p == above) {
            chest.try_insert(back);
        } else if let Some((_, furn)) = furnaces.iter_mut().find(|(p, _)| *p == above) {
            match furn.output.as_mut() {
                None => furn.output = Some(back),
                Some(out) if out.item == back.item => out.count = out.count.saturating_add(1),
                _ => {}
            }
        }
        return false;
    }
    true
}
