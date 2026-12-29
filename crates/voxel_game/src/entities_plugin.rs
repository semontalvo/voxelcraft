use ahash::AHashMap;
use bevy::prelude::*;
use voxel_core::DimensionId;
use voxel_core::audio_synth::SfxId;
use voxel_core::entities::{
    DragonPhase, DroppedItemSim, EndCrystalSim, MobAction, MobKind, MobSim, ProjectileKind,
    ProjectileSim, VoidDragonSim, XpOrbSim, can_pickup_item, ray_intersects_aabb,
    step_dropped_item, step_mob_ex, step_projectile, step_void_dragon, step_xp_orb,
};
use voxel_core::inventory::{ItemId, ItemStack};
use voxel_core::mob_skins::{SkinKind, SkinRegion};
use voxel_core::portal::activate_end_return_portal;
use voxel_core::world_to_chunk;

use crate::atlas_plugin::VoxelMaterials;
use crate::atmosphere_plugin::WorldClock;
use crate::mesh_helpers::{build_block_mini_mesh, build_item_quad_mesh, build_uv_box_mesh};
use crate::state::{
    AppScreen, GameMode, GameSession, LanBroadcastMessage, PlaySfxMessage, Player,
    ReturnToMenuMessage, SpawnParticlesMessage, StartWorldMessage, SwitchDimensionMessage, UiMode,
    WorldProgress,
};
use crate::world_plugin::WorldResource;

const MAX_LIVE_MOBS: usize = 16;
const SPAWN_INTERVAL_SECS: f32 = 3.2;
const DESPAWN_DIST_SQ: f32 = 64.0 * 64.0;
const ITEM_MAX_AGE: f32 = 300.0;

#[derive(Component)]
pub struct MobEntity(pub MobSim);

#[derive(Component)]
pub struct MobLimb {
    pub swing_sign: f32,
    pub is_blaze_rod: Option<usize>,
}

#[derive(Component)]
pub struct DroppedItemEntity(pub DroppedItemSim);

#[derive(Component)]
pub struct XpOrbEntity(pub XpOrbSim);

#[derive(Component)]
pub struct EndCrystalEntity {
    pub index: usize,
    pub sim: EndCrystalSim,
}

#[derive(Component)]
pub struct VoidDragonEntity(pub VoidDragonSim);

#[derive(Component)]
pub struct DragonWing(pub f32);

#[derive(Component)]
pub struct ProjectileEntity(pub ProjectileSim);

/// Mensaje interno para generar drops físicos texturizados.
#[derive(Message, Clone, Debug)]
pub struct SpawnDropMessage {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub stack: ItemStack,
}

/// Mensaje interno para generar un mob (usado por `/summon` y comandos).
#[derive(Message, Clone, Debug)]
pub struct SpawnMobMessage {
    pub kind: MobKind,
    pub pos: [f32; 3],
}

/// Mensaje interno para soltar un orbe de experiencia.
#[derive(Message, Clone, Debug)]
pub struct SpawnXpOrbMessage {
    pub pos: [f32; 3],
    pub value: u32,
}

/// Mensaje interno para lanzar proyectiles (`Arrow`, `EnemyArrow`, `Fireball`, `ThrownVoidEye`).
#[derive(Message, Clone, Debug)]
pub struct SpawnProjectileMessage {
    pub kind: ProjectileKind,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub max_age: f32,
    pub target_pos: Option<[f32; 3]>,
}

#[derive(Resource)]
struct EntityRenderAssets {
    item_drop_mat: Handle<StandardMaterial>,
    arrow_mesh: Handle<Mesh>,
    arrow_mat: Handle<StandardMaterial>,
    fireball_mesh: Handle<Mesh>,
    fireball_mat: Handle<StandardMaterial>,
    eye_mesh: Handle<Mesh>,
    eye_mat: Handle<StandardMaterial>,
    xp_mesh: Handle<Mesh>,
    xp_mat: Handle<StandardMaterial>,
    quad_cache: AHashMap<ItemId, Handle<Mesh>>,
    block_cache: AHashMap<u16, Handle<Mesh>>,
}

#[derive(Resource)]
struct MobSpawnTimer(Timer);

#[derive(Resource, Default)]
struct EntityRng(u64);

impl EntityRng {
    fn next(&mut self) -> u64 {
        if self.0 == 0 {
            self.0 = 0x5A17_9C3E_2B41_D785;
        }
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

pub struct EntitiesPlugin;

impl Plugin for EntitiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SpawnDropMessage>()
            .add_message::<SpawnProjectileMessage>()
            .add_message::<SpawnMobMessage>()
            .add_message::<SpawnXpOrbMessage>()
            .insert_resource(MobSpawnTimer(Timer::from_seconds(
                SPAWN_INTERVAL_SECS,
                TimerMode::Repeating,
            )))
            .init_resource::<EntityRng>()
            .add_systems(Startup, setup_entity_assets)
            .add_systems(
                Update,
                (
                    sync_entities_on_world_events,
                    process_spawn_mobs,
                    process_spawn_xp_orbs,
                    process_spawn_drops,
                    process_spawn_projectiles,
                    handle_manual_mob_spawn,
                    natural_mob_spawner,
                    update_mobs,
                    update_end_crystals_and_dragon,
                    update_projectiles,
                    update_xp_orbs,
                    update_dropped_items,
                )
                    .chain(),
            );
    }
}

fn setup_entity_assets(
    mut commands: Commands,
    voxel_mats: Res<VoxelMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let item_drop_mat = materials.add(StandardMaterial {
        base_color_texture: Some(voxel_mats.item_atlas_image.clone()),
        alpha_mode: AlphaMode::Mask(0.5),
        double_sided: true,
        cull_mode: None,
        perceptual_roughness: 0.78,
        ..default()
    });

    commands.insert_resource(EntityRenderAssets {
        item_drop_mat,
        arrow_mesh: meshes.add(Cuboid::new(0.08, 0.08, 0.55)),
        arrow_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.74, 0.56),
            ..default()
        }),
        fireball_mesh: meshes.add(Sphere::new(0.24)),
        fireball_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.56, 0.14),
            emissive: LinearRgba::rgb(2.6, 1.1, 0.2),
            ..default()
        }),
        eye_mesh: meshes.add(build_item_quad_mesh(ItemId::VOID_EYE, 0.42)),
        eye_mat: materials.add(StandardMaterial {
            base_color_texture: Some(voxel_mats.item_atlas_image.clone()),
            emissive: LinearRgba::rgb(0.5, 1.6, 1.2),
            alpha_mode: AlphaMode::Mask(0.5),
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
        xp_mesh: meshes.add(Cuboid::new(0.18, 0.18, 0.18)),
        xp_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.45, 0.98, 0.35),
            emissive: LinearRgba::rgb(0.9, 2.4, 0.5),
            ..default()
        }),
        quad_cache: AHashMap::new(),
        block_cache: AHashMap::new(),
    });
}

