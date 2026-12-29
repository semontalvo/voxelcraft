use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::picking::events::PointerClick;
use bevy::ui_widgets::Button as UiButton;
use voxel_core::DimensionId;
use voxel_core::persistence::{list_saved_worlds, save_user_settings};

use crate::atlas_plugin::{VoxelMaterials, reload_texture_pack};
use crate::atmosphere_plugin::WorldClock;
use crate::player_plugin::set_cursor_locked;
use crate::simulation_plugin::save_world_now;
use crate::state::{
    AppScreen, GameConfig, GameMode, GameSession, InventoryUiState, Player, ReturnToMenuMessage,
    StartWorldMessage, UiMode, WorldProgress,
};
use crate::window_plugin::{AppSettings, set_fullscreen};
use crate::world_plugin::WorldResource;

const PRESET_WORLDS: &[(&str, &str, u64)] = &[
    ("mundo_principal", "Mundo Principal", 2026_1228),
    ("valle_esmeralda", "Valle Esmeralda", 77_342_119),
    ("cumbre_obsidiana", "Cumbre Obsidiana", 90_817_263),
    ("horizonte_infinito", "Horizonte Infinito", 42_042_042),
];

#[derive(Resource)]
struct NewWorldDraft {
    preset_idx: usize,
    creative: bool,
    seed: u64,
    saved_folders: Vec<String>,
}

impl Default for NewWorldDraft {
    fn default() -> Self {
        Self {
            preset_idx: 0,
            creative: false,
            seed: PRESET_WORLDS[0].2,
            saved_folders: Vec::new(),
        }
    }
}

#[derive(Component)]
struct MainMenuRoot;

#[derive(Component)]
struct WorldSelectRoot;

#[derive(Component)]
struct WorldDraftLabel;

#[derive(Component)]
struct SavedWorldButton(usize);

#[derive(Component)]
struct SavedWorldLabel(usize);

#[derive(Component)]
struct SettingsRoot;

#[derive(Component)]
struct SettingsValuesText;

#[derive(Component)]
struct PauseRoot;

#[derive(Component)]
struct PauseModeLabel;

#[derive(Component)]
struct EndingRoot;

#[derive(Component)]
struct EndingStatsText;

#[derive(Component)]
struct MenuButton(MenuAction);

#[derive(Copy, Clone, Debug)]
enum MenuAction {
    OpenWorldSelect,
    OpenSettingsFromMenu,
    OpenSettingsFromPause,
    BackFromSettings,
    BackToMainMenu,
    NextPreset,
    RandomSeed,
    ToggleNewCreative,
    CreateAndPlay,
    ToggleFullscreen,
    DecRenderDist,
    IncRenderDist,
    DecFov,
    IncFov,
    DecSens,
    IncSens,
    CycleCamera,
    ReloadPack,
    Resume,
    SaveWorld,
    ToggleGameMode,
    SaveAndMenu,
    ContinueAfterEnding,
    Quit,
}

pub struct MenuUiPlugin;

impl Plugin for MenuUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NewWorldDraft>()
            .add_systems(Startup, setup_menus)
            .add_systems(Update, sync_menu_screens);
    }
}

fn spawn_mc_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    width: f32,
    action: MenuAction,
) {
    parent
        .spawn((
            UiButton,
            Node {
                width: Val::Px(width),
                height: Val::Px(40.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                ..default()
            },
            BorderColor::all(Color::srgb(0.68, 0.70, 0.74)),
            BackgroundColor(Color::srgb(0.32, 0.34, 0.38)),
            MenuButton(action),
        ))
        .observe(on_menu_button_click)
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Pickable::IGNORE,
            ));
        });
}

