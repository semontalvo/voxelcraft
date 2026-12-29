//! Física AABB estilo Minecraft y raycasting voxel 3D DDA (Amanatides & Woo).

use crate::block::{BlockShape, is_climbable, shape_boxes};
use crate::chunk::VoxelWorldData;

pub const PLAYER_HALF_WIDTH: f32 = 0.3;
pub const PLAYER_HEIGHT: f32 = 1.8;
pub const PLAYER_EYE_HEIGHT: f32 = 1.62;
pub const SNEAK_EYE_HEIGHT: f32 = 1.42;

pub const GRAVITY: f32 = 28.0;
pub const JUMP_VEL: f32 = 8.8;
pub const WALK_SPEED: f32 = 4.317;
pub const SPRINT_SPEED: f32 = 5.612;
pub const SNEAK_SPEED: f32 = 1.3;
pub const FLY_SPEED: f32 = 11.0;

/// Estado físico del cuerpo del jugador (`pos` = centro de los pies).
#[derive(Clone, Debug)]
pub struct PlayerBody {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub on_ground: bool,
    pub in_water: bool,
    pub eye_in_water: bool,
    pub flying: bool,
    pub sneaking: bool,
    pub sprinting: bool,
    pub fall_distance: f32,
    /// `true` mientras el jugador trepa una escalera de mano.
    pub on_ladder: bool,
}

impl Default for PlayerBody {
    fn default() -> Self {
        Self {
            pos: [0.5, 80.0, 0.5],
            vel: [0.0, 0.0, 0.0],
            on_ground: false,
            in_water: false,
            eye_in_water: false,
            flying: false,
            sneaking: false,
            sprinting: false,
            fall_distance: 0.0,
            on_ladder: false,
        }
    }
}

impl PlayerBody {
    #[inline]
    pub fn eye_height(&self) -> f32 {
        if self.sneaking && !self.flying {
            SNEAK_EYE_HEIGHT
        } else {
            PLAYER_EYE_HEIGHT
        }
    }

    #[inline]
    pub fn eye_pos(&self) -> [f32; 3] {
        [self.pos[0], self.pos[1] + self.eye_height(), self.pos[2]]
    }
}

/// Entrada de movimiento normalizada en el plano horizontal.
#[derive(Copy, Clone, Debug, Default)]
pub struct MoveInput {
    pub wish_x: f32,
    pub wish_z: f32,
    pub jump: bool,
    pub sneak: bool,
    pub sprint: bool,
}

/// Comprueba si el AABB del jugador interseca el bloque entero `[bx, by, bz]`.
#[inline]
pub fn aabb_intersects_block(player_pos: [f32; 3], block_pos: [i32; 3]) -> bool {
    let min_x = player_pos[0] - PLAYER_HALF_WIDTH;
    let max_x = player_pos[0] + PLAYER_HALF_WIDTH;
    let min_y = player_pos[1];
    let max_y = player_pos[1] + PLAYER_HEIGHT;
    let min_z = player_pos[2] - PLAYER_HALF_WIDTH;
    let max_z = player_pos[2] + PLAYER_HALF_WIDTH;

    let bx = block_pos[0] as f32;
    let by = block_pos[1] as f32;
    let bz = block_pos[2] as f32;

    max_x > bx
        && min_x < bx + 1.0
        && max_y > by
        && min_y < by + 1.0
        && max_z > bz
        && min_z < bz + 1.0
}