fn mob_skin(mob: &MobSim) -> SkinKind {
    match mob.kind {
        MobKind::Pig => SkinKind::Pig,
        MobKind::Cow => SkinKind::Cow,
        MobKind::Zombie => SkinKind::Zombie,
        MobKind::Slime => SkinKind::Slime,
        MobKind::VoidStalker => SkinKind::VoidStalker,
        MobKind::BlazeSpirit => SkinKind::BlazeSpirit,
        MobKind::Creeper => SkinKind::Creeper,
        MobKind::Skeleton => SkinKind::Skeleton,
        MobKind::Spider => SkinKind::Spider,
        MobKind::Sheep => {
            if mob.sheared {
                SkinKind::SheepSheared
            } else {
                SkinKind::Sheep
            }
        }
        MobKind::Wolf => {
            if mob.tamed {
                SkinKind::WolfTamed
            } else {
                SkinKind::Wolf
            }
        }
        MobKind::Villager => SkinKind::Villager,
    }
}

/// Construye un mob articulado texturizado con su piel `64×64`.
fn spawn_mob_entity(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    voxel_mats: &VoxelMaterials,
    kind: MobKind,
    pos: [f32; 3],
) {
    let sim = MobSim::new(kind, pos);
    let mat = voxel_mats.skin_mats[&mob_skin(&sim)].clone();
    let root = commands
        .spawn((
            Transform::from_xyz(pos[0], pos[1], pos[2]),
            Visibility::Visible,
            MobEntity(sim),
        ))
        .id();

    let add_box = |m: &mut Assets<Mesh>, size: Vec3, f: SkinRegion, s: SkinRegion| {
        m.add(build_uv_box_mesh(size, f, s, s))
    };

    commands.entity(root).with_children(|p| match kind {
        MobKind::Pig => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.58, 0.44, 0.88), SkinRegion::Body, SkinRegion::Body)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.50, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.46, 0.44, 0.46), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.62, -0.56),
            ));
            for (x, z, s) in [
                (-0.18, -0.28, 1.0),
                (0.18, -0.28, -1.0),
                (-0.18, 0.28, -1.0),
                (0.18, 0.28, 1.0),
            ] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.18, 0.30, 0.18), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 0.15, z),
                    MobLimb {
                        swing_sign: s,
                        is_blaze_rod: None,
                    },
                ));
            }
        }
        MobKind::Cow => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.72, 0.62, 1.04), SkinRegion::Body, SkinRegion::Body)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.84, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.52, 0.50, 0.50), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.05, -0.66),
            ));
            for (x, z, s) in [
                (-0.22, -0.34, 1.0),
                (0.22, -0.34, -1.0),
                (-0.22, 0.34, -1.0),
                (0.22, 0.34, 1.0),
            ] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.22, 0.54, 0.22), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 0.27, z),
                    MobLimb {
                        swing_sign: s,
                        is_blaze_rod: None,
                    },
                ));
            }
        }
        MobKind::Zombie => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.48, 0.48, 0.48), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.62, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.48, 0.68, 0.24), SkinRegion::Body, SkinRegion::Body)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.04, 0.0),
            ));
            for x in [-0.35, 0.35] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.20, 0.20, 0.62), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 1.24, -0.26),
                ));
            }
            for (x, s) in [(-0.13, 1.0), (0.13, -1.0)] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.22, 0.70, 0.22), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 0.35, 0.0),
                    MobLimb {
                        swing_sign: s,
                        is_blaze_rod: None,
                    },
                ));
            }
        }
        MobKind::Slime => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.60, 0.60, 0.60), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.44, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::splat(0.88), SkinRegion::Limb, SkinRegion::Limb)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.44, 0.0),
            ));
        }
        MobKind::VoidStalker => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.46, 0.46, 0.46), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 2.45, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.42, 0.68, 0.22), SkinRegion::Body, SkinRegion::Body)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.88, 0.0),
            ));
            for (x, s) in [(-0.29, -1.0), (0.29, 1.0)] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.11, 1.48, 0.11), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 1.48, 0.0),
                    MobLimb {
                        swing_sign: s,
                        is_blaze_rod: None,
                    },
                ));
            }
            for (x, s) in [(-0.12, 1.0), (0.12, -1.0)] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.11, 1.54, 0.11), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 0.77, 0.0),
                    MobLimb {
                        swing_sign: s,
                        is_blaze_rod: None,
                    },
                ));
            }
        }
        MobKind::BlazeSpirit => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.48, 0.48, 0.48), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.32, 0.0),
            ));
            for i in 0..4 {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.13, 0.66, 0.13), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(0.0, 0.88, 0.0),
                    MobLimb {
                        swing_sign: 0.0,
                        is_blaze_rod: Some(i),
                    },
                ));
            }
        }
        MobKind::Creeper => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.48, 0.48, 0.48), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.56, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.48, 0.78, 0.28), SkinRegion::Body, SkinRegion::Body)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.94, 0.0),
            ));
            for (x, z, s) in [
                (-0.16, -0.18, 1.0),
                (0.16, -0.18, -1.0),
                (-0.16, 0.18, -1.0),
                (0.16, 0.18, 1.0),
            ] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.20, 0.48, 0.20), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 0.24, z),
                    MobLimb {
                        swing_sign: s,
                        is_blaze_rod: None,
                    },
                ));
            }
        }
        MobKind::Skeleton => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.46, 0.46, 0.46), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.60, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.42, 0.68, 0.20), SkinRegion::Body, SkinRegion::Body)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.04, 0.0),
            ));
            for (x, s) in [(-0.29, -1.0), (0.29, 1.0)] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.12, 0.66, 0.12), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 1.08, -0.14),
                    MobLimb {
                        swing_sign: s * 0.6,
                        is_blaze_rod: None,
                    },
                ));
            }
            for (x, s) in [(-0.12, 1.0), (0.12, -1.0)] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.12, 0.72, 0.12), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 0.36, 0.0),
                    MobLimb {
                        swing_sign: s,
                        is_blaze_rod: None,
                    },
                ));
            }
        }
        MobKind::Spider => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.68, 0.46, 0.68), SkinRegion::Body, SkinRegion::Body)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.44, 0.28),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.46, 0.42, 0.46), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.42, -0.32),
            ));
            for side in [-1.0f32, 1.0f32] {
                for i in 0..4 {
                    let z = -0.24 + i as f32 * 0.22;
                    let sign = if (i % 2 == 0) ^ (side > 0.0) { 1.0 } else { -1.0 };
                    p.spawn((
                        Mesh3d(add_box(meshes, Vec3::new(0.56, 0.10, 0.10), SkinRegion::Limb, SkinRegion::Limb)),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(side * 0.48, 0.28, z)
                            .with_rotation(Quat::from_rotation_z(side * -0.45)),
                        MobLimb {
                            swing_sign: sign * 0.4,
                            is_blaze_rod: None,
                        },
                    ));
                }
            }
        }
        MobKind::Sheep => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.68, 0.56, 0.96), SkinRegion::Body, SkinRegion::Body)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.72, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.42, 0.42, 0.48), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.90, -0.60),
            ));
            for (x, z, s) in [
                (-0.20, -0.30, 1.0),
                (0.20, -0.30, -1.0),
                (-0.20, 0.30, -1.0),
                (0.20, 0.30, 1.0),
            ] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.18, 0.46, 0.18), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 0.23, z),
                    MobLimb {
                        swing_sign: s,
                        is_blaze_rod: None,
                    },
                ));
            }
        }
        MobKind::Wolf => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.44, 0.38, 0.76), SkinRegion::Body, SkinRegion::Body)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.46, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.38, 0.36, 0.42), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.62, -0.46),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.12, 0.12, 0.42), SkinRegion::Limb, SkinRegion::Limb)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.50, 0.52).with_rotation(Quat::from_rotation_x(0.45)),
            ));
            for (x, z, s) in [
                (-0.14, -0.24, 1.0),
                (0.14, -0.24, -1.0),
                (-0.14, 0.24, -1.0),
                (0.14, 0.24, 1.0),
            ] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.13, 0.34, 0.13), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 0.17, z),
                    MobLimb {
                        swing_sign: s,
                        is_blaze_rod: None,
                    },
                ));
            }
        }
        MobKind::Villager => {
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.48, 0.58, 0.48), SkinRegion::HeadFront, SkinRegion::HeadSide)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.56, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.52, 0.90, 0.34), SkinRegion::Body, SkinRegion::Body)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 0.88, 0.0),
            ));
            p.spawn((
                Mesh3d(add_box(meshes, Vec3::new(0.68, 0.22, 0.22), SkinRegion::Limb, SkinRegion::Limb)),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, 1.12, -0.24),
            ));
            for (x, s) in [(-0.14, 1.0), (0.14, -1.0)] {
                p.spawn((
                    Mesh3d(add_box(meshes, Vec3::new(0.22, 0.56, 0.22), SkinRegion::Limb, SkinRegion::Limb)),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(x, 0.28, 0.0),
                    MobLimb {
                        swing_sign: s,
                        is_blaze_rod: None,
                    },
                ));
            }
        }
    });
}

