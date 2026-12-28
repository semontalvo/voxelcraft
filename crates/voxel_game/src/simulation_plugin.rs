use bevy::app::AppExit;
use bevy::prelude::*;
use voxel_core::block::BlockId;
use voxel_core::lighting::update_light_at;
use voxel_core::persistence::{WorldMeta, save_chunk, save_world_meta};
use voxel_core::simulation::tick_world_simulation;

use crate::atmosphere_plugin::WorldClock;
use crate::state::{GameConfig, GameMode, GameSession, Player};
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
            .add_systems(Update, (tick_status_banner, handle_saving));
    }
}

fn advance_world_clock(mut clock: ResMut<WorldClock>) {
    clock.advance_fixed();
}

fn step_world_ticks(mut world: ResMut<WorldResource>) {
    let WorldResource {
        data,
        pending_updates,
        ..
    } = &mut *world;
    tick_world_simulation(data, pending_updates, 64);
}

fn tick_furnaces(mut world: ResMut<WorldResource>) {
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
    world: Res<WorldResource>,
    mut player_q: Query<&mut Player>,
) {
    if session.game_mode != GameMode::Survival {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs();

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
        let y = world
            .data
            .get_chunk(0, 0)
            .map(|c| c.surface_solid_y(8, 8) + 2)
            .unwrap_or(90);
        player.body.pos = [8.5, y as f32, 8.5];
        player.body.vel = [0.0; 3];
        player.health = 20.0;
        player.hunger = 20.0;
        player.air = 10.0;
        session.notify("¡Te has ahogado! Reapareciendo en el spawn...");
    }
}

fn tick_status_banner(time: Res<Time>, mut session: ResMut<GameSession>) {
    if let Some((_, ttl)) = &mut session.status_banner {
        *ttl -= time.delta_secs();
        if *ttl <= 0.0 {
            session.status_banner = None;
        }
    }
}

pub fn save_world_now(
    config: &GameConfig,
    world: &mut WorldResource,
    player: &Player,
    clock: &WorldClock,
    session: &GameSession,
) -> usize {
    let mut saved_chunks = 0;
    for col in world.data.chunks.values_mut() {
        if col.modified && save_chunk(&config.world_dir, col).is_ok() {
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
) {
    let manual = keys.just_pressed(KeyCode::F6);
    let periodic = save_timer.0.tick(time.delta()).just_finished();
    let exiting = exit_reader.read().count() > 0;

    if (manual || periodic || exiting)
        && let Ok(player) = player_q.single()
    {
        let count = save_world_now(&config, &mut world, player, &clock, &session);
        if manual {
            session.notify(format!("Mundo guardado ({count} chunks modificados)"));
        }
    }
}