/// Extensión vertical `(techo_mínimo, suelo_máximo)` de las cajas sólidas que solapan al jugador en `pos`.
/// Devuelve `(min_bottom, max_top)` en coordenadas de mundo, o `None` si no hay colisión.
fn collision_extent(pos: [f32; 3], world: &VoxelWorldData) -> Option<(f32, f32)> {
    const EPS: f32 = 1e-4;
    let min_x = (pos[0] - PLAYER_HALF_WIDTH + EPS).floor() as i32;
    let max_x = (pos[0] + PLAYER_HALF_WIDTH - EPS).floor() as i32;
    let min_y = (pos[1] + EPS).floor() as i32;
    let max_y = (pos[1] + PLAYER_HEIGHT - EPS).floor() as i32;
    let min_z = (pos[2] - PLAYER_HALF_WIDTH + EPS).floor() as i32;
    let max_z = (pos[2] + PLAYER_HALF_WIDTH - EPS).floor() as i32;

    let p_min = [pos[0] - PLAYER_HALF_WIDTH, pos[1], pos[2] - PLAYER_HALF_WIDTH];
    let p_max = [pos[0] + PLAYER_HALF_WIDTH, pos[1] + PLAYER_HEIGHT, pos[2] + PLAYER_HALF_WIDTH];
    let mut result: Option<(f32, f32)> = None;
    let mut add = |bottom: f32, top: f32| {
        result = Some(match result {
            Some((b, t)) => (b.min(bottom), t.max(top)),
            None => (bottom, top),
        });
    };

    for y in min_y..=max_y {
        for z in min_z..=max_z {
            for x in min_x..=max_x {
                let b = world.get_block(x, y, z);
                let def = b.def();
                if !def.is_solid {
                    continue;
                }
                if def.shape != BlockShape::Boxes {
                    add(y as f32, y as f32 + 1.0);
                    continue;
                }
                for bx in shape_boxes(b) {
                    let x0 = x as f32 + bx[0] as f32 / 16.0;
                    let y0 = y as f32 + bx[1] as f32 / 16.0;
                    let z0 = z as f32 + bx[2] as f32 / 16.0;
                    let x1 = x as f32 + bx[3] as f32 / 16.0;
                    let y1 = y as f32 + bx[4] as f32 / 16.0;
                    let z1 = z as f32 + bx[5] as f32 / 16.0;
                    if p_max[0] - EPS > x0
                        && p_min[0] + EPS < x1
                        && p_max[1] - EPS > y0
                        && p_min[1] + EPS < y1
                        && p_max[2] - EPS > z0
                        && p_min[2] + EPS < z1
                    {
                        add(y0, y1);
                    }
                }
            }
        }
    }
    result
}

#[inline]
fn overlaps_solid(pos: [f32; 3], world: &VoxelWorldData) -> bool {
    collision_extent(pos, world).is_some()
}

/// Intenta subir un escalón (≤ 0.6 bloques) cuando el movimiento horizontal choca; devuelve la nueva `y`.
fn try_step_up(next: [f32; 3], world: &VoxelWorldData) -> Option<f32> {
    let (_, top) = collision_extent(next, world)?;
    let lift = top - next[1];
    if lift > 0.0 && lift <= 0.6 {
        let raised = [next[0], top + 1e-3, next[2]];
        if !overlaps_solid(raised, world) {
            return Some(raised[1]);
        }
    }
    None
}

fn has_ground_below(pos: [f32; 3], world: &VoxelWorldData) -> bool {
    const EPS: f32 = 1e-3;
    let probe_y = (pos[1] - 0.08).floor() as i32;
    let min_x = (pos[0] - PLAYER_HALF_WIDTH + EPS).floor() as i32;
    let max_x = (pos[0] + PLAYER_HALF_WIDTH - EPS).floor() as i32;
    let min_z = (pos[2] - PLAYER_HALF_WIDTH + EPS).floor() as i32;
    let max_z = (pos[2] + PLAYER_HALF_WIDTH - EPS).floor() as i32;

    for z in min_z..=max_z {
        for x in min_x..=max_x {
            if world.get_block(x, probe_y, z).def().is_solid {
                return true;
            }
        }
    }
    false
}