fn spawn_end_boss_and_crystals(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    voxel_mats: &VoxelMaterials,
    progress: &WorldProgress,
) {
    let crystal_mat = voxel_mats.skin_mats[&SkinKind::EndCrystal].clone();
    let core_mesh = meshes.add(build_uv_box_mesh(
        Vec3::splat(0.95),
        SkinRegion::HeadFront,
        SkinRegion::HeadFront,
        SkinRegion::HeadFront,
    ));
    let frame_mesh = meshes.add(build_uv_box_mesh(
        Vec3::splat(1.25),
        SkinRegion::HeadSide,
        SkinRegion::HeadSide,
        SkinRegion::HeadSide,
    ));
    for (idx, &top) in progress.end_crystals_alive.iter().enumerate() {
        let sim = EndCrystalSim::new(top, idx as f32 * 1.1);
        commands
            .spawn((
                Transform::from_xyz(sim.pos[0], sim.pos[1], sim.pos[2]),
                Visibility::Visible,
                EndCrystalEntity { index: idx, sim },
            ))
            .with_children(|p| {
                p.spawn((Mesh3d(core_mesh.clone()), MeshMaterial3d(crystal_mat.clone())));
                p.spawn((Mesh3d(frame_mesh.clone()), MeshMaterial3d(crystal_mat.clone())));
            });
    }

    if !progress.dragon_defeated {
        let dmat = voxel_mats.skin_mats[&SkinKind::VoidDragon].clone();
        let dragon = VoidDragonSim::default();
        commands
            .spawn((
                Transform::from_xyz(dragon.pos[0], dragon.pos[1], dragon.pos[2]),
                Visibility::Visible,
                VoidDragonEntity(dragon),
            ))
            .with_children(|p| {
                // Cuerpo
                p.spawn((
                    Mesh3d(meshes.add(build_uv_box_mesh(
                        Vec3::new(1.9, 1.4, 4.4),
                        SkinRegion::Body,
                        SkinRegion::Body,
                        SkinRegion::Body,
                    ))),
                    MeshMaterial3d(dmat.clone()),
                ));
                // Cuello y cabeza
                p.spawn((
                    Mesh3d(meshes.add(build_uv_box_mesh(
                        Vec3::new(0.9, 0.9, 2.2),
                        SkinRegion::Body,
                        SkinRegion::Body,
                        SkinRegion::Body,
                    ))),
                    MeshMaterial3d(dmat.clone()),
                    Transform::from_xyz(0.0, 0.35, -3.0),
                ));
                p.spawn((
                    Mesh3d(meshes.add(build_uv_box_mesh(
                        Vec3::new(1.3, 1.1, 1.6),
                        SkinRegion::HeadFront,
                        SkinRegion::HeadSide,
                        SkinRegion::HeadSide,
                    ))),
                    MeshMaterial3d(dmat.clone()),
                    Transform::from_xyz(0.0, 0.45, -4.6),
                ));
                // Alas enormes
                for (side, x) in [(-1.0, -3.2), (1.0, 3.2)] {
                    p.spawn((
                        Mesh3d(meshes.add(build_uv_box_mesh(
                            Vec3::new(4.8, 0.22, 2.8),
                            SkinRegion::Limb,
                            SkinRegion::Limb,
                            SkinRegion::Limb,
                        ))),
                        MeshMaterial3d(dmat.clone()),
                        Transform::from_xyz(x, 0.55, -0.3),
                        DragonWing(side),
                    ));
                }
                // Cola
                p.spawn((
                    Mesh3d(meshes.add(build_uv_box_mesh(
                        Vec3::new(0.85, 0.85, 3.8),
                        SkinRegion::Body,
                        SkinRegion::Body,
                        SkinRegion::Body,
                    ))),
                    MeshMaterial3d(dmat),
                    Transform::from_xyz(0.0, 0.1, 3.8),
                ));
            });
    }
}

