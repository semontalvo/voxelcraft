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
    VoidStalker,
    BlazeSpirit,
    Creeper,
    Skeleton,
    Spider,
    Sheep,
    Wolf,
    Villager,
}

impl MobKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pig => "Cerdo",
            Self::Cow => "Vaca",
            Self::Zombie => "Zombi",
            Self::Slime => "Slime",
            Self::VoidStalker => "Acechador del Vacío",
            Self::BlazeSpirit => "Espíritu Ígneo",
            Self::Creeper => "Creeper",
            Self::Skeleton => "Esqueleto",
            Self::Spider => "Araña",
            Self::Sheep => "Oveja",
            Self::Wolf => "Lobo",
            Self::Villager => "Aldeano",
        }
    }

    pub const fn max_health(self) -> f32 {
        match self {
            Self::Pig | Self::Cow => 10.0,
            Self::Sheep | Self::Wolf => 8.0,
            Self::Villager => 20.0,
            Self::Zombie | Self::Creeper | Self::Skeleton => 20.0,
            Self::Spider => 16.0,
            Self::Slime => 12.0,
            Self::VoidStalker => 30.0,
            Self::BlazeSpirit => 24.0,
        }
    }

    pub const fn half_width(self) -> f32 {
        match self {
            Self::Pig | Self::Cow | Self::Sheep => 0.45,
            Self::Wolf => 0.35,
            Self::Spider => 0.65,
            Self::Zombie | Self::BlazeSpirit | Self::Creeper | Self::Skeleton | Self::Villager => 0.35,
            Self::VoidStalker => 0.32,
            Self::Slime => 0.48,
        }
    }

    pub const fn height(self) -> f32 {
        match self {
            Self::Pig => 0.9,
            Self::Sheep => 1.25,
            Self::Wolf => 0.85,
            Self::Spider => 0.9,
            Self::Cow => 1.35,
            Self::Zombie | Self::Creeper | Self::Skeleton | Self::Villager => 1.85,
            Self::Slime => 0.95,
            Self::VoidStalker => 2.75,
            Self::BlazeSpirit => 1.75,
        }
    }

    pub const fn move_speed(self) -> f32 {
        match self {
            Self::Pig => 2.1,
            Self::Cow | Self::Sheep => 1.9,
            Self::Villager => 2.0,
            Self::Wolf => 3.5,
            Self::Zombie => 2.65,
            Self::Creeper => 2.55,
            Self::Skeleton => 2.6,
            Self::Spider => 3.6,
            Self::Slime => 2.2,
            Self::VoidStalker => 3.6,
            Self::BlazeSpirit => 2.4,
        }
    }

    pub const fn is_hostile(self) -> bool {
        matches!(
            self,
            Self::Zombie
                | Self::Slime
                | Self::VoidStalker
                | Self::BlazeSpirit
                | Self::Creeper
                | Self::Skeleton
                | Self::Spider
        )
    }

    pub const fn attack_damage(self) -> f32 {
        match self {
            Self::Zombie => 3.0,
            Self::Slime | Self::Spider => 2.0,
            Self::Skeleton => 3.0,
            Self::VoidStalker => 5.0,
            Self::BlazeSpirit => 4.0,
            Self::Wolf => 4.0,
            _ => 0.0,
        }
    }

    pub const fn burns_in_sun(self) -> bool {
        matches!(self, Self::Zombie | Self::Skeleton)
    }

    pub const fn xp_reward(self) -> u32 {
        match self {
            Self::Pig | Self::Cow | Self::Sheep => 2,
            Self::Zombie | Self::Creeper | Self::Skeleton | Self::Spider | Self::Slime => 5,
            Self::VoidStalker | Self::BlazeSpirit => 10,
            Self::Wolf | Self::Villager => 0,
        }
    }

    pub fn drop_table(self, seed: u64) -> Vec<ItemStack> {
        match self {
            Self::Pig => vec![ItemStack::new(ItemId::RAW_PORK, 1 + (seed % 2) as u8)],
            Self::Cow => vec![
                ItemStack::new(ItemId::RAW_BEEF, 1 + (seed % 3) as u8),
                ItemStack::new(ItemId::LEATHER, 1 + (seed % 2) as u8),
            ],
            Self::Sheep => vec![
                ItemStack::new(ItemId::RAW_MUTTON, 1 + (seed % 2) as u8),
                ItemStack::new(ItemId::WOOL_WHITE, 1),
            ],
            Self::Zombie => vec![if seed.is_multiple_of(3) {
                ItemStack::new(ItemId::RAW_IRON, 1)
            } else {
                ItemStack::new(ItemId::ROTTEN_FLESH, 1 + (seed % 2) as u8)
            }],
            Self::Creeper => vec![ItemStack::new(ItemId::GUNPOWDER, 1 + (seed % 2) as u8)],
            Self::Skeleton => vec![
                ItemStack::new(ItemId::BONE, 1 + (seed % 2) as u8),
                ItemStack::new(ItemId::ARROW, 1 + (seed % 3) as u8),
            ],
            Self::Spider => vec![ItemStack::new(ItemId::STRING, 1 + (seed % 2) as u8)],
            Self::Slime => vec![ItemStack::new(ItemId::CLAY, 1 + (seed % 2) as u8)],
            Self::VoidStalker => vec![ItemStack::new(ItemId::VOID_PEARL, 1 + (seed % 2) as u8)],
            Self::BlazeSpirit => vec![ItemStack::new(ItemId::BLAZE_ROD, 1 + (seed % 2) as u8)],
            Self::Wolf | Self::Villager => Vec::new(),
        }
    }
}

