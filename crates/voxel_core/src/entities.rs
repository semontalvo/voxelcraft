//! Entidades dinámicas puras: ítems físicos caídos, mobs con IA, daño por sol y combate.

use crate::block::ToolKind;
use crate::chunk::VoxelWorldData;
use crate::inventory::{ItemId, ItemStack};
use crate::physics::GRAVITY;

/// Ítem físico en el suelo con gravedad, rebote y retraso de recogida.
#[derive(Clone, Debug)]
pub struct DroppedItemSim {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub stack: ItemStack,
    pub age: f32,
    pub pickup_delay: f32,
}

impl DroppedItemSim {
    pub fn new(pos: [f32; 3], vel: [f32; 3], stack: ItemStack) -> Self {
        Self {
            pos,
            vel,
            stack,
            age: 0.0,
            pickup_delay: 0.35,
        }
    }
}

/// Avanza la física de un ítem físico caído.
pub fn step_dropped_item(item: &mut DroppedItemSim, world: &VoxelWorldData, dt: f32) {
    let dt = dt.clamp(0.0, 0.05);
    item.age += dt;
    item.pickup_delay = (item.pickup_delay - dt).max(0.0);

    item.vel[1] -= (GRAVITY * 0.72) * dt;
    item.vel[1] = item.vel[1].max(-22.0);

    // Movimiento horizontal con rozamiento.
    let nx = item.pos[0] + item.vel[0] * dt;
    let check_x = world.get_block(
        nx.floor() as i32,
        (item.pos[1] + 0.15).floor() as i32,
        item.pos[2].floor() as i32,
    );
    if check_x.def().is_solid {
        item.vel[0] = -item.vel[0] * 0.25;
    } else {
        item.pos[0] = nx;
    }

    let nz = item.pos[2] + item.vel[2] * dt;
    let check_z = world.get_block(
        item.pos[0].floor() as i32,
        (item.pos[1] + 0.15).floor() as i32,
        nz.floor() as i32,
    );
    if check_z.def().is_solid {
        item.vel[2] = -item.vel[2] * 0.25;
    } else {
        item.pos[2] = nz;
    }

    // Movimiento vertical y reposo sobre bloques sólidos.
    let ny = item.pos[1] + item.vel[1] * dt;
    let below = world.get_block(
        item.pos[0].floor() as i32,
        ny.floor() as i32,
        item.pos[2].floor() as i32,
    );
    if item.vel[1] <= 0.0 && below.def().is_solid {
        item.pos[1] = ny.floor() + 1.0 + 0.02;
        if item.vel[1] < -2.5 {
            item.vel[1] = -item.vel[1] * 0.28;
        } else {
            item.vel[1] = 0.0;
        }
        item.vel[0] *= (1.0 - 9.0 * dt).max(0.0);
        item.vel[2] *= (1.0 - 9.0 * dt).max(0.0);
    } else {
        item.pos[1] = ny;
        item.vel[0] *= (1.0 - 1.5 * dt).max(0.0);
        item.vel[2] *= (1.0 - 1.5 * dt).max(0.0);
    }
}

/// Comprueba si el jugador puede recoger un ítem caído.
#[inline]
pub fn can_pickup_item(item: &DroppedItemSim, player_pos: [f32; 3]) -> bool {
    if item.pickup_delay > 0.0 {
        return false;
    }
    let dx = item.pos[0] - player_pos[0];
    let dy = item.pos[1] - (player_pos[1] + 0.8);
    let dz = item.pos[2] - player_pos[2];
    dx * dx + dy * dy + dz * dz <= 1.75 * 1.75
}

/// Especies de mobs soportadas.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum MobKind {
    Pig,
    Cow,
    Zombie,
    Slime,
}

