use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use voxel_core::DimensionId;
use voxel_core::block::BlockId;
use voxel_core::entities::{
    ProjectileKind, apply_mob_hit, ray_intersects_aabb, weapon_attack_damage,
};
use voxel_core::furnace::FurnaceState;
use voxel_core::inventory::{ItemId, ItemStack, calculate_break_time};
use voxel_core::lighting::update_light_at;
use voxel_core::mob_skins::{SkinKind, SkinRegion};
use voxel_core::persistence::save_user_settings;
use voxel_core::physics::{
    MoveInput, aabb_intersects_block, raycast_voxel, raycast_voxel_ex, step_player_physics,
};
use voxel_core::portal::{try_activate_end_portal, try_ignite_nether_portal};

use crate::atlas_plugin::VoxelMaterials;
use crate::entities_plugin::{
    EndCrystalEntity, MobEntity, SpawnDropMessage, SpawnProjectileMessage, VoidDragonEntity,
};
use crate::mesh_helpers::{build_block_mini_mesh, build_item_quad_mesh, build_uv_box_mesh};
use crate::state::{
    AppScreen, CameraPerspective, GameConfig, GameMode, GameSession, InventoryUiState, Player,
    PlayerCamera, SwitchDimensionMessage, UiMode, WorldProgress,
};
use crate::window_plugin::AppSettings;
use crate::world_plugin::WorldResource;

const REACH_DISTANCE: f32 = 5.5;
const MELEE_REACH: f32 = 4.2;

#[derive(Component)]
pub struct PlayerAvatar;

#[derive(Component)]
struct AvatarLimb {
    sign: f32,
    is_right_arm: bool,
}

#[derive(Component)]
struct ViewmodelArm;

#[derive(Component)]
struct ViewmodelHeldItem {
    current_item: Option<ItemId>,
}

#[derive(Resource)]
struct HeldItemAssets {
    quad_mat: Handle<StandardMaterial>,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player_and_avatar).add_systems(
            Update,
            (
                handle_ui_and_mode_keys,
                handle_cursor_lock,
                player_look,
                player_move_and_physics,
                handle_portals_and_hazards,
                handle_hotbar_selection,
                player_drop_item_key,
                player_raycast_and_actions,
                update_avatar_and_viewmodel,
                draw_block_outline,
            )
                .chain(),
        );
    }
}

