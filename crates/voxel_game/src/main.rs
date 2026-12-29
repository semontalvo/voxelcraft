#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod atlas_plugin;
mod atmosphere_plugin;
mod audio_plugin;
mod entities_plugin;
mod hud_plugin;
mod inventory_ui;
mod lan_plugin;
mod menu_ui;
mod mesh_helpers;
mod particles_plugin;
mod player_plugin;
mod simulation_plugin;
mod state;
mod window_plugin;
mod world_plugin;

use std::path::PathBuf;

use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PresentMode, WindowMode};
use voxel_core::atlas::{export_atlas_png, export_template_pack, load_atlas_with_pack};
use voxel_core::persistence::load_user_settings;

use crate::atlas_plugin::AtlasPlugin;
use crate::atmosphere_plugin::AtmospherePlugin;
use crate::audio_plugin::AudioGamePlugin;
use crate::entities_plugin::EntitiesPlugin;
use crate::hud_plugin::HudPlugin;
use crate::inventory_ui::InventoryUiPlugin;
use crate::lan_plugin::LanPlugin;
use crate::menu_ui::MenuUiPlugin;
use crate::particles_plugin::ParticlesPlugin;
use crate::player_plugin::PlayerPlugin;
use crate::simulation_plugin::SimulationPlugin;
use crate::state::{
    CameraPerspective, GameConfig, GameSession, InventoryUiState, LanBroadcastMessage,
    PlaySfxMessage, ReturnToMenuMessage, SpawnParticlesMessage, StartWorldMessage,
    SwitchDimensionMessage, WorldProgress,
};
use crate::window_plugin::{AppSettings, WindowSetupPlugin};
use crate::world_plugin::WorldPlugin;

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

fn resolve_data_root(force_portable: bool) -> PathBuf {
    let exe_folder = exe_dir();
    let has_portable_flag = exe_folder
        .as_ref()
        .map(|d| d.join("portable.flag").exists())
        .unwrap_or(false);

    if force_portable || has_portable_flag {
        return exe_folder.unwrap_or_else(|| PathBuf::from("."));
    }

    if cfg!(target_os = "windows")
        && let Some(appdata) = std::env::var_os("APPDATA")
    {
        return PathBuf::from(appdata).join("VoxelCraft");
    }

    PathBuf::from(".")
}

fn parse_args() -> (GameConfig, AppSettings, Option<PathBuf>, Option<PathBuf>) {
    let mut world_name = "mundo_principal".to_string();
    let mut seed: u64 = 2026_1228;
    let mut pack_dir: Option<PathBuf> = None;
    let mut export_atlas: Option<PathBuf> = None;
    let mut export_pack: Option<PathBuf> = None;
    let mut force_portable = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seed" => {
                if let Some(v) = args.next() {
                    seed = v.parse().unwrap_or(seed);
                }
            }
            "--world" => {
                if let Some(v) = args.next() {
                    world_name = v;
                }
            }
            "--pack" => {
                if let Some(v) = args.next() {
                    pack_dir = Some(PathBuf::from(v));
                }
            }
            "--export-atlas" => {
                if let Some(v) = args.next() {
                    export_atlas = Some(PathBuf::from(v));
                }
            }
            "--export-template-pack" => {
                if let Some(v) = args.next() {
                    export_pack = Some(PathBuf::from(v));
                }
            }
            "--portable" => {
                force_portable = true;
            }
            _ => {}
        }
    }

    let data_root = resolve_data_root(force_portable);
    let saves_dir = data_root.join("saves");
    let user_settings = load_user_settings(&data_root);

    if pack_dir.is_none() {
        let candidates = [
            data_root.join("texture_packs").join("active"),
            exe_dir()
                .map(|d| d.join("texture_packs").join("active"))
                .unwrap_or_else(|| PathBuf::from("texture_packs/active")),
            PathBuf::from("texture_packs/active"),
        ];
        pack_dir = candidates.into_iter().find(|p| p.exists());
    }

    let world_dir = saves_dir.join(&world_name);
    let config = GameConfig {
        data_root,
        saves_dir,
        world_name,
        seed,
        world_dir,
        pack_dir,
        render_distance: user_settings.render_distance.clamp(4, 16),
        fov_deg: user_settings.fov_deg.clamp(60.0, 110.0),
        mouse_sensitivity: user_settings.mouse_sensitivity.clamp(0.0005, 0.008),
    };
    (config, AppSettings(user_settings), export_atlas, export_pack)
}

fn main() {
    let (config, settings, export_atlas, export_pack) = parse_args();

    if export_atlas.is_some() || export_pack.is_some() {
        let atlas = load_atlas_with_pack(config.pack_dir.as_deref());
        if let Some(path) = export_atlas {
            export_atlas_png(&atlas, &path).expect("no se pudo exportar el atlas PNG");
            println!(
                "Atlas {}×{} exportado a {} ({} overrides externos)",
                atlas.width,
                atlas.height,
                path.display(),
                atlas.overrides_loaded
            );
        }
        if let Some(dir) = export_pack {
            export_template_pack(&atlas, &dir)
                .expect("no se pudo exportar la plantilla de texture pack");
            println!("Plantilla de texture pack exportada a {}", dir.display());
        }
        return;
    }

    // Cargar Add-Ons JSON (crea el ejemplo en español si la carpeta aún está vacía).
    let addons_dir = config.data_root.join("addons");
    if !addons_dir.exists() {
        let _ = voxel_core::addons::write_example_addon(&addons_dir);
    }
    let addon_reg = voxel_core::addons::load_addons_from_dir(&addons_dir, true);

    let window_mode = if settings.0.fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    let mut session = GameSession::default();
    session.perspective = CameraPerspective::from_u8(settings.0.camera_mode);
    session.addons_loaded = addon_reg.packs_loaded;
    for msg in addon_reg.welcome_messages {
        session.push_chat(format!("[Add-On] {msg}"));
    }

    App::new()
        .insert_resource(config)
        .insert_resource(settings)
        .insert_resource(session)
        .init_resource::<WorldProgress>()
        .init_resource::<InventoryUiState>()
        .add_message::<StartWorldMessage>()
        .add_message::<SwitchDimensionMessage>()
        .add_message::<ReturnToMenuMessage>()
        .add_message::<PlaySfxMessage>()
        .add_message::<SpawnParticlesMessage>()
        .add_message::<LanBroadcastMessage>()
        .insert_resource(Time::<Fixed>::from_hz(20.0))
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "VoxelCraft v2.0.0 — Rust + Bevy".into(),
                    resolution: (1280, 720).into(),
                    mode: window_mode,
                    present_mode: PresentMode::AutoVsync,
                    ..default()
                }),
                ..default()
            }),
            FrameTimeDiagnosticsPlugin::default(),
        ))
        .add_plugins((
            WindowSetupPlugin,
            AtlasPlugin,
            WorldPlugin,
            AtmospherePlugin,
            AudioGamePlugin,
            ParticlesPlugin,
            LanPlugin,
            EntitiesPlugin,
            PlayerPlugin,
            SimulationPlugin,
            HudPlugin,
            MenuUiPlugin,
            InventoryUiPlugin,
        ))
        .run();
}