impl MobKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pig => "Cerdo",
            Self::Cow => "Vaca",
            Self::Zombie => "Zombi",
            Self::Slime => "Slime",
        }
    }

    pub const fn max_health(self) -> f32 {
        match self {
            Self::Pig | Self::Cow => 10.0,
            Self::Zombie => 20.0,
            Self::Slime => 12.0,
        }
    }

    pub const fn half_width(self) -> f32 {
        match self {
            Self::Pig | Self::Cow => 0.45,
            Self::Zombie => 0.35,
            Self::Slime => 0.48,
        }
    }

    pub const fn height(self) -> f32 {
        match self {
            Self::Pig => 0.9,
            Self::Cow => 1.35,
            Self::Zombie => 1.85,
            Self::Slime => 0.95,
        }
    }

    pub const fn move_speed(self) -> f32 {
        match self {
            Self::Pig => 2.1,
            Self::Cow => 1.9,
            Self::Zombie => 2.65,
            Self::Slime => 2.2,
        }
    }

    pub const fn is_hostile(self) -> bool {
        matches!(self, Self::Zombie | Self::Slime)
    }

    pub const fn attack_damage(self) -> f32 {
        match self {
            Self::Zombie => 3.0,
            Self::Slime => 2.0,
            _ => 0.0,
        }
    }

    pub const fn burns_in_sun(self) -> bool {
        matches!(self, Self::Zombie)
    }

    pub fn drop_table(self, seed: u64) -> Vec<ItemStack> {
        match self {
            Self::Pig => vec![ItemStack::new(ItemId::RAW_BEEF, 1 + (seed % 2) as u8)],
            Self::Cow => vec![ItemStack::new(ItemId::RAW_BEEF, 1 + (seed % 3) as u8)],
            Self::Zombie => {
                if seed.is_multiple_of(3) {
                    vec![ItemStack::new(ItemId::RAW_IRON, 1)]
                } else {
                    vec![ItemStack::new(ItemId::COAL, 1)]
                }
            }
            Self::Slime => vec![ItemStack::new(ItemId::CLAY, 1 + (seed % 2) as u8)],
        }
    }
}

/// Estado lógico de un mob.
#[derive(Clone, Debug)]
pub struct MobSim {
    pub kind: MobKind,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub yaw: f32,
    pub health: f32,
    pub on_ground: bool,
    pub hurt_timer: f32,
    pub attack_cooldown: f32,
    pub ai_timer: f32,
    pub wander_dir: [f32; 2],
    pub flee_timer: f32,
    pub dead: bool,
}

impl MobSim {
    pub fn new(kind: MobKind, pos: [f32; 3]) -> Self {
        Self {
            kind,
            pos,
            vel: [0.0; 3],
            yaw: 0.0,
            health: kind.max_health(),
            on_ground: false,
            hurt_timer: 0.0,
            attack_cooldown: 0.0,
            ai_timer: 0.5,
            wander_dir: [0.0, 0.0],
            flee_timer: 0.0,
            dead: false,
        }
    }

    #[inline]
    pub fn aabb(&self) -> ([f32; 3], [f32; 3]) {
        let hw = self.kind.half_width();
        (
            [self.pos[0] - hw, self.pos[1], self.pos[2] - hw],
            [self.pos[0] + hw, self.pos[1] + self.kind.height(), self.pos[2] + hw],
        )
    }
}

fn mob_overlaps_solid(mob: &MobSim, pos: [f32; 3], world: &VoxelWorldData) -> bool {
    const EPS: f32 = 1e-4;
    let hw = mob.kind.half_width();
    let h = mob.kind.height();
    let min_x = (pos[0] - hw + EPS).floor() as i32;
    let max_x = (pos[0] + hw - EPS).floor() as i32;
    let min_y = (pos[1] + EPS).floor() as i32;
    let max_y = (pos[1] + h - EPS).floor() as i32;
    let min_z = (pos[2] - hw + EPS).floor() as i32;
    let max_z = (pos[2] + hw - EPS).floor() as i32;

    for y in min_y..=max_y {
        for z in min_z..=max_z {
            for x in min_x..=max_x {
                if world.get_block(x, y, z).def().is_solid {
                    return true;
                }
            }
        }
    }
    false
}