/// Eventos secundarios emitidos por la IA de un mob en un paso.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum MobAction {
    None,
    /// Explosión de Creeper al agotar la mecha.
    Explode { pos: [f32; 3], radius: f32 },
    /// Disparo de flecha enemiga (Esqueleto).
    ShootArrow { origin: [f32; 3], vel: [f32; 3] },
}

/// Resultado de avanzar la IA de un mob.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MobStepOutcome {
    pub melee_damage: f32,
    pub action: MobAction,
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
    pub tamed: bool,
    pub sitting: bool,
    pub sheared: bool,
    pub fuse_timer: f32,
    pub regrow_timer: f32,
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
            tamed: false,
            sitting: false,
            sheared: false,
            fuse_timer: 0.0,
            regrow_timer: 0.0,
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

/// Avanza la IA, quemadura solar, colisiones AABB y ataque de un mob.
/// Devuelve el daño cuerpo a cuerpo infligido al jugador (envoltura de [`step_mob_ex`]).
pub fn step_mob(
    mob: &mut MobSim,
    player_pos: [f32; 3],
    is_daytime: bool,
    world: &VoxelWorldData,
    dt: f32,
    rng_seed: u64,
) -> f32 {
    step_mob_ex(mob, player_pos, is_daytime, world, dt, rng_seed).melee_damage
}

