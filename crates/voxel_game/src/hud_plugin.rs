use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::ui_widgets::Button as UiButton;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use voxel_core::furnace::{fuel_burn_ticks, smelt_output};
use voxel_core::inventory::{ItemStack, RECIPES};
use voxel_core::{section_to_world_y, world_to_chunk, y_to_section};

use crate::atlas_plugin::VoxelMaterials;
use crate::atmosphere_plugin::WorldClock;
use crate::simulation_plugin::save_world_now;
use crate::state::{GameConfig, GameMode, GameSession, Player, UiMode};
use crate::world_plugin::WorldResource;

#[derive(Component)]
struct MiningBarRoot;

#[derive(Component)]
struct MiningBarFill;

#[derive(Component)]
struct HotbarSlotBorder(usize);

#[derive(Component)]
struct HotbarSlotSwatch(usize);

#[derive(Component)]
struct HotbarSlotCount(usize);

#[derive(Component)]
struct SelectedItemLabel;

#[derive(Component)]
struct StatusBannerText;

#[derive(Component)]
struct HealthBarFill;

#[derive(Component)]
struct HungerBarFill;

#[derive(Component)]
struct BreathBarRoot;

#[derive(Component)]
struct BreathBarFill;

#[derive(Component)]
struct DebugHudText;

#[derive(Component)]
struct CraftingOverlayRoot;

#[derive(Component)]
struct CraftingHeaderText;

#[derive(Component)]
struct CraftingBagText;

#[derive(Component)]
struct CraftRecipeButton(usize);

#[derive(Component)]
struct FurnaceOverlayRoot;

#[derive(Component)]
struct FurnaceSlotsText;

#[derive(Component)]
struct FurnaceFireFill;

#[derive(Component)]
struct FurnaceCookFill;

#[derive(Component)]
struct FurnaceButton(FurnaceAction);

#[derive(Copy, Clone, Debug)]
enum FurnaceAction {
    LoadInput,
    LoadFuel,
    TakeOutput,
    EmptyAll,
}

#[derive(Component)]
struct PauseOverlayRoot;

#[derive(Component)]
struct PauseButton(PauseAction);

#[derive(Copy, Clone, Debug)]
enum PauseAction {
    Resume,
    Save,
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud).add_systems(
            Update,
            (
                update_hotbar_and_bars,
                update_debug_hud,
                update_overlays,
                update_furnace_overlay,
            ),
        );
    }
}