/// Avanza la IA, quemadura solar, colisiones AABB y ataque cuerpo a cuerpo de un mob.
/// Devuelve el daño infligido al jugador en este paso.
pub fn step_mob(
    mob: &mut MobSim,
    player_pos: [f32; 3],
    is_daytime: bool,
    world: &VoxelWorldData,
    dt: f32,
    rng_seed: u64,
) -> f32 {
    if mob.dead {
        return 0.0;
    }
    let dt = dt.clamp(0.0, 0.05);
    mob.hurt_timer = (mob.hurt_timer - dt).max(0.0);
    mob.attack_cooldown = (mob.attack_cooldown - dt).max(0.0);
    mob.flee_timer = (mob.flee_timer - dt).max(0.0);

    // Quemadura por luz solar (Zombi)
    if mob.kind.burns_in_sun() && is_daytime {
        let bx = mob.pos[0].floor() as i32;
        let by = mob.pos[1].floor() as i32;
        let bz = mob.pos[2].floor() as i32;
        let (sky, _) = world.get_light(bx, by + 1, bz);
        if sky >= 14 {
            mob.health -= 2.0 * dt;
            if mob.hurt_timer <= 0.0 {
                mob.hurt_timer = 0.2;
            }
            if mob.health <= 0.0 {
                mob.health = 0.0;
                mob.dead = true;
                return 0.0;
            }
        }
    }

    let to_px = player_pos[0] - mob.pos[0];
    let to_py = player_pos[1] - mob.pos[1];
    let to_pz = player_pos[2] - mob.pos[2];
    let dist_xz = (to_px * to_px + to_pz * to_pz).sqrt();
    let dist_3d = (dist_xz * dist_xz + to_py * to_py).sqrt();

    let mut wish = [0.0f32, 0.0f32];
    let mut speed = mob.kind.move_speed();

    if mob.kind.is_hostile() && dist_3d <= 16.0 {
        if dist_xz > 0.2 {
            wish = [to_px / dist_xz, to_pz / dist_xz];
            mob.yaw = (-wish[0]).atan2(-wish[1]);
        }
    } else if mob.flee_timer > 0.0 && dist_xz > 0.1 {
        wish = [-to_px / dist_xz, -to_pz / dist_xz];
        speed *= 1.55;
        mob.yaw = (-wish[0]).atan2(-wish[1]);
    } else {
        mob.ai_timer -= dt;
        if mob.ai_timer <= 0.0 {
            let roll = rng_seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
            if roll % 3 == 0 {
                mob.wander_dir = [0.0, 0.0];
                mob.ai_timer = 1.6 + ((roll % 15) as f32) * 0.15;
            } else {
                let angle = ((roll % 360) as f32).to_radians();
                mob.wander_dir = [angle.cos(), angle.sin()];
                mob.yaw = (-mob.wander_dir[0]).atan2(-mob.wander_dir[1]);
                mob.ai_timer = 2.0 + ((roll % 20) as f32) * 0.1;
            }
        }
        wish = mob.wander_dir;
    }

    let blend = (8.0 * dt).clamp(0.0, 1.0);
    mob.vel[0] += (wish[0] * speed - mob.vel[0]) * blend;
    mob.vel[2] += (wish[1] * speed - mob.vel[2]) * blend;
    mob.vel[1] -= GRAVITY * dt;
    mob.vel[1] = mob.vel[1].max(-45.0);

    // Eje X
    let mut blocked = false;
    let mut next_x = mob.pos;
    next_x[0] += mob.vel[0] * dt;
    if mob_overlaps_solid(mob, next_x, world) {
        mob.vel[0] = 0.0;
        blocked = true;
    } else {
        mob.pos[0] = next_x[0];
    }

    // Eje Z
    let mut next_z = mob.pos;
    next_z[2] += mob.vel[2] * dt;
    if mob_overlaps_solid(mob, next_z, world) {
        mob.vel[2] = 0.0;
        blocked = true;
    } else {
        mob.pos[2] = next_z[2];
    }

    // Auto-salto de 1 bloque si choca con un escalón o si es Slime.
    if mob.on_ground && (blocked || (mob.kind == MobKind::Slime && wish != [0.0, 0.0])) {
        mob.vel[1] = 8.4;
        mob.on_ground = false;
    }

    // Eje Y
    let mut next_y = mob.pos;
    next_y[1] += mob.vel[1] * dt;
    if mob_overlaps_solid(mob, next_y, world) {
        if mob.vel[1] < 0.0 {
            mob.pos[1] = next_y[1].floor() + 1.0;
            mob.on_ground = true;
        }
        mob.vel[1] = 0.0;
    } else {
        mob.pos[1] = next_y[1];
        mob.on_ground = false;
    }

    // Ataque cuerpo a cuerpo si es hostil y está al alcance.
    let mut dmg = 0.0;
    if mob.kind.is_hostile() && dist_3d <= 1.65 && mob.attack_cooldown <= 0.0 {
        dmg = mob.kind.attack_damage();
        mob.attack_cooldown = 1.0;
    }
    dmg
}

