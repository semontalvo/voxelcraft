use std::path::PathBuf;

use bevy::prelude::*;
use voxel_core::DimensionId;
use voxel_core::inventory::{ItemId, Inventory, ItemStack};
use voxel_core::physics::PlayerBody;

/// Pantalla principal de la aplicación.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum AppScreen {
    #[default]
    MainMenu,
    WorldSelect,
    Settings {
        return_to_menu: bool,
    },
    Playing,
    Ending,
}

/// Modo de juego activo.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum GameMode {
    #[default]
    Survival,
    Creative,
}

/// Estado de interfaz superpuesta cuando `AppScreen::Playing`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum UiMode {
    #[default]
    Playing,
    Inventory,
    CraftingTable,
    Furnace([i32; 3]),
    Paused,
}

/// Perspectiva de cámara (`F5`).
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum CameraPerspective {
    #[default]
    FirstPerson,
    ThirdPersonBack,
    ThirdPersonFront,
}

impl CameraPerspective {
    pub fn next(self) -> Self {
        match self {
            Self::FirstPerson => Self::ThirdPersonBack,
            Self::ThirdPersonBack => Self::ThirdPersonFront,
            Self::ThirdPersonFront => Self::FirstPerson,
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v % 3 {
            1 => Self::ThirdPersonBack,
            2 => Self::ThirdPersonFront,
            _ => Self::FirstPerson,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::FirstPerson => "Primera persona",
            Self::ThirdPersonBack => "Tercera (espalda)",
            Self::ThirdPersonFront => "Tercera (frontal)",
        }
    }
}

/// Configuración global de la sesión y rutas.
#[derive(Resource, Clone, Debug)]
pub struct GameConfig {
    pub data_root: PathBuf,
    pub saves_dir: PathBuf,
    pub world_name: String,
    pub seed: u64,
    pub world_dir: PathBuf,
    pub pack_dir: Option<PathBuf>,
    pub render_distance: i32,
    pub fov_deg: f32,
    pub mouse_sensitivity: f32,
}

/// Estado principal de pantallas, cursor y notificaciones.
#[derive(Resource, Clone, Debug)]
pub struct GameSession {
    pub screen: AppScreen,
    pub game_mode: GameMode,
    pub ui_mode: UiMode,
    pub perspective: CameraPerspective,
    pub show_debug: bool,
    pub cursor_locked: bool,
    pub status_banner: Option<(String, f32)>,
    pub portal_timer: f32,
}

impl Default for GameSession {
    fn default() -> Self {
        Self {
            screen: AppScreen::MainMenu,
            game_mode: GameMode::Survival,
            ui_mode: UiMode::Playing,
            perspective: CameraPerspective::FirstPerson,
            show_debug: false,
            cursor_locked: false,
            status_banner: None,
            portal_timer: 0.0,
        }
    }
}

impl GameSession {
    pub fn notify(&mut self, msg: impl Into<String>) {
        self.status_banner = Some((msg.into(), 3.2));
    }
}

/// Progreso persistente de campaña hacia el Final.
#[derive(Resource, Clone, Debug)]
pub struct WorldProgress {
    pub dimension: DimensionId,
    pub overworld_return_pos: [f32; 3],
    pub stronghold_pos: [i32; 3],
    pub dragon_defeated: bool,
    pub end_crystals_alive: Vec<[i32; 3]>,
    pub blocks_mined: u64,
    pub mobs_defeated: u64,
    pub play_time_secs: f64,
    pub visited_nether: bool,
    pub visited_end: bool,
}

impl Default for WorldProgress {
    fn default() -> Self {
        Self {
            dimension: DimensionId::Overworld,
            overworld_return_pos: [8.5, 90.0, 8.5],
            stronghold_pos: [0, 42, 0],
            dragon_defeated: false,
            end_crystals_alive: Vec::new(),
            blocks_mined: 0,
            mobs_defeated: 0,
            play_time_secs: 0.0,
            visited_nether: false,
            visited_end: false,
        }
    }
}

/// Estado interactivo del inventario gráfico (pila flotante, tooltip, cuadrícula).
#[derive(Resource, Clone, Debug, Default)]
pub struct InventoryUiState {
    pub cursor_stack: Option<ItemStack>,
    pub hovered_item: Option<ItemId>,
    pub hovered_label: Option<String>,
    pub creative_tab: bool,
    pub pointer_pos: Vec2,
}

/// Mensaje para iniciar o cargar un mundo desde el Menú Principal.
#[derive(Message, Clone, Debug)]
pub struct StartWorldMessage {
    pub folder_name: String,
    pub display_name: String,
    pub seed: u64,
    pub creative_mode: bool,
    pub is_new: bool,
}

/// Mensaje para cambiar entre `Overworld`, `Nether` y `End`.
#[derive(Message, Clone, Debug)]
pub struct SwitchDimensionMessage {
    pub target: DimensionId,
}

/// Mensaje para guardar y volver al Menú Principal.
#[derive(Message, Clone, Debug)]
pub struct ReturnToMenuMessage;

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
    pub swing_timer: f32,
    pub walk_anim: f32,
    pub last_space_time: f64,
    pub hunger_tick_accum: f32,
    pub regen_tick_accum: f32,
    pub drown_tick_accum: f32,
    pub magma_tick_accum: f32,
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
            swing_timer: 0.0,
            walk_anim: 0.0,
            last_space_time: -10.0,
            hunger_tick_accum: 0.0,
            regen_tick_accum: 0.0,
            drown_tick_accum: 0.0,
            magma_tick_accum: 0.0,
        }
    }
}

/// Marcador para la cámara principal (1ª/3ª persona y órbita del menú).
#[derive(Component)]
pub struct PlayerCamera;