fn spawn_player_and_avatar(
    mut commands: Commands,
    config: Res<GameConfig>,
    world: Res<WorldResource>,
    voxel_mats: Res<VoxelMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut player = Player::default();
    if let Some(col) = world.data.get_chunk(0, 0) {
        let surface_y = col.surface_solid_y(8, 8);
        player.body.pos = [8.5, (surface_y + 2) as f32, 8.5];
    } else {
        player.body.pos = [8.5, 92.0, 8.5];
    }

    let eye = player.body.eye_pos();
    let far = (config.render_distance * 16) as f32;
    let skin_mat = voxel_mats.skin_mats[&SkinKind::Player].clone();
    let quad_mat = materials.add(StandardMaterial {
        base_color_texture: Some(voxel_mats.item_atlas_image.clone()),
        alpha_mode: AlphaMode::Mask(0.5),
        double_sided: true,
        cull_mode: None,
        perceptual_roughness: 0.72,
        ..default()
    });
    commands.insert_resource(HeldItemAssets {
        quad_mat: quad_mat.clone(),
    });

    // Cámara principal con Viewmodel de 1ª persona (brazo + ítem en mano)
    commands
        .spawn((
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
        ))
        .with_children(|cam| {
            cam.spawn((
                Mesh3d(meshes.add(build_uv_box_mesh(
                    Vec3::new(0.18, 0.52, 0.18),
                    SkinRegion::Limb,
                    SkinRegion::Limb,
                    SkinRegion::Limb,
                ))),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_xyz(0.42, -0.34, -0.58).with_rotation(Quat::from_euler(
                    EulerRot::XYZ,
                    -0.38,
                    -0.35,
                    0.22,
                )),
                ViewmodelArm,
            ));
            cam.spawn((
                Mesh3d(meshes.add(build_block_mini_mesh(BlockId::GRASS_BLOCK, 0.28))),
                MeshMaterial3d(voxel_mats.drop_block_mat.clone()),
                Transform::from_xyz(0.42, -0.26, -0.62)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.15, -0.58, 0.0)),
                Visibility::Hidden,
                ViewmodelHeldItem { current_item: None },
            ));
        });

    // Personaje voxel 3D articulado (visible en 3ª persona con F5)
    commands
        .spawn((
            Transform::from_xyz(player.body.pos[0], player.body.pos[1], player.body.pos[2]),
            Visibility::Hidden,
            PlayerAvatar,
        ))
        .with_children(|p| {
            // Cabeza
            p.spawn((
                Mesh3d(meshes.add(build_uv_box_mesh(
                    Vec3::splat(0.46),
                    SkinRegion::HeadFront,
                    SkinRegion::HeadSide,
                    SkinRegion::HeadSide,
                ))),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_xyz(0.0, 1.56, 0.0),
            ));
            // Torso
            p.spawn((
                Mesh3d(meshes.add(build_uv_box_mesh(
                    Vec3::new(0.46, 0.66, 0.24),
                    SkinRegion::Body,
                    SkinRegion::Body,
                    SkinRegion::Body,
                ))),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_xyz(0.0, 1.00, 0.0),
            ));
            // Brazos
            for (x, s, is_r) in [(-0.34, -1.0, false), (0.34, 1.0, true)] {
                p.spawn((
                    Mesh3d(meshes.add(build_uv_box_mesh(
                        Vec3::new(0.20, 0.64, 0.20),
                        SkinRegion::Limb,
                        SkinRegion::Limb,
                        SkinRegion::Limb,
                    ))),
                    MeshMaterial3d(skin_mat.clone()),
                    Transform::from_xyz(x, 1.00, 0.0),
                    AvatarLimb {
                        sign: s,
                        is_right_arm: is_r,
                    },
                ));
            }
            // Piernas
            for (x, s) in [(-0.12, 1.0), (0.12, -1.0)] {
                p.spawn((
                    Mesh3d(meshes.add(build_uv_box_mesh(
                        Vec3::new(0.22, 0.68, 0.22),
                        SkinRegion::Limb,
                        SkinRegion::Limb,
                        SkinRegion::Limb,
                    ))),
                    MeshMaterial3d(skin_mat.clone()),
                    Transform::from_xyz(x, 0.34, 0.0),
                    AvatarLimb {
                        sign: s,
                        is_right_arm: false,
                    },
                ));
            }
        });

    commands.spawn(player);
}