/// Avanza la física del jugador en `dt` segundos.
/// Devuelve el daño por caída infligido en este paso (0.0 si no hubo).
pub fn step_player_physics(
    body: &mut PlayerBody,
    input: MoveInput,
    world: &VoxelWorldData,
    dt: f32,
) -> f32 {
    let dt = dt.clamp(0.0, 0.05);
    body.sneaking = input.sneak;

    // Detecta inmersión en agua.
    let feet_block = world.get_block(
        body.pos[0].floor() as i32,
        (body.pos[1] + 0.4).floor() as i32,
        body.pos[2].floor() as i32,
    );
    let eye = body.eye_pos();
    let eye_block = world.get_block(
        eye[0].floor() as i32,
        eye[1].floor() as i32,
        eye[2].floor() as i32,
    );
    let ladder_low = world.get_block(
        body.pos[0].floor() as i32,
        (body.pos[1] + 0.08).floor() as i32,
        body.pos[2].floor() as i32,
    );
    let ladder_high = world.get_block(
        body.pos[0].floor() as i32,
        (body.pos[1] + 0.9).floor() as i32,
        body.pos[2].floor() as i32,
    );
    body.on_ladder = (is_climbable(ladder_low) || is_climbable(ladder_high)) && !body.flying;
    body.in_water = feet_block.def().is_fluid;
    body.eye_in_water = eye_block.def().is_fluid;

    let wish_len = (input.wish_x * input.wish_x + input.wish_z * input.wish_z).sqrt();
    let (wx, wz) = if wish_len > 1e-4 {
        (input.wish_x / wish_len.max(1.0), input.wish_z / wish_len.max(1.0))
    } else {
        (0.0, 0.0)
    };

    body.sprinting = input.sprint && !input.sneak && wish_len > 0.1;

    let max_speed = if body.flying {
        if body.sprinting {
            FLY_SPEED * 1.9
        } else {
            FLY_SPEED
        }
    } else if body.sneaking {
        SNEAK_SPEED
    } else if body.sprinting {
        SPRINT_SPEED
    } else if body.in_water {
        WALK_SPEED * 0.62
    } else {
        WALK_SPEED
    };

    let accel = if body.flying || body.on_ground || body.in_water {
        16.0
    } else {
        6.5
    };
    let blend = (accel * dt).clamp(0.0, 1.0);
    body.vel[0] += (wx * max_speed - body.vel[0]) * blend;
    body.vel[2] += (wz * max_speed - body.vel[2]) * blend;

    // Movimiento vertical
    if body.flying {
        let mut vy = 0.0;
        if input.jump {
            vy += FLY_SPEED * 0.9;
        }
        if input.sneak {
            vy -= FLY_SPEED * 0.9;
        }
        body.vel[1] += (vy - body.vel[1]) * (12.0 * dt).clamp(0.0, 1.0);
        body.fall_distance = 0.0;
    } else if body.on_ladder {
        body.vel[1] = if input.jump {
            3.4
        } else if input.sneak {
            0.0
        } else {
            -2.2
        };
        body.fall_distance = 0.0;
    } else if body.in_water {
        body.vel[1] -= (GRAVITY * 0.25) * dt;
        body.vel[1] *= (1.0 - 3.5 * dt).max(0.0);
        if input.jump {
            body.vel[1] = 4.2;
        }
        body.vel[1] = body.vel[1].clamp(-6.0, 6.0);
        body.fall_distance = 0.0;
    } else {
        if input.jump && body.on_ground {
            body.vel[1] = JUMP_VEL;
            body.on_ground = false;
        }
        body.vel[1] -= GRAVITY * dt;
        body.vel[1] = body.vel[1].max(-55.0);
    }

    let prev_y = body.pos[1];
    let was_on_ground = body.on_ground;
    let mut fall_damage = 0.0;

    // --- Resolución eje X (con protección anti-caída al agacharse) ---
    let mut next_x = body.pos;
    next_x[0] += body.vel[0] * dt;
    if overlaps_solid(next_x, world) {
        if let (true, false, Some(ny)) = (was_on_ground, body.flying, try_step_up(next_x, world)) {
            body.pos[0] = next_x[0];
            body.pos[1] = ny;
        } else {
            body.vel[0] = 0.0;
        }
    } else if was_on_ground && body.sneaking && !body.flying && !has_ground_below(next_x, world) {
        body.vel[0] = 0.0;
    } else {
        body.pos[0] = next_x[0];
    }

    // --- Resolución eje Z ---
    let mut next_z = body.pos;
    next_z[2] += body.vel[2] * dt;
    if overlaps_solid(next_z, world) {
        if let (true, false, Some(ny)) = (was_on_ground, body.flying, try_step_up(next_z, world)) {
            body.pos[2] = next_z[2];
            body.pos[1] = ny;
        } else {
            body.vel[2] = 0.0;
        }
    } else if was_on_ground && body.sneaking && !body.flying && !has_ground_below(next_z, world) {
        body.vel[2] = 0.0;
    } else {
        body.pos[2] = next_z[2];
    }

    // --- Resolución eje Y ---
    let mut next_y = body.pos;
    next_y[1] += body.vel[1] * dt;
    if let Some((min_bottom, max_top)) = collision_extent(next_y, world) {
        if body.vel[1] < 0.0 {
            // Ajusta exactamente sobre la cara superior de la caja sólida más alta debajo.
            body.pos[1] = max_top;
            if body.fall_distance > 3.0 && !body.in_water && !body.flying {
                fall_damage = (body.fall_distance - 3.0).floor();
            }
            body.fall_distance = 0.0;
            body.on_ground = true;
        } else if body.vel[1] > 0.0 {
            // Tope con el techo.
            body.pos[1] = min_bottom - PLAYER_HEIGHT - 1e-4;
        }
        body.vel[1] = 0.0;
    } else {
        body.pos[1] = next_y[1];
        body.on_ground = false;
        if body.pos[1] < prev_y && !body.flying && !body.in_water {
            body.fall_distance += prev_y - body.pos[1];
        } else if body.pos[1] > prev_y {
            body.fall_distance = 0.0;
        }
    }

    fall_damage
}

