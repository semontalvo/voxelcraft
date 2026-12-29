use bevy::app::AppExit;
use bevy::prelude::*;
use voxel_core::block::BlockId;
use voxel_core::lighting::update_light_at;
use voxel_core::persistence::{WorldMeta, save_chunk_dim, save_world_meta};
use voxel_core::simulation::tick_world_simulation;

use crate::atmosphere_plugin::WorldClock;
use crate::state::{AppScreen, GameConfig, GameMode, GameSession, Player, UiMode, WorldProgress};
use crate::world_plugin::WorldResource;

const AUTOSAVE_INTERVAL_SECS: f32 = 60.0;

#[derive(Resource)]
pub struct SaveTimer(pub Timer);

impl Default for SaveTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(AUTOSAVE_INTERVAL_SECS, TimerMode::Repeating))
    }
}

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SaveTimer>()
            .add_systems(
                FixedUpdate,
                (
                    advance_world_clock,
                    step_world_ticks,
                    tick_furnaces,
                    update_survival_stats,
                )
                    .chain(),
            )
            .add_systems(Update, (tick_status_banner, track_play_time, handle_saving));
    }
}

fn advance_world_clock(session: Res<GameSession>, mut clock: ResMut<WorldClock>) {
    if session.screen == AppScreen::Playing && session.ui_mode == UiMode::Playing {
        clock.advance_fixed();
    } else if session.screen != AppScreen::Playing {
        // Giro lento de luz en el panorama del menú principal
        clock.ticks = clock.ticks.wrapping_add(1);
    }
}

fn step_world_ticks(
    session: Res<GameSession>,
    mut world: ResMut<WorldResource>,
    mut progress: ResMut<WorldProgress>,
    player_q: Query<&Player>,
) {
    if session.screen != AppScreen::Playing {
        return;
    }
    let WorldResource {
        data,
        pending_updates,
        furnaces,
        ..
    } = &mut *world;
    tick_world_simulation(data, pending_updates, 64);

    // Ticks aleatorios de cultivo/césped/árboles cerca del jugador cada 10 ticks (~0.5 s).
    if pending_updates.tick_counter.is_multiple_of(10)
        && let Ok(p) = player_q.single()
    {
        let (pcx, pcz) = voxel_core::world_to_chunk(p.body.pos[0].floor() as i32, p.body.pos[2].floor() as i32);
        let seed_base = pending_updates.tick_counter.wrapping_mul(0x9E37_79B9);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let _ = voxel_core::simulation::random_tick_chunk_blocks(
                    data,
                    pcx + dx,
                    pcz + dz,
                    seed_base ^ ((dx + 3) as u64) << 8 ^ ((dz + 3) as u64) << 16,
                );
            }
        }
    }

    // Tolvas cada 8 ticks (~0.4 s): transfieren ítems entre cofres/hornos adyacentes.
    if pending_updates.tick_counter.is_multiple_of(8) && !progress.chests.is_empty() {
        let mut hopper_positions = Vec::new();
        for (pos, _) in &progress.chests {
            for dy in [-1, 1] {
                let hp = [pos[0], pos[1] + dy, pos[2]];
                if data.get_block(hp[0], hp[1], hp[2]) == BlockId::HOPPER {
                    hopper_positions.push(hp);
                }
            }
        }
        let mut furn_vec: Vec<([i32; 3], voxel_core::furnace::FurnaceState)> =
            furnaces.iter().map(|(&p, s)| (p, s.clone())).collect();
        let mut touched = false;
        for hp in hopper_positions {
            if voxel_core::redstone::tick_hopper(hp, &mut progress.chests, &mut furn_vec) {
                touched = true;
            }
        }
        if touched {
            for (p, s) in furn_vec {
                furnaces.insert(p, s);
            }
        }
    }
}

fn tick_furnaces(session: Res<GameSession>, mut world: ResMut<WorldResource>) {
    if session.screen != AppScreen::Playing {
        return;
    }
    let mut toggled = Vec::new();
    for (&pos, state) in &mut world.furnaces {
        if state.tick() {
            toggled.push((pos, state.is_lit()));
        }
    }
    for (pos, lit) in toggled {
        let cur = world.data.get_block(pos[0], pos[1], pos[2]);
        if cur == BlockId::FURNACE || cur == BlockId::FURNACE_LIT {
            let target = if lit {
                BlockId::FURNACE_LIT
            } else {
                BlockId::FURNACE
            };
            if cur != target {
                world.data.set_block(pos[0], pos[1], pos[2], target);
                update_light_at(&mut world.data, pos[0], pos[1], pos[2], cur, target);
            }
        }
    }
}