pub fn set_cursor_locked(
    cursor_q: &mut Query<&mut CursorOptions, With<PrimaryWindow>>,
    lock: bool,
) {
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
    config: Res<GameConfig>,
    mut settings: ResMut<AppSettings>,
    mut session: ResMut<GameSession>,
    mut inv_ui: ResMut<InventoryUiState>,
    mut player_q: Query<&mut Player>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if session.screen != AppScreen::Playing {
        return;
    }

    if keys.just_pressed(KeyCode::F3) {
        session.show_debug = !session.show_debug;
    }

    if keys.just_pressed(KeyCode::F5) {
        session.perspective = session.perspective.next();
        settings.0.camera_mode = match session.perspective {
            CameraPerspective::FirstPerson => 0,
            CameraPerspective::ThirdPersonBack => 1,
            CameraPerspective::ThirdPersonFront => 2,
        };
        let _ = save_user_settings(&config.data_root, &settings.0);
        let label = session.perspective.name();
        session.notify(format!("Cámara: {label}"));
    }

    if keys.just_pressed(KeyCode::Escape) {
        match session.ui_mode {
            UiMode::Playing => {
                session.ui_mode = UiMode::Paused;
                session.cursor_locked = false;
                set_cursor_locked(&mut cursor_q, false);
            }
            UiMode::Paused | UiMode::Inventory | UiMode::CraftingTable | UiMode::Furnace(_) => {
                if let Ok(mut p) = player_q.single_mut() {
                    return_cursor_and_grid_to_inv(&mut p.inventory, &mut inv_ui);
                }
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
                inv_ui.creative_tab = session.game_mode == GameMode::Creative;
                set_cursor_locked(&mut cursor_q, false);
            }
            UiMode::Inventory | UiMode::CraftingTable | UiMode::Furnace(_) => {
                if let Ok(mut p) = player_q.single_mut() {
                    return_cursor_and_grid_to_inv(&mut p.inventory, &mut inv_ui);
                }
                session.ui_mode = UiMode::Playing;
                session.cursor_locked = true;
                set_cursor_locked(&mut cursor_q, true);
            }
            UiMode::Paused => {}
        }
    }

    if keys.just_pressed(KeyCode::KeyG)
        && session.ui_mode == UiMode::Playing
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
        && session.ui_mode == UiMode::Playing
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

pub fn return_cursor_and_grid_to_inv(
    inv: &mut voxel_core::inventory::Inventory,
    inv_ui: &mut InventoryUiState,
) {
    if let Some(st) = inv_ui.cursor_stack.take() {
        inv.add_item(st.item, st.count);
    }
    for i in 0..inv.craft_grid.len() {
        if let Some(st) = inv.craft_grid[i].take() {
            inv.add_item(st.item, st.count);
        }
    }
    inv_ui.hovered_item = None;
    inv_ui.hovered_label = None;
}

fn handle_cursor_lock(
    mouse: Res<ButtonInput<MouseButton>>,
    mut session: ResMut<GameSession>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if session.screen == AppScreen::Playing
        && session.ui_mode == UiMode::Playing
        && !session.cursor_locked
        && mouse.just_pressed(MouseButton::Left)
    {
        session.cursor_locked = true;
        set_cursor_locked(&mut cursor_q, true);
    }
}

fn player_look(
    motion: Res<AccumulatedMouseMotion>,
    config: Res<GameConfig>,
    session: Res<GameSession>,
    mut player_q: Query<&mut Player>,
) {
    if session.screen != AppScreen::Playing
        || session.ui_mode != UiMode::Playing
        || !session.cursor_locked
    {
        return;
    }
    if motion.delta == Vec2::ZERO {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    player.yaw -= motion.delta.x * config.mouse_sensitivity;
    player.pitch = (player.pitch - motion.delta.y * config.mouse_sensitivity).clamp(-1.54, 1.54);
}

fn player_move_and_physics(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    config: Res<GameConfig>,
    mut session: ResMut<GameSession>,
    world: Res<WorldResource>,
    mut player_q: Query<&mut Player>,
    mut cam_q: Query<(&mut Transform, &mut Projection), With<PlayerCamera>>,
) {
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();

    // Panorama aéreo en vivo para Menú Principal / Selector / Ajustes desde menú
    let in_menu_panorama = matches!(
        session.screen,
        AppScreen::MainMenu
            | AppScreen::WorldSelect
            | AppScreen::Settings {
                return_to_menu: true
            }
            | AppScreen::Ending
    );
    if in_menu_panorama {
        if let Ok((mut tf, mut proj)) = cam_q.single_mut() {
            let angle = elapsed * 0.14;
            let base_y = world
                .data
                .get_chunk(0, 0)
                .map(|c| c.surface_solid_y(8, 8) as f32 + 18.0)
                .unwrap_or(96.0);
            let pos = Vec3::new(8.5 + angle.cos() * 24.0, base_y, 8.5 + angle.sin() * 24.0);
            tf.translation = pos;
            tf.look_at(Vec3::new(8.5, base_y - 10.0, 8.5), Vec3::Y);
            if let Projection::Perspective(p) = &mut *proj {
                p.fov = config.fov_deg.to_radians();
            }
        }
        return;
    }

    let Ok(mut player) = player_q.single_mut() else {
        return;
    };

    if session.screen == AppScreen::Playing && session.ui_mode == UiMode::Playing {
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

        // Arena de almas ralentiza el movimiento al 55%
        let under = world.data.get_block(
            player.body.pos[0].floor() as i32,
            (player.body.pos[1] - 0.15).floor() as i32,
            player.body.pos[2].floor() as i32,
        );
        let slow = if under == BlockId::SOUL_SAND { 0.55 } else { 1.0 };

        let sin_y = player.yaw.sin();
        let cos_y = player.yaw.cos();
        let wish_x = (-sin_y * fwd + cos_y * right) * slow;
        let wish_z = (-cos_y * fwd - sin_y * right) * slow;

        let input = MoveInput {
            wish_x,
            wish_z,
            jump: keys.pressed(KeyCode::Space),
            sneak: keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight),
            sprint: keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight),
        };

        let fall_dmg = step_player_physics(&mut player.body, input, &world.data, dt);
        let h_speed = player.body.vel[0].hypot(player.body.vel[2]);
        if player.body.on_ground && h_speed > 0.3 {
            player.walk_anim += dt * h_speed * 2.1;
        }
        if fall_dmg > 0.0 && session.game_mode == GameMode::Survival {
            player.health = (player.health - fall_dmg).max(0.0);
            if player.health <= 0.0 {
                respawn_player(&mut player, &world);
                session.notify("¡Has muerto por caída! Reapareciendo...");
            }
        }
    }

    let eye = Vec3::from_array(player.body.eye_pos());
    let look_rot = Quat::from_rotation_y(player.yaw) * Quat::from_rotation_x(player.pitch);
    let forward = look_rot * -Vec3::Z;

    if let Ok((mut tf, mut proj)) = cam_q.single_mut() {
        if let Projection::Perspective(p) = &mut *proj {
            p.fov = config.fov_deg.to_radians();
        }
        match session.perspective {
            CameraPerspective::FirstPerson => {
                tf.translation = eye;
                tf.rotation = look_rot;
            }
            CameraPerspective::ThirdPersonBack => {
                let dir = -forward;
                let max_d = 3.8;
                let dist = raycast_voxel(
                    &world.data,
                    eye.to_array(),
                    dir.to_array(),
                    max_d,
                )
                .map(|h| (h.distance() - 0.3).max(0.5))
                .unwrap_or(max_d);
                tf.translation = eye + dir * dist;
                tf.look_at(eye + forward * 1.5, Vec3::Y);
            }
            CameraPerspective::ThirdPersonFront => {
                let dir = forward;
                let max_d = 3.6;
                let dist = raycast_voxel(
                    &world.data,
                    eye.to_array(),
                    dir.to_array(),
                    max_d,
                )
                .map(|h| (h.distance() - 0.3).max(0.5))
                .unwrap_or(max_d);
                tf.translation = eye + dir * dist;
                tf.look_at(eye - Vec3::Y * 0.15, Vec3::Y);
            }
        }
    }
}