/// Resultado de un raycast voxel 3D DDA.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct RaycastHit {
    pub block: [i32; 3],
    pub normal: [i32; 3],
    /// Distancia en bloques cuantizada en milésimas para comparar fácilmente.
    pub dist_mm: u32,
}

impl RaycastHit {
    #[inline]
    pub fn distance(self) -> f32 {
        self.dist_mm as f32 / 1000.0
    }

    /// Bloque adyacente donde colocar un bloque nuevo sobre la cara golpeada.
    #[inline]
    pub fn place_pos(self) -> [i32; 3] {
        [
            self.block[0] + self.normal[0],
            self.block[1] + self.normal[1],
            self.block[2] + self.normal[2],
        ]
    }
}

/// Trazado exacto 3D DDA (Amanatides & Woo) ignorando aire y fluidos.
pub fn raycast_voxel(
    world: &VoxelWorldData,
    origin: [f32; 3],
    dir: [f32; 3],
    max_dist: f32,
) -> Option<RaycastHit> {
    raycast_voxel_ex(world, origin, dir, max_dist, false)
}

/// Trazado exacto 3D DDA con opción de detectar bloques de fluido (útil para cubos vacíos).
pub fn raycast_voxel_ex(
    world: &VoxelWorldData,
    origin: [f32; 3],
    dir: [f32; 3],
    max_dist: f32,
    include_fluids: bool,
) -> Option<RaycastHit> {
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if len < 1e-6 {
        return None;
    }
    let dx = dir[0] / len;
    let dy = dir[1] / len;
    let dz = dir[2] / len;

    let mut x = origin[0].floor() as i32;
    let mut y = origin[1].floor() as i32;
    let mut z = origin[2].floor() as i32;

    let step_x = if dx > 0.0 { 1 } else if dx < 0.0 { -1 } else { 0 };
    let step_y = if dy > 0.0 { 1 } else if dy < 0.0 { -1 } else { 0 };
    let step_z = if dz > 0.0 { 1 } else if dz < 0.0 { -1 } else { 0 };

    let t_delta_x = if step_x != 0 { (1.0 / dx).abs() } else { f32::INFINITY };
    let t_delta_y = if step_y != 0 { (1.0 / dy).abs() } else { f32::INFINITY };
    let t_delta_z = if step_z != 0 { (1.0 / dz).abs() } else { f32::INFINITY };

    let mut t_max_x = if step_x > 0 {
        ((x + 1) as f32 - origin[0]) * t_delta_x
    } else if step_x < 0 {
        (origin[0] - x as f32) * t_delta_x
    } else {
        f32::INFINITY
    };
    let mut t_max_y = if step_y > 0 {
        ((y + 1) as f32 - origin[1]) * t_delta_y
    } else if step_y < 0 {
        (origin[1] - y as f32) * t_delta_y
    } else {
        f32::INFINITY
    };
    let mut t_max_z = if step_z > 0 {
        ((z + 1) as f32 - origin[2]) * t_delta_z
    } else if step_z < 0 {
        (origin[2] - z as f32) * t_delta_z
    } else {
        f32::INFINITY
    };

    let mut t = 0.0;
    let mut normal = [0, 0, 0];

    for _ in 0..128 {
        if t > max_dist {
            return None;
        }
        let b = world.get_block(x, y, z);
        if !b.is_air() && (include_fluids || !b.def().is_fluid) {
            return Some(RaycastHit {
                block: [x, y, z],
                normal,
                dist_mm: (t * 1000.0).round() as u32,
            });
        }

        if t_max_x < t_max_y && t_max_x < t_max_z {
            x += step_x;
            t = t_max_x;
            t_max_x += t_delta_x;
            normal = [-step_x, 0, 0];
        } else if t_max_y < t_max_z {
            y += step_y;
            t = t_max_y;
            t_max_y += t_delta_y;
            normal = [0, -step_y, 0];
        } else {
            z += step_z;
            t = t_max_z;
            t_max_z += t_delta_z;
            normal = [0, 0, -step_z];
        }
    }

    None
}