fn sync_entities_on_world_events(
    mut commands: Commands,
    mut start_r: MessageReader<StartWorldMessage>,
    mut dim_r: MessageReader<SwitchDimensionMessage>,
    mut menu_r: MessageReader<ReturnToMenuMessage>,
    progress: Res<WorldProgress>,
    voxel_mats: Res<VoxelMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mobs_q: Query<Entity, With<MobEntity>>,
    drops_q: Query<Entity, With<DroppedItemEntity>>,
    projs_q: Query<Entity, With<ProjectileEntity>>,
    crystals_q: Query<Entity, With<EndCrystalEntity>>,
    dragons_q: Query<Entity, With<VoidDragonEntity>>,
    orbs_q: Query<Entity, With<XpOrbEntity>>,
) {
    let changed_world = start_r.read().count() > 0;
    let changed_dim = dim_r.read().count() > 0;
    let to_menu = menu_r.read().count() > 0;

    if !changed_world && !changed_dim && !to_menu {
        return;
    }
    for e in mobs_q
        .iter()
        .chain(drops_q.iter())
        .chain(projs_q.iter())
        .chain(crystals_q.iter())
        .chain(dragons_q.iter())
        .chain(orbs_q.iter())
    {
        commands.entity(e).despawn();
    }

    if !to_menu && progress.dimension == DimensionId::End {
        spawn_end_boss_and_crystals(&mut commands, &mut meshes, &voxel_mats, &progress);
    }
}

fn process_spawn_mobs(
    mut commands: Commands,
    mut reader: MessageReader<SpawnMobMessage>,
    voxel_mats: Res<VoxelMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for msg in reader.read() {
        spawn_mob_entity(&mut commands, &mut meshes, &voxel_mats, msg.kind, msg.pos);
    }
}

fn process_spawn_xp_orbs(
    mut commands: Commands,
    mut reader: MessageReader<SpawnXpOrbMessage>,
    assets: Res<EntityRenderAssets>,
) {
    for msg in reader.read() {
        if msg.value == 0 {
            continue;
        }
        commands.spawn((
            Mesh3d(assets.xp_mesh.clone()),
            MeshMaterial3d(assets.xp_mat.clone()),
            Transform::from_xyz(msg.pos[0], msg.pos[1], msg.pos[2]),
            XpOrbEntity(XpOrbSim::new(msg.pos, msg.value)),
        ));
    }
}

fn process_spawn_drops(
    mut commands: Commands,
    mut reader: MessageReader<SpawnDropMessage>,
    mut assets: ResMut<EntityRenderAssets>,
    voxel_mats: Res<VoxelMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for msg in reader.read() {
        let item = msg.stack.item;
        let (mesh, mat) = if let Some(block) = item.def().place_block {
            let m = assets
                .block_cache
                .entry(block.0)
                .or_insert_with(|| meshes.add(build_block_mini_mesh(block, 0.30)))
                .clone();
            (m, voxel_mats.drop_block_mat.clone())
        } else {
            let m = assets
                .quad_cache
                .entry(item)
                .or_insert_with(|| meshes.add(build_item_quad_mesh(item, 0.36)))
                .clone();
            (m, assets.item_drop_mat.clone())
        };
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            Transform::from_xyz(msg.pos[0], msg.pos[1], msg.pos[2]),
            DroppedItemEntity(DroppedItemSim::new(msg.pos, msg.vel, msg.stack)),
        ));
    }
}

fn process_spawn_projectiles(
    mut commands: Commands,
    mut reader: MessageReader<SpawnProjectileMessage>,
    assets: Res<EntityRenderAssets>,
) {
    for msg in reader.read() {
        let (mesh, mat) = match msg.kind {
            ProjectileKind::Arrow | ProjectileKind::EnemyArrow => {
                (assets.arrow_mesh.clone(), assets.arrow_mat.clone())
            }
            ProjectileKind::Fireball => (assets.fireball_mesh.clone(), assets.fireball_mat.clone()),
            ProjectileKind::ThrownVoidEye => (assets.eye_mesh.clone(), assets.eye_mat.clone()),
        };
        let sim = ProjectileSim {
            kind: msg.kind,
            pos: msg.pos,
            vel: msg.vel,
            age: 0.0,
            max_age: msg.max_age,
            target_pos: msg.target_pos,
        };
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            Transform::from_xyz(msg.pos[0], msg.pos[1], msg.pos[2]),
            ProjectileEntity(sim),
        ));
    }
}

/// `F7` genera un enemigo según dimensión (`Shift+F7` genera una Vaca).
fn handle_manual_mob_spawn(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    voxel_mats: Res<VoxelMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    progress: Res<WorldProgress>,
    player_q: Query<&Player>,
    mut session: ResMut<GameSession>,
) {
    if session.screen != AppScreen::Playing || !keys.just_pressed(KeyCode::F7) {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };
    let kind = if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
        MobKind::Cow
    } else {
        match progress.dimension {
            DimensionId::Overworld => MobKind::Zombie,
            DimensionId::Nether => MobKind::BlazeSpirit,
            DimensionId::End => MobKind::VoidStalker,
        }
    };
    let forward = Quat::from_rotation_y(player.yaw) * -Vec3::Z;
    let pos = [
        player.body.pos[0] + forward.x * 5.0,
        player.body.pos[1] + 1.0,
        player.body.pos[2] + forward.z * 5.0,
    ];
    spawn_mob_entity(&mut commands, &mut meshes, &voxel_mats, kind, pos);
    session.notify(format!("{} generado frente a ti (F7)", kind.name()));
}

