use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use bevy::winit::WINIT_WINDOWS;
use voxel_core::atlas::generate_app_icon_rgba;
use voxel_core::persistence::{UserSettings, save_user_settings};

use crate::state::{GameConfig, GameSession};

#[derive(Resource, Default)]
struct WindowIconState {
    applied: bool,
}

#[derive(Resource, Clone, Debug)]
pub struct AppSettings(pub UserSettings);

pub struct WindowSetupPlugin;

impl Plugin for WindowSetupPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WindowIconState>()
            .add_systems(Update, (apply_runtime_window_icon, handle_fullscreen_key));
    }
}

/// Establece el ícono de ventana **y barra de tareas** en tiempo de ejecución desde el hilo principal.
fn apply_runtime_window_icon(
    _main_thread: NonSendMarker,
    mut state: ResMut<WindowIconState>,
    primary_q: Query<Entity, With<PrimaryWindow>>,
) {
    if state.applied {
        return;
    }
    let Ok(win_entity) = primary_q.single() else {
        return;
    };

    let size = 64u32;
    let rgba = generate_app_icon_rgba(size);
    let Ok(icon) = winit::window::Icon::from_rgba(rgba, size, size) else {
        state.applied = true;
        return;
    };

    WINIT_WINDOWS.with_borrow(|winit_windows| {
        if let Some(window) = winit_windows.get_window(win_entity) {
            window.set_window_icon(Some(icon.clone()));
            #[cfg(target_os = "windows")]
            {
                use winit::platform::windows::WindowExtWindows;
                window.set_taskbar_icon(Some(icon));
            }
            state.applied = true;
        }
    });
}

/// Aplica el modo pantalla completa sin bordes o ventana estándar y persiste `settings.json`.
pub fn set_fullscreen(
    window_q: &mut Query<&mut Window, With<PrimaryWindow>>,
    settings: &mut AppSettings,
    config: &GameConfig,
    fullscreen: bool,
) {
    if let Ok(mut window) = window_q.single_mut() {
        window.mode = if fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };
    }
    settings.0.fullscreen = fullscreen;
    let _ = save_user_settings(&config.data_root, &settings.0);
}

fn handle_fullscreen_key(
    keys: Res<ButtonInput<KeyCode>>,
    mut window_q: Query<&mut Window, With<PrimaryWindow>>,
    mut settings: ResMut<AppSettings>,
    config: Res<GameConfig>,
    mut session: ResMut<GameSession>,
) {
    if !keys.just_pressed(KeyCode::F11) {
        return;
    }
    let target = !settings.0.fullscreen;
    set_fullscreen(&mut window_q, &mut settings, &config, target);
    session.notify(if target {
        "Pantalla completa activada (F11)"
    } else {
        "Modo ventana activado (F11)"
    });
}
