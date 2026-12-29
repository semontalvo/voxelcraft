use ahash::AHashMap;
use bevy::prelude::*;
use voxel_core::DimensionId;
use voxel_core::entities::{
    DragonPhase, DroppedItemSim, EndCrystalSim, MobKind, MobSim, ProjectileKind, ProjectileSim,
    VoidDragonSim, can_pickup_item, ray_intersects_aabb, step_dropped_item, step_mob,
    step_projectile, step_void_dragon,
};
use voxel_core::inventory::{ItemId, ItemStack};
use voxel_core::mob_skins::{SkinKind, SkinRegion};
use voxel_core::portal::activate_end_return_portal;
use voxel_core::world_to_chunk;

use crate::atlas_plugin::VoxelMaterials;
use crate::atmosphere_plugin::WorldClock;
use crate::mesh_helpers::{build_block_mini_mesh, build_item_quad_mesh, build_uv_box_mesh};
use crate::state::{
    AppScreen, GameMode, GameSession, Player, ReturnToMenuMessage, StartWorldMessage,
    SwitchDimensionMessage, UiMode, WorldProgress,
};
use crate::world_plugin::WorldResource;

const MAX_LIVE_MOBS: usize = 14;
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

/// Mensaje interno para lanzar proyectiles (`Arrow`, `Fireball`, `ThrownVoidEye`).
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
                    process_spawn_drops,
                    process_spawn_projectiles,
                    handle_manual_mob_spawn,
                    natural_mob_spawner,
                    update_mobs,
                    update_end_crystals_and_dragon,
                    update_projectiles,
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
        quad_cache: AHashMap::new(),
        block_cache: AHashMap::new(),
    });
}