/// Daño cuerpo a cuerpo según la herramienta/arma en la mano (estilo Minecraft Wiki).
pub fn weapon_attack_damage(held: Option<ItemId>) -> f32 {
    let Some(item) = held else {
        return 1.0;
    };
    let Some((kind, tier, _)) = item.def().tool else {
        return 1.0;
    };
    let tier_idx = tier as u8 as f32;
    match kind {
        ToolKind::Sword => 3.0 + tier_idx,    // Madera=4, Piedra=5, Hierro=6, Diamante=7
        ToolKind::Axe => 2.0 + tier_idx * 0.75,
        ToolKind::Pickaxe => 1.0 + tier_idx * 0.75,
        ToolKind::Shovel => 1.0 + tier_idx * 0.5,
        ToolKind::None => 1.0,
    }
}

/// Test exacto rayo-AABB (método slab) para combate cuerpo a cuerpo.
pub fn ray_intersects_aabb(
    origin: [f32; 3],
    dir: [f32; 3],
    max_dist: f32,
    min: [f32; 3],
    max: [f32; 3],
) -> Option<f32> {
    let mut tmin = 0.0f32;
    let mut tmax = max_dist;
    for i in 0..3 {
        if dir[i].abs() < 1e-6 {
            if origin[i] < min[i] || origin[i] > max[i] {
                return None;
            }
        } else {
            let inv = 1.0 / dir[i];
            let mut t1 = (min[i] - origin[i]) * inv;
            let mut t2 = (max[i] - origin[i]) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    if tmin >= 0.0 && tmin <= max_dist {
        Some(tmin)
    } else {
        None
    }
}

/// Aplica daño y retroceso (knockback) a un mob. Devuelve `true` si murió.
pub fn apply_mob_hit(mob: &mut MobSim, damage: f32, knockback_dir: [f32; 3]) -> bool {
    if mob.dead {
        return false;
    }
    mob.health -= damage;
    mob.hurt_timer = 0.35;
    if !mob.kind.is_hostile() {
        mob.flee_timer = 4.0;
    }
    let len = knockback_dir[0].hypot(knockback_dir[2]).max(1e-4);
    mob.vel[0] = (knockback_dir[0] / len) * 5.5;
    mob.vel[2] = (knockback_dir[2] / len) * 5.5;
    mob.vel[1] = 4.2;
    mob.on_ground = false;

    if mob.health <= 0.0 {
        mob.health = 0.0;
        mob.dead = true;
        true
    } else {
        false
    }
}