fn natural_mob_spawner(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<MobSpawnTimer>,
    voxel_mats: Res<VoxelMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    world: Res<WorldResource>,
    clock: Res<WorldClock>,
    progress: Res<WorldProgress>,
    session: Res<GameSession>,
    player_q: Query<&Player>,
    mobs_q: Query<&MobEntity>,
    mut rng: ResMut<EntityRng>,
) {
    if session.screen != AppScreen::Playing || session.ui_mode != UiMode::Playing {
        return;
    }
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    if mobs_q.iter().count() >= MAX_LIVE_MOBS {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };

    let roll = rng.next();

    // Generación periódica en mazmorras (`MOB_SPAWNER`) si el jugador está cerca.
    if progress.dimension == DimensionId::Overworld {
        let px = player.body.pos[0].floor() as i32;
        let py = player.body.pos[1].floor() as i32;
        let pz = player.body.pos[2].floor() as i32;
        let dg = voxel_core::worldgen::nearest_dungeon_center(world.generator.seed, px, pz);
        let ddx = dg[0] - px;
        let ddy = dg[1] - py;
        let ddz = dg[2] - pz;
        if ddx * ddx + ddy * ddy + ddz * ddz <= 16 * 16
            && world.data.get_block(dg[0], dg[1], dg[2]) == voxel_core::block::BlockId::MOB_SPAWNER
        {
            let sk = match roll % 3 {
                0 => MobKind::Skeleton,
                1 => MobKind::Spider,
                _ => MobKind::Zombie,
            };
            spawn_mob_entity(
                &mut commands,
                &mut meshes,
                &voxel_mats,
                sk,
                [dg[0] as f32 + 1.5, dg[1] as f32, dg[2] as f32 + 0.5],
            );
            return;
        }
    }

    let angle = ((roll % 360) as f32).to_radians();
    let dist = 12.0 + ((roll >> 16) % 16) as f32;
    let sx = (player.body.pos[0] + angle.cos() * dist).floor() as i32;
    let sz = (player.body.pos[2] + angle.sin() * dist).floor() as i32;
    let (cx, cz) = world_to_chunk(sx, sz);
    let Some(col) = world.data.get_chunk(cx, cz) else {
        return;
    };
    let lx = sx.rem_euclid(16) as usize;
    let lz = sz.rem_euclid(16) as usize;

    let (kind, spawn_y) = match progress.dimension {
        DimensionId::Overworld => {
            let sy = col.surface_solid_y(lx, lz);
            let ground = col.get_block(lx, sy, lz);
            if ground.def().is_fluid || sy < 58 {
                return;
            }
            let tod = clock.time_of_day();
            let is_day = tod < 12_500 || tod > 23_500;
            let k = if is_day {
                let vc = voxel_core::worldgen::nearest_village_center(world.generator.seed, sx, sz);
                let near_village = (vc[0] - sx).abs() <= 24 && (vc[2] - sz).abs() <= 24;
                let villagers_alive = mobs_q
                    .iter()
                    .filter(|m| m.0.kind == MobKind::Villager)
                    .count();
                if near_village && villagers_alive < 3 {
                    MobKind::Villager
                } else {
                    match (roll >> 8) % 6 {
                        0 => MobKind::Pig,
                        1 => MobKind::Cow,
                        2 | 3 => MobKind::Sheep,
                        4 => MobKind::Wolf,
                        _ => MobKind::Cow,
                    }
                }
            } else {
                match (roll >> 8) % 7 {
                    0 => MobKind::VoidStalker,
                    1 => MobKind::Slime,
                    2 => MobKind::Creeper,
                    3 => MobKind::Skeleton,
                    4 => MobKind::Spider,
                    _ => MobKind::Zombie,
                }
            };
            (k, sy + 1)
        }
        DimensionId::Nether => {
            let sy = 48;
            let k = if (roll >> 8).is_multiple_of(2) {
                MobKind::BlazeSpirit
            } else {
                MobKind::VoidStalker
            };
            if col.get_block(lx, sy, lz).def().is_solid {
                return;
            }
            (k, sy)
        }
        DimensionId::End => {
            let sy = col.surface_solid_y(lx, lz);
            if sy < 48 {
                return;
            }
            (MobKind::VoidStalker, sy + 1)
        }
    };

    spawn_mob_entity(
        &mut commands,
        &mut meshes,
        &voxel_mats,
        kind,
        [sx as f32 + 0.5, spawn_y as f32, sz as f32 + 0.5],
    );
}

#[derive(bevy::ecs::system::SystemParam)]
struct MobUpdateEvents<'w> {
    world: ResMut<'w, WorldResource>,
    session: ResMut<'w, GameSession>,
    progress: ResMut<'w, WorldProgress>,
    drop_writer: MessageWriter<'w, SpawnDropMessage>,
    proj_writer: MessageWriter<'w, SpawnProjectileMessage>,
    xp_writer: MessageWriter<'w, SpawnXpOrbMessage>,
    particles: MessageWriter<'w, SpawnParticlesMessage>,
    sfx: MessageWriter<'w, PlaySfxMessage>,
    lan: MessageWriter<'w, LanBroadcastMessage>,
}

fn trigger_explosion_in_world(
    center: [f32; 3],
    radius: f32,
    player: &mut Player,
    ctx: &mut MobUpdateEvents,
    roll: u32,
) {
    let mut queue = vec![(center, radius)];
    let mut total_blocks = 0usize;
    while let Some((c, r)) = queue.pop() {
        let exp = voxel_core::containers::detonate_explosion(&mut ctx.world.data, c, r);
        for (idx, (bpos, bid)) in exp.broken_blocks.iter().enumerate() {
            ctx.progress.record_block_edit(*bpos, voxel_core::block::BlockId::AIR.0);
            ctx.lan.write(LanBroadcastMessage {
                packet: voxel_core::net_lan::LanPacket::BlockEdit {
                    dimension: ctx.progress.dimension,
                    pos: *bpos,
                    block_id: voxel_core::block::BlockId::AIR.0,
                },
            });
            if bid.0 == voxel_core::block::BlockId::CHEST.0
                && let Some(pos_i) = ctx.progress.chests.iter().position(|(p, _)| p == bpos)
            {
                let (_, mut chest) = ctx.progress.chests.swap_remove(pos_i);
                for st in chest.drain_all() {
                    ctx.drop_writer.write(SpawnDropMessage {
                        pos: [bpos[0] as f32 + 0.5, bpos[1] as f32 + 0.5, bpos[2] as f32 + 0.5],
                        vel: [0.0, 2.5, 0.0],
                        stack: st,
                    });
                }
            } else if idx % 3 == 0 {
                if let Some((item, count)) = voxel_core::inventory::drop_for_block_ex(*bid, None, idx as u32) {
                    ctx.drop_writer.write(SpawnDropMessage {
                        pos: [bpos[0] as f32 + 0.5, bpos[1] as f32 + 0.5, bpos[2] as f32 + 0.5],
                        vel: [
                            ((idx as f32 * 1.7).sin()) * 2.0,
                            3.0,
                            ((idx as f32 * 2.3).cos()) * 2.0,
                        ],
                        stack: ItemStack::new(item, count),
                    });
                }
            }
            total_blocks += 1;
        }
        for tpos in exp.chain_tnt {
            ctx.progress.record_block_edit(tpos, voxel_core::block::BlockId::AIR.0);
            queue.push(([tpos[0] as f32 + 0.5, tpos[1] as f32 + 0.5, tpos[2] as f32 + 0.5], 4.2));
        }
        ctx.particles.write(SpawnParticlesMessage {
            pos: Vec3::from_array(c),
            color: Color::srgb(0.95, 0.65, 0.25),
            count: 24,
            spread: 1.6,
            speed: 5.5,
        });
        if total_blocks > 256 {
            break;
        }
    }

    ctx.sfx.write(PlaySfxMessage::at(SfxId::Explosion, Vec3::from_array(center)));
    ctx.session.camera_shake = ctx.session.camera_shake.max(0.6);

    if ctx.session.game_mode == GameMode::Survival && ctx.session.ui_mode == UiMode::Playing {
        let ppos = player.body.pos;
        let dx = ppos[0] - center[0];
        let dy = ppos[1] + 0.9 - center[1];
        let dz = ppos[2] - center[2];
        let d = (dx * dx + dy * dy + dz * dz).sqrt();
        if d < radius * 2.2 {
            let mut raw = (1.0 - d / (radius * 2.2)) * 16.0;
            if ctx.session.shield_blocking {
                raw *= 0.35;
            }
            let dmg = player.inventory.absorb_damage(raw, roll);
            player.health = (player.health - dmg).max(0.0);
        }
    }
}