fn setup_menus(mut commands: Commands) {
    // --- 1. MENÚ PRINCIPAL ---
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                display: Display::Flex,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.08, 0.12, 0.42)),
            MainMenuRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("VOXELCRAFT"),
                TextFont {
                    font_size: FontSize::Px(64.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.96, 0.98)),
                Pickable::IGNORE,
            ));
            root.spawn((
                Text::new("Edición Completa v1.0  •  Pixel-Art 32×32  •  Rust + Bevy"),
                TextFont {
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.86, 0.34)),
                Node {
                    margin: UiRect::bottom(Val::Px(22.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ));

            spawn_mc_button(root, "Jugar", 320.0, MenuAction::OpenWorldSelect);
            spawn_mc_button(root, "Ajustes", 320.0, MenuAction::OpenSettingsFromMenu);
            spawn_mc_button(root, "Salir del juego", 320.0, MenuAction::Quit);

            root.spawn((
                Text::new("F11: Pantalla completa   •   F5: Cámara 1ª/3ª   •   E: Inventario   •   F9: Texture pack"),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgba(0.90, 0.92, 0.96, 0.85)),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(18.0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        });

    // --- 2. SELECTOR DE MUNDOS ---
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.72)),
            WorldSelectRoot,
        ))
        .with_children(|bg| {
            bg.spawn((
                Node {
                    width: Val::Px(640.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(24.0)),
                    row_gap: Val::Px(12.0),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.62, 0.65, 0.70)),
                BackgroundColor(Color::srgba(0.14, 0.16, 0.20, 0.96)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("Seleccionar o Crear Mundo"),
                    TextFont {
                        font_size: FontSize::Px(24.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));

                // Hasta 4 mundos guardados
                for i in 0..4 {
                    panel
                        .spawn((
                            UiButton,
                            Node {
                                width: Val::Px(560.0),
                                height: Val::Px(38.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(2.0)),
                                display: Display::None,
                                ..default()
                            },
                            BorderColor::all(Color::srgb(0.55, 0.66, 0.52)),
                            BackgroundColor(Color::srgb(0.22, 0.28, 0.24)),
                            SavedWorldButton(i),
                        ))
                        .observe(on_saved_world_click)
                        .with_children(|b| {
                            b.spawn((
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(14.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                Pickable::IGNORE,
                                SavedWorldLabel(i),
                            ));
                        });
                }

                panel.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.88, 0.44)),
                    WorldDraftLabel,
                ));

                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(8.0),
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_mc_button(row, "Cambiar nombre", 180.0, MenuAction::NextPreset);
                        spawn_mc_button(row, "Nueva semilla", 180.0, MenuAction::RandomSeed);
                        spawn_mc_button(
                            row,
                            "Modo: Supervivencia/Creativo",
                            240.0,
                            MenuAction::ToggleNewCreative,
                        );
                    });

                spawn_mc_button(panel, "¡Crear y Jugar!", 300.0, MenuAction::CreateAndPlay);
                spawn_mc_button(panel, "Volver", 200.0, MenuAction::BackToMainMenu);
            });
        });

    // --- 3. AJUSTES ---
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.78)),
            SettingsRoot,
        ))
        .with_children(|bg| {
            bg.spawn((
                Node {
                    width: Val::Px(560.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(24.0)),
                    row_gap: Val::Px(10.0),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.62, 0.65, 0.70)),
                BackgroundColor(Color::srgba(0.14, 0.16, 0.20, 0.96)),
            ))
            .with_children(|p| {
                p.spawn((
                    Text::new("Ajustes del Juego"),
                    TextFont {
                        font_size: FontSize::Px(24.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
                p.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.92, 0.94, 0.98)),
                    SettingsValuesText,
                ));

                spawn_mc_button(
                    p,
                    "Alternar Pantalla Completa (F11)",
                    380.0,
                    MenuAction::ToggleFullscreen,
                );
                p.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|r| {
                    spawn_mc_button(r, "Visión -", 140.0, MenuAction::DecRenderDist);
                    spawn_mc_button(r, "Visión +", 140.0, MenuAction::IncRenderDist);
                    spawn_mc_button(r, "FOV -", 100.0, MenuAction::DecFov);
                    spawn_mc_button(r, "FOV +", 100.0, MenuAction::IncFov);
                });
                p.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|r| {
                    spawn_mc_button(r, "Sensibilidad -", 165.0, MenuAction::DecSens);
                    spawn_mc_button(r, "Sensibilidad +", 165.0, MenuAction::IncSens);
                });
                spawn_mc_button(p, "Cambiar Cámara (F5)", 340.0, MenuAction::CycleCamera);
                spawn_mc_button(
                    p,
                    "Recargar Texture Pack 32×32 (F9)",
                    340.0,
                    MenuAction::ReloadPack,
                );
                spawn_mc_button(p, "Volver", 220.0, MenuAction::BackFromSettings);
            });
        });

    // --- 4. MENÚ DE PAUSA (ESC) ---
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.65)),
            PauseRoot,
        ))
        .with_children(|bg| {
            bg.spawn((
                Node {
                    width: Val::Px(460.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(24.0)),
                    row_gap: Val::Px(10.0),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.60, 0.64, 0.70)),
                BackgroundColor(Color::srgba(0.14, 0.16, 0.20, 0.96)),
            ))
            .with_children(|p| {
                p.spawn((
                    Text::new("Juego en Pausa"),
                    TextFont {
                        font_size: FontSize::Px(24.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
                p.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.86, 0.44)),
                    PauseModeLabel,
                ));
                spawn_mc_button(p, "Reanudar partida", 320.0, MenuAction::Resume);
                spawn_mc_button(p, "Ajustes", 320.0, MenuAction::OpenSettingsFromPause);
                spawn_mc_button(p, "Guardar mundo (F6)", 320.0, MenuAction::SaveWorld);
                spawn_mc_button(
                    p,
                    "Cambiar Supervivencia / Creativo",
                    320.0,
                    MenuAction::ToggleGameMode,
                );
                spawn_mc_button(
                    p,
                    "Guardar y volver al Menú",
                    320.0,
                    MenuAction::SaveAndMenu,
                );
                spawn_mc_button(p, "Salir del juego", 320.0, MenuAction::Quit);
            });
        });

    // --- 5. PANTALLA FINAL (TRAS VENCER AL DRAGÓN DEL VACÍO) ---
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(16.0),
                padding: UiRect::all(Val::Px(32.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.02, 0.08, 0.94)),
            EndingRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("✦  EL FINAL  ✦"),
                TextFont {
                    font_size: FontSize::Px(42.0),
                    ..default()
                },
                TextColor(Color::srgb(0.76, 0.94, 0.88)),
            ));
            root.spawn((
                Text::new(
                    "\"Has cruzado la piedra y la sombra, has bajado al fuego de las profundidades\n\
                     y has encendido los doce ojos que abren el cielo negro.\n\
                     El guardián del vacío ha caído, pero el mundo sigue respirando.\n\
                     Todo bloque que colocaste, cada antorcha en la noche, cada semilla que sembraste\n\
                     sigue esperando tu próximo paso. Despierta, constructor.\"",
                ),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.90, 0.98)),
            ));
            root.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.86, 0.40)),
                BackgroundColor(Color::srgba(0.12, 0.09, 0.22, 0.88)),
                Node {
                    padding: UiRect::all(Val::Px(16.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.58, 0.42, 0.84)),
                EndingStatsText,
            ));
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(16.0),
                ..default()
            })
            .with_children(|row| {
                spawn_mc_button(
                    row,
                    "Continuar en el Mundo Principal",
                    280.0,
                    MenuAction::ContinueAfterEnding,
                );
                spawn_mc_button(
                    row,
                    "Volver al Menú Principal",
                    240.0,
                    MenuAction::BackToMainMenu,
                );
            });
        });
}

