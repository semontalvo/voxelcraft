use std::sync::Arc;

use ahash::{AHashMap, AHashSet};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use futures_lite::future;
use voxel_core::chunk::{ChunkColumn, VoxelWorldData};
use voxel_core::furnace::FurnaceState;
use voxel_core::lighting::propagate_chunk_lighting;
use voxel_core::meshing::{MeshBuffers, SectionMeshOutput, SectionSnapshot, mesh_section};
use voxel_core::persistence::{load_chunk, save_chunk};
use voxel_core::simulation::PendingUpdates;
use voxel_core::worldgen::WorldGenerator;
use voxel_core::{CHUNK_SIZE, SECTIONS_PER_CHUNK, section_to_world_y, world_to_chunk};

use crate::atlas_plugin::VoxelMaterials;
use crate::state::{GameConfig, GameSession, Player};

const MAX_GEN_TASKS: usize = 8;
const MAX_MESH_TASKS: usize = 16;
const MAX_MESH_UPLOADS_PER_FRAME: usize = 10;

/// Recurso central del mundo voxel, hornos activos y entidades de subchunks.
#[derive(Resource)]
pub struct WorldResource {
    pub data: VoxelWorldData,
    pub generator: Arc<WorldGenerator>,
    pub pending_updates: PendingUpdates,
    pub furnaces: AHashMap<[i32; 3], FurnaceState>,
    /// Mapea `(cx, cz, sy)` a las 4 entidades `[opaque, cutout, water, emissive]`.
    pub section_entities: AHashMap<(i32, i32, usize), [Option<Entity>; 4]>,
    pub active_meshes: usize,
}

impl WorldResource {
    pub fn new(seed: u64) -> Self {
        Self {
            data: VoxelWorldData::new(),
            generator: Arc::new(WorldGenerator::new(seed)),
            pending_updates: PendingUpdates::new(),
            furnaces: AHashMap::new(),
            section_entities: AHashMap::new(),
            active_meshes: 0,
        }
    }
}

type MeshTaskResult = ((i32, i32, usize), SectionMeshOutput);

/// Tareas asíncronas de carga/generación y mallado en `AsyncComputeTaskPool`.
#[derive(Resource, Default)]
pub struct AsyncChunkTasks {
    gen_tasks: Vec<Task<ChunkColumn>>,
    gen_in_flight: AHashSet<(i32, i32)>,
    mesh_tasks: Vec<Task<MeshTaskResult>>,
    mesh_in_flight: AHashSet<(i32, i32, usize)>,
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        let seed = app
            .world()
            .get_resource::<GameConfig>()
            .map(|c| c.seed)
            .unwrap_or(2026);
        app.insert_resource(WorldResource::new(seed))
            .init_resource::<AsyncChunkTasks>()
            .add_systems(PreStartup, generate_initial_spawn_area)
            .add_systems(
                Update,
                (
                    adjust_render_distance,
                    poll_chunk_gen_tasks,
                    schedule_chunk_loading,
                    unload_far_chunks,
                    schedule_section_meshing,
                    poll_section_mesh_tasks,
                )
                    .chain(),
            );
    }
}

/// Genera de forma inmediata un área pequeña `3×3` para que el jugador aparezca sobre terreno sólido.
fn generate_initial_spawn_area(mut world: ResMut<WorldResource>, config: Res<GameConfig>) {
    let world_gen = world.generator.clone();
    for cz in -1..=1 {
        for cx in -1..=1 {
            let col = load_chunk(&config.world_dir, cx, cz)
                .unwrap_or_else(|| world_gen.generate_chunk(cx, cz));
            world.data.insert_chunk(col);
        }
    }
    for cz in -1..=1 {
        for cx in -1..=1 {
            propagate_chunk_lighting(&mut world.data, cx, cz);
        }
    }
}

fn adjust_render_distance(
    keys: Res<ButtonInput<KeyCode>>,
    mut config: ResMut<GameConfig>,
    mut session: ResMut<GameSession>,
) {
    if keys.just_pressed(KeyCode::BracketRight) {
        config.render_distance = (config.render_distance + 1).min(16);
        session.notify(format!("Distancia de visión: {} chunks", config.render_distance));
    } else if keys.just_pressed(KeyCode::BracketLeft) {
        config.render_distance = (config.render_distance - 1).max(4);
        session.notify(format!("Distancia de visión: {} chunks", config.render_distance));
    }
}

