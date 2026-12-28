use bevy::prelude::*;
use voxel_core::entities::{
    DroppedItemSim, MobKind, MobSim, can_pickup_item, step_dropped_item, step_mob,
};
use voxel_core::inventory::ItemStack;
use voxel_core::world_to_chunk;

use crate::atmosphere_plugin::WorldClock;
use crate::state::{GameMode, GameSession, Player};
use crate::world_plugin::WorldResource;

const MAX_LIVE_MOBS: usize = 12;
const SPAWN_INTERVAL_SECS: f32 = 3.0;
const DESPAWN_DIST_SQ: f32 = 56.0 * 56.0;
const ITEM_MAX_AGE: f32 = 300.0;

#[derive(Component)]
pub struct MobEntity(pub MobSim);

#[derive(Component)]
pub struct DroppedItemEntity(pub DroppedItemSim);

/// Mensaje interno para generar drops físicos desde minado, combates, hornos o tecla `Q`.
#[derive(Message, Clone, Debug)]
pub struct SpawnDropMessage {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub stack: ItemStack,
}

#[derive(Resource)]
struct EntityRenderAssets {
    pig_mesh: Handle<Mesh>,
    cow_mesh: Handle<Mesh>,
    zombie_mesh: Handle<Mesh>,
    slime_mesh: Handle<Mesh>,
    drop_mesh: Handle<Mesh>,
    pig_mat: Handle<StandardMaterial>,
    cow_mat: Handle<StandardMaterial>,
    zombie_mat: Handle<StandardMaterial>,
    slime_mat: Handle<StandardMaterial>,
    hurt_mat: Handle<StandardMaterial>,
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
            .insert_resource(MobSpawnTimer(Timer::from_seconds(
                SPAWN_INTERVAL_SECS,
                TimerMode::Repeating,
            )))
            .init_resource::<EntityRng>()
            .add_systems(Startup, setup_entity_assets)
            .add_systems(
                Update,
                (
                    process_spawn_drops,
                    handle_manual_mob_spawn,
                    natural_mob_spawner,
                    update_mobs,
                    update_dropped_items,
                )
                    .chain(),
            );
    }
}

fn setup_entity_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(EntityRenderAssets {
        pig_mesh: meshes.add(Cuboid::new(0.85, 0.80, 1.05)),
        cow_mesh: meshes.add(Cuboid::new(0.88, 1.25, 1.15)),
        zombie_mesh: meshes.add(Cuboid::new(0.66, 1.80, 0.50)),
        slime_mesh: meshes.add(Cuboid::new(0.90, 0.90, 0.90)),
        drop_mesh: meshes.add(Cuboid::new(0.28, 0.28, 0.28)),
        pig_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.64, 0.68),
            perceptual_roughness: 0.9,
            ..default()
        }),
        cow_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.29, 0.20),
            perceptual_roughness: 0.9,
            ..default()
        }),
        zombie_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 0.56, 0.30),
            perceptual_roughness: 0.88,
            ..default()
        }),
        slime_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.32, 0.86, 0.36, 0.86),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.35,
            ..default()
        }),
        hurt_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.20, 0.20),
            emissive: LinearRgba::rgb(0.9, 0.1, 0.1),
            ..default()
        }),
    });
}

fn spawn_mob_entity(
    commands: &mut Commands,
    assets: &EntityRenderAssets,
    kind: MobKind,
    pos: [f32; 3],
) {
    let (mesh, mat) = match kind {
        MobKind::Pig => (assets.pig_mesh.clone(), assets.pig_mat.clone()),
        MobKind::Cow => (assets.cow_mesh.clone(), assets.cow_mat.clone()),
        MobKind::Zombie => (assets.zombie_mesh.clone(), assets.zombie_mat.clone()),
        MobKind::Slime => (assets.slime_mesh.clone(), assets.slime_mat.clone()),
    };
    let h = kind.height();
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        Transform::from_xyz(pos[0], pos[1] + h * 0.5, pos[2]),
        MobEntity(MobSim::new(kind, pos)),
    ));
}

fn process_spawn_drops(
    mut commands: Commands,
    mut reader: MessageReader<SpawnDropMessage>,
    assets: Res<EntityRenderAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for msg in reader.read() {
        let [r, g, b, _] = msg.stack.item.def().preview_color;
        let mat = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.7,
            ..default()
        });
        commands.spawn((
            Mesh3d(assets.drop_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(msg.pos[0], msg.pos[1], msg.pos[2]),
            DroppedItemEntity(DroppedItemSim::new(msg.pos, msg.vel, msg.stack)),
        ));
    }
}

/// `F7` genera un Zombi cercano (`Shift+F7` genera una Vaca) para probar combate y drops.
fn handle_manual_mob_spawn(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    assets: Res<EntityRenderAssets>,
    player_q: Query<&Player>,
    mut session: ResMut<GameSession>,
) {
    if !keys.just_pressed(KeyCode::F7) {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };
    let kind = if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
        MobKind::Cow
    } else {
        MobKind::Zombie
    };
    let forward = Quat::from_rotation_y(player.yaw) * -Vec3::Z;
    let pos = [
        player.body.pos[0] + forward.x * 5.0,
        player.body.pos[1] + 1.5,
        player.body.pos[2] + forward.z * 5.0,
    ];
    spawn_mob_entity(&mut commands, &assets, kind, pos);
    session.notify(format!("{} generado frente a ti (F7)", kind.name()));
}