/// Versión extendida de IA para v2.0.0: devuelve daño cuerpo a cuerpo + acción especial
/// (`Explode` para Creeper, `ShootArrow` para Esqueleto).
pub fn step_mob_ex(
    mob: &mut MobSim,
    player_pos: [f32; 3],
    is_daytime: bool,
    world: &VoxelWorldData,
    dt: f32,
    rng_seed: u64,
) -> MobStepOutcome {
    let mut outcome = MobStepOutcome {
        melee_damage: 0.0,
        action: MobAction::None,
    };
    if mob.dead {
        return outcome;
    }
    let dt = dt.clamp(0.0, 0.05);
    mob.hurt_timer = (mob.hurt_timer - dt).max(0.0);
    mob.attack_cooldown = (mob.attack_cooldown - dt).max(0.0);
    mob.flee_timer = (mob.flee_timer - dt).max(0.0);

    // Regeneración de lana en ovejas esquiladas sobre césped.
    if mob.kind == MobKind::Sheep && mob.sheared {
        mob.regrow_timer -= dt;
        let below = world.get_block(
            mob.pos[0].floor() as i32,
            (mob.pos[1] - 0.1).floor() as i32,
            mob.pos[2].floor() as i32,
        );
        if mob.regrow_timer <= 0.0 && below == crate::block::BlockId::GRASS_BLOCK {
            mob.sheared = false;
            mob.regrow_timer = 0.0;
        }
    }

    // Quemadura por luz solar (Zombi y Esqueleto)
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
                return outcome;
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

    // Lobo domesticado: sentado no se mueve; si está lejos, se teletransporta junto al dueño.
    if mob.kind == MobKind::Wolf && mob.tamed {
        if mob.sitting {
            mob.vel[0] = 0.0;
            mob.vel[2] = 0.0;
        } else if dist_3d > 18.0 {
            mob.pos = [player_pos[0] + 1.2, player_pos[1] + 0.5, player_pos[2] + 1.2];
            mob.vel = [0.0; 3];
        } else if dist_xz > 2.8 {
            wish = [to_px / dist_xz, to_pz / dist_xz];
            mob.yaw = (-wish[0]).atan2(-wish[1]);
        }
    } else if mob.kind == MobKind::Creeper {
        if dist_3d <= 2.6 {
            mob.fuse_timer += dt;
            if dist_xz > 0.1 {
                mob.yaw = (-to_px / dist_xz).atan2(-to_pz / dist_xz);
            }
            if mob.fuse_timer >= 1.5 {
                mob.dead = true;
                outcome.action = MobAction::Explode {
                    pos: [mob.pos[0], mob.pos[1] + 0.8, mob.pos[2]],
                    radius: 3.2,
                };
                return outcome;
            }
        } else {
            if dist_3d > 5.0 {
                mob.fuse_timer = (mob.fuse_timer - dt * 1.5).max(0.0);
            }
            if dist_3d <= 16.0 && dist_xz > 0.2 {
                wish = [to_px / dist_xz, to_pz / dist_xz];
                mob.yaw = (-wish[0]).atan2(-wish[1]);
            }
        }
    } else if mob.kind == MobKind::Skeleton && dist_3d <= 18.0 {
        if dist_xz > 0.1 {
            mob.yaw = (-to_px / dist_xz).atan2(-to_pz / dist_xz);
        }
        if dist_xz > 10.5 {
            wish = [to_px / dist_xz, to_pz / dist_xz];
        } else if dist_xz < 5.5 {
            wish = [-to_px / dist_xz, -to_pz / dist_xz];
        }
        if mob.attack_cooldown <= 0.0 && dist_3d <= 16.0 {
            let inv = 1.0 / dist_3d.max(0.1);
            let aim = [
                to_px * inv * 15.0,
                (to_py + 0.9) * inv * 15.0 + 2.2,
                to_pz * inv * 15.0,
            ];
            outcome.action = MobAction::ShootArrow {
                origin: [mob.pos[0], mob.pos[1] + 1.45, mob.pos[2]],
                vel: aim,
            };
            mob.attack_cooldown = 2.2;
        }
    } else if mob.kind.is_hostile() && dist_3d <= 16.0 && (mob.kind != MobKind::Spider || !is_daytime || dist_3d <= 6.0) {
        if dist_xz > 0.2 {
            wish = [to_px / dist_xz, to_pz / dist_xz];
            mob.yaw = (-wish[0]).atan2(-wish[1]);
        }
        if mob.kind == MobKind::Spider && mob.on_ground && dist_3d > 2.0 && dist_3d < 5.2 && mob.attack_cooldown <= 0.0 {
            mob.vel[1] = 6.2;
            mob.on_ground = false;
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

    // Ataque cuerpo a cuerpo (no aplica a Creeper ni Esqueleto).
    if mob.kind.is_hostile()
        && !matches!(mob.kind, MobKind::Creeper | MobKind::Skeleton)
        && dist_3d <= 1.65
        && mob.attack_cooldown <= 0.0
    {
        outcome.melee_damage = mob.kind.attack_damage();
        mob.attack_cooldown = 1.0;
    }
    outcome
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
        ToolKind::Hoe => 1.0 + tier_idx * 0.25,
        ToolKind::None | ToolKind::Shears | ToolKind::Armor | ToolKind::Shield => 1.0,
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

/// Cristal curativo del Vacío colocado sobre cada pilar de obsidiana en El Fin.
#[derive(Clone, Debug)]
pub struct EndCrystalSim {
    pub pos: [f32; 3],
    pub alive: bool,
    pub bob_phase: f32,
}

impl EndCrystalSim {
    pub fn new(top: [i32; 3], phase: f32) -> Self {
        Self {
            pos: [top[0] as f32 + 0.5, top[1] as f32 + 1.5, top[2] as f32 + 0.5],
            alive: true,
            bob_phase: phase,
        }
    }

    pub fn aabb(&self) -> ([f32; 3], [f32; 3]) {
        (
            [self.pos[0] - 0.85, self.pos[1] - 0.85, self.pos[2] - 0.85],
            [self.pos[0] + 0.85, self.pos[1] + 0.85, self.pos[2] + 0.85],
        )
    }
}

/// Fase de comportamiento del jefe final **Dragón del Vacío**.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum DragonPhase {
    Orbiting,
    Diving,
    Perching,
    Defeated,
}

/// Estado completo del jefe final **Dragón del Vacío**.
#[derive(Clone, Debug)]
pub struct VoidDragonSim {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub health: f32,
    pub max_health: f32,
    pub phase: DragonPhase,
    pub phase_timer: f32,
    pub orbit_angle: f32,
    pub wing_phase: f32,
    pub attack_cooldown: f32,
    pub hurt_timer: f32,
    pub linked_crystal: Option<usize>,
}

impl Default for VoidDragonSim {
    fn default() -> Self {
        Self {
            pos: [24.0, 82.0, 0.0],
            vel: [0.0; 3],
            yaw: 0.0,
            pitch: 0.0,
            health: 200.0,
            max_health: 200.0,
            phase: DragonPhase::Orbiting,
            phase_timer: 8.0,
            orbit_angle: 0.0,
            wing_phase: 0.0,
            attack_cooldown: 0.0,
            hurt_timer: 0.0,
            linked_crystal: None,
        }
    }
}

impl VoidDragonSim {
    pub fn aabb(&self) -> ([f32; 3], [f32; 3]) {
        (
            [self.pos[0] - 2.6, self.pos[1] - 1.6, self.pos[2] - 2.6],
            [self.pos[0] + 2.6, self.pos[1] + 2.0, self.pos[2] + 2.6],
        )
    }

    pub fn apply_hit(&mut self, dmg: f32) -> bool {
        if self.phase == DragonPhase::Defeated {
            return false;
        }
        self.health = (self.health - dmg).max(0.0);
        self.hurt_timer = 0.32;
        if self.health <= 0.0 {
            self.phase = DragonPhase::Defeated;
            true
        } else {
            false
        }
    }
}

/// Avanza la IA del Dragón del Vacío, su curación desde los cristales vivos y el daño al jugador.
pub fn step_void_dragon(
    dragon: &mut VoidDragonSim,
    crystals: &[EndCrystalSim],
    player_pos: [f32; 3],
    dt: f32,
) -> f32 {
    if dragon.phase == DragonPhase::Defeated {
        return 0.0;
    }
    let dt = dt.clamp(0.0, 0.05);
    dragon.hurt_timer = (dragon.hurt_timer - dt).max(0.0);
    dragon.attack_cooldown = (dragon.attack_cooldown - dt).max(0.0);
    dragon.wing_phase += dt * if dragon.phase == DragonPhase::Perching { 2.8 } else { 6.0 };
    dragon.phase_timer -= dt;

    // Enlace al cristal vivo más cercano (cura +2.5 HP/s)
    let mut best: Option<(usize, f32)> = None;
    for (i, c) in crystals.iter().enumerate() {
        if !c.alive {
            continue;
        }
        let dx = c.pos[0] - dragon.pos[0];
        let dy = c.pos[1] - dragon.pos[1];
        let dz = c.pos[2] - dragon.pos[2];
        let d2 = dx * dx + dy * dy + dz * dz;
        if d2 <= 42.0 * 42.0 && best.map(|(_, bd)| d2 < bd).unwrap_or(true) {
            best = Some((i, d2));
        }
    }
    dragon.linked_crystal = best.map(|(i, _)| i);
    if dragon.linked_crystal.is_some() {
        dragon.health = (dragon.health + 2.5 * dt).min(dragon.max_health);
    }

    let target = match dragon.phase {
        DragonPhase::Orbiting => {
            dragon.orbit_angle += dt * 0.42;
            let r = 24.0;
            if dragon.phase_timer <= 0.0 {
                dragon.phase = DragonPhase::Diving;
                dragon.phase_timer = 4.5;
            }
            [
                dragon.orbit_angle.cos() * r,
                76.0 + (dragon.orbit_angle * 2.0).sin() * 6.0,
                dragon.orbit_angle.sin() * r,
            ]
        }
        DragonPhase::Diving => {
            if dragon.phase_timer <= 0.0 {
                dragon.phase = DragonPhase::Perching;
                dragon.phase_timer = 7.0;
            }
            [player_pos[0], player_pos[1] + 2.0, player_pos[2]]
        }
        DragonPhase::Perching => {
            if dragon.phase_timer <= 0.0 {
                dragon.phase = DragonPhase::Orbiting;
                dragon.phase_timer = 9.0;
            }
            [0.5, 67.2, 0.5]
        }
        DragonPhase::Defeated => dragon.pos,
    };

    let dx = target[0] - dragon.pos[0];
    let dy = target[1] - dragon.pos[1];
    let dz = target[2] - dragon.pos[2];
    let dist = (dx * dx + dy * dy + dz * dz).sqrt().max(0.01);
    let max_speed: f32 = match dragon.phase {
        DragonPhase::Orbiting => 10.5,
        DragonPhase::Diving => 13.0,
        DragonPhase::Perching => 7.0,
        DragonPhase::Defeated => 0.0,
    };
    let desired_vx = dx / dist * max_speed.min(dist * 2.5);
    let desired_vy = dy / dist * max_speed.min(dist * 2.5);
    let desired_vz = dz / dist * max_speed.min(dist * 2.5);
    let blend = (dt * 3.5).clamp(0.0, 1.0);
    dragon.vel[0] += (desired_vx - dragon.vel[0]) * blend;
    dragon.vel[1] += (desired_vy - dragon.vel[1]) * blend;
    dragon.vel[2] += (desired_vz - dragon.vel[2]) * blend;
    dragon.pos[0] += dragon.vel[0] * dt;
    dragon.pos[1] += dragon.vel[1] * dt;
    dragon.pos[2] += dragon.vel[2] * dt;

    let spd_xz = dragon.vel[0].hypot(dragon.vel[2]);
    if spd_xz > 0.4 {
        dragon.yaw = (-dragon.vel[0]).atan2(-dragon.vel[2]);
        dragon.pitch = (dragon.vel[1] / spd_xz).atan().clamp(-0.6, 0.6);
    }

    // Daño por impacto al acercarse
    let px = player_pos[0] - dragon.pos[0];
    let py = player_pos[1] + 0.9 - dragon.pos[1];
    let pz = player_pos[2] - dragon.pos[2];
    if px * px + py * py + pz * pz <= 3.4 * 3.4 && dragon.attack_cooldown <= 0.0 {
        dragon.attack_cooldown = 1.6;
        return 5.0;
    }
    0.0
}

/// Tipo de proyectil en vuelo.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ProjectileKind {
    Arrow,
    EnemyArrow,
    Fireball,
    ThrownVoidEye,
}

/// Proyectil físico o guía hacia el Santuario del Fin.
#[derive(Clone, Debug)]
pub struct ProjectileSim {
    pub kind: ProjectileKind,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub age: f32,
    pub max_age: f32,
    pub target_pos: Option<[f32; 3]>,
}

/// Avanza un proyectil. Devuelve `true` si debe eliminarse (impacto o expiración).
pub fn step_projectile(proj: &mut ProjectileSim, world: &VoxelWorldData, dt: f32) -> bool {
    let dt = dt.clamp(0.0, 0.05);
    proj.age += dt;
    if proj.age >= proj.max_age {
        return true;
    }
    match proj.kind {
        ProjectileKind::ThrownVoidEye => {
            if let Some(t) = proj.target_pos {
                let dx = t[0] - proj.pos[0];
                let dz = t[2] - proj.pos[2];
                let len = dx.hypot(dz).max(0.01);
                proj.vel[0] = (dx / len) * 6.5;
                proj.vel[2] = (dz / len) * 6.5;
                proj.vel[1] = if proj.age < 1.2 { 2.6 } else { 0.4 };
            }
            proj.pos[0] += proj.vel[0] * dt;
            proj.pos[1] += proj.vel[1] * dt;
            proj.pos[2] += proj.vel[2] * dt;
            false
        }
        ProjectileKind::Arrow | ProjectileKind::EnemyArrow => {
            proj.vel[1] -= GRAVITY * 0.45 * dt;
            proj.pos[0] += proj.vel[0] * dt;
            proj.pos[1] += proj.vel[1] * dt;
            proj.pos[2] += proj.vel[2] * dt;
            world
                .get_block(
                    proj.pos[0].floor() as i32,
                    proj.pos[1].floor() as i32,
                    proj.pos[2].floor() as i32,
                )
                .def()
                .is_solid
        }
        ProjectileKind::Fireball => {
            proj.pos[0] += proj.vel[0] * dt;
            proj.pos[1] += proj.vel[1] * dt;
            proj.pos[2] += proj.vel[2] * dt;
            world
                .get_block(
                    proj.pos[0].floor() as i32,
                    proj.pos[1].floor() as i32,
                    proj.pos[2].floor() as i32,
                )
                .def()
                .is_solid
        }
    }
}

/// Orbe físico de experiencia que gravita hacia el jugador cercano.
#[derive(Clone, Debug)]
pub struct XpOrbSim {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub value: u32,
    pub age: f32,
}

impl XpOrbSim {
    pub fn new(pos: [f32; 3], value: u32) -> Self {
        Self {
            pos,
            vel: [0.0, 2.8, 0.0],
            value,
            age: 0.0,
        }
    }
}

/// Avanza un orbe de XP; devuelve `true` si el jugador lo recogió.
pub fn step_xp_orb(
    orb: &mut XpOrbSim,
    player_pos: [f32; 3],
    world: &VoxelWorldData,
    dt: f32,
) -> bool {
    let dt = dt.clamp(0.0, 0.05);
    orb.age += dt;
    let tx = player_pos[0] - orb.pos[0];
    let ty = player_pos[1] + 0.9 - orb.pos[1];
    let tz = player_pos[2] - orb.pos[2];
    let d2 = tx * tx + ty * ty + tz * tz;
    if d2 <= 1.15 * 1.15 {
        return true;
    }
    if d2 <= 5.0 * 5.0 {
        let d = d2.sqrt().max(0.01);
        orb.vel[0] += (tx / d * 9.0 - orb.vel[0]) * (dt * 8.0).clamp(0.0, 1.0);
        orb.vel[1] += (ty / d * 9.0 - orb.vel[1]) * (dt * 8.0).clamp(0.0, 1.0);
        orb.vel[2] += (tz / d * 9.0 - orb.vel[2]) * (dt * 8.0).clamp(0.0, 1.0);
    } else {
        orb.vel[1] -= GRAVITY * 0.55 * dt;
        orb.vel[0] *= (1.0 - 4.0 * dt).max(0.0);
        orb.vel[2] *= (1.0 - 4.0 * dt).max(0.0);
    }
    orb.pos[0] += orb.vel[0] * dt;
    orb.pos[2] += orb.vel[2] * dt;
    let ny = orb.pos[1] + orb.vel[1] * dt;
    let below = world.get_block(orb.pos[0].floor() as i32, ny.floor() as i32, orb.pos[2].floor() as i32);
    if orb.vel[1] <= 0.0 && below.def().is_solid && d2 > 5.0 * 5.0 {
        orb.pos[1] = ny.floor() + 1.12;
        orb.vel[1] = 0.0;
    } else {
        orb.pos[1] = ny;
    }
    false
}

