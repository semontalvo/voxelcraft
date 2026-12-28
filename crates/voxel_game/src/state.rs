use std::path::PathBuf;

use bevy::prelude::*;
use voxel_core::inventory::Inventory;
use voxel_core::physics::PlayerBody;

/// Modo de juego activo.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum GameMode {
    #[default]
    Survival,
    Creative,
}

/// Estado de interfaz activa.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum UiMode {
    #[default]
    Playing,
    Inventory,
    CraftingTable,
    Furnace([i32; 3]),
    Paused,
}

/// Configuración global del juego/mundo.
#[derive(Resource, Clone, Debug)]
pub struct GameConfig {
    pub world_name: String,
    pub seed: u64,
    pub world_dir: PathBuf,
    pub pack_dir: Option<PathBuf>,
    pub render_distance: i32,
    pub fov_deg: f32,
}

/// Estado principal de la sesión.
#[derive(Resource, Clone, Debug)]
pub struct GameSession {
    pub game_mode: GameMode,
    pub ui_mode: UiMode,
    pub show_debug: bool,
    pub cursor_locked: bool,
    pub status_banner: Option<(String, f32)>,
}

impl Default for GameSession {
    fn default() -> Self {
        Self {
            game_mode: GameMode::Survival,
            ui_mode: UiMode::Playing,
            show_debug: false,
            cursor_locked: false,
            status_banner: None,
        }
    }
}

impl GameSession {
    pub fn notify(&mut self, msg: impl Into<String>) {
        self.status_banner = Some((msg.into(), 2.8));
    }
}

/// Datos del jugador en ECS.
#[derive(Component)]
pub struct Player {
    pub body: PlayerBody,
    pub yaw: f32,
    pub pitch: f32,
    pub health: f32,
    pub hunger: f32,
    pub saturation: f32,
    pub air: f32,
    pub inventory: Inventory,
    pub target_block: Option<[i32; 3]>,
    pub target_normal: Option<[i32; 3]>,
    pub breaking_block: Option<[i32; 3]>,
    pub break_progress: f32,
    pub action_cooldown: f32,
    pub last_space_time: f64,
    pub hunger_tick_accum: f32,
    pub regen_tick_accum: f32,
    pub drown_tick_accum: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            body: PlayerBody::default(),
            yaw: 0.0,
            pitch: -0.15,
            health: 20.0,
            hunger: 20.0,
            saturation: 5.0,
            air: 10.0,
            inventory: Inventory::new_starter(),
            target_block: None,
            target_normal: None,
            breaking_block: None,
            break_progress: 0.0,
            action_cooldown: 0.0,
            last_space_time: -10.0,
            hunger_tick_accum: 0.0,
            regen_tick_accum: 0.0,
            drown_tick_accum: 0.0,
        }
    }
}

/// Marcador para la cámara de primera persona.
#[derive(Component)]
pub struct PlayerCamera;
