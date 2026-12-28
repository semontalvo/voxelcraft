use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use voxel_core::block::BlockId;
use voxel_core::entities::{apply_mob_hit, ray_intersects_aabb, weapon_attack_damage};
use voxel_core::furnace::FurnaceState;
use voxel_core::inventory::{ItemId, ItemStack, calculate_break_time};
use voxel_core::lighting::update_light_at;
use voxel_core::persistence::load_world_meta;
use voxel_core::physics::{
    MoveInput, aabb_intersects_block, raycast_voxel, raycast_voxel_ex, step_player_physics,
};

use crate::atmosphere_plugin::WorldClock;
use crate::entities_plugin::{MobEntity, SpawnDropMessage};
use crate::state::{GameConfig, GameMode, GameSession, Player, PlayerCamera, UiMode};
use crate::world_plugin::WorldResource;

const MOUSE_SENSITIVITY: f32 = 0.0022;
const REACH_DISTANCE: f32 = 5.5;
const MELEE_REACH: f32 = 3.6;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player).add_systems(
            Update,
            (
                handle_ui_and_mode_keys,
                handle_cursor_lock,
                player_look,
                player_move_and_physics,
                handle_hotbar_selection,
                player_drop_item_key,
                player_raycast_and_actions,
                draw_block_outline,
            )
                .chain(),
        );
    }
}

fn spawn_player(
    mut commands: Commands,
    config: Res<GameConfig>,
    mut world: ResMut<WorldResource>,
    mut session: ResMut<GameSession>,
    mut clock: ResMut<WorldClock>,
) {
    let mut player = Player::default();
    if let Some(meta) = load_world_meta(&config.world_dir) {
        player.body.pos = meta.player_pos;
        player.yaw = meta.player_yaw;
        player.pitch = meta.player_pitch;
        player.health = meta.health;
        player.hunger = meta.hunger;
        player.inventory = meta.inventory;
        session.game_mode = if meta.creative_mode {
            GameMode::Creative
        } else {
            GameMode::Survival
        };
        clock.ticks = meta.ticks;
        for (pos, state) in meta.furnaces {
            world.furnaces.insert(pos, state);
        }
    } else if let Some(col) = world.data.get_chunk(0, 0) {
        let surface_y = col.surface_solid_y(8, 8);
        player.body.pos = [8.5, (surface_y + 2) as f32, 8.5];
    } else {
        player.body.pos = [8.5, 92.0, 8.5];
    }

    let eye = player.body.eye_pos();
    let far = (config.render_distance * 16) as f32;

    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: config.fov_deg.to_radians(),
            near: 0.08,
            far: (far + 96.0).max(256.0),
            ..default()
        }),
        DistanceFog {
            color: Color::srgb(0.49, 0.72, 0.98),
            falloff: FogFalloff::Linear {
                start: far * 0.52,
                end: far * 0.98,
            },
            ..default()
        },
        Transform::from_xyz(eye[0], eye[1], eye[2]).with_rotation(
            Quat::from_rotation_y(player.yaw) * Quat::from_rotation_x(player.pitch),
        ),
        PlayerCamera,
    ));

    commands.spawn(player);
}

fn set_cursor_locked(cursor_q: &mut Query<&mut CursorOptions, With<PrimaryWindow>>, lock: bool) {
    if let Ok(mut cursor) = cursor_q.single_mut() {
        cursor.visible = !lock;
        cursor.grab_mode = if lock {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        };
    }
}

