use std::sync::Arc;

use ahash::{AHashMap, AHashSet};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use futures_lite::future;
use voxel_core::chunk::{ChunkColumn, VoxelWorldData};
use voxel_core::furnace::FurnaceState;
use voxel_core::lighting::propagate_chunk_lighting;
use voxel_core::meshing::{MeshBuffers, SectionMeshOutput, SectionSnapshot, mesh_section};
use voxel_core::persistence::{load_chunk_dim, load_world_meta, save_chunk_dim};
use voxel_core::portal::build_arrival_nether_portal;
use voxel_core::simulation::PendingUpdates;
use voxel_core::worldgen::{WorldGenerator, end_pillar_tops, stronghold_center};
use voxel_core::{
    CHUNK_SIZE, DimensionId, SECTIONS_PER_CHUNK, section_to_world_y, world_to_chunk,
};

use crate::atlas_plugin::VoxelMaterials;
use crate::atmosphere_plugin::WorldClock;
use crate::simulation_plugin::save_world_now;
use crate::state::{
    AppScreen, GameConfig, GameMode, GameSession, InventoryUiState, Player, ReturnToMenuMessage,
    StartWorldMessage, SwitchDimensionMessage, UiMode, WorldProgress,
};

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

type MeshTaskResult = (DimensionId, (i32, i32, usize), SectionMeshOutput);
type GenTaskResult = (DimensionId, ChunkColumn);

/// Tareas asíncronas de carga/generación y mallado en `AsyncComputeTaskPool`.
#[derive(Resource, Default)]
pub struct AsyncChunkTasks {
    gen_tasks: Vec<Task<GenTaskResult>>,
    gen_in_flight: AHashSet<(i32, i32)>,
    mesh_tasks: Vec<Task<MeshTaskResult>>,
    mesh_in_flight: AHashSet<(i32, i32, usize)>,
}