fn update_mobs(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<WorldClock>,
    voxel_mats: Res<VoxelMaterials>,
    mut player_q: Query<&mut Player>,
    mut mobs_q: Query<(Entity, &mut MobEntity, &mut Transform, &Children)>,
    mut limbs_q: Query<(&MobLimb, &mut Transform), Without<MobEntity>>,
    mut mat_q: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut rng: ResMut<EntityRng>,
    mut ctx: MobUpdateEvents,
) {
    if ctx.session.screen != AppScreen::Playing {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let tod = clock.time_of_day();
    let is_day = ctx.progress.dimension == DimensionId::Overworld && (tod < 12_500 || tod > 23_500);
    let ppos = player.body.pos;

    // Lobos domesticados activos pueden defender al jugador mordiendo hostiles cercanos.
    let mut wolf_positions: Vec<[f32; 3]> = Vec::new();
    for (_, mob, _, _) in &mobs_q {
        if mob.0.kind == MobKind::Wolf && mob.0.tamed && !mob.0.sitting && !mob.0.dead {
            wolf_positions.push(mob.0.pos);
        }
    }

    let mut explosions: Vec<([f32; 3], f32)> = Vec::new();
    let last_roll = rng.next() as u32;

    for (ent, mut mob, mut tf, children) in &mut mobs_q {
        let dx = mob.0.pos[0] - ppos[0];
        let dz = mob.0.pos[2] - ppos[2];
        if dx * dx + dz * dz > DESPAWN_DIST_SQ {
            commands.entity(ent).despawn();
            continue;
        }

        // Defensa de lobos domesticados contra hostiles a menos de 2.8 bloques.
        if mob.0.kind.is_hostile() && mob.0.hurt_timer <= 0.0 && !wolf_positions.is_empty() {
            for &wp in &wolf_positions {
                let wx = mob.0.pos[0] - wp[0];
                let wz = mob.0.pos[2] - wp[2];
                if wx * wx + wz * wz <= 2.8 * 2.8 {
                    let dir = Vec3::new(wx, 0.25, wz).normalize_or_zero().to_array();
                    voxel_core::entities::apply_mob_hit(&mut mob.0, 4.0, dir);
                    ctx.sfx.write(PlaySfxMessage::at(SfxId::Hit, Vec3::from_array(mob.0.pos)));
                    break;
                }
            }
        }

        let prev_fuse = mob.0.fuse_timer;
        let seed = rng.next();
        let outcome = step_mob_ex(&mut mob.0, ppos, is_day, &ctx.world.data, dt, seed);

        if mob.0.kind == MobKind::Creeper && prev_fuse <= 0.0 && mob.0.fuse_timer > 0.0 {
            ctx.sfx.write(PlaySfxMessage::at(SfxId::FuseHiss, Vec3::from_array(mob.0.pos)));
        }

        match outcome.action {
            MobAction::Explode { pos, radius } => {
                explosions.push((pos, radius));
            }
            MobAction::ShootArrow { origin, vel } => {
                ctx.proj_writer.write(SpawnProjectileMessage {
                    kind: ProjectileKind::EnemyArrow,
                    pos: origin,
                    vel,
                    max_age: 4.5,
                    target_pos: None,
                });
                ctx.sfx.write(PlaySfxMessage::at(SfxId::BowShoot, Vec3::from_array(origin)));
            }
            MobAction::None => {}
        }

        if mob.0.dead {
            if !matches!(outcome.action, MobAction::Explode { .. }) {
                ctx.progress.mobs_defeated += 1;
                if mob.0.kind.is_hostile() {
                    ctx.progress.unlock(voxel_core::rpg::AdvancementId::MonsterHunter, &mut ctx.session);
                }
                let xp = mob.0.kind.xp_reward();
                if xp > 0 {
                    ctx.xp_writer.write(SpawnXpOrbMessage {
                        pos: [mob.0.pos[0], mob.0.pos[1] + 0.5, mob.0.pos[2]],
                        value: xp,
                    });
                }
                for stack in mob.0.kind.drop_table(seed) {
                    ctx.drop_writer.write(SpawnDropMessage {
                        pos: [mob.0.pos[0], mob.0.pos[1] + 0.5, mob.0.pos[2]],
                        vel: [
                            ((seed & 7) as f32 - 3.5) * 0.4,
                            3.2,
                            (((seed >> 4) & 7) as f32 - 3.5) * 0.4,
                        ],
                        stack,
                    });
                }
            }
            commands.entity(ent).despawn();
            continue;
        }

        // Espíritu Ígneo dispara bola de fuego periódicamente si ve al jugador
        if mob.0.kind == MobKind::BlazeSpirit
            && ctx.session.game_mode == GameMode::Survival
            && dx * dx + dz * dz < 18.0 * 18.0
            && mob.0.attack_cooldown <= 0.0
        {
            mob.0.attack_cooldown = 3.2;
            let to_p = Vec3::new(
                ppos[0] - mob.0.pos[0],
                ppos[1] + 1.0 - (mob.0.pos[1] + 1.3),
                ppos[2] - mob.0.pos[2],
            )
            .normalize_or_zero();
            ctx.proj_writer.write(SpawnProjectileMessage {
                kind: ProjectileKind::Fireball,
                pos: [mob.0.pos[0], mob.0.pos[1] + 1.3, mob.0.pos[2]],
                vel: (to_p * 11.0).to_array(),
                max_age: 4.0,
                target_pos: None,
            });
            ctx.sfx.write(PlaySfxMessage::at(SfxId::BowShoot, Vec3::from_array(mob.0.pos)));
        }

        if outcome.melee_damage > 0.0
            && ctx.session.game_mode == GameMode::Survival
            && ctx.session.ui_mode == UiMode::Playing
        {
            let mut raw = outcome.melee_damage;
            if ctx.session.shield_blocking {
                raw *= 0.35;
                ctx.sfx.write(PlaySfxMessage::global(SfxId::Hit));
            } else {
                ctx.sfx.write(PlaySfxMessage::global(SfxId::PlayerHurt));
            }
            let final_dmg = player.inventory.absorb_damage(raw, seed as u32);
            player.health = (player.health - final_dmg).max(0.0);
            ctx.session.camera_shake = ctx.session.camera_shake.max(0.16);
        }

        tf.translation = Vec3::new(mob.0.pos[0], mob.0.pos[1], mob.0.pos[2]);
        tf.rotation = Quat::from_rotation_y(mob.0.yaw);

        let speed = mob.0.vel[0].hypot(mob.0.vel[2]);
        let fuse_flash = mob.0.kind == MobKind::Creeper
            && mob.0.fuse_timer > 0.0
            && ((mob.0.fuse_timer * 10.0) as i32) % 2 == 0;
        let target_mat = if mob.0.hurt_timer > 0.0 || fuse_flash {
            voxel_mats.hurt_mat.clone()
        } else {
            voxel_mats.skin_mats[&mob_skin(&mob.0)].clone()
        };

        for child in children.iter() {
            if let Ok(mut cm) = mat_q.get_mut(child) {
                cm.0 = target_mat.clone();
            }
            if let Ok((limb, mut ltf)) = limbs_q.get_mut(child) {
                if let Some(rod_i) = limb.is_blaze_rod {
                    let a = elapsed * 2.4 + rod_i as f32 * std::f32::consts::FRAC_PI_2;
                    ltf.translation = Vec3::new(a.cos() * 0.48, 0.88 + (a * 2.0).sin() * 0.12, a.sin() * 0.48);
                } else {
                    let swing = if speed > 0.25 {
                        (elapsed * 9.0).sin() * 0.55 * limb.swing_sign
                    } else {
                        0.0
                    };
                    ltf.rotation = Quat::from_rotation_x(swing);
                }
            }
        }
    }

    for (pos, radius) in explosions {
        trigger_explosion_in_world(pos, radius, &mut player, &mut ctx, last_roll);
    }
}

fn update_end_crystals_and_dragon(
    mut commands: Commands,
    time: Res<Time>,
    mut gizmos: Gizmos,
    voxel_mats: Res<VoxelMaterials>,
    mut world: ResMut<WorldResource>,
    mut session: ResMut<GameSession>,
    mut progress: ResMut<WorldProgress>,
    mut player_q: Query<&mut Player>,
    mut crystals_q: Query<(Entity, &mut EndCrystalEntity, &mut Transform)>,
    mut dragons_q: Query<(Entity, &mut VoidDragonEntity, &mut Transform, &Children), Without<EndCrystalEntity>>,
    mut wings_q: Query<(&DragonWing, &mut Transform), (Without<EndCrystalEntity>, Without<VoidDragonEntity>)>,
    mut mat_q: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut sfx_writer: MessageWriter<PlaySfxMessage>,
    mut xp_writer: MessageWriter<SpawnXpOrbMessage>,
) {
    if session.screen != AppScreen::Playing || progress.dimension != DimensionId::End {
        return;
    }
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();

    let mut crystal_sims = Vec::new();
    for (ent, mut c, mut tf) in &mut crystals_q {
        if !c.sim.alive {
            commands.entity(ent).despawn();
            continue;
        }
        c.sim.bob_phase += dt * 2.2;
        tf.translation = Vec3::new(
            c.sim.pos[0],
            c.sim.pos[1] + c.sim.bob_phase.sin() * 0.28,
            c.sim.pos[2],
        );
        tf.rotation = Quat::from_euler(EulerRot::YXZ, elapsed * 1.4, elapsed * 0.8, 0.0);
        crystal_sims.push(c.sim.clone());
    }

    let Ok(mut player) = player_q.single_mut() else {
        return;
    };

    for (ent, mut d, mut tf, children) in &mut dragons_q {
        let dmg = step_void_dragon(&mut d.0, &crystal_sims, player.body.pos, dt);
        if dmg > 0.0 && session.game_mode == GameMode::Survival && session.ui_mode == UiMode::Playing {
            let final_dmg = player.inventory.absorb_damage(dmg, (elapsed * 100.0) as u32);
            player.health = (player.health - final_dmg).max(0.0);
            session.camera_shake = session.camera_shake.max(0.32);
            sfx_writer.write(PlaySfxMessage::global(SfxId::PlayerHurt));
        }
        if d.0.phase == DragonPhase::Defeated {
            progress.dragon_defeated = true;
            progress.mobs_defeated += 1;
            progress.unlock(voxel_core::rpg::AdvancementId::TheEnd, &mut session);
            xp_writer.write(SpawnXpOrbMessage {
                pos: d.0.pos,
                value: 150,
            });
            sfx_writer.write(PlaySfxMessage::global(SfxId::DragonRoar));
            activate_end_return_portal(&mut world.data);
            commands.entity(ent).despawn();
            session.notify("¡DRAGÓN DEL VACÍO DERROTADO! Entra al Portal de Retorno en el centro.");
            continue;
        }

        if let Some(ci) = d.0.linked_crystal
            && let Some(cs) = crystal_sims.get(ci)
        {
            gizmos.line(
                Vec3::from_array(cs.pos),
                Vec3::from_array(d.0.pos),
                Color::srgb(0.95, 0.28, 1.0),
            );
        }

        tf.translation = Vec3::from_array(d.0.pos);
        tf.rotation = Quat::from_rotation_y(d.0.yaw) * Quat::from_rotation_x(d.0.pitch);

        let mat = if d.0.hurt_timer > 0.0 {
            voxel_mats.hurt_mat.clone()
        } else {
            voxel_mats.skin_mats[&SkinKind::VoidDragon].clone()
        };
        let flap = d.0.wing_phase.sin() * 0.55;
        for child in children.iter() {
            if let Ok(mut cm) = mat_q.get_mut(child) {
                cm.0 = mat.clone();
            }
            if let Ok((wing, mut wtf)) = wings_q.get_mut(child) {
                wtf.rotation = Quat::from_rotation_z(flap * wing.0);
            }
        }
    }
}

fn update_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<WorldResource>,
    mut session: ResMut<GameSession>,
    mut progress: ResMut<WorldProgress>,
    mut player_q: Query<&mut Player>,
    mut projs_q: Query<(Entity, &mut ProjectileEntity, &mut Transform)>,
    mut mobs_q: Query<&mut MobEntity>,
    mut crystals_q: Query<&mut EndCrystalEntity>,
    mut dragons_q: Query<&mut VoidDragonEntity>,
    mut drop_writer: MessageWriter<SpawnDropMessage>,
    mut sfx_writer: MessageWriter<PlaySfxMessage>,
    mut rng: ResMut<EntityRng>,
) {
    if session.screen != AppScreen::Playing {
        return;
    }
    let dt = time.delta_secs();
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };

    for (ent, mut proj, mut tf) in &mut projs_q {
        let mut remove = step_projectile(&mut proj.0, &world.data, dt);

        if proj.0.kind == ProjectileKind::ThrownVoidEye && remove {
            drop_writer.write(SpawnDropMessage {
                pos: proj.0.pos,
                vel: [0.0, 2.0, 0.0],
                stack: ItemStack::new(ItemId::VOID_EYE, 1),
            });
            commands.entity(ent).despawn();
            continue;
        }

        if proj.0.kind == ProjectileKind::Fireball || proj.0.kind == ProjectileKind::EnemyArrow {
            let ppos = player.body.pos;
            if (proj.0.pos[0] - ppos[0]).abs() < 0.85
                && (proj.0.pos[1] - (ppos[1] + 0.9)).abs() < 1.1
                && (proj.0.pos[2] - ppos[2]).abs() < 0.85
            {
                if session.game_mode == GameMode::Survival && session.ui_mode == UiMode::Playing {
                    let mut raw = if proj.0.kind == ProjectileKind::Fireball {
                        4.0
                    } else {
                        3.5
                    };
                    if session.shield_blocking {
                        raw *= 0.35;
                        sfx_writer.write(PlaySfxMessage::global(SfxId::Hit));
                    } else {
                        sfx_writer.write(PlaySfxMessage::global(SfxId::PlayerHurt));
                    }
                    let roll = rng.next() as u32;
                    let final_dmg = player.inventory.absorb_damage(raw, roll);
                    player.health = (player.health - final_dmg).max(0.0);
                    session.camera_shake = session.camera_shake.max(0.18);
                }
                remove = true;
            }
        }

        if proj.0.kind == ProjectileKind::Arrow {
            let dir = Vec3::from_array(proj.0.vel).normalize_or_zero().to_array();
            for mut mob in &mut mobs_q {
                let (min, max) = mob.0.aabb();
                if ray_intersects_aabb(proj.0.pos, dir, 1.0, min, max).is_some() {
                    voxel_core::entities::apply_mob_hit(&mut mob.0, 7.0, dir);
                    sfx_writer.write(PlaySfxMessage::at(SfxId::Hit, Vec3::from_array(proj.0.pos)));
                    remove = true;
                    break;
                }
            }
            if !remove {
                for mut crystal in &mut crystals_q {
                    if !crystal.sim.alive {
                        continue;
                    }
                    let (min, max) = crystal.sim.aabb();
                    if ray_intersects_aabb(proj.0.pos, dir, 1.2, min, max).is_some() {
                        crystal.sim.alive = false;
                        progress.end_crystals_alive.retain(|&p| {
                            (p[0] as f32 + 0.5 - crystal.sim.pos[0]).abs() > 0.5
                                || (p[2] as f32 + 0.5 - crystal.sim.pos[2]).abs() > 0.5
                        });
                        for mut d in &mut dragons_q {
                            if d.0.linked_crystal == Some(crystal.index) {
                                d.0.apply_hit(15.0);
                            }
                        }
                        sfx_writer.write(PlaySfxMessage::at(SfxId::Explosion, Vec3::from_array(crystal.sim.pos)));
                        remove = true;
                        break;
                    }
                }
            }
            if !remove {
                for mut d in &mut dragons_q {
                    let (min, max) = d.0.aabb();
                    if ray_intersects_aabb(proj.0.pos, dir, 1.4, min, max).is_some() {
                        d.0.apply_hit(9.0);
                        sfx_writer.write(PlaySfxMessage::at(SfxId::Hit, Vec3::from_array(proj.0.pos)));
                        remove = true;
                        break;
                    }
                }
            }
        }

        if remove {
            commands.entity(ent).despawn();
            continue;
        }
        tf.translation = Vec3::from_array(proj.0.pos);
        if matches!(proj.0.kind, ProjectileKind::Arrow | ProjectileKind::EnemyArrow) {
            let v = Vec3::from_array(proj.0.vel).normalize_or_zero();
            if v.length_squared() > 0.01 {
                tf.look_to(v, Vec3::Y);
            }
        } else {
            tf.rotation = Quat::from_rotation_y(proj.0.age * 3.0);
        }
    }
}

