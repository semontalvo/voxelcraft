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
    LanMenu,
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
    Chest([i32; 3]),
    Enchanting([i32; 3]),
    Anvil,
    Trading,
    SignEdit([i32; 3]),
    Advancements,
    Chat,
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

/// Estado principal de pantallas, cursor, clima, chat y notificaciones.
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
    pub weather: voxel_core::commands::WeatherKind,
    pub weather_timer: f32,
    pub lightning_flash: f32,
    pub camera_shake: f32,
    pub active_effects: Vec<voxel_core::rpg::ActiveEffect>,
    pub chat_log: Vec<String>,
    pub chat_input: String,
    pub sign_input: String,
    pub advancement_toast: Option<(voxel_core::rpg::AdvancementId, f32)>,
    pub addons_loaded: usize,
    pub lan_join_ip: String,
    pub shield_blocking: bool,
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
            weather: voxel_core::commands::WeatherKind::Clear,
            weather_timer: 180.0,
            lightning_flash: 0.0,
            camera_shake: 0.0,
            active_effects: Vec::new(),
            chat_log: vec!["Usa T o / para abrir el chat (/help para comandos).".into()],
            chat_input: String::new(),
            sign_input: String::new(),
            advancement_toast: None,
            addons_loaded: 0,
            lan_join_ip: "127.0.0.1:25566".into(),
            shield_blocking: false,
        }
    }
}

impl GameSession {
    pub fn notify(&mut self, msg: impl Into<String>) {
        self.status_banner = Some((msg.into(), 3.2));
    }

    pub fn push_chat(&mut self, msg: impl Into<String>) {
        self.chat_log.push(msg.into());
        if self.chat_log.len() > 24 {
            let drain = self.chat_log.len() - 24;
            self.chat_log.drain(0..drain);
        }
    }
}

/// Progreso persistente de campaña, contenedores, RPG y sincronización LAN.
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
    pub chests: Vec<([i32; 3], voxel_core::containers::ChestState)>,
    pub signs: Vec<([i32; 3], String)>,
    pub respawn_pos: Option<[f32; 3]>,
    pub last_death_pos: Option<([f32; 3], DimensionId)>,
    pub xp_level: u32,
    pub xp_points: u32,
    pub unlocked_advancements: Vec<u8>,
    pub block_edit_log: Vec<([i32; 3], u16)>,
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
            chests: Vec::new(),
            signs: Vec::new(),
            respawn_pos: None,
            last_death_pos: None,
            xp_level: 0,
            xp_points: 0,
            unlocked_advancements: Vec::new(),
            block_edit_log: Vec::new(),
        }
    }
}

impl WorldProgress {
    pub fn record_block_edit(&mut self, pos: [i32; 3], block_id: u16) {
        self.block_edit_log.push((pos, block_id));
        if self.block_edit_log.len() > 4096 {
            let extra = self.block_edit_log.len() - 4096;
            self.block_edit_log.drain(0..extra);
        }
    }

    pub fn grant_xp(&mut self, amount: u32) -> bool {
        let old_lvl = self.xp_level;
        let (nl, np) = voxel_core::rpg::add_xp(self.xp_level, self.xp_points, amount);
        self.xp_level = nl;
        self.xp_points = np;
        nl > old_lvl
    }

    pub fn unlock(&mut self, id: voxel_core::rpg::AdvancementId, session: &mut GameSession) -> bool {
        if voxel_core::rpg::unlock_advancement(&mut self.unlocked_advancements, id) {
            session.advancement_toast = Some((id, 4.5));
            true
        } else {
            false
        }
    }
}

/// Estado interactivo del inventario gráfico y estaciones (`Yunque`).
#[derive(Resource, Clone, Debug, Default)]
pub struct InventoryUiState {
    pub cursor_stack: Option<ItemStack>,
    pub hovered_item: Option<ItemId>,
    pub hovered_label: Option<String>,
    pub creative_tab: bool,
    pub pointer_pos: Vec2,
    pub anvil_a: Option<ItemStack>,
    pub anvil_b: Option<ItemStack>,
    pub enchant_item: Option<ItemStack>,
}

/// Mensaje para reproducir un efecto de sonido procedural (global o espacial 3D).
#[derive(Message, Clone, Debug)]
pub struct PlaySfxMessage {
    pub id: voxel_core::audio_synth::SfxId,
    pub pos: Option<Vec3>,
    pub volume: f32,
    pub pitch: f32,
}

impl PlaySfxMessage {
    pub fn global(id: voxel_core::audio_synth::SfxId) -> Self {
        Self { id, pos: None, volume: 1.0, pitch: 1.0 }
    }
    pub fn at(id: voxel_core::audio_synth::SfxId, pos: Vec3) -> Self {
        Self { id, pos: Some(pos), volume: 1.0, pitch: 1.0 }
    }
}

/// Mensaje para emitir partículas ligeras 3D.
#[derive(Message, Clone, Debug)]
pub struct SpawnParticlesMessage {
    pub pos: Vec3,
    pub color: Color,
    pub count: u8,
    pub spread: f32,
    pub speed: f32,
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

/// Mensaje de red LAN saliente (edición de bloque o chat).
#[derive(Message, Clone, Debug)]
pub struct LanBroadcastMessage {
    pub packet: voxel_core::net_lan::LanPacket,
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