fn handle_ui_and_mode_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    mut player_q: Query<&mut Player>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if keys.just_pressed(KeyCode::F3) {
        session.show_debug = !session.show_debug;
    }

    if keys.just_pressed(KeyCode::Escape) {
        match session.ui_mode {
            UiMode::Playing => {
                session.ui_mode = UiMode::Paused;
                session.cursor_locked = false;
                set_cursor_locked(&mut cursor_q, false);
            }
            UiMode::Paused | UiMode::Inventory | UiMode::CraftingTable | UiMode::Furnace(_) => {
                session.ui_mode = UiMode::Playing;
                session.cursor_locked = true;
                set_cursor_locked(&mut cursor_q, true);
            }
        }
    }

    if keys.just_pressed(KeyCode::KeyE) {
        match session.ui_mode {
            UiMode::Playing => {
                session.ui_mode = UiMode::Inventory;
                session.cursor_locked = false;
                if let Ok(mut p) = player_q.single_mut() {
                    p.inventory.craft_size = 2;
                }
                set_cursor_locked(&mut cursor_q, false);
            }
            UiMode::Inventory | UiMode::CraftingTable | UiMode::Furnace(_) => {
                session.ui_mode = UiMode::Playing;
                session.cursor_locked = true;
                set_cursor_locked(&mut cursor_q, true);
            }
            UiMode::Paused => {}
        }
    }

    if keys.just_pressed(KeyCode::KeyG)
        && let Ok(mut p) = player_q.single_mut()
    {
        match session.game_mode {
            GameMode::Survival => {
                session.game_mode = GameMode::Creative;
                p.inventory.populate_creative_hotbar();
                session.notify("Modo Creativo activado (F para volar)");
            }
            GameMode::Creative => {
                session.game_mode = GameMode::Survival;
                p.body.flying = false;
                session.notify("Modo Supervivencia activado");
            }
        }
    }

    if keys.just_pressed(KeyCode::KeyF)
        && session.game_mode == GameMode::Creative
        && let Ok(mut p) = player_q.single_mut()
    {
        p.body.flying = !p.body.flying;
        p.body.vel[1] = 0.0;
        session.notify(if p.body.flying {
            "Vuelo activado"
        } else {
            "Vuelo desactivado"
        });
    }
}

fn handle_cursor_lock(
    mouse: Res<ButtonInput<MouseButton>>,
    mut session: ResMut<GameSession>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if session.ui_mode == UiMode::Playing && !session.cursor_locked && mouse.just_pressed(MouseButton::Left) {
        session.cursor_locked = true;
        set_cursor_locked(&mut cursor_q, true);
    }
}

fn player_look(
    motion: Res<AccumulatedMouseMotion>,
    session: Res<GameSession>,
    mut player_q: Query<&mut Player>,
) {
    if session.ui_mode != UiMode::Playing || !session.cursor_locked {
        return;
    }
    if motion.delta == Vec2::ZERO {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    player.yaw -= motion.delta.x * MOUSE_SENSITIVITY;
    player.pitch = (player.pitch - motion.delta.y * MOUSE_SENSITIVITY).clamp(-1.54, 1.54);
}

fn player_move_and_physics(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    world: Res<WorldResource>,
    mut player_q: Query<&mut Player>,
    mut cam_q: Query<&mut Transform, With<PlayerCamera>>,
) {
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs();

    if session.ui_mode == UiMode::Playing {
        if session.game_mode == GameMode::Creative && keys.just_pressed(KeyCode::Space) {
            let now = time.elapsed_secs_f64();
            if now - player.last_space_time < 0.30 {
                player.body.flying = !player.body.flying;
                player.body.vel[1] = 0.0;
            }
            player.last_space_time = now;
        }

        let mut fwd = 0.0f32;
        let mut right = 0.0f32;
        if keys.pressed(KeyCode::KeyW) {
            fwd += 1.0;
        }
        if keys.pressed(KeyCode::KeyS) {
            fwd -= 1.0;
        }
        if keys.pressed(KeyCode::KeyD) {
            right += 1.0;
        }
        if keys.pressed(KeyCode::KeyA) {
            right -= 1.0;
        }

        let sin_y = player.yaw.sin();
        let cos_y = player.yaw.cos();
        let wish_x = -sin_y * fwd + cos_y * right;
        let wish_z = -cos_y * fwd - sin_y * right;

        let input = MoveInput {
            wish_x,
            wish_z,
            jump: keys.pressed(KeyCode::Space),
            sneak: keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight),
            sprint: keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight),
        };

        let fall_dmg = step_player_physics(&mut player.body, input, &world.data, dt);
        if fall_dmg > 0.0 && session.game_mode == GameMode::Survival {
            player.health = (player.health - fall_dmg).max(0.0);
            if player.health <= 0.0 {
                respawn_player(&mut player, &world);
                session.notify("¡Has muerto por caída! Reapareciendo...");
            }
        }
    }

    let eye = player.body.eye_pos();
    if let Ok(mut tf) = cam_q.single_mut() {
        tf.translation = Vec3::new(eye[0], eye[1], eye[2]);
        tf.rotation = Quat::from_rotation_y(player.yaw) * Quat::from_rotation_x(player.pitch);
    }
}