fn update_xp_orbs(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<WorldResource>,
    session: Res<GameSession>,
    mut progress: ResMut<WorldProgress>,
    player_q: Query<&Player>,
    mut orbs_q: Query<(Entity, &mut XpOrbEntity, &mut Transform)>,
    mut sfx_writer: MessageWriter<PlaySfxMessage>,
) {
    if session.screen != AppScreen::Playing {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };
    let dt = time.delta_secs();
    let ppos = player.body.pos;

    for (ent, mut orb, mut tf) in &mut orbs_q {
        if orb.0.age > ITEM_MAX_AGE {
            commands.entity(ent).despawn();
            continue;
        }
        if step_xp_orb(&mut orb.0, ppos, &world.data, dt) {
            let leveled = progress.grant_xp(orb.0.value);
            if leveled {
                sfx_writer.write(PlaySfxMessage::global(SfxId::LevelUp));
            } else {
                sfx_writer.write(PlaySfxMessage::global(SfxId::OrbPickup));
            }
            commands.entity(ent).despawn();
            continue;
        }
        let bob = (orb.0.age * 4.5).sin() * 0.06;
        tf.translation = Vec3::new(orb.0.pos[0], orb.0.pos[1] + bob, orb.0.pos[2]);
        tf.rotation = Quat::from_rotation_y(orb.0.age * 3.5);
    }
}

fn update_dropped_items(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<WorldResource>,
    session: Res<GameSession>,
    mut player_q: Query<&mut Player>,
    mut items_q: Query<(Entity, &mut DroppedItemEntity, &mut Transform)>,
    mut sfx_writer: MessageWriter<PlaySfxMessage>,
) {
    if session.screen != AppScreen::Playing {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let ppos = player.body.pos;

    for (ent, mut item, mut tf) in &mut items_q {
        step_dropped_item(&mut item.0, &world.data, dt);
        if item.0.age > ITEM_MAX_AGE {
            commands.entity(ent).despawn();
            continue;
        }
        if can_pickup_item(&item.0, ppos) {
            let leftover = player
                .inventory
                .add_item(item.0.stack.item, item.0.stack.count);
            if leftover == 0 {
                sfx_writer.write(PlaySfxMessage::global(SfxId::OrbPickup));
                commands.entity(ent).despawn();
                continue;
            }
            item.0.stack.count = leftover;
        }

        let bob = (item.0.age * 3.2).sin() * 0.08 + 0.16;
        tf.translation = Vec3::new(item.0.pos[0], item.0.pos[1] + bob, item.0.pos[2]);
        tf.rotation = Quat::from_rotation_y(item.0.age * 2.0);
    }
}