fn update_survival_stats(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut progress: ResMut<WorldProgress>,
    world: Res<WorldResource>,
    mut player_q: Query<&mut Player>,
) {
    if session.screen != AppScreen::Playing
        || session.ui_mode != UiMode::Playing
    {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs();

    // Efectos de poción activos (también regeneración).
    let regen = voxel_core::rpg::tick_effects(&mut session.active_effects, dt);
    if regen > 0.0 && player.health < 20.0 {
        player.health = (player.health + regen).min(20.0);
    }

    if session.game_mode != GameMode::Survival {
        return;
    }

    if player.body.sprinting {
        player.hunger_tick_accum += dt * 0.28;
    } else if player.body.vel[0].hypot(player.body.vel[2]) > 0.4 {
        player.hunger_tick_accum += dt * 0.05;
    }
    if player.hunger_tick_accum >= 4.0 {
        player.hunger_tick_accum = 0.0;
        if player.saturation > 0.0 {
            player.saturation = (player.saturation - 1.0).max(0.0);
        } else {
            player.hunger = (player.hunger - 1.0).max(0.0);
        }
    }

    player.regen_tick_accum += dt;
    if player.regen_tick_accum >= 3.5 {
        player.regen_tick_accum = 0.0;
        if player.hunger >= 18.0 && player.health < 20.0 {
            player.health = (player.health + 1.0).min(20.0);
            player.hunger = (player.hunger - 0.5).max(0.0);
        } else if player.hunger <= 0.0 {
            player.health = (player.health - 1.0).max(1.0);
        }
    }

    if player.body.eye_in_water {
        player.air = (player.air - dt).max(0.0);
        if player.air <= 0.0 {
            player.drown_tick_accum += dt;
            if player.drown_tick_accum >= 1.0 {
                player.drown_tick_accum = 0.0;
                player.health = (player.health - 2.0).max(0.0);
            }
        }
    } else {
        player.air = (player.air + dt * 4.0).min(10.0);
        player.drown_tick_accum = 0.0;
    }

    if player.health <= 0.0 {
        progress.last_death_pos = Some((player.body.pos, progress.dimension));
        let spawn = progress.respawn_pos.unwrap_or_else(|| {
            let y = world
                .data
                .get_chunk(0, 0)
                .map(|c| c.surface_solid_y(8, 8) + 2)
                .unwrap_or(90);
            [8.5, y as f32, 8.5]
        });
        player.body.pos = spawn;
        player.body.vel = [0.0; 3];
        player.health = 20.0;
        player.hunger = 20.0;
        player.air = 10.0;
        session.active_effects.clear();
        session.notify("¡Has caído! Reapareciendo en tu cama/punto inicial...");
    }
}

fn track_play_time(
    time: Res<Time>,
    session: Res<GameSession>,
    mut progress: ResMut<WorldProgress>,
) {
    if session.screen == AppScreen::Playing && session.ui_mode == UiMode::Playing {
        progress.play_time_secs += time.delta_secs_f64();
    }
}

fn tick_status_banner(time: Res<Time>, mut session: ResMut<GameSession>) {
    let dt = time.delta_secs();
    if let Some((_, ttl)) = &mut session.status_banner {
        *ttl -= dt;
        if *ttl <= 0.0 {
            session.status_banner = None;
        }
    }
    if let Some((_, ttl)) = &mut session.advancement_toast {
        *ttl -= dt;
        if *ttl <= 0.0 {
            session.advancement_toast = None;
        }
    }
}

pub fn save_world_now(
    config: &GameConfig,
    world: &mut WorldResource,
    player: &Player,
    clock: &WorldClock,
    session: &GameSession,
    progress: &WorldProgress,
) -> usize {
    let mut saved_chunks = 0;
    for col in world.data.chunks.values_mut() {
        if col.modified && save_chunk_dim(&config.world_dir, progress.dimension, col).is_ok() {
            col.modified = false;
            saved_chunks += 1;
        }
    }

    let furnaces = world
        .furnaces
        .iter()
        .map(|(&pos, state)| (pos, state.clone()))
        .collect();

    let meta = WorldMeta {
        world_name: config.world_name.clone(),
        seed: config.seed,
        ticks: clock.ticks,
        creative_mode: session.game_mode == GameMode::Creative,
        player_pos: player.body.pos,
        player_yaw: player.yaw,
        player_pitch: player.pitch,
        health: player.health,
        hunger: player.hunger,
        inventory: player.inventory.clone(),
        furnaces,
        dimension: progress.dimension,
        overworld_return_pos: progress.overworld_return_pos,
        stronghold_pos: progress.stronghold_pos,
        dragon_defeated: progress.dragon_defeated,
        end_crystals_alive: progress.end_crystals_alive.clone(),
        blocks_mined: progress.blocks_mined,
        mobs_defeated: progress.mobs_defeated,
        play_time_secs: progress.play_time_secs,
        visited_nether: progress.visited_nether,
        visited_end: progress.visited_end,
        chests: progress.chests.clone(),
        signs: progress.signs.clone(),
        respawn_pos: progress.respawn_pos,
        last_death_pos: progress.last_death_pos,
        xp_level: progress.xp_level,
        xp_points: progress.xp_points,
        unlocked_advancements: progress.unlocked_advancements.clone(),
        weather: session.weather,
        block_edit_log: progress.block_edit_log.clone(),
    };
    let _ = save_world_meta(&config.world_dir, &meta);
    saved_chunks
}

fn handle_saving(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut exit_reader: MessageReader<AppExit>,
    mut save_timer: ResMut<SaveTimer>,
    config: Res<GameConfig>,
    mut world: ResMut<WorldResource>,
    player_q: Query<&Player>,
    clock: Res<WorldClock>,
    mut session: ResMut<GameSession>,
    progress: Res<WorldProgress>,
) {
    let exiting = exit_reader.read().count() > 0;
    if session.screen != AppScreen::Playing {
        return;
    }
    let manual = keys.just_pressed(KeyCode::F6);
    let periodic = save_timer.0.tick(time.delta()).just_finished();

    if (manual || periodic || exiting)
        && let Ok(player) = player_q.single()
    {
        let count = save_world_now(&config, &mut world, player, &clock, &session, &progress);
        if manual {
            session.notify(format!("Mundo guardado ({count} chunks modificados)"));
        }
    }
}