fn natural_mob_spawner(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<MobSpawnTimer>,
    assets: Res<EntityRenderAssets>,
    world: Res<WorldResource>,
    clock: Res<WorldClock>,
    player_q: Query<&Player>,
    mobs_q: Query<&MobEntity>,
    mut rng: ResMut<EntityRng>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    if mobs_q.iter().count() >= MAX_LIVE_MOBS {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };

    let tod = clock.time_of_day();
    let is_day = tod < 12_500 || tod > 23_500;
    let roll = rng.next();
    let angle = ((roll % 360) as f32).to_radians();
    let dist = 14.0 + ((roll >> 16) % 14) as f32;
    let sx = (player.body.pos[0] + angle.cos() * dist).floor() as i32;
    let sz = (player.body.pos[2] + angle.sin() * dist).floor() as i32;
    let (cx, cz) = world_to_chunk(sx, sz);
    let Some(col) = world.data.get_chunk(cx, cz) else {
        return;
    };
    let lx = sx.rem_euclid(16) as usize;
    let lz = sz.rem_euclid(16) as usize;
    let sy = col.surface_solid_y(lx, lz);
    let ground = col.get_block(lx, sy, lz);
    if ground.def().is_fluid || sy < 58 {
        return;
    }

    let kind = if is_day {
        if (roll >> 8).is_multiple_of(2) {
            MobKind::Pig
        } else {
            MobKind::Cow
        }
    } else if (roll >> 8).is_multiple_of(3) {
        MobKind::Slime
    } else {
        MobKind::Zombie
    };

    spawn_mob_entity(&mut commands, &assets, kind, [sx as f32 + 0.5, (sy + 1) as f32, sz as f32 + 0.5]);
}

fn update_mobs(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<WorldResource>,
    clock: Res<WorldClock>,
    assets: Res<EntityRenderAssets>,
    mut session: ResMut<GameSession>,
    mut player_q: Query<&mut Player>,
    mut mobs_q: Query<(Entity, &mut MobEntity, &mut Transform, &mut MeshMaterial3d<StandardMaterial>)>,
    mut drop_writer: MessageWriter<SpawnDropMessage>,
    mut rng: ResMut<EntityRng>,
) {
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let tod = clock.time_of_day();
    let is_day = tod < 12_500 || tod > 23_500;
    let ppos = player.body.pos;

    for (ent, mut mob, mut tf, mut mat) in &mut mobs_q {
        let dx = mob.0.pos[0] - ppos[0];
        let dz = mob.0.pos[2] - ppos[2];
        if dx * dx + dz * dz > DESPAWN_DIST_SQ {
            commands.entity(ent).despawn();
            continue;
        }

        let seed = rng.next();
        let dmg = step_mob(&mut mob.0, ppos, is_day, &world.data, dt, seed);

        if mob.0.dead {
            for stack in mob.0.kind.drop_table(seed) {
                drop_writer.write(SpawnDropMessage {
                    pos: [mob.0.pos[0], mob.0.pos[1] + 0.5, mob.0.pos[2]],
                    vel: [((seed & 7) as f32 - 3.5) * 0.4, 3.2, (((seed >> 4) & 7) as f32 - 3.5) * 0.4],
                    stack,
                });
            }
            commands.entity(ent).despawn();
            continue;
        }

        if dmg > 0.0 && session.game_mode == GameMode::Survival {
            player.health = (player.health - dmg).max(0.0);
            if player.health <= 0.0 {
                let y = world
                    .data
                    .get_chunk(0, 0)
                    .map(|c| c.surface_solid_y(8, 8) + 2)
                    .unwrap_or(90);
                player.body.pos = [8.5, y as f32, 8.5];
                player.body.vel = [0.0; 3];
                player.health = 20.0;
                player.hunger = 20.0;
                session.notify(format!("Derrotado por {}! Reapareciendo...", mob.0.kind.name()));
            }
        }

        let h = mob.0.kind.height();
        tf.translation = Vec3::new(mob.0.pos[0], mob.0.pos[1] + h * 0.5, mob.0.pos[2]);
        tf.rotation = Quat::from_rotation_y(mob.0.yaw);

        let base_mat = if mob.0.hurt_timer > 0.0 {
            assets.hurt_mat.clone()
        } else {
            match mob.0.kind {
                MobKind::Pig => assets.pig_mat.clone(),
                MobKind::Cow => assets.cow_mat.clone(),
                MobKind::Zombie => assets.zombie_mat.clone(),
                MobKind::Slime => assets.slime_mat.clone(),
            }
        };
        mat.0 = base_mat;
    }
}

fn update_dropped_items(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<WorldResource>,
    mut player_q: Query<&mut Player>,
    mut items_q: Query<(Entity, &mut DroppedItemEntity, &mut Transform)>,
) {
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
            let leftover = player.inventory.add_item(item.0.stack.item, item.0.stack.count);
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