fn on_saved_world_click(
    click: On<PointerClick>,
    btn_q: Query<&SavedWorldButton>,
    draft: Res<NewWorldDraft>,
    mut start_writer: MessageWriter<StartWorldMessage>,
) {
    let Ok(btn) = btn_q.get(click.entity) else {
        return;
    };
    if let Some(folder) = draft.saved_folders.get(btn.0) {
        start_writer.write(StartWorldMessage {
            folder_name: folder.clone(),
            display_name: folder.clone(),
            seed: 0,
            creative_mode: false,
            is_new: false,
        });
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct MenuClickCtx<'w, 's> {
    time: Res<'w, Time>,
    draft: ResMut<'w, NewWorldDraft>,
    config: ResMut<'w, GameConfig>,
    settings: ResMut<'w, AppSettings>,
    session: ResMut<'w, GameSession>,
    progress: ResMut<'w, WorldProgress>,
    world: ResMut<'w, WorldResource>,
    clock: Res<'w, WorldClock>,
    voxel_mats: ResMut<'w, VoxelMaterials>,
    images: ResMut<'w, Assets<Image>>,
    player_q: Query<'w, 's, &'static mut Player>,
    inv_ui: ResMut<'w, InventoryUiState>,
    window_q: Query<'w, 's, &'static mut Window, With<PrimaryWindow>>,
    cursor_q: Query<'w, 's, &'static mut bevy::window::CursorOptions, With<PrimaryWindow>>,
    start_writer: MessageWriter<'w, StartWorldMessage>,
    menu_writer: MessageWriter<'w, ReturnToMenuMessage>,
    exit_writer: MessageWriter<'w, AppExit>,
}

fn on_menu_button_click(
    click: On<PointerClick>,
    btn_q: Query<&MenuButton>,
    mut ctx: MenuClickCtx,
) {
    let Ok(btn) = btn_q.get(click.entity) else {
        return;
    };
    match btn.0 {
        MenuAction::OpenWorldSelect => {
            ctx.session.screen = AppScreen::WorldSelect;
        }
        MenuAction::OpenSettingsFromMenu => {
            ctx.session.screen = AppScreen::Settings {
                return_to_menu: true,
            };
        }
        MenuAction::OpenSettingsFromPause => {
            ctx.session.screen = AppScreen::Settings {
                return_to_menu: false,
            };
        }
        MenuAction::BackFromSettings => {
            let to_menu = matches!(
                ctx.session.screen,
                AppScreen::Settings {
                    return_to_menu: true
                }
            );
            if to_menu {
                ctx.session.screen = AppScreen::MainMenu;
            } else {
                ctx.session.screen = AppScreen::Playing;
                ctx.session.ui_mode = UiMode::Paused;
            }
        }
        MenuAction::BackToMainMenu => {
            ctx.session.screen = AppScreen::MainMenu;
            ctx.session.ui_mode = UiMode::Playing;
            ctx.session.cursor_locked = false;
            set_cursor_locked(&mut ctx.cursor_q, false);
        }
        MenuAction::NextPreset => {
            ctx.draft.preset_idx = (ctx.draft.preset_idx + 1) % PRESET_WORLDS.len();
            ctx.draft.seed = PRESET_WORLDS[ctx.draft.preset_idx].2;
        }
        MenuAction::RandomSeed => {
            let t = (ctx.time.elapsed_secs_f64() * 1_000_000.0) as u64;
            ctx.draft.seed = ctx
                .draft
                .seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(t ^ 1442695040888963407)
                % 999_999_999;
        }
        MenuAction::ToggleNewCreative => {
            ctx.draft.creative = !ctx.draft.creative;
        }
        MenuAction::CreateAndPlay => {
            let (folder, label, _) = PRESET_WORLDS[ctx.draft.preset_idx];
            ctx.start_writer.write(StartWorldMessage {
                folder_name: format!("{folder}_{}", ctx.draft.seed % 10000),
                display_name: label.to_string(),
                seed: ctx.draft.seed,
                creative_mode: ctx.draft.creative,
                is_new: true,
            });
        }
        MenuAction::ToggleFullscreen => {
            let target = !ctx.settings.0.fullscreen;
            set_fullscreen(&mut ctx.window_q, &mut ctx.settings, &ctx.config, target);
        }
        MenuAction::DecRenderDist => {
            ctx.config.render_distance = (ctx.config.render_distance - 1).max(4);
            ctx.settings.0.render_distance = ctx.config.render_distance;
            let _ = save_user_settings(&ctx.config.data_root, &ctx.settings.0);
        }
        MenuAction::IncRenderDist => {
            ctx.config.render_distance = (ctx.config.render_distance + 1).min(16);
            ctx.settings.0.render_distance = ctx.config.render_distance;
            let _ = save_user_settings(&ctx.config.data_root, &ctx.settings.0);
        }
        MenuAction::DecFov => {
            ctx.config.fov_deg = (ctx.config.fov_deg - 5.0).max(60.0);
            ctx.settings.0.fov_deg = ctx.config.fov_deg;
            let _ = save_user_settings(&ctx.config.data_root, &ctx.settings.0);
        }
        MenuAction::IncFov => {
            ctx.config.fov_deg = (ctx.config.fov_deg + 5.0).min(110.0);
            ctx.settings.0.fov_deg = ctx.config.fov_deg;
            let _ = save_user_settings(&ctx.config.data_root, &ctx.settings.0);
        }
        MenuAction::DecSens => {
            ctx.config.mouse_sensitivity = (ctx.config.mouse_sensitivity - 0.0004).max(0.0006);
            ctx.settings.0.mouse_sensitivity = ctx.config.mouse_sensitivity;
            let _ = save_user_settings(&ctx.config.data_root, &ctx.settings.0);
        }
        MenuAction::IncSens => {
            ctx.config.mouse_sensitivity = (ctx.config.mouse_sensitivity + 0.0004).min(0.006);
            ctx.settings.0.mouse_sensitivity = ctx.config.mouse_sensitivity;
            let _ = save_user_settings(&ctx.config.data_root, &ctx.settings.0);
        }
        MenuAction::CycleCamera => {
            ctx.session.perspective = ctx.session.perspective.next();
            ctx.settings.0.camera_mode = match ctx.session.perspective {
                crate::state::CameraPerspective::FirstPerson => 0,
                crate::state::CameraPerspective::ThirdPersonBack => 1,
                crate::state::CameraPerspective::ThirdPersonFront => 2,
            };
            let _ = save_user_settings(&ctx.config.data_root, &ctx.settings.0);
        }
        MenuAction::ReloadPack => {
            let n = reload_texture_pack(&ctx.config, &mut ctx.voxel_mats, &mut ctx.images);
            ctx.session
                .notify(format!("Texture pack 32×32 recargado ({n} archivos)"));
        }
        MenuAction::Resume => {
            ctx.session.ui_mode = UiMode::Playing;
            ctx.session.cursor_locked = true;
            set_cursor_locked(&mut ctx.cursor_q, true);
        }
        MenuAction::SaveWorld => {
            if let Ok(p) = ctx.player_q.single() {
                let c = save_world_now(
                    &ctx.config,
                    &mut ctx.world,
                    p,
                    &ctx.clock,
                    &ctx.session,
                    &ctx.progress,
                );
                ctx.session.notify(format!("Mundo guardado ({c} chunks)"));
            }
        }
        MenuAction::ToggleGameMode => {
            if let Ok(mut p) = ctx.player_q.single_mut() {
                match ctx.session.game_mode {
                    GameMode::Survival => {
                        ctx.session.game_mode = GameMode::Creative;
                        p.inventory.populate_creative_hotbar();
                        ctx.inv_ui.creative_tab = true;
                    }
                    GameMode::Creative => {
                        ctx.session.game_mode = GameMode::Survival;
                        p.body.flying = false;
                        ctx.inv_ui.creative_tab = false;
                    }
                }
            }
        }
        MenuAction::SaveAndMenu => {
            ctx.menu_writer.write(ReturnToMenuMessage);
        }
        MenuAction::ContinueAfterEnding => {
            ctx.progress.dimension = DimensionId::Overworld;
            if let Ok(mut p) = ctx.player_q.single_mut() {
                p.body.pos = ctx.progress.overworld_return_pos;
                p.body.vel = [0.0; 3];
            }
            ctx.session.screen = AppScreen::Playing;
            ctx.session.ui_mode = UiMode::Playing;
            ctx.session.cursor_locked = true;
            set_cursor_locked(&mut ctx.cursor_q, true);
        }
        MenuAction::Quit => {
            if ctx.session.screen == AppScreen::Playing
                && let Ok(p) = ctx.player_q.single()
            {
                save_world_now(
                    &ctx.config,
                    &mut ctx.world,
                    p,
                    &ctx.clock,
                    &ctx.session,
                    &ctx.progress,
                );
            }
            ctx.exit_writer.write(AppExit::Success);
        }
    }
}

fn sync_menu_screens(
    session: Res<GameSession>,
    config: Res<GameConfig>,
    settings: Res<AppSettings>,
    progress: Res<WorldProgress>,
    mut draft: ResMut<NewWorldDraft>,
    mut main_q: Query<&mut Node, With<MainMenuRoot>>,
    mut sel_q: Query<&mut Node, (With<WorldSelectRoot>, Without<MainMenuRoot>)>,
    mut set_q: Query<
        &mut Node,
        (With<SettingsRoot>, Without<MainMenuRoot>, Without<WorldSelectRoot>),
    >,
    mut pause_q: Query<
        &mut Node,
        (
            With<PauseRoot>,
            Without<MainMenuRoot>,
            Without<WorldSelectRoot>,
            Without<SettingsRoot>,
        ),
    >,
    mut end_q: Query<
        &mut Node,
        (
            With<EndingRoot>,
            Without<MainMenuRoot>,
            Without<WorldSelectRoot>,
            Without<SettingsRoot>,
            Without<PauseRoot>,
        ),
    >,
    mut draft_text_q: Query<&mut Text, With<WorldDraftLabel>>,
    mut saved_btns_q: Query<
        (&SavedWorldButton, &mut Node),
        (
            Without<MainMenuRoot>,
            Without<WorldSelectRoot>,
            Without<SettingsRoot>,
            Without<PauseRoot>,
            Without<EndingRoot>,
        ),
    >,
    mut saved_labels_q: Query<(&SavedWorldLabel, &mut Text), Without<WorldDraftLabel>>,
    mut settings_text_q: Query<
        &mut Text,
        (With<SettingsValuesText>, Without<WorldDraftLabel>, Without<SavedWorldLabel>),
    >,
    mut pause_mode_q: Query<
        &mut Text,
        (
            With<PauseModeLabel>,
            Without<WorldDraftLabel>,
            Without<SavedWorldLabel>,
            Without<SettingsValuesText>,
        ),
    >,
    mut end_stats_q: Query<
        &mut Text,
        (
            With<EndingStatsText>,
            Without<WorldDraftLabel>,
            Without<SavedWorldLabel>,
            Without<SettingsValuesText>,
            Without<PauseModeLabel>,
        ),
    >,
) {
    let show = |b: bool| if b { Display::Flex } else { Display::None };

    if let Ok(mut n) = main_q.single_mut() {
        n.display = show(session.screen == AppScreen::MainMenu);
    }
    let in_sel = session.screen == AppScreen::WorldSelect;
    if let Ok(mut n) = sel_q.single_mut() {
        n.display = show(in_sel);
    }
    if in_sel {
        let worlds = list_saved_worlds(&config.saves_dir);
        draft.saved_folders = worlds.iter().take(4).map(|w| w.folder_name.clone()).collect();
        for (btn, mut node) in &mut saved_btns_q {
            node.display = show(btn.0 < worlds.len());
        }
        for (lbl, mut text) in &mut saved_labels_q {
            if let Some(w) = worlds.get(lbl.0) {
                let tag = if w.dragon_defeated { " [COMPLETADO]" } else { "" };
                text.0 = format!(
                    "{} — {} | Semilla {}{}",
                    w.display_name,
                    if w.creative_mode { "Creativo" } else { "Supervivencia" },
                    w.seed,
                    tag
                );
            }
        }
        if let Ok(mut t) = draft_text_q.single_mut() {
            let mode = if draft.creative { "Creativo" } else { "Supervivencia" };
            t.0 = format!(
                "Nuevo: \"{}\"  |  Semilla: {}  |  {}",
                PRESET_WORLDS[draft.preset_idx].1, draft.seed, mode
            );
        }
    }

    let in_set = matches!(session.screen, AppScreen::Settings { .. });
    if let Ok(mut n) = set_q.single_mut() {
        n.display = show(in_set);
    }
    if in_set && let Ok(mut t) = settings_text_q.single_mut() {
        t.0 = format!(
            "Pantalla completa: {}   |   Visión: {} chunks   |   FOV: {:.0}°\n\
             Sensibilidad: {:.4}   |   Cámara: {}",
            if settings.0.fullscreen { "SÍ" } else { "NO" },
            config.render_distance,
            config.fov_deg,
            config.mouse_sensitivity,
            session.perspective.name(),
        );
    }

    let in_pause = session.screen == AppScreen::Playing && session.ui_mode == UiMode::Paused;
    if let Ok(mut n) = pause_q.single_mut() {
        n.display = show(in_pause);
    }
    if in_pause && let Ok(mut t) = pause_mode_q.single_mut() {
        t.0 = format!(
            "Mundo: {}  •  {}  •  {}",
            config.world_name,
            progress.dimension.name(),
            if session.game_mode == GameMode::Creative {
                "Creativo"
            } else {
                "Supervivencia"
            }
        );
    }

    let in_end = session.screen == AppScreen::Ending;
    if let Ok(mut n) = end_q.single_mut() {
        n.display = show(in_end);
    }
    if in_end && let Ok(mut t) = end_stats_q.single_mut() {
        let mins = (progress.play_time_secs / 60.0).floor() as u64;
        let secs = (progress.play_time_secs % 60.0).floor() as u64;
        t.0 = format!(
            "Logro desbloqueado: ¡Cazador del Vacío!\n\
             Bloques minados: {}   |   Mobs derrotados: {}\n\
             Tiempo jugado: {:02}:{:02}   |   Inframundo: {}   |   El Fin: {}",
            progress.blocks_mined,
            progress.mobs_defeated,
            mins,
            secs,
            if progress.visited_nether { "Visitado" } else { "—" },
            if progress.visited_end { "Visitado" } else { "—" },
        );
    }
}