fn handle_portals_and_hazards(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    world: Res<WorldResource>,
    mut session: ResMut<GameSession>,
    progress: Res<WorldProgress>,
    mut player_q: Query<&mut Player>,
    mut dim_writer: MessageWriter<SwitchDimensionMessage>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if session.screen != AppScreen::Playing || session.ui_mode != UiMode::Playing {
        return;
    }
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let px = player.body.pos[0].floor() as i32;
    let py = (player.body.pos[1] + 0.5).floor() as i32;
    let pz = player.body.pos[2].floor() as i32;
    let inside = world.data.get_block(px, py, pz);
    let under = world
        .data
        .get_block(px, (player.body.pos[1] - 0.15).floor() as i32, pz);

    // Daño leve por bloque de magma (evitable agachándose)
    let sneaking = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if under == BlockId::MAGMA_BLOCK && !sneaking && session.game_mode == GameMode::Survival {
        player.magma_tick_accum += dt;
        if player.magma_tick_accum >= 0.65 {
            player.magma_tick_accum = 0.0;
            player.health = (player.health - 1.0).max(0.0);
        }
    } else {
        player.magma_tick_accum = 0.0;
    }

    // Portales
    if inside == BlockId::NETHER_PORTAL {
        session.portal_timer += dt;
        if session.portal_timer >= 1.2 {
            session.portal_timer = 0.0;
            let target = if progress.dimension == DimensionId::Nether {
                DimensionId::Overworld
            } else {
                DimensionId::Nether
            };
            dim_writer.write(SwitchDimensionMessage { target });
        }
    } else if inside == BlockId::END_PORTAL
        || under == BlockId::END_PORTAL
    {
        if progress.dimension == DimensionId::End && progress.dragon_defeated {
            session.screen = AppScreen::Ending;
            session.ui_mode = UiMode::Playing;
            session.cursor_locked = false;
            set_cursor_locked(&mut cursor_q, false);
        } else if progress.dimension != DimensionId::End {
            dim_writer.write(SwitchDimensionMessage {
                target: DimensionId::End,
            });
        }
    } else {
        session.portal_timer = 0.0;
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
    if session.screen != AppScreen::Playing || session.ui_mode != UiMode::Playing {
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
    if session.screen != AppScreen::Playing
        || session.ui_mode != UiMode::Playing
        || !keys.just_pressed(KeyCode::KeyQ)
    {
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
        pos: [
            eye[0] + forward.x * 0.7,
            eye[1] - 0.15,
            eye[2] + forward.z * 0.7,
        ],
        vel: [forward.x * 5.2, forward.y * 3.0 + 2.0, forward.z * 5.2],
        stack: drop_stack,
    });
}

fn player_raycast_and_actions(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut session: ResMut<GameSession>,
    mut progress: ResMut<WorldProgress>,
    mut world: ResMut<WorldResource>,
    mut player_q: Query<&mut Player>,
    mut mobs_q: Query<(Entity, &mut MobEntity)>,
    mut crystals_q: Query<&mut EndCrystalEntity>,
    mut dragons_q: Query<&mut VoidDragonEntity>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
    mut commands: Commands,
    mut drop_writer: MessageWriter<SpawnDropMessage>,
    mut proj_writer: MessageWriter<SpawnProjectileMessage>,
) {
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    player.action_cooldown = (player.action_cooldown - dt).max(0.0);
    player.swing_timer = (player.swing_timer - dt).max(0.0);

    if session.screen != AppScreen::Playing
        || session.ui_mode != UiMode::Playing
        || !session.cursor_locked
    {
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

    // --- 1. Combate cuerpo a cuerpo (Cristales, Dragón del Vacío y Mobs) ---
    if mouse.just_pressed(MouseButton::Left) {
        player.swing_timer = 0.24;

        // 1a. Cristales del Vacío
        for mut c in &mut crystals_q {
            if !c.sim.alive {
                continue;
            }
            let (min, max) = c.sim.aabb();
            if ray_intersects_aabb(eye, dir, MELEE_REACH + 1.0, min, max).is_some() {
                c.sim.alive = false;
                progress.end_crystals_alive.retain(|&p| {
                    (p[0] as f32 + 0.5 - c.sim.pos[0]).abs() > 0.5
                        || (p[2] as f32 + 0.5 - c.sim.pos[2]).abs() > 0.5
                });
                for mut d in &mut dragons_q {
                    if d.0.linked_crystal == Some(c.index) {
                        d.0.apply_hit(15.0);
                    }
                }
                session.notify("¡Cristal del Vacío destruido!");
                player.action_cooldown = 0.25;
                return;
            }
        }

        // 1b. Dragón del Vacío
        for mut d in &mut dragons_q {
            let (min, max) = d.0.aabb();
            if ray_intersects_aabb(eye, dir, MELEE_REACH + 1.5, min, max).is_some() {
                let dmg = weapon_attack_damage(held) + 2.0;
                d.0.apply_hit(dmg);
                if !creative {
                    player.inventory.damage_selected_tool();
                }
                player.action_cooldown = 0.25;
                return;
            }
        }

        // 1c. Mobs estándar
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
                progress.mobs_defeated += 1;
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
        player.swing_timer = 0.22;
        let target = h.block;
        let block = world.data.get_block(target[0], target[1], target[2]);

        if let Some(break_time) = calculate_break_time(block, held, creative) {
            if player.breaking_block != Some(target) {
                player.breaking_block = Some(target);
                player.break_progress = 0.0;
            }
            player.break_progress += dt / break_time;
            if player.break_progress >= 1.0 && player.action_cooldown <= 0.0 {
                let old = world
                    .data
                    .set_block(target[0], target[1], target[2], BlockId::AIR);
                update_light_at(
                    &mut world.data,
                    target[0],
                    target[1],
                    target[2],
                    old,
                    BlockId::AIR,
                );
                world.pending_updates.push_with_neighbors(target);
                progress.blocks_mined += 1;

                if (old == BlockId::FURNACE || old == BlockId::FURNACE_LIT)
                    && let Some(mut fstate) = world.furnaces.remove(&target)
                {
                    for stack in fstate.drain_all() {
                        drop_writer.write(SpawnDropMessage {
                            pos: [
                                target[0] as f32 + 0.5,
                                target[1] as f32 + 0.5,
                                target[2] as f32 + 0.5,
                            ],
                            vel: [0.0, 2.8, 0.0],
                            stack,
                        });
                    }
                }

                if !creative {
                    if let Some((drop_item, drop_count)) = ItemId::drop_for_block(old, held) {
                        drop_writer.write(SpawnDropMessage {
                            pos: [
                                target[0] as f32 + 0.5,
                                target[1] as f32 + 0.45,
                                target[2] as f32 + 0.5,
                            ],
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

    // --- 3. Botón derecho: mesa / horno / pedernal / ojo del vacío / arco / cubos / comida / bloque ---
    if mouse.just_pressed(MouseButton::Right) {
        player.swing_timer = 0.22;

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
                world
                    .furnaces
                    .entry(h.block)
                    .or_insert_with(FurnaceState::default);
                session.ui_mode = UiMode::Furnace(h.block);
                session.cursor_locked = false;
                set_cursor_locked(&mut cursor_q, false);
                return;
            }
            if targeted == BlockId::END_PORTAL_FRAME && held == Some(ItemId::VOID_EYE) {
                world
                    .data
                    .set_block(h.block[0], h.block[1], h.block[2], BlockId::END_PORTAL_FRAME_LIT);
                update_light_at(
                    &mut world.data,
                    h.block[0],
                    h.block[1],
                    h.block[2],
                    BlockId::END_PORTAL_FRAME,
                    BlockId::END_PORTAL_FRAME_LIT,
                );
                if !creative {
                    player.inventory.consume_selected(1);
                }
                if try_activate_end_portal(&mut world.data, h.block).is_some() {
                    session.notify("¡EL PORTAL DEL FIN SE HA ACTIVADO! Salta en él.");
                } else {
                    session.notify("Ojo del Vacío colocado en el marco");
                }
                return;
            }
        }

        if let Some(held_id) = held {
            // Pedernal y acero: encender Portal del Inframundo o Fuego
            if held_id == ItemId::FLINT_AND_STEEL {
                if let Some(h) = hit {
                    let target = h.place_pos();
                    if try_ignite_nether_portal(&mut world.data, target).is_some() {
                        session.notify("¡Portal del Inframundo encendido!");
                    } else if world.data.get_block(target[0], target[1], target[2]).is_air() {
                        world.data.set_block(target[0], target[1], target[2], BlockId::FIRE);
                        update_light_at(
                            &mut world.data,
                            target[0],
                            target[1],
                            target[2],
                            BlockId::AIR,
                            BlockId::FIRE,
                        );
                    }
                }
                return;
            }

            // Ojo del Vacío al aire: guía hacia el Santuario del Fin
            if held_id == ItemId::VOID_EYE {
                if !creative {
                    player.inventory.consume_selected(1);
                }
                let sh = progress.stronghold_pos;
                let dist = ((sh[0] as f32 - eye[0]).hypot(sh[2] as f32 - eye[2])).round() as i32;
                proj_writer.write(SpawnProjectileMessage {
                    kind: ProjectileKind::ThrownVoidEye,
                    pos: [eye[0] + dir[0] * 0.8, eye[1], eye[2] + dir[2] * 0.8],
                    vel: [dir[0] * 4.0, 2.5, dir[2] * 4.0],
                    max_age: 2.4,
                    target_pos: Some([sh[0] as f32 + 0.5, sh[1] as f32, sh[2] as f32 + 0.5]),
                });
                session.notify(format!("El Ojo señala al Santuario (~{dist} bloques)"));
                return;
            }

            // Arco
            if held_id == ItemId::BOW {
                if creative || player.inventory.remove_item(ItemId::ARROW, 1) {
                    proj_writer.write(SpawnProjectileMessage {
                        kind: ProjectileKind::Arrow,
                        pos: [eye[0] + dir[0] * 0.8, eye[1] - 0.1, eye[2] + dir[2] * 0.8],
                        vel: [dir[0] * 28.0, dir[1] * 28.0 + 1.5, dir[2] * 28.0],
                        max_age: 5.0,
                        target_pos: None,
                    });
                } else {
                    session.notify("Necesitas flechas para disparar el arco");
                }
                return;
            }

            // Cubo vacío
            if held_id == ItemId::BUCKET {
                if let Some(fh) = raycast_voxel_ex(&world.data, eye, dir, REACH_DISTANCE, true) {
                    let fb = world.data.get_block(fh.block[0], fh.block[1], fh.block[2]);
                    let level = world
                        .data
                        .get_fluid_level(fh.block[0], fh.block[1], fh.block[2]);
                    if (fb == BlockId::WATER || fb == BlockId::LAVA) && level == 7 {
                        let filled = if fb == BlockId::WATER {
                            ItemId::WATER_BUCKET
                        } else {
                            ItemId::LAVA_BUCKET
                        };
                        world
                            .data
                            .set_block(fh.block[0], fh.block[1], fh.block[2], BlockId::AIR);
                        update_light_at(
                            &mut world.data,
                            fh.block[0],
                            fh.block[1],
                            fh.block[2],
                            fb,
                            BlockId::AIR,
                        );
                        world.pending_updates.push_with_neighbors(fh.block);
                        player.inventory.consume_selected(1);
                        player.inventory.add_item(filled, 1);
                        session.notify(format!("Recogido {}", filled.def().name));
                    }
                }
                return;
            }

            // Cubo con agua / lava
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
                        update_light_at(
                            &mut world.data,
                            target[0],
                            target[1],
                            target[2],
                            old,
                            fluid,
                        );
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
                        world
                            .furnaces
                            .entry(target)
                            .or_insert_with(FurnaceState::default);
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

fn update_avatar_and_viewmodel(
    session: Res<GameSession>,
    voxel_mats: Res<VoxelMaterials>,
    held_assets: Res<HeldItemAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    player_q: Query<&Player>,
    mut avatar_q: Query<(&mut Transform, &mut Visibility), With<PlayerAvatar>>,
    mut limbs_q: Query<(&AvatarLimb, &mut Transform), Without<PlayerAvatar>>,
    mut arm_q: Query<
        (&mut Transform, &mut Visibility),
        (With<ViewmodelArm>, Without<PlayerAvatar>, Without<AvatarLimb>),
    >,
    mut held_q: Query<
        (
            &mut ViewmodelHeldItem,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Transform,
            &mut Visibility,
        ),
        (
            Without<PlayerAvatar>,
            Without<AvatarLimb>,
            Without<ViewmodelArm>,
        ),
    >,
) {
    let Ok(player) = player_q.single() else {
        return;
    };

    let show_avatar = session.screen == AppScreen::Playing
        && session.perspective != CameraPerspective::FirstPerson;
    let show_fp = session.screen == AppScreen::Playing
        && session.perspective == CameraPerspective::FirstPerson;
    let swing = if player.swing_timer > 0.0 {
        ((player.swing_timer / 0.24) * std::f32::consts::PI).sin()
    } else {
        0.0
    };
    let bob_x = (player.walk_anim * 0.5).cos() * 0.02;
    let bob_y = player.walk_anim.sin().abs() * 0.025;

    if let Ok((mut tf, mut vis)) = avatar_q.single_mut() {
        *vis = if show_avatar {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        tf.translation = Vec3::from_array(player.body.pos);
        tf.rotation = Quat::from_rotation_y(player.yaw);
    }

    let walk_swing = if player.body.vel[0].hypot(player.body.vel[2]) > 0.3 {
        player.walk_anim.sin() * 0.65
    } else {
        0.0
    };
    for (limb, mut ltf) in &mut limbs_q {
        let extra = if limb.is_right_arm { -swing * 1.1 } else { 0.0 };
        ltf.rotation = Quat::from_rotation_x(walk_swing * limb.sign + extra);
    }

    let held = player.inventory.selected_item();
    if let Ok((mut tf, mut vis)) = arm_q.single_mut() {
        *vis = if show_fp && held.is_none() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        tf.translation = Vec3::new(0.42 + bob_x, -0.34 - bob_y, -0.58 - swing * 0.14);
        tf.rotation = Quat::from_euler(EulerRot::XYZ, -0.38 - swing * 0.75, -0.35, 0.22);
    }

    if let Ok((mut state, mut mesh3d, mut mat3d, mut tf, mut vis)) = held_q.single_mut() {
        if show_fp && let Some(item) = held {
            *vis = Visibility::Visible;
            if state.current_item != Some(item) {
                state.current_item = Some(item);
                if let Some(block) = item.def().place_block {
                    mesh3d.0 = meshes.add(build_block_mini_mesh(block, 0.28));
                    mat3d.0 = voxel_mats.drop_block_mat.clone();
                } else {
                    mesh3d.0 = meshes.add(build_item_quad_mesh(item, 0.34));
                    mat3d.0 = held_assets.quad_mat.clone();
                }
            }
            tf.translation = Vec3::new(0.42 + bob_x, -0.25 - bob_y, -0.60 - swing * 0.16);
            tf.rotation = Quat::from_euler(EulerRot::XYZ, 0.15 - swing * 0.9, -0.58, 0.0);
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

fn draw_block_outline(session: Res<GameSession>, player_q: Query<&Player>, mut gizmos: Gizmos) {
    if session.screen != AppScreen::Playing || session.ui_mode != UiMode::Playing {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };
    let Some(pos) = player.target_block else {
        return;
    };
    let center = Vec3::new(
        pos[0] as f32 + 0.5,
        pos[1] as f32 + 0.5,
        pos[2] as f32 + 0.5,
    );
    gizmos.cube(
        Transform::from_translation(center).with_scale(Vec3::splat(1.006)),
        Color::srgba(0.05, 0.05, 0.05, 0.85),
    );
}