impl AsyncChunkTasks {
    pub fn clear(&mut self) {
        self.gen_tasks.clear();
        self.gen_in_flight.clear();
        self.mesh_tasks.clear();
        self.mesh_in_flight.clear();
    }
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        let seed = app
            .world()
            .get_resource::<GameConfig>()
            .map(|c| c.seed)
            .unwrap_or(2026_1228);
        app.insert_resource(WorldResource::new(seed))
            .init_resource::<AsyncChunkTasks>()
            .add_systems(PreStartup, generate_initial_spawn_area)
            .add_systems(
                Update,
                (
                    handle_start_world,
                    handle_switch_dimension,
                    handle_return_to_menu,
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

fn clear_loaded_chunks_and_meshes(
    commands: &mut Commands,
    world: &mut WorldResource,
    tasks: &mut AsyncChunkTasks,
    config: &GameConfig,
    dim: DimensionId,
) {
    for col in world.data.chunks.values_mut() {
        if col.modified && save_chunk_dim(&config.world_dir, dim, col).is_ok() {
            col.modified = false;
        }
    }
    for slots in world.section_entities.drain().map(|(_, s)| s) {
        for ent in slots.into_iter().flatten() {
            commands.entity(ent).despawn();
        }
    }
    world.active_meshes = 0;
    world.data.chunks.clear();
    world.pending_updates = PendingUpdates::new();
    tasks.clear();
}

fn load_3x3_at(world: &mut WorldResource, config: &GameConfig, dim: DimensionId, pcx: i32, pcz: i32) {
    let world_gen = world.generator.clone();
    for dz in -1..=1 {
        for dx in -1..=1 {
            let cx = pcx + dx;
            let cz = pcz + dz;
            let col = load_chunk_dim(&config.world_dir, dim, cx, cz)
                .unwrap_or_else(|| world_gen.generate_chunk_for_dim(dim, cx, cz));
            world.data.insert_chunk(col);
        }
    }
    for dz in -1..=1 {
        for dx in -1..=1 {
            propagate_chunk_lighting(&mut world.data, pcx + dx, pcz + dz);
        }
    }
}

/// Genera el paisaje panorámico `3×3` inicial para el fondo en vivo del Menú Principal.
fn generate_initial_spawn_area(
    mut world: ResMut<WorldResource>,
    config: Res<GameConfig>,
    mut progress: ResMut<WorldProgress>,
) {
    progress.stronghold_pos = stronghold_center(config.seed);
    progress.end_crystals_alive = end_pillar_tops().to_vec();
    load_3x3_at(&mut world, &config, DimensionId::Overworld, 0, 0);
}

fn handle_start_world(
    mut commands: Commands,
    mut reader: MessageReader<StartWorldMessage>,
    mut config: ResMut<GameConfig>,
    mut world: ResMut<WorldResource>,
    mut tasks: ResMut<AsyncChunkTasks>,
    mut session: ResMut<GameSession>,
    mut progress: ResMut<WorldProgress>,
    mut clock: ResMut<WorldClock>,
    mut inv_ui: ResMut<InventoryUiState>,
    mut player_q: Query<&mut Player>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let Some(msg) = reader.read().last().cloned() else {
        return;
    };

    if session.screen == AppScreen::Playing
        && let Ok(player) = player_q.single()
    {
        save_world_now(&config, &mut world, player, &clock, &session, &progress);
    }

    clear_loaded_chunks_and_meshes(&mut commands, &mut world, &mut tasks, &config, progress.dimension);
    world.furnaces.clear();
    inv_ui.cursor_stack = None;
    inv_ui.hovered_item = None;
    inv_ui.hovered_label = None;

    config.world_name = msg.display_name.clone();
    config.world_dir = config.saves_dir.join(&msg.folder_name);

    let loaded_meta = if msg.is_new {
        None
    } else {
        load_world_meta(&config.world_dir)
    };

    let seed = loaded_meta.as_ref().map(|m| m.seed).unwrap_or(msg.seed);
    config.seed = seed;
    world.generator = Arc::new(WorldGenerator::new(seed));

    if let Some(meta) = loaded_meta {
        progress.dimension = meta.dimension;
        progress.overworld_return_pos = meta.overworld_return_pos;
        progress.stronghold_pos = if meta.stronghold_pos == [0, 0, 0] {
            stronghold_center(seed)
        } else {
            meta.stronghold_pos
        };
        progress.dragon_defeated = meta.dragon_defeated;
        progress.end_crystals_alive = if meta.end_crystals_alive.is_empty() && !meta.dragon_defeated {
            end_pillar_tops().to_vec()
        } else {
            meta.end_crystals_alive
        };
        progress.blocks_mined = meta.blocks_mined;
        progress.mobs_defeated = meta.mobs_defeated;
        progress.play_time_secs = meta.play_time_secs;
        progress.visited_nether = meta.visited_nether;
        progress.visited_end = meta.visited_end;
        progress.chests = meta.chests;
        progress.signs = meta.signs;
        progress.respawn_pos = meta.respawn_pos;
        progress.last_death_pos = meta.last_death_pos;
        progress.xp_level = meta.xp_level;
        progress.xp_points = meta.xp_points;
        progress.unlocked_advancements = meta.unlocked_advancements;
        progress.block_edit_log = meta.block_edit_log;
        session.weather = meta.weather;

        clock.ticks = meta.ticks;
        session.game_mode = if meta.creative_mode {
            GameMode::Creative
        } else {
            GameMode::Survival
        };
        for (pos, st) in meta.furnaces {
            world.furnaces.insert(pos, st);
        }

        let (pcx, pcz) = world_to_chunk(meta.player_pos[0].floor() as i32, meta.player_pos[2].floor() as i32);
        load_3x3_at(&mut world, &config, progress.dimension, pcx, pcz);

        if let Ok(mut player) = player_q.single_mut() {
            player.body.pos = meta.player_pos;
            player.body.vel = [0.0; 3];
            player.yaw = meta.player_yaw;
            player.pitch = meta.player_pitch;
            player.health = meta.health.max(1.0);
            player.hunger = meta.hunger;
            player.air = 10.0;
            player.inventory = meta.inventory;
        }
    } else {
        *progress = WorldProgress {
            dimension: DimensionId::Overworld,
            overworld_return_pos: [8.5, 90.0, 8.5],
            stronghold_pos: stronghold_center(seed),
            dragon_defeated: false,
            end_crystals_alive: end_pillar_tops().to_vec(),
            blocks_mined: 0,
            mobs_defeated: 0,
            play_time_secs: 0.0,
            visited_nether: false,
            visited_end: false,
            ..Default::default()
        };
        session.weather = voxel_core::commands::WeatherKind::Clear;
        clock.ticks = 1000;
        session.game_mode = if msg.creative_mode {
            GameMode::Creative
        } else {
            GameMode::Survival
        };

        load_3x3_at(&mut world, &config, DimensionId::Overworld, 0, 0);
        let sy = world
            .data
            .get_chunk(0, 0)
            .map(|c| c.surface_solid_y(8, 8) + 2)
            .unwrap_or(90);

        if let Ok(mut player) = player_q.single_mut() {
            *player = Player::default();
            player.body.pos = [8.5, sy as f32, 8.5];
            if msg.creative_mode {
                player.inventory.populate_creative_hotbar();
            }
            progress.overworld_return_pos = player.body.pos;
        }
    }

    session.screen = AppScreen::Playing;
    session.ui_mode = UiMode::Playing;
    session.portal_timer = 0.0;
    session.cursor_locked = true;
    if let Ok(mut cursor) = cursor_q.single_mut() {
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
    session.notify(format!("Mundo \"{}\" — {}", config.world_name, progress.dimension.name()));
}

fn handle_switch_dimension(
    mut commands: Commands,
    mut reader: MessageReader<SwitchDimensionMessage>,
    config: Res<GameConfig>,
    mut world: ResMut<WorldResource>,
    mut tasks: ResMut<AsyncChunkTasks>,
    mut session: ResMut<GameSession>,
    mut progress: ResMut<WorldProgress>,
    clock: Res<WorldClock>,
    mut player_q: Query<&mut Player>,
) {
    let Some(msg) = reader.read().last().cloned() else {
        return;
    };
    let old_dim = progress.dimension;
    if msg.target == old_dim {
        return;
    }

    if let Ok(player) = player_q.single() {
        if old_dim == DimensionId::Overworld {
            progress.overworld_return_pos = [
                player.body.pos[0],
                player.body.pos[1] + 0.5,
                player.body.pos[2] + 2.0,
            ];
        }
        save_world_now(&config, &mut world, player, &clock, &session, &progress);
    }

    clear_loaded_chunks_and_meshes(&mut commands, &mut world, &mut tasks, &config, old_dim);
    progress.dimension = msg.target;
    session.portal_timer = 0.0;

    let spawn_pos = match msg.target {
        DimensionId::Overworld => {
            let p = progress.overworld_return_pos;
            let (pcx, pcz) = world_to_chunk(p[0].floor() as i32, p[2].floor() as i32);
            load_3x3_at(&mut world, &config, DimensionId::Overworld, pcx, pcz);
            p
        }
        DimensionId::Nether => {
            progress.visited_nether = true;
            load_3x3_at(&mut world, &config, DimensionId::Nether, 0, 0);
            build_arrival_nether_portal(&mut world.data, [0, 48, 0]);
            [0.5, 49.0, 2.5]
        }
        DimensionId::End => {
            progress.visited_end = true;
            load_3x3_at(&mut world, &config, DimensionId::End, 0, 2);
            load_3x3_at(&mut world, &config, DimensionId::End, 0, 0);
            [0.5, 64.0, 34.5]
        }
    };

    if let Ok(mut player) = player_q.single_mut() {
        player.body.pos = spawn_pos;
        player.body.vel = [0.0; 3];
        if msg.target == DimensionId::End {
            player.yaw = 0.0;
            player.pitch = 0.08;
        }
    }

    session.notify(match msg.target {
        DimensionId::Overworld => "Has regresado al Mundo Principal",
        DimensionId::Nether => "¡Has entrado a El Inframundo! Busca Espíritus Ígneos",
        DimensionId::End => "¡Has llegado a El Fin! Destruye los cristales y derrota al Dragón",
    });
}

fn handle_return_to_menu(
    mut reader: MessageReader<ReturnToMenuMessage>,
    config: Res<GameConfig>,
    mut world: ResMut<WorldResource>,
    clock: Res<WorldClock>,
    mut session: ResMut<GameSession>,
    progress: Res<WorldProgress>,
    player_q: Query<&Player>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if reader.read().count() == 0 {
        return;
    }
    if let Ok(player) = player_q.single() {
        save_world_now(&config, &mut world, player, &clock, &session, &progress);
    }
    session.screen = AppScreen::MainMenu;
    session.ui_mode = UiMode::Playing;
    session.cursor_locked = false;
    if let Ok(mut cursor) = cursor_q.single_mut() {
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    }
}

fn adjust_render_distance(
    keys: Res<ButtonInput<KeyCode>>,
    mut config: ResMut<GameConfig>,
    mut session: ResMut<GameSession>,
) {
    if session.screen != AppScreen::Playing {
        return;
    }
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
    progress: Res<WorldProgress>,
    session: Res<GameSession>,
    mut tasks: ResMut<AsyncChunkTasks>,
) {
    if tasks.gen_tasks.len() >= MAX_GEN_TASKS || session.screen != AppScreen::Playing {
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
    let dim = progress.dimension;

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
            let col = load_chunk_dim(&dir, dim, cx, cz)
                .unwrap_or_else(|| world_gen.generate_chunk_for_dim(dim, cx, cz));
            (dim, col)
        });
        tasks.gen_tasks.push(task);
    }
}

fn poll_chunk_gen_tasks(
    mut world: ResMut<WorldResource>,
    progress: Res<WorldProgress>,
    mut tasks: ResMut<AsyncChunkTasks>,
) {
    let mut completed = Vec::new();
    let mut idx = 0;
    while idx < tasks.gen_tasks.len() {
        if let Some((dim, col)) = future::block_on(future::poll_once(&mut tasks.gen_tasks[idx])) {
            drop(tasks.gen_tasks.swap_remove(idx));
            tasks.gen_in_flight.remove(&col.pos);
            if dim == progress.dimension {
                completed.push(col);
            }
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
    progress: Res<WorldProgress>,
    session: Res<GameSession>,
    mut world: ResMut<WorldResource>,
) {
    if session.screen != AppScreen::Playing {
        return;
    }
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
            let _ = save_chunk_dim(&config.world_dir, progress.dimension, &col);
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
    progress: Res<WorldProgress>,
    mut world: ResMut<WorldResource>,
    mut tasks: ResMut<AsyncChunkTasks>,
) {
    if tasks.mesh_tasks.len() >= MAX_MESH_TASKS {
        return;
    }
    let (pcx, pcz, py) = player_q
        .single()
        .map(|p| {
            let (cx, cz) = world_to_chunk(
                p.body.pos[0].floor() as i32,
                p.body.pos[2].floor() as i32,
            );
            (cx, cz, p.body.pos[1].floor() as i32)
        })
        .unwrap_or((0, 0, 80));

    let dim = progress.dimension;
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
            (dim, key, output)
        });
        tasks.mesh_tasks.push(task);
    }
}

fn poll_section_mesh_tasks(
    mut commands: Commands,
    mut world: ResMut<WorldResource>,
    progress: Res<WorldProgress>,
    mut tasks: ResMut<AsyncChunkTasks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mats: Res<VoxelMaterials>,
) {
    let mut uploaded = 0;
    let mut idx = 0;
    while idx < tasks.mesh_tasks.len() && uploaded < MAX_MESH_UPLOADS_PER_FRAME {
        if let Some((dim, key, output)) =
            future::block_on(future::poll_once(&mut tasks.mesh_tasks[idx]))
        {
            drop(tasks.mesh_tasks.swap_remove(idx));
            tasks.mesh_in_flight.remove(&key);
            if dim != progress.dimension {
                continue;
            }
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
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, buf.positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, buf.normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, buf.uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, buf.uvs_b);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, buf.colors);
    mesh.insert_indices(Indices::U32(buf.indices));
    mesh
}