fn setup_hud(mut commands: Commands) {
    // 1. Mira central (crosshair)
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            width: Val::Px(14.0),
            height: Val::Px(2.0),
            margin: UiRect {
                left: Val::Px(-7.0),
                top: Val::Px(-1.0),
                ..default()
            },
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            width: Val::Px(2.0),
            height: Val::Px(14.0),
            margin: UiRect {
                left: Val::Px(-1.0),
                top: Val::Px(-7.0),
                ..default()
            },
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
    ));

    // 2. Barra de progreso de minado
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: Val::Px(76.0),
                height: Val::Px(6.0),
                margin: UiRect {
                    left: Val::Px(-38.0),
                    top: Val::Px(18.0),
                    ..default()
                },
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.05, 0.78)),
            MiningBarRoot,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: Val::Percent(0.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.95, 0.82, 0.25)),
                MiningBarFill,
            ));
        });

    // 3. Banner temporal de estado (arriba al centro)
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.96, 0.72)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(18.0),
            left: Val::Percent(30.0),
            ..default()
        },
        StatusBannerText,
    ));

    // 4. Panel F3 de depuración (arriba izquierda)
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(13.0),
            ..default()
        },
        TextColor(Color::WHITE),
        BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.65)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            padding: UiRect::all(Val::Px(8.0)),
            display: Display::None,
            ..default()
        },
        DebugHudText,
    ));

    // 5. Contenedor inferior: nombre de ítem, barras de vida/hambre/oxígeno y hotbar
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(14.0),
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|root| {
            root.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                SelectedItemLabel,
            ));

            root.spawn((
                Node {
                    width: Val::Px(220.0),
                    height: Val::Px(7.0),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.1, 0.2, 0.75)),
                BreathBarRoot,
            ))
            .with_children(|b| {
                b.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.32, 0.78, 1.0)),
                    BreathBarFill,
                ));
            });

            root.spawn(Node {
                width: Val::Px(460.0),
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|bars| {
                bars.spawn((
                    Node {
                        width: Val::Px(190.0),
                        height: Val::Px(12.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BorderColor::all(Color::BLACK),
                    BackgroundColor(Color::srgba(0.12, 0.04, 0.04, 0.85)),
                ))
                .with_children(|hp| {
                    hp.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.86, 0.20, 0.20)),
                        HealthBarFill,
                    ));
                });
                bars.spawn((
                    Node {
                        width: Val::Px(190.0),
                        height: Val::Px(12.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BorderColor::all(Color::BLACK),
                    BackgroundColor(Color::srgba(0.14, 0.08, 0.04, 0.85)),
                ))
                .with_children(|hg| {
                    hg.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.84, 0.56, 0.16)),
                        HungerBarFill,
                    ));
                });
            });

            root.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(4.0),
                    padding: UiRect::all(Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.78)),
            ))
            .with_children(|bar| {
                for i in 0..9 {
                    bar.spawn((
                        Node {
                            width: Val::Px(46.0),
                            height: Val::Px(46.0),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderColor::all(Color::srgba(0.5, 0.5, 0.55, 0.5)),
                        BackgroundColor(Color::srgba(0.16, 0.18, 0.22, 0.82)),
                        HotbarSlotBorder(i),
                    ))
                    .with_children(|slot| {
                        slot.spawn((
                            Node {
                                width: Val::Px(26.0),
                                height: Val::Px(26.0),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            HotbarSlotSwatch(i),
                        ));
                        slot.spawn((
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(11.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            Node {
                                position_type: PositionType::Absolute,
                                bottom: Val::Px(2.0),
                                right: Val::Px(4.0),
                                ..default()
                            },
                            HotbarSlotCount(i),
                        ));
                    });
                }
            });
        });

    // 6. Overlay de Inventario y Crafteo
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
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.62)),
            CraftingOverlayRoot,
        ))
        .with_children(|bg| {
            bg.spawn((
                Node {
                    width: Val::Px(680.0),
                    max_height: Val::Percent(82.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(20.0)),
                    row_gap: Val::Px(12.0),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.45, 0.52, 0.62)),
                BackgroundColor(Color::srgba(0.11, 0.13, 0.17, 0.96)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("Inventario y Crafteo (2×2)"),
                    TextFont {
                        font_size: FontSize::Px(20.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    CraftingHeaderText,
                ));

                panel.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.84, 0.88, 0.94)),
                    CraftingBagText,
                ));

                panel.spawn((
                    Text::new("Recetas disponibles (clic para fabricar):"),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.84, 0.42)),
                ));

                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|grid| {
                        for (idx, recipe) in RECIPES.iter().enumerate() {
                            grid.spawn((
                                UiButton,
                                Node {
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                BorderColor::all(Color::srgb(0.35, 0.42, 0.5)),
                                BackgroundColor(Color::srgb(0.18, 0.22, 0.28)),
                                CraftRecipeButton(idx),
                            ))
                            .observe(on_craft_button_click)
                            .with_children(|btn| {
                                btn.spawn((
                                    Text::new(recipe.name),
                                    TextFont {
                                        font_size: FontSize::Px(12.0),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                        }
                    });

                panel.spawn((
                    Text::new("Pulsa E o ESC para volver al juego"),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.68, 0.72, 0.80)),
                ));
            });
        });

    // 7. Overlay de Horno (clic derecho sobre Horno)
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
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.62)),
            FurnaceOverlayRoot,
        ))
        .with_children(|bg| {
            bg.spawn((
                Node {
                    width: Val::Px(480.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(22.0)),
                    row_gap: Val::Px(12.0),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.84, 0.52, 0.24)),
                BackgroundColor(Color::srgba(0.12, 0.11, 0.11, 0.96)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("Horno de fundición"),
                    TextFont {
                        font_size: FontSize::Px(20.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.84, 0.45)),
                ));

                panel.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    FurnaceSlotsText,
                ));

                // Barra de fuego
                panel.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(10.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BorderColor::all(Color::BLACK),
                    BackgroundColor(Color::srgb(0.18, 0.12, 0.10)),
                ))
                .with_children(|f| {
                    f.spawn((
                        Node {
                            width: Val::Percent(0.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.98, 0.48, 0.12)),
                        FurnaceFireFill,
                    ));
                });

                // Barra de progreso de fundición
                panel.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(12.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BorderColor::all(Color::BLACK),
                    BackgroundColor(Color::srgb(0.14, 0.16, 0.18)),
                ))
                .with_children(|c| {
                    c.spawn((
                        Node {
                            width: Val::Percent(0.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.95, 0.84, 0.28)),
                        FurnaceCookFill,
                    ));
                });

                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|row| {
                        for (label, action) in [
                            ("Cargar mineral/comida", FurnaceAction::LoadInput),
                            ("Cargar combustible", FurnaceAction::LoadFuel),
                            ("Recoger resultado", FurnaceAction::TakeOutput),
                            ("Vaciar horno", FurnaceAction::EmptyAll),
                        ] {
                            row.spawn((
                                UiButton,
                                Node {
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                BorderColor::all(Color::srgb(0.65, 0.48, 0.30)),
                                BackgroundColor(Color::srgb(0.26, 0.20, 0.16)),
                                FurnaceButton(action),
                            ))
                            .observe(on_furnace_button_click)
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(label),
                                    TextFont {
                                        font_size: FontSize::Px(13.0),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                        }
                    });

                panel.spawn((
                    Text::new("Pulsa E o ESC para cerrar (sigue fundiendo en segundo plano)"),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.70, 0.72, 0.76)),
                ));
            });
        });

    // 8. Overlay de Pausa (ESC)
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
            PauseOverlayRoot,
        ))
        .with_children(|bg| {
            bg.spawn((
                Node {
                    width: Val::Px(440.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(24.0)),
                    row_gap: Val::Px(12.0),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.45, 0.52, 0.62)),
                BackgroundColor(Color::srgba(0.10, 0.12, 0.16, 0.96)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("VOXELCRAFT v0.2.0 — PAUSA"),
                    TextFont {
                        font_size: FontSize::Px(22.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));

                for (label, action) in [
                    ("Reanudar", PauseAction::Resume),
                    ("Guardar mundo (F6)", PauseAction::Save),
                ] {
                    panel
                        .spawn((
                            UiButton,
                            Node {
                                width: Val::Px(240.0),
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BorderColor::all(Color::srgb(0.55, 0.65, 0.78)),
                            BackgroundColor(Color::srgb(0.20, 0.28, 0.38)),
                            PauseButton(action),
                        ))
                        .observe(on_pause_button_click)
                        .with_children(|b| {
                            b.spawn((
                                Text::new(label),
                                TextFont {
                                    font_size: FontSize::Px(15.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                }

                panel.spawn((
                    Text::new(
                        "WASD: Mover  |  Espacio: Saltar/Nadar  |  Shift: Agacharse\n\
                         Ctrl: Correr  |  Clic Izq: Minar / Atacar  |  Clic Der: Usar/Colocar\n\
                         1-9/Rueda: Hotbar  |  Q: Soltar ítem  |  E: Inventario\n\
                         G: Creativo  |  F: Volar  |  F3: Debug  |  F5: Texturas\n\
                         F6: Guardar  |  F7: Zombi (Shift+F7: Vaca)  |  T: Ciclo  |  [ / ]: RD",
                    ),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.76, 0.80, 0.88)),
                ));
            });
        });
}

fn on_craft_button_click(
    click: On<PointerClick>,
    btns: Query<&CraftRecipeButton>,
    mut session: ResMut<GameSession>,
    mut player_q: Query<&mut Player>,
) {
    if !matches!(session.ui_mode, UiMode::Inventory | UiMode::CraftingTable) {
        return;
    }
    let Ok(btn) = btns.get(click.entity) else {
        return;
    };
    let has_table = session.ui_mode == UiMode::CraftingTable;
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };

    let recipe = &RECIPES[btn.0];
    if player
        .inventory
        .craft_recipe_from_inventory(recipe, has_table)
    {
        session.notify(format!("Fabricado: {}", recipe.name));
    } else if recipe.requires_3x3 && !has_table {
        session.notify("Necesitas usar una Mesa de trabajo (clic derecho)");
    } else {
        session.notify("Materiales insuficientes");
    }
}

fn on_furnace_button_click(
    click: On<PointerClick>,
    btns: Query<&FurnaceButton>,
    mut session: ResMut<GameSession>,
    mut world: ResMut<WorldResource>,
    mut player_q: Query<&mut Player>,
) {
    let UiMode::Furnace(pos) = session.ui_mode else {
        return;
    };
    let Ok(btn) = btns.get(click.entity) else {
        return;
    };
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let fstate = world.furnaces.entry(pos).or_default();

    match btn.0 {
        FurnaceAction::LoadInput => {
            let candidate = player
                .inventory
                .slots
                .iter()
                .flatten()
                .find(|s| smelt_output(s.item).is_some())
                .copied();
            if let Some(stack) = candidate {
                if let Some(cur) = &mut fstate.input {
                    if cur.item == stack.item && cur.count < stack.item.def().max_stack {
                        let space = stack.item.def().max_stack - cur.count;
                        let move_n = space.min(stack.count);
                        cur.count += move_n;
                        player.inventory.remove_item(stack.item, move_n);
                        session.notify(format!("Añadido {}×{move_n}", stack.item.def().name));
                    } else {
                        session.notify("La entrada ya contiene otro material");
                    }
                } else {
                    fstate.input = Some(ItemStack::new(stack.item, stack.count));
                    player.inventory.remove_item(stack.item, stack.count);
                    session.notify(format!("Cargado {}×{}", stack.item.def().name, stack.count));
                }
            } else {
                session.notify("No tienes minerales, arena, troncos ni carne cruda");
            }
        }
        FurnaceAction::LoadFuel => {
            let candidate = player
                .inventory
                .slots
                .iter()
                .flatten()
                .find(|s| fuel_burn_ticks(s.item).is_some())
                .copied();
            if let Some(stack) = candidate {
                if let Some(cur) = &mut fstate.fuel {
                    if cur.item == stack.item && cur.count < stack.item.def().max_stack {
                        let space = stack.item.def().max_stack - cur.count;
                        let move_n = space.min(stack.count);
                        cur.count += move_n;
                        player.inventory.remove_item(stack.item, move_n);
                        session.notify(format!("Combustible añadido: {}×{move_n}", stack.item.def().name));
                    } else {
                        session.notify("El espacio de combustible está ocupado");
                    }
                } else {
                    fstate.fuel = Some(ItemStack::new(stack.item, stack.count));
                    player.inventory.remove_item(stack.item, stack.count);
                    session.notify(format!("Combustible cargado: {}", stack.item.def().name));
                }
            } else {
                session.notify("Necesitas carbón, tablones, palos o cubo de lava");
            }
        }
        FurnaceAction::TakeOutput => {
            if let Some(out) = fstate.output.take() {
                let left = player.inventory.add_item(out.item, out.count);
                if left > 0 {
                    fstate.output = Some(ItemStack::new(out.item, left));
                }
                session.notify(format!("Recogido {}×{}", out.item.def().name, out.count - left));
            }
        }
        FurnaceAction::EmptyAll => {
            for stack in fstate.drain_all() {
                player.inventory.add_item(stack.item, stack.count);
            }
            session.notify("Horno vaciado");
        }
    }
}

fn on_pause_button_click(
    click: On<PointerClick>,
    btns: Query<&PauseButton>,
    mut session: ResMut<GameSession>,
    config: Res<GameConfig>,
    mut world: ResMut<WorldResource>,
    clock: Res<WorldClock>,
    player_q: Query<&Player>,
    mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if session.ui_mode != UiMode::Paused {
        return;
    }
    let Ok(btn) = btns.get(click.entity) else {
        return;
    };
    match btn.0 {
        PauseAction::Resume => {
            session.ui_mode = UiMode::Playing;
            session.cursor_locked = true;
            if let Ok(mut c) = cursor_q.single_mut() {
                c.visible = false;
                c.grab_mode = CursorGrabMode::Locked;
            }
        }
        PauseAction::Save => {
            if let Ok(player) = player_q.single() {
                let count = save_world_now(&config, &mut world, player, &clock, &session);
                session.notify(format!("Mundo guardado ({count} chunks)"));
            }
        }
    }
}

fn update_hotbar_and_bars(
    session: Res<GameSession>,
    player_q: Query<&Player>,
    mut slot_borders: Query<(&HotbarSlotBorder, &mut BorderColor)>,
    mut slot_swatches: Query<(&HotbarSlotSwatch, &mut BackgroundColor)>,
    mut slot_counts: Query<(&HotbarSlotCount, &mut Text)>,
    mut selected_label: Query<
        &mut Text,
        (
            With<SelectedItemLabel>,
            Without<HotbarSlotCount>,
            Without<StatusBannerText>,
        ),
    >,
    mut banner_text: Query<
        &mut Text,
        (
            With<StatusBannerText>,
            Without<HotbarSlotCount>,
            Without<SelectedItemLabel>,
        ),
    >,
    mut mining_root: Query<&mut Node, With<MiningBarRoot>>,
    mut mining_fill: Query<&mut Node, (With<MiningBarFill>, Without<MiningBarRoot>)>,
    mut hp_fill: Query<
        &mut Node,
        (With<HealthBarFill>, Without<MiningBarRoot>, Without<MiningBarFill>),
    >,
    mut hg_fill: Query<
        &mut Node,
        (
            With<HungerBarFill>,
            Without<MiningBarRoot>,
            Without<MiningBarFill>,
            Without<HealthBarFill>,
        ),
    >,
    mut breath_root: Query<
        &mut Node,
        (
            With<BreathBarRoot>,
            Without<MiningBarRoot>,
            Without<MiningBarFill>,
            Without<HealthBarFill>,
            Without<HungerBarFill>,
        ),
    >,
    mut breath_fill: Query<
        &mut Node,
        (
            With<BreathBarFill>,
            Without<MiningBarRoot>,
            Without<MiningBarFill>,
            Without<HealthBarFill>,
            Without<HungerBarFill>,
            Without<BreathBarRoot>,
        ),
    >,
) {
    let Ok(player) = player_q.single() else {
        return;
    };

    for (idx, mut bc) in &mut slot_borders {
        *bc = if idx.0 == player.inventory.selected_hotbar {
            BorderColor::all(Color::srgb(1.0, 0.92, 0.45))
        } else {
            BorderColor::all(Color::srgba(0.5, 0.5, 0.55, 0.45))
        };
    }

    for (idx, mut bg) in &mut slot_swatches {
        if let Some(stack) = player.inventory.slots.get(idx.0).copied().flatten() {
            let [r, g, b, a] = stack.item.def().preview_color;
            bg.0 = Color::srgba_u8(r, g, b, a);
        } else {
            bg.0 = Color::NONE;
        }
    }

    for (idx, mut txt) in &mut slot_counts {
        if let Some(stack) = player.inventory.slots.get(idx.0).copied().flatten() {
            txt.0 = if stack.count > 1 {
                stack.count.to_string()
            } else {
                String::new()
            };
        } else {
            txt.0.clear();
        }
    }

    if let Ok(mut label) = selected_label.single_mut() {
        label.0 = player
            .inventory
            .selected_stack()
            .map(|s| {
                if let Some(dur) = s.durability {
                    format!("{} ({dur})", s.item.def().name)
                } else {
                    s.item.def().name.to_string()
                }
            })
            .unwrap_or_default();
    }

    if let Ok(mut banner) = banner_text.single_mut() {
        banner.0 = session
            .status_banner
            .as_ref()
            .map(|(m, _)| m.clone())
            .unwrap_or_default();
    }

    if let (Ok(mut root), Ok(mut fill)) = (mining_root.single_mut(), mining_fill.single_mut()) {
        if player.breaking_block.is_some() && player.break_progress > 0.01 {
            root.display = Display::Flex;
            fill.width = Val::Percent((player.break_progress * 100.0).clamp(0.0, 100.0));
        } else {
            root.display = Display::None;
        }
    }

    if let Ok(mut hp) = hp_fill.single_mut() {
        hp.width = Val::Percent((player.health / 20.0 * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut hg) = hg_fill.single_mut() {
        hg.width = Val::Percent((player.hunger / 20.0 * 100.0).clamp(0.0, 100.0));
    }
    if let (Ok(mut br), Ok(mut bf)) = (breath_root.single_mut(), breath_fill.single_mut()) {
        if player.body.eye_in_water {
            br.display = Display::Flex;
            bf.width = Val::Percent((player.air / 10.0 * 100.0).clamp(0.0, 100.0));
        } else {
            br.display = Display::None;
        }
    }
}

fn update_debug_hud(
    diagnostics: Res<DiagnosticsStore>,
    session: Res<GameSession>,
    config: Res<GameConfig>,
    clock: Res<WorldClock>,
    world: Res<WorldResource>,
    mats: Res<VoxelMaterials>,
    player_q: Query<&Player>,
    mut text_q: Query<(&mut Text, &mut Node), With<DebugHudText>>,
) {
    let Ok((mut txt, mut node)) = text_q.single_mut() else {
        return;
    };
    if !session.show_debug {
        node.display = Display::None;
        return;
    }
    node.display = Display::Flex;

    let Ok(player) = player_q.single() else {
        return;
    };
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);
    let ms = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);

    let bx = player.body.pos[0].floor() as i32;
    let by = player.body.pos[1].floor() as i32;
    let bz = player.body.pos[2].floor() as i32;
    let (cx, cz) = world_to_chunk(bx, bz);
    let sy = y_to_section(by).map(|(s, _)| s).unwrap_or(0);
    let biome = world.data.get_biome(bx, bz);
    let (sky, blk) = world.data.get_light(bx, by + 1, bz);

    let mode = match session.game_mode {
        GameMode::Survival => "Supervivencia",
        GameMode::Creative => "Creativo",
    };

    txt.0 = format!(
        "VoxelCraft v0.2.0 (Greedy Meshing + Bevy 0.20.1)\n\
         FPS: {fps:.1} ({ms:.2} ms)\n\
         XYZ: {:.2} / {:.2} / {:.2}\n\
         Chunk: ({cx}, {cz})  Subchunk: {sy} (Y={})\n\
         Bioma: {}  Luz: sky={sky} / blk={blk}\n\
         Chunks: {}  Mallas: {}  Hornos: {}  Cola sim: {}\n\
         Modo: {mode}  Día {} ({})  RD: {}\n\
         Pack externo: {} overrides",
        player.body.pos[0],
        player.body.pos[1],
        player.body.pos[2],
        section_to_world_y(sy, 0),
        biome.name(),
        world.data.chunks.len(),
        world.active_meshes,
        world.furnaces.len(),
        world.pending_updates.len(),
        clock.day(),
        clock.clock_label(),
        config.render_distance,
        mats.overrides_loaded,
    );
}

fn update_overlays(
    session: Res<GameSession>,
    player_q: Query<&Player>,
    mut craft_root: Query<&mut Node, With<CraftingOverlayRoot>>,
    mut pause_root: Query<&mut Node, (With<PauseOverlayRoot>, Without<CraftingOverlayRoot>)>,
    mut craft_header: Query<&mut Text, With<CraftingHeaderText>>,
    mut craft_bag: Query<&mut Text, (With<CraftingBagText>, Without<CraftingHeaderText>)>,
    mut recipe_btns: Query<(&CraftRecipeButton, &mut BackgroundColor, &mut BorderColor)>,
) {
    let in_craft = matches!(session.ui_mode, UiMode::Inventory | UiMode::CraftingTable);
    let has_table = session.ui_mode == UiMode::CraftingTable;

    if let Ok(mut node) = craft_root.single_mut() {
        node.display = if in_craft { Display::Flex } else { Display::None };
    }
    if let Ok(mut node) = pause_root.single_mut() {
        node.display = if session.ui_mode == UiMode::Paused {
            Display::Flex
        } else {
            Display::None
        };
    }

    if !in_craft {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };

    if let Ok(mut hdr) = craft_header.single_mut() {
        hdr.0 = if has_table {
            "Mesa de trabajo (3×3) e Inventario".into()
        } else {
            "Inventario y Crafteo (2×2)".into()
        };
    }

    if let Ok(mut bag) = craft_bag.single_mut() {
        let mut items = Vec::new();
        for stack in player.inventory.slots.iter().flatten() {
            items.push(format!("{}×{}", stack.item.def().name, stack.count));
        }
        bag.0 = format!("Mochila: {}", items.join("  •  "));
    }

    for (btn, mut bg, mut bc) in &mut recipe_btns {
        let recipe = &RECIPES[btn.0];
        let available = player.inventory.can_craft_recipe(recipe, has_table);
        if available {
            bg.0 = Color::srgb(0.20, 0.42, 0.24);
            *bc = BorderColor::all(Color::srgb(0.55, 0.90, 0.58));
        } else {
            bg.0 = Color::srgb(0.16, 0.17, 0.20);
            *bc = BorderColor::all(Color::srgb(0.32, 0.34, 0.38));
        }
    }
}

fn update_furnace_overlay(
    session: Res<GameSession>,
    world: Res<WorldResource>,
    mut root_q: Query<&mut Node, With<FurnaceOverlayRoot>>,
    mut text_q: Query<&mut Text, With<FurnaceSlotsText>>,
    mut fire_q: Query<&mut Node, (With<FurnaceFireFill>, Without<FurnaceOverlayRoot>)>,
    mut cook_q: Query<
        &mut Node,
        (
            With<FurnaceCookFill>,
            Without<FurnaceOverlayRoot>,
            Without<FurnaceFireFill>,
        ),
    >,
) {
    let Ok(mut root) = root_q.single_mut() else {
        return;
    };
    let UiMode::Furnace(pos) = session.ui_mode else {
        root.display = Display::None;
        return;
    };
    root.display = Display::Flex;

    let default_state = voxel_core::furnace::FurnaceState::default();
    let fstate = world.furnaces.get(&pos).unwrap_or(&default_state);

    let fmt_slot = |s: Option<ItemStack>| -> String {
        s.map(|st| format!("{} ×{}", st.item.def().name, st.count))
            .unwrap_or_else(|| "Vacío".into())
    };

    if let Ok(mut txt) = text_q.single_mut() {
        txt.0 = format!(
            "Entrada: {}    Combustible: {}\nSalida: {}    Estado: {}",
            fmt_slot(fstate.input),
            fmt_slot(fstate.fuel),
            fmt_slot(fstate.output),
            if fstate.is_lit() { "Encendido" } else { "Apagado" },
        );
    }
    if let Ok(mut fire) = fire_q.single_mut() {
        fire.width = Val::Percent(fstate.burn_progress() * 100.0);
    }
    if let Ok(mut cook) = cook_q.single_mut() {
        cook.width = Val::Percent(fstate.cook_progress() * 100.0);
    }
}