fn respawn_player(player: &mut Player, world: &WorldResource) {
    let y = world
        .data
        .get_chunk(0, 0)
        .map(|c| c.surface_solid_y(8, 8) + 2)
        .unwrap_or(90);
    player.body.pos = [8.5, y as f32, 8.5];
    player.body.vel = [0.0; 3];
    player.body.fall_distance = 0.0;
    player.health = 20.0;
    player.hunger = 20.0;
    player.air = 10.0;
}

fn handle_hotbar_selection(
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    session: Res<GameSession>,
    mut player_q: Query<&mut Player>,
) {
    if session.ui_mode != UiMode::Playing {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };

    let num_keys = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    for (idx, code) in num_keys.into_iter().enumerate() {
        if keys.just_pressed(code) {
            player.inventory.selected_hotbar = idx;
        }
    }

    if scroll.delta.y.abs() > 0.01 {
        let dir: isize = if scroll.delta.y > 0.0 { -1 } else { 1 };
        let next = (player.inventory.selected_hotbar as isize + dir).rem_euclid(9) as usize;
        player.inventory.selected_hotbar = next;
    }
}

/// `Q` suelta 1 unidad del ítem seleccionado como drop físico al frente.
fn player_drop_item_key(
    keys: Res<ButtonInput<KeyCode>>,
    session: Res<GameSession>,
    mut player_q: Query<&mut Player>,
    mut drop_writer: MessageWriter<SpawnDropMessage>,
) {
    if session.ui_mode != UiMode::Playing || !keys.just_pressed(KeyCode::KeyQ) {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let Some(stack) = player.inventory.selected_stack() else {
        return;
    };
    let drop_stack = ItemStack {
        item: stack.item,
        count: 1,
        durability: stack.durability,
    };
    player.inventory.consume_selected(1);

    let rot = Quat::from_rotation_y(player.yaw) * Quat::from_rotation_x(player.pitch);
    let forward = rot * -Vec3::Z;
    let eye = player.body.eye_pos();
    drop_writer.write(SpawnDropMessage {
        pos: [eye[0] + forward.x * 0.7, eye[1] - 0.15, eye[2] + forward.z * 0.7],
        vel: [forward.x * 5.2, forward.y * 3.0 + 2.0, forward.z * 5.2],
        stack: drop_stack,
    });
}

fn player_raycast_and_actions(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut session: ResMut<GameSession>,
    mut world: ResMut<WorldResource>,
    mut player_q: Query<&mut Player>,
    mut mobs_q: Query<(Entity, &mut MobEntity)>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
    mut commands: Commands,
    mut drop_writer: MessageWriter<SpawnDropMessage>,
) {
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    player.action_cooldown = (player.action_cooldown - dt).max(0.0);

    if session.ui_mode != UiMode::Playing || !session.cursor_locked {
        player.target_block = None;
        player.target_normal = None;
        player.breaking_block = None;
        player.break_progress = 0.0;
        return;
    }

    let eye = player.body.eye_pos();
    let rot = Quat::from_rotation_y(player.yaw) * Quat::from_rotation_x(player.pitch);
    let forward = rot * -Vec3::Z;
    let dir = [forward.x, forward.y, forward.z];
    let hit = raycast_voxel(&world.data, eye, dir, REACH_DISTANCE);

    player.target_block = hit.map(|h| h.block);
    player.target_normal = hit.map(|h| h.normal);

    let creative = session.game_mode == GameMode::Creative;
    let held = player.inventory.selected_item();

    // --- 1. Combate cuerpo a cuerpo al hacer clic izquierdo sobre un mob ---
    if mouse.just_pressed(MouseButton::Left) {
        let mut closest: Option<(Entity, f32)> = None;
        for (ent, mob) in &mobs_q {
            if mob.0.dead {
                continue;
            }
            let (min, max) = mob.0.aabb();
            if let Some(t) = ray_intersects_aabb(eye, dir, MELEE_REACH, min, max)
                && closest.is_none_or(|(_, best)| t < best)
            {
                closest = Some((ent, t));
            }
        }
        if let Some((mob_ent, _)) = closest
            && let Ok((_, mut mob)) = mobs_q.get_mut(mob_ent)
        {
            let dmg = weapon_attack_damage(held);
            let died = apply_mob_hit(&mut mob.0, dmg, dir);
            if !creative {
                player.inventory.damage_selected_tool();
                player.hunger_tick_accum += 0.2;
            }
            if died {
                let seed = (time.elapsed_secs_f64() * 10_000.0) as u64;
                for stack in mob.0.kind.drop_table(seed) {
                    drop_writer.write(SpawnDropMessage {
                        pos: [mob.0.pos[0], mob.0.pos[1] + 0.5, mob.0.pos[2]],
                        vel: [dir[0] * 1.4, 3.2, dir[2] * 1.4],
                        stack,
                    });
                }
                commands.entity(mob_ent).despawn();
                session.notify(format!("¡{} derrotado!", mob.0.kind.name()));
            }
            player.action_cooldown = 0.25;
            return;
        }
    }

    // --- 2. Botón izquierdo: minar / romper bloques ---
    if mouse.pressed(MouseButton::Left)
        && let Some(h) = hit
    {
        let target = h.block;
        let block = world.data.get_block(target[0], target[1], target[2]);

        if let Some(break_time) = calculate_break_time(block, held, creative) {
            if player.breaking_block != Some(target) {
                player.breaking_block = Some(target);
                player.break_progress = 0.0;
            }
            player.break_progress += dt / break_time;
            if player.break_progress >= 1.0 && player.action_cooldown <= 0.0 {
                let old = world.data.set_block(target[0], target[1], target[2], BlockId::AIR);
                update_light_at(&mut world.data, target[0], target[1], target[2], old, BlockId::AIR);
                world.pending_updates.push_with_neighbors(target);

                // Si era un horno, suelta todo su contenido como drops físicos.
                if (old == BlockId::FURNACE || old == BlockId::FURNACE_LIT)
                    && let Some(mut fstate) = world.furnaces.remove(&target)
                {
                    for stack in fstate.drain_all() {
                        drop_writer.write(SpawnDropMessage {
                            pos: [target[0] as f32 + 0.5, target[1] as f32 + 0.5, target[2] as f32 + 0.5],
                            vel: [0.0, 2.8, 0.0],
                            stack,
                        });
                    }
                }

                if !creative {
                    if let Some((drop_item, drop_count)) = ItemId::drop_for_block(old, held) {
                        drop_writer.write(SpawnDropMessage {
                            pos: [target[0] as f32 + 0.5, target[1] as f32 + 0.45, target[2] as f32 + 0.5],
                            vel: [0.0, 2.6, 0.0],
                            stack: ItemStack::new(drop_item, drop_count),
                        });
                    }
                    player.inventory.damage_selected_tool();
                    player.hunger_tick_accum += 0.25;
                }
                player.breaking_block = None;
                player.break_progress = 0.0;
                player.action_cooldown = if creative { 0.14 } else { 0.06 };
            }
        } else {
            player.breaking_block = None;
            player.break_progress = 0.0;
        }
    } else {
        player.breaking_block = None;
        player.break_progress = 0.0;
    }

    // --- 3. Botón derecho: mesa / horno / cubos / comer / colocar bloque ---
    if mouse.just_pressed(MouseButton::Right) {
        if let Some(h) = hit {
            let targeted = world.data.get_block(h.block[0], h.block[1], h.block[2]);
            if targeted == BlockId::CRAFTING_TABLE {
                session.ui_mode = UiMode::CraftingTable;
                session.cursor_locked = false;
                player.inventory.craft_size = 3;
                set_cursor_locked(&mut cursor_q, false);
                return;
            }
            if targeted == BlockId::FURNACE || targeted == BlockId::FURNACE_LIT {
                world.furnaces.entry(h.block).or_insert_with(FurnaceState::default);
                session.ui_mode = UiMode::Furnace(h.block);
                session.cursor_locked = false;
                set_cursor_locked(&mut cursor_q, false);
                return;
            }
        }

        if let Some(held_id) = held {
            // Cubo vacío: recoge agua o lava fuente.
            if held_id == ItemId::BUCKET {
                if let Some(fh) = raycast_voxel_ex(&world.data, eye, dir, REACH_DISTANCE, true) {
                    let fb = world.data.get_block(fh.block[0], fh.block[1], fh.block[2]);
                    let level = world.data.get_fluid_level(fh.block[0], fh.block[1], fh.block[2]);
                    if (fb == BlockId::WATER || fb == BlockId::LAVA) && level == 7 {
                        let filled = if fb == BlockId::WATER {
                            ItemId::WATER_BUCKET
                        } else {
                            ItemId::LAVA_BUCKET
                        };
                        world.data.set_block(fh.block[0], fh.block[1], fh.block[2], BlockId::AIR);
                        update_light_at(&mut world.data, fh.block[0], fh.block[1], fh.block[2], fb, BlockId::AIR);
                        world.pending_updates.push_with_neighbors(fh.block);
                        player.inventory.consume_selected(1);
                        player.inventory.add_item(filled, 1);
                        session.notify(format!("Recogido {}", filled.def().name));
                    }
                }
                return;
            }

            // Cubo con agua / lava: vierte fuente y devuelve cubo vacío.
            if held_id == ItemId::WATER_BUCKET || held_id == ItemId::LAVA_BUCKET {
                if let Some(h) = hit {
                    let target = h.place_pos();
                    let existing = world.data.get_block(target[0], target[1], target[2]);
                    if existing.def().is_replaceable {
                        let fluid = if held_id == ItemId::WATER_BUCKET {
                            BlockId::WATER
                        } else {
                            BlockId::LAVA
                        };
                        let old = world.data.set_block(target[0], target[1], target[2], fluid);
                        world.data.set_fluid_level(target[0], target[1], target[2], 7);
                        update_light_at(&mut world.data, target[0], target[1], target[2], old, fluid);
                        if fluid == BlockId::LAVA {
                            world.pending_updates.push_lava(target);
                        }
                        world.pending_updates.push_with_neighbors(target);
                        if !creative {
                            let slot = player.inventory.selected_hotbar;
                            player.inventory.slots[slot] = Some(ItemStack::new(ItemId::BUCKET, 1));
                        }
                    }
                }
                return;
            }

            // Comida
            let def = held_id.def();
            if let Some((food, sat)) = def.food_restore
                && player.hunger < 20.0
            {
                player.hunger = (player.hunger + food as f32).min(20.0);
                player.saturation = (player.saturation + sat).min(player.hunger);
                player.inventory.consume_selected(1);
                session.notify(format!("Has comido {}", def.name));
                return;
            }

            // Colocar bloque
            if let Some(place_block) = def.place_block
                && let Some(h) = hit
            {
                let target = h.place_pos();
                let existing = world.data.get_block(target[0], target[1], target[2]);
                let intersects_player =
                    place_block.def().is_solid && aabb_intersects_block(player.body.pos, target);
                if existing.def().is_replaceable && !intersects_player {
                    let old = world
                        .data
                        .set_block(target[0], target[1], target[2], place_block);
                    update_light_at(
                        &mut world.data,
                        target[0],
                        target[1],
                        target[2],
                        old,
                        place_block,
                    );
                    if place_block == BlockId::FURNACE {
                        world.furnaces.entry(target).or_insert_with(FurnaceState::default);
                    }
                    world.pending_updates.push_with_neighbors(target);
                    if !creative {
                        player.inventory.consume_selected(1);
                    }
                }
            }
        }
    }
}

fn draw_block_outline(player_q: Query<&Player>, mut gizmos: Gizmos) {
    let Ok(player) = player_q.single() else {
        return;
    };
    let Some(pos) = player.target_block else {
        return;
    };
    let center = Vec3::new(pos[0] as f32 + 0.5, pos[1] as f32 + 0.5, pos[2] as f32 + 0.5);
    gizmos.cube(
        Transform::from_translation(center).with_scale(Vec3::splat(1.006)),
        Color::srgba(0.05, 0.05, 0.05, 0.85),
    );
}