fn mob_skin(kind: MobKind) -> SkinKind {
    match kind {
        MobKind::Pig => SkinKind::Pig,
        MobKind::Cow => SkinKind::Cow,
        MobKind::Zombie => SkinKind::Zombie,
        MobKind::Slime => SkinKind::Slime,
        MobKind::VoidStalker => SkinKind::VoidStalker,
        MobKind::BlazeSpirit => SkinKind::BlazeSpirit,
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
    let mat = voxel_mats.skin_mats[&mob_skin(kind)].clone();
    let root = commands
        .spawn((
            Transform::from_xyz(pos[0], pos[1], pos[2]),
            Visibility::Visible,
            MobEntity(MobSim::new(kind, pos)),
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
    {
        commands.entity(e).despawn();
    }

    if !to_menu && progress.dimension == DimensionId::End {
        spawn_end_boss_and_crystals(&mut commands, &mut meshes, &voxel_mats, &progress);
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
            ProjectileKind::Arrow => (assets.arrow_mesh.clone(), assets.arrow_mat.clone()),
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
                if (roll >> 8).is_multiple_of(2) {
                    MobKind::Pig
                } else {
                    MobKind::Cow
                }
            } else {
                match (roll >> 8) % 5 {
                    0 => MobKind::VoidStalker,
                    1 => MobKind::Slime,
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

fn update_mobs(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<WorldResource>,
    clock: Res<WorldClock>,
    voxel_mats: Res<VoxelMaterials>,
    session: Res<GameSession>,
    mut progress: ResMut<WorldProgress>,
    mut player_q: Query<&mut Player>,
    mut mobs_q: Query<(Entity, &mut MobEntity, &mut Transform, &Children)>,
    mut limbs_q: Query<(&MobLimb, &mut Transform), Without<MobEntity>>,
    mut mat_q: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut drop_writer: MessageWriter<SpawnDropMessage>,
    mut proj_writer: MessageWriter<SpawnProjectileMessage>,
    mut rng: ResMut<EntityRng>,
) {
    if session.screen != AppScreen::Playing {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let tod = clock.time_of_day();
    let is_day = progress.dimension == DimensionId::Overworld && (tod < 12_500 || tod > 23_500);
    let ppos = player.body.pos;

    for (ent, mut mob, mut tf, children) in &mut mobs_q {
        let dx = mob.0.pos[0] - ppos[0];
        let dz = mob.0.pos[2] - ppos[2];
        if dx * dx + dz * dz > DESPAWN_DIST_SQ {
            commands.entity(ent).despawn();
            continue;
        }

        let seed = rng.next();
        let dmg = step_mob(&mut mob.0, ppos, is_day, &world.data, dt, seed);

        if mob.0.dead {
            progress.mobs_defeated += 1;
            for stack in mob.0.kind.drop_table(seed) {
                drop_writer.write(SpawnDropMessage {
                    pos: [mob.0.pos[0], mob.0.pos[1] + 0.5, mob.0.pos[2]],
                    vel: [
                        ((seed & 7) as f32 - 3.5) * 0.4,
                        3.2,
                        (((seed >> 4) & 7) as f32 - 3.5) * 0.4,
                    ],
                    stack,
                });
            }
            commands.entity(ent).despawn();
            continue;
        }

        // Espíritu Ígneo dispara bola de fuego periódicamente si ve al jugador
        if mob.0.kind == MobKind::BlazeSpirit
            && session.game_mode == GameMode::Survival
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
            proj_writer.write(SpawnProjectileMessage {
                kind: ProjectileKind::Fireball,
                pos: [mob.0.pos[0], mob.0.pos[1] + 1.3, mob.0.pos[2]],
                vel: (to_p * 11.0).to_array(),
                max_age: 4.0,
                target_pos: None,
            });
        }

        if dmg > 0.0 && session.game_mode == GameMode::Survival && session.ui_mode == UiMode::Playing {
            player.health = (player.health - dmg).max(0.0);
        }

        tf.translation = Vec3::new(mob.0.pos[0], mob.0.pos[1], mob.0.pos[2]);
        tf.rotation = Quat::from_rotation_y(mob.0.yaw);

        let speed = mob.0.vel[0].hypot(mob.0.vel[2]);
        let target_mat = if mob.0.hurt_timer > 0.0 {
            voxel_mats.hurt_mat.clone()
        } else {
            voxel_mats.skin_mats[&mob_skin(mob.0.kind)].clone()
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
            player.health = (player.health - dmg).max(0.0);
        }
        if d.0.phase == DragonPhase::Defeated {
            progress.dragon_defeated = true;
            progress.mobs_defeated += 1;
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
    session: Res<GameSession>,
    mut progress: ResMut<WorldProgress>,
    mut player_q: Query<&mut Player>,
    mut projs_q: Query<(Entity, &mut ProjectileEntity, &mut Transform)>,
    mut mobs_q: Query<&mut MobEntity>,
    mut crystals_q: Query<&mut EndCrystalEntity>,
    mut dragons_q: Query<&mut VoidDragonEntity>,
    mut drop_writer: MessageWriter<SpawnDropMessage>,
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

        if proj.0.kind == ProjectileKind::Fireball {
            let ppos = player.body.pos;
            if (proj.0.pos[0] - ppos[0]).abs() < 0.85
                && (proj.0.pos[1] - (ppos[1] + 0.9)).abs() < 1.1
                && (proj.0.pos[2] - ppos[2]).abs() < 0.85
            {
                if session.game_mode == GameMode::Survival {
                    player.health = (player.health - 4.0).max(0.0);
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
        if proj.0.kind == ProjectileKind::Arrow {
            let v = Vec3::from_array(proj.0.vel).normalize_or_zero();
            if v.length_squared() > 0.01 {
                tf.look_to(v, Vec3::Y);
            }
        } else {
            tf.rotation = Quat::from_rotation_y(proj.0.age * 3.0);
        }
    }
}

fn update_dropped_items(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<WorldResource>,
    session: Res<GameSession>,
    mut player_q: Query<&mut Player>,
    mut items_q: Query<(Entity, &mut DroppedItemEntity, &mut Transform)>,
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