fn schedule_chunk_loading(
    player_q: Query<&Player>,
    world: Res<WorldResource>,
    config: Res<GameConfig>,
    mut tasks: ResMut<AsyncChunkTasks>,
) {
    if tasks.gen_tasks.len() >= MAX_GEN_TASKS {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };
    let (pcx, pcz) = world_to_chunk(
        player.body.pos[0].floor() as i32,
        player.body.pos[2].floor() as i32,
    );
    let radius = config.render_distance;

    let mut candidates = Vec::new();
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            let dist2 = dx * dx + dz * dz;
            if dist2 > radius * radius {
                continue;
            }
            let pos = (pcx + dx, pcz + dz);
            if !world.data.chunks.contains_key(&pos) && !tasks.gen_in_flight.contains(&pos) {
                candidates.push((dist2, pos));
            }
        }
    }
    candidates.sort_unstable_by_key(|&(d, _)| d);

    let pool = AsyncComputeTaskPool::get();
    for (_, (cx, cz)) in candidates {
        if tasks.gen_tasks.len() >= MAX_GEN_TASKS {
            break;
        }
        let world_gen = world.generator.clone();
        let dir = config.world_dir.clone();
        tasks.gen_in_flight.insert((cx, cz));
        let task = pool.spawn(async move {
            load_chunk(&dir, cx, cz).unwrap_or_else(|| world_gen.generate_chunk(cx, cz))
        });
        tasks.gen_tasks.push(task);
    }
}

fn poll_chunk_gen_tasks(mut world: ResMut<WorldResource>, mut tasks: ResMut<AsyncChunkTasks>) {
    let mut completed = Vec::new();
    let mut idx = 0;
    while idx < tasks.gen_tasks.len() {
        if let Some(col) = future::block_on(future::poll_once(&mut tasks.gen_tasks[idx])) {
            drop(tasks.gen_tasks.swap_remove(idx));
            tasks.gen_in_flight.remove(&col.pos);
            completed.push(col);
        } else {
            idx += 1;
        }
    }

    for col in completed {
        let (cx, cz) = col.pos;
        world.data.insert_chunk(col);
        propagate_chunk_lighting(&mut world.data, cx, cz);
    }
}

fn unload_far_chunks(
    mut commands: Commands,
    player_q: Query<&Player>,
    config: Res<GameConfig>,
    mut world: ResMut<WorldResource>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };
    let (pcx, pcz) = world_to_chunk(
        player.body.pos[0].floor() as i32,
        player.body.pos[2].floor() as i32,
    );
    let max_r = config.render_distance + 2;
    let max_r2 = max_r * max_r;

    let to_remove: Vec<(i32, i32)> = world
        .data
        .chunks
        .keys()
        .copied()
        .filter(|&(cx, cz)| {
            let dx = cx - pcx;
            let dz = cz - pcz;
            dx * dx + dz * dz > max_r2
        })
        .collect();

    for (cx, cz) in to_remove {
        if let Some(col) = world.data.chunks.remove(&(cx, cz))
            && col.modified
        {
            let _ = save_chunk(&config.world_dir, &col);
        }
        for sy in 0..SECTIONS_PER_CHUNK {
            if let Some(slots) = world.section_entities.remove(&(cx, cz, sy)) {
                for ent in slots.into_iter().flatten() {
                    commands.entity(ent).despawn();
                    world.active_meshes = world.active_meshes.saturating_sub(1);
                }
            }
        }
    }
}

fn schedule_section_meshing(
    mut commands: Commands,
    player_q: Query<&Player>,
    mut world: ResMut<WorldResource>,
    mut tasks: ResMut<AsyncChunkTasks>,
) {
    if tasks.mesh_tasks.len() >= MAX_MESH_TASKS {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };
    let (pcx, pcz) = world_to_chunk(
        player.body.pos[0].floor() as i32,
        player.body.pos[2].floor() as i32,
    );
    let py = player.body.pos[1].floor() as i32;

    let mut dirty: Vec<(i32, (i32, i32, usize))> = Vec::new();
    for (&(cx, cz), col) in &world.data.chunks {
        if col.dirty_sections == 0 {
            continue;
        }
        let d_xz = (cx - pcx).abs() + (cz - pcz).abs();
        let mut mask = col.dirty_sections;
        while mask != 0 {
            let sy = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            let key = (cx, cz, sy);
            if tasks.mesh_in_flight.contains(&key) {
                continue;
            }
            let sy_world = section_to_world_y(sy, 8);
            let score = d_xz * 10 + (sy_world - py).abs() / 16;
            dirty.push((score, key));
        }
    }
    dirty.sort_unstable_by_key(|&(score, _)| score);

    let pool = AsyncComputeTaskPool::get();
    for (_, (cx, cz, sy)) in dirty {
        if tasks.mesh_tasks.len() >= MAX_MESH_TASKS {
            break;
        }
        if let Some(col) = world.data.chunks.get_mut(&(cx, cz)) {
            col.dirty_sections &= !(1u32 << sy);
        }
        let key = (cx, cz, sy);
        let Some(snapshot) = SectionSnapshot::capture(&world.data, cx, cz, sy) else {
            if let Some(slots) = world.section_entities.remove(&key) {
                for ent in slots.into_iter().flatten() {
                    commands.entity(ent).despawn();
                    world.active_meshes = world.active_meshes.saturating_sub(1);
                }
            }
            continue;
        };
        tasks.mesh_in_flight.insert(key);
        let task = pool.spawn(async move {
            let output = mesh_section(&snapshot);
            (key, output)
        });
        tasks.mesh_tasks.push(task);
    }
}

fn poll_section_mesh_tasks(
    mut commands: Commands,
    mut world: ResMut<WorldResource>,
    mut tasks: ResMut<AsyncChunkTasks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mats: Res<VoxelMaterials>,
) {
    let mut uploaded = 0;
    let mut idx = 0;
    while idx < tasks.mesh_tasks.len() && uploaded < MAX_MESH_UPLOADS_PER_FRAME {
        if let Some((key, output)) = future::block_on(future::poll_once(&mut tasks.mesh_tasks[idx])) {
            drop(tasks.mesh_tasks.swap_remove(idx));
            tasks.mesh_in_flight.remove(&key);
            uploaded += 1;

            let (cx, cz, sy) = key;
            if !world.data.chunks.contains_key(&(cx, cz)) {
                continue;
            }
            let translation = Vec3::new(
                (cx * CHUNK_SIZE as i32) as f32,
                section_to_world_y(sy, 0) as f32,
                (cz * CHUNK_SIZE as i32) as f32,
            );

            let buffers = [
                (output.opaque, mats.opaque.clone()),
                (output.cutout, mats.cutout.clone()),
                (output.water, mats.water.clone()),
                (output.emissive, mats.emissive.clone()),
            ];

            let slots = world.section_entities.entry(key).or_insert([None; 4]);
            let mut active_delta: isize = 0;

            for (pass_idx, (buf, mat_handle)) in buffers.into_iter().enumerate() {
                if buf.is_empty() {
                    if let Some(old_ent) = slots[pass_idx].take() {
                        commands.entity(old_ent).despawn();
                        active_delta -= 1;
                    }
                    continue;
                }
                let mesh = build_bevy_mesh(buf);
                let mesh_handle = meshes.add(mesh);

                if let Some(ent) = slots[pass_idx] {
                    commands.entity(ent).insert(Mesh3d(mesh_handle));
                } else {
                    let ent = commands
                        .spawn((
                            Mesh3d(mesh_handle),
                            MeshMaterial3d(mat_handle),
                            Transform::from_translation(translation),
                        ))
                        .id();
                    slots[pass_idx] = Some(ent);
                    active_delta += 1;
                }
            }

            if active_delta >= 0 {
                world.active_meshes += active_delta as usize;
            } else {
                world.active_meshes = world.active_meshes.saturating_sub((-active_delta) as usize);
            }
        } else {
            idx += 1;
        }
    }
}

fn build_bevy_mesh(buf: MeshBuffers) -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, buf.positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, buf.normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, buf.uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, buf.uvs_b);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, buf.colors);
    mesh.insert_indices(Indices::U32(buf.indices));
    mesh
}
