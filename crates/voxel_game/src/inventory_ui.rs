use bevy::picking::events::{PointerClick, PointerOut, PointerOver};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use voxel_core::inventory::{
    CREATIVE_CATALOG, ItemStack, RECIPES, click_item_slot, match_crafting_grid,
};
use voxel_core::item_atlas::{hud_icons, item_sprite_index};

use crate::atlas_plugin::VoxelMaterials;
use crate::state::{
    AppScreen, GameMode, GameSession, InventoryUiState, Player, UiMode, WorldProgress,
};
use crate::world_plugin::WorldResource;

const SLOT_SIZE: f32 = 44.0;
const ICON_SIZE: f32 = 34.0;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum SlotKind {
    Inv(usize),
    Craft(usize),
    CraftOutput,
    FurnaceInput,
    FurnaceFuel,
    FurnaceOutput,
}

#[derive(Component)]
struct InvSlot(SlotKind);

#[derive(Component)]
struct SlotIcon(SlotKind);

#[derive(Component)]
struct SlotCount(SlotKind);

#[derive(Component)]
struct InvOverlayRoot;

#[derive(Component)]
struct InvTitleText;

#[derive(Component)]
struct InvProgressText;

#[derive(Component)]
struct InvCraftRow2;

#[derive(Component)]
struct InvCraftSection;

#[derive(Component)]
struct InvFurnaceSection;

#[derive(Component)]
struct InvFurnaceFlame;

#[derive(Component)]
struct InvFurnaceArrow;

#[derive(Component)]
struct InvRecipePanel;

#[derive(Component)]
struct InvCreativePanel;

#[derive(Component)]
struct RecipeQuickButton(usize);

#[derive(Component)]
struct CreativePickButton(usize);

#[derive(Component)]
struct FloatingCursorRoot;

#[derive(Component)]
struct FloatingCursorIcon;

#[derive(Component)]
struct FloatingCursorCount;

#[derive(Component)]
struct HoverTooltipRoot;

#[derive(Component)]
struct HoverTooltipText;

pub struct InventoryUiPlugin;

impl Plugin for InventoryUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_inventory_ui).add_systems(
            Update,
            (sync_inventory_ui, update_floating_cursor_and_tooltip),
        );
    }
}

fn spawn_slot(
    parent: &mut ChildSpawnerCommands,
    kind: SlotKind,
    atlas_img: &Handle<Image>,
    atlas_layout: &Handle<TextureAtlasLayout>,
) {
    parent
        .spawn((
            Node {
                width: Val::Px(SLOT_SIZE),
                height: Val::Px(SLOT_SIZE),
                border: UiRect::all(Val::Px(2.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor::all(Color::srgb(0.24, 0.24, 0.26)),
            BackgroundColor(Color::srgb(0.54, 0.54, 0.56)),
            InvSlot(kind),
        ))
        .observe(on_slot_click)
        .observe(on_slot_hover)
        .observe(on_slot_out)
        .with_children(|s| {
            s.spawn((
                ImageNode::from_atlas_image(
                    atlas_img.clone(),
                    TextureAtlas {
                        layout: atlas_layout.clone(),
                        index: 1,
                    },
                ),
                Node {
                    width: Val::Px(ICON_SIZE),
                    height: Val::Px(ICON_SIZE),
                    display: Display::None,
                    ..default()
                },
                Pickable::IGNORE,
                SlotIcon(kind),
            ));
            s.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(1.0),
                    right: Val::Px(3.0),
                    ..default()
                },
                Pickable::IGNORE,
                SlotCount(kind),
            ));
        });
}

fn setup_inventory_ui(mut commands: Commands, voxel_mats: Res<VoxelMaterials>) {
    let img = &voxel_mats.item_atlas_image;
    let layout = &voxel_mats.item_atlas_layout;

    // Overlay principal del inventario / mesa / horno
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.62)),
            GlobalZIndex(20),
            InvOverlayRoot,
        ))
        .with_children(|bg| {
            // --- Panel lateral izquierdo: Libro de recetas (Supervivencia) ---
            bg.spawn((
                Node {
                    width: Val::Px(250.0),
                    max_height: Val::Px(460.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(10.0)),
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.90, 0.90, 0.92)),
                BackgroundColor(Color::srgb(0.76, 0.76, 0.78)),
                InvRecipePanel,
            ))
            .with_children(|book| {
                book.spawn((
                    Text::new("Libro de Recetas"),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.14, 0.14, 0.16)),
                ));
                book.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(4.0),
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|grid| {
                    for (idx, recipe) in RECIPES.iter().enumerate() {
                        grid.spawn((
                            Node {
                                width: Val::Px(38.0),
                                height: Val::Px(38.0),
                                border: UiRect::all(Val::Px(2.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BorderColor::all(Color::srgb(0.30, 0.30, 0.34)),
                            BackgroundColor(Color::srgb(0.56, 0.56, 0.58)),
                            RecipeQuickButton(idx),
                        ))
                        .observe(on_recipe_quick_click)
                        .observe(on_recipe_hover)
                        .observe(on_slot_out)
                        .with_children(|btn| {
                            btn.spawn((
                                ImageNode::from_atlas_image(
                                    img.clone(),
                                    TextureAtlas {
                                        layout: layout.clone(),
                                        index: item_sprite_index(recipe.output),
                                    },
                                ),
                                Node {
                                    width: Val::Px(28.0),
                                    height: Val::Px(28.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                        });
                    }
                });
            });

            // --- Panel lateral izquierdo alternativo: Catálogo Creativo ---
            bg.spawn((
                Node {
                    width: Val::Px(250.0),
                    max_height: Val::Px(460.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(10.0)),
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(3.0)),
                    display: Display::None,
                    ..default()
                },
                BorderColor::all(Color::srgb(0.92, 0.88, 0.62)),
                BackgroundColor(Color::srgb(0.76, 0.76, 0.78)),
                InvCreativePanel,
            ))
            .with_children(|cat| {
                cat.spawn((
                    Text::new("Catálogo Creativo"),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.14, 0.14, 0.16)),
                ));
                cat.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(3.0),
                    row_gap: Val::Px(3.0),
                    ..default()
                })
                .with_children(|grid| {
                    for (idx, &item) in CREATIVE_CATALOG.iter().enumerate() {
                        grid.spawn((
                            Node {
                                width: Val::Px(34.0),
                                height: Val::Px(34.0),
                                border: UiRect::all(Val::Px(1.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BorderColor::all(Color::srgb(0.28, 0.28, 0.30)),
                            BackgroundColor(Color::srgb(0.54, 0.54, 0.56)),
                            CreativePickButton(idx),
                        ))
                        .observe(on_creative_pick_click)
                        .observe(on_creative_hover)
                        .observe(on_slot_out)
                        .with_children(|btn| {
                            btn.spawn((
                                ImageNode::from_atlas_image(
                                    img.clone(),
                                    TextureAtlas {
                                        layout: layout.clone(),
                                        index: item_sprite_index(item),
                                    },
                                ),
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(26.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                        });
                    }
                });
            });

            // --- Panel principal estilo Minecraft gris piedra biselado ---
            bg.spawn((
                Node {
                    width: Val::Px(460.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(14.0)),
                    row_gap: Val::Px(10.0),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.92, 0.92, 0.94)),
                BackgroundColor(Color::srgb(0.77, 0.77, 0.79)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("Inventario"),
                    TextFont {
                        font_size: FontSize::Px(17.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.16, 0.16, 0.18)),
                    InvTitleText,
                ));

                // Sección superior: Retrato + Progreso + Cuadrícula de crafteo 2×2 / 3×3
                panel
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            padding: UiRect::bottom(Val::Px(6.0)),
                            ..default()
                        },
                        InvCraftSection,
                    ))
                    .with_children(|top| {
                        // Retrato y meta
                        top.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            ..default()
                        })
                        .with_children(|id_box| {
                            id_box
                                .spawn((
                                    Node {
                                        width: Val::Px(74.0),
                                        height: Val::Px(74.0),
                                        border: UiRect::all(Val::Px(2.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BorderColor::all(Color::srgb(0.32, 0.32, 0.36)),
                                    BackgroundColor(Color::srgb(0.12, 0.13, 0.18)),
                                ))
                                .with_children(|p| {
                                    p.spawn((
                                        ImageNode::from_atlas_image(
                                            img.clone(),
                                            TextureAtlas {
                                                layout: layout.clone(),
                                                index: hud_icons::PLAYER_PORTRAIT,
                                            },
                                        ),
                                        Node {
                                            width: Val::Px(62.0),
                                            height: Val::Px(62.0),
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ));
                                });
                            id_box.spawn((
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(11.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.16, 0.16, 0.18)),
                                InvProgressText,
                            ));
                        });

                        // Cuadrícula de crafteo 3×3 (fila 2 y col 2 se ocultan en modo 2×2)
                        top.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|craft| {
                            craft
                                .spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(2.0),
                                    ..default()
                                })
                                .with_children(|rows| {
                                    for r in 0..3 {
                                        let mut row_ec = rows.spawn(Node {
                                            flex_direction: FlexDirection::Row,
                                            column_gap: Val::Px(2.0),
                                            ..default()
                                        });
                                        if r == 2 {
                                            row_ec.insert(InvCraftRow2);
                                        }
                                        row_ec.with_children(|rc| {
                                            for c in 0..3 {
                                                let idx = r * 3 + c;
                                                spawn_slot(rc, SlotKind::Craft(idx), img, layout);
                                            }
                                        });
                                    }
                                });
                            craft.spawn((
                                ImageNode::from_atlas_image(
                                    img.clone(),
                                    TextureAtlas {
                                        layout: layout.clone(),
                                        index: hud_icons::ARROW_FULL,
                                    },
                                ),
                                Node {
                                    width: Val::Px(28.0),
                                    height: Val::Px(28.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                            spawn_slot(craft, SlotKind::CraftOutput, img, layout);
                        });
                    });

                // Sección superior alternativa: Horno gráfico
                panel
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(22.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                            display: Display::None,
                            ..default()
                        },
                        InvFurnaceSection,
                    ))
                    .with_children(|f| {
                        f.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|col| {
                            spawn_slot(col, SlotKind::FurnaceInput, img, layout);
                            col.spawn((
                                ImageNode::from_atlas_image(
                                    img.clone(),
                                    TextureAtlas {
                                        layout: layout.clone(),
                                        index: hud_icons::FLAME_EMPTY,
                                    },
                                ),
                                Node {
                                    width: Val::Px(30.0),
                                    height: Val::Px(30.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                                InvFurnaceFlame,
                            ));
                            spawn_slot(col, SlotKind::FurnaceFuel, img, layout);
                        });

                        f.spawn((
                            ImageNode::from_atlas_image(
                                img.clone(),
                                TextureAtlas {
                                    layout: layout.clone(),
                                    index: hud_icons::ARROW_EMPTY,
                                },
                            ),
                            Node {
                                width: Val::Px(38.0),
                                height: Val::Px(38.0),
                                ..default()
                            },
                            Pickable::IGNORE,
                            InvFurnaceArrow,
                        ));

                        spawn_slot(f, SlotKind::FurnaceOutput, img, layout);
                    });

                // Mochila principal 3×9 (`slots[9..36]`)
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(3.0),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|bag| {
                        for r in 0..3 {
                            bag.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(3.0),
                                ..default()
                            })
                            .with_children(|row| {
                                for c in 0..9 {
                                    spawn_slot(row, SlotKind::Inv(9 + r * 9 + c), img, layout);
                                }
                            });
                        }
                    });

                // Hotbar 1×9 (`slots[0..9]`)
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(3.0),
                        justify_content: JustifyContent::Center,
                        margin: UiRect::top(Val::Px(6.0)),
                        ..default()
                    })
                    .with_children(|hb| {
                        for i in 0..9 {
                            spawn_slot(hb, SlotKind::Inv(i), img, layout);
                        }
                    });

                panel.spawn((
                    Text::new("Clic izq.: mover/apilar   •   Clic der.: mitad/dejar 1   •   E / ESC: cerrar"),
                    TextFont {
                        font_size: FontSize::Px(11.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.24, 0.24, 0.26)),
                ));
            });
        });

    // Ícono flotante siguiendo al cursor
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(38.0),
                height: Val::Px(38.0),
                display: Display::None,
                ..default()
            },
            GlobalZIndex(100),
            Pickable::IGNORE,
            FloatingCursorRoot,
        ))
        .with_children(|p| {
            p.spawn((
                ImageNode::from_atlas_image(
                    img.clone(),
                    TextureAtlas {
                        layout: layout.clone(),
                        index: 1,
                    },
                ),
                Node {
                    width: Val::Px(34.0),
                    height: Val::Px(34.0),
                    ..default()
                },
                Pickable::IGNORE,
                FloatingCursorIcon,
            ));
            p.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(0.0),
                    right: Val::Px(2.0),
                    ..default()
                },
                Pickable::IGNORE,
                FloatingCursorCount,
            ));
        });

    // Tooltip oscuro al pasar el ratón por cualquier slot
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                border: UiRect::all(Val::Px(2.0)),
                display: Display::None,
                ..default()
            },
            BorderColor::all(Color::srgb(0.46, 0.28, 0.86)),
            BackgroundColor(Color::srgba(0.08, 0.04, 0.14, 0.94)),
            GlobalZIndex(110),
            Pickable::IGNORE,
            HoverTooltipRoot,
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Pickable::IGNORE,
                HoverTooltipText,
            ));
        });
}

fn on_slot_click(
    click: On<PointerClick>,
    slots_q: Query<&InvSlot>,
    keys: Res<ButtonInput<KeyCode>>,
    session: Res<GameSession>,
    mut inv_ui: ResMut<InventoryUiState>,
    mut world: ResMut<WorldResource>,
    mut player_q: Query<&mut Player>,
) {
    let Ok(slot_comp) = slots_q.get(click.entity) else {
        return;
    };
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let right_click = click.button == PointerButton::Secondary;
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);

    match slot_comp.0 {
        SlotKind::Inv(i) => {
            if shift {
                if let Some(st) = player.inventory.slots[i].take() {
                    if let UiMode::Furnace(pos) = session.ui_mode {
                        let fs = world.furnaces.entry(pos).or_default();
                        if voxel_core::furnace::smelt_output(st.item).is_some() && fs.input.is_none() {
                            fs.input = Some(st);
                        } else if voxel_core::furnace::fuel_burn_ticks(st.item).is_some() && fs.fuel.is_none() {
                            fs.fuel = Some(st);
                        } else {
                            player.inventory.slots[i] = Some(st);
                        }
                    } else {
                        let target_range = if i < 9 { 9..36 } else { 0..9 };
                        let mut placed = false;
                        for dst in target_range {
                            if player.inventory.slots[dst].is_none() {
                                player.inventory.slots[dst] = Some(st);
                                placed = true;
                                break;
                            }
                        }
                        if !placed {
                            player.inventory.slots[i] = Some(st);
                        }
                    }
                }
            } else {
                click_item_slot(&mut player.inventory.slots[i], &mut inv_ui.cursor_stack, right_click);
            }
        }
        SlotKind::Craft(i) => {
            click_item_slot(&mut player.inventory.craft_grid[i], &mut inv_ui.cursor_stack, right_click);
        }
        SlotKind::CraftOutput => {
            let side = player.inventory.craft_size;
            if let Some((_, out)) = match_crafting_grid(&player.inventory.craft_grid, side) {
                let can_take = match inv_ui.cursor_stack {
                    None => true,
                    Some(c) => {
                        c.item == out.item
                            && c.item.def().max_stack >= c.count + out.count
                    }
                };
                if can_take {
                    // Consumir 1 de cada celda ocupada
                    for r in 0..side {
                        for c in 0..side {
                            let idx = r * 3 + c;
                            if let Some(st) = &mut player.inventory.craft_grid[idx] {
                                if st.count <= 1 {
                                    player.inventory.craft_grid[idx] = None;
                                } else {
                                    st.count -= 1;
                                }
                            }
                        }
                    }
                    match &mut inv_ui.cursor_stack {
                        None => inv_ui.cursor_stack = Some(out),
                        Some(c) => c.count += out.count,
                    }
                }
            }
        }
        SlotKind::FurnaceInput => {
            if let UiMode::Furnace(pos) = session.ui_mode {
                let fs = world.furnaces.entry(pos).or_default();
                click_item_slot(&mut fs.input, &mut inv_ui.cursor_stack, right_click);
            }
        }
        SlotKind::FurnaceFuel => {
            if let UiMode::Furnace(pos) = session.ui_mode {
                let fs = world.furnaces.entry(pos).or_default();
                click_item_slot(&mut fs.fuel, &mut inv_ui.cursor_stack, right_click);
            }
        }
        SlotKind::FurnaceOutput => {
            if let UiMode::Furnace(pos) = session.ui_mode {
                let fs = world.furnaces.entry(pos).or_default();
                if let Some(out) = fs.output {
                    if shift {
                        let left = player.inventory.add_item(out.item, out.count);
                        fs.output = if left == 0 {
                            None
                        } else {
                            Some(ItemStack::new(out.item, left))
                        };
                    } else if inv_ui.cursor_stack.is_none() {
                        inv_ui.cursor_stack = fs.output.take();
                    }
                }
            }
        }
    }
}

fn on_recipe_quick_click(
    click: On<PointerClick>,
    btns: Query<&RecipeQuickButton>,
    mut session: ResMut<GameSession>,
    mut player_q: Query<&mut Player>,
) {
    let Ok(btn) = btns.get(click.entity) else {
        return;
    };
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    let has_table = session.ui_mode == UiMode::CraftingTable;
    let recipe = &RECIPES[btn.0];
    if player.inventory.craft_recipe_from_inventory(recipe, has_table) {
        session.notify(format!("Fabricado: {}", recipe.name));
    } else if recipe.requires_3x3 && !has_table {
        session.notify("Necesitas una Mesa de Trabajo (3×3)");
    } else {
        session.notify(format!("Faltan ingredientes para {}", recipe.name));
    }
}

fn on_creative_pick_click(
    click: On<PointerClick>,
    btns: Query<&CreativePickButton>,
    mut inv_ui: ResMut<InventoryUiState>,
) {
    let Ok(btn) = btns.get(click.entity) else {
        return;
    };
    if let Some(&item) = CREATIVE_CATALOG.get(btn.0) {
        inv_ui.cursor_stack = Some(ItemStack::new(item, item.def().max_stack));
    }
}

fn on_slot_hover(
    ev: On<PointerOver>,
    slots_q: Query<&InvSlot>,
    session: Res<GameSession>,
    world: Res<WorldResource>,
    player_q: Query<&Player>,
    mut inv_ui: ResMut<InventoryUiState>,
) {
    let Ok(slot) = slots_q.get(ev.entity) else {
        return;
    };
    let Ok(player) = player_q.single() else {
        return;
    };
    let stack = match slot.0 {
        SlotKind::Inv(i) => player.inventory.slots[i],
        SlotKind::Craft(i) => player.inventory.craft_grid[i],
        SlotKind::CraftOutput => match_crafting_grid(&player.inventory.craft_grid, player.inventory.craft_size).map(|(_, s)| s),
        SlotKind::FurnaceInput => match session.ui_mode {
            UiMode::Furnace(p) => world.furnaces.get(&p).and_then(|f| f.input),
            _ => None,
        },
        SlotKind::FurnaceFuel => match session.ui_mode {
            UiMode::Furnace(p) => world.furnaces.get(&p).and_then(|f| f.fuel),
            _ => None,
        },
        SlotKind::FurnaceOutput => match session.ui_mode {
            UiMode::Furnace(p) => world.furnaces.get(&p).and_then(|f| f.output),
            _ => None,
        },
    };
    inv_ui.hovered_item = stack.map(|s| s.item);
    inv_ui.hovered_label = stack.map(|s| s.item.def().name.to_string());
}

fn on_recipe_hover(
    ev: On<PointerOver>,
    btns: Query<&RecipeQuickButton>,
    mut inv_ui: ResMut<InventoryUiState>,
) {
    let Ok(btn) = btns.get(ev.entity) else {
        return;
    };
    let r = &RECIPES[btn.0];
    inv_ui.hovered_label = Some(format!(
        "{}{}",
        r.name,
        if r.requires_3x3 { " [Mesa 3×3]" } else { "" }
    ));
}

fn on_creative_hover(
    ev: On<PointerOver>,
    btns: Query<&CreativePickButton>,
    mut inv_ui: ResMut<InventoryUiState>,
) {
    let Ok(btn) = btns.get(ev.entity) else {
        return;
    };
    if let Some(&item) = CREATIVE_CATALOG.get(btn.0) {
        inv_ui.hovered_label = Some(item.def().name.to_string());
    }
}

fn on_slot_out(_ev: On<PointerOut>, mut inv_ui: ResMut<InventoryUiState>) {
    inv_ui.hovered_item = None;
    inv_ui.hovered_label = None;
}

fn sync_inventory_ui(
    session: Res<GameSession>,
    progress: Res<WorldProgress>,
    world: Res<WorldResource>,
    player_q: Query<&Player>,
    mut root_q: Query<&mut Node, With<InvOverlayRoot>>,
    mut title_q: Query<&mut Text, With<InvTitleText>>,
    mut prog_q: Query<&mut Text, (With<InvProgressText>, Without<InvTitleText>)>,
    mut craft_sec_q: Query<&mut Node, (With<InvCraftSection>, Without<InvOverlayRoot>)>,
    mut craft_row2_q: Query<&mut Node, (With<InvCraftRow2>, Without<InvOverlayRoot>, Without<InvCraftSection>)>,
    mut furn_sec_q: Query<
        &mut Node,
        (
            With<InvFurnaceSection>,
            Without<InvOverlayRoot>,
            Without<InvCraftSection>,
            Without<InvCraftRow2>,
        ),
    >,
    mut rec_panel_q: Query<
        &mut Node,
        (
            With<InvRecipePanel>,
            Without<InvOverlayRoot>,
            Without<InvCraftSection>,
            Without<InvCraftRow2>,
            Without<InvFurnaceSection>,
        ),
    >,
    mut crea_panel_q: Query<
        &mut Node,
        (
            With<InvCreativePanel>,
            Without<InvOverlayRoot>,
            Without<InvCraftSection>,
            Without<InvCraftRow2>,
            Without<InvFurnaceSection>,
            Without<InvRecipePanel>,
        ),
    >,
    mut icons_q: Query<
        (&SlotIcon, &mut ImageNode, &mut Node),
        (
            Without<InvOverlayRoot>,
            Without<InvCraftSection>,
            Without<InvCraftRow2>,
            Without<InvFurnaceSection>,
            Without<InvRecipePanel>,
            Without<InvCreativePanel>,
        ),
    >,
    mut counts_q: Query<(&SlotCount, &mut Text), (Without<InvTitleText>, Without<InvProgressText>)>,
    mut flame_q: Query<&mut ImageNode, (With<InvFurnaceFlame>, Without<SlotIcon>)>,
    mut arrow_q: Query<&mut ImageNode, (With<InvFurnaceArrow>, Without<SlotIcon>, Without<InvFurnaceFlame>)>,
) {
    let show = session.screen == AppScreen::Playing
        && matches!(
            session.ui_mode,
            UiMode::Inventory | UiMode::CraftingTable | UiMode::Furnace(_)
        );
    if let Ok(mut n) = root_q.single_mut() {
        n.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };

    let is_furnace = matches!(session.ui_mode, UiMode::Furnace(_));
    let is_table = session.ui_mode == UiMode::CraftingTable;
    let is_creative = session.game_mode == GameMode::Creative && !is_furnace;

    if let Ok(mut t) = title_q.single_mut() {
        t.0 = if is_furnace {
            "Horno de Fundición".into()
        } else if is_table {
            "Mesa de Trabajo (3×3)".into()
        } else if is_creative {
            "Inventario Creativo".into()
        } else {
            "Inventario y Crafteo (2×2)".into()
        };
    }

    if let Ok(mut p) = prog_q.single_mut() {
        p.0 = format!(
            "Meta: El Fin\nInframundo: {}\nEl Fin: {}\nDragón: {}",
            if progress.visited_nether { "✓" } else { "—" },
            if progress.visited_end { "✓" } else { "—" },
            if progress.dragon_defeated { "✓" } else { "—" },
        );
    }

    if let Ok(mut n) = craft_sec_q.single_mut() {
        n.display = if is_furnace { Display::None } else { Display::Flex };
    }
    if let Ok(mut n) = craft_row2_q.single_mut() {
        n.display = if is_table { Display::Flex } else { Display::None };
    }
    if let Ok(mut n) = furn_sec_q.single_mut() {
        n.display = if is_furnace { Display::Flex } else { Display::None };
    }
    if let Ok(mut n) = rec_panel_q.single_mut() {
        n.display = if !is_furnace && !is_creative {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut n) = crea_panel_q.single_mut() {
        n.display = if is_creative {
            Display::Flex
        } else {
            Display::None
        };
    }

    let furnace_state = match session.ui_mode {
        UiMode::Furnace(pos) => world.furnaces.get(&pos),
        _ => None,
    };
    if let Ok(mut fl) = flame_q.single_mut()
        && let Some(at) = &mut fl.texture_atlas
    {
        at.index = if furnace_state.is_some_and(|f| f.is_lit()) {
            hud_icons::FLAME_FULL
        } else {
            hud_icons::FLAME_EMPTY
        };
    }
    if let Ok(mut ar) = arrow_q.single_mut()
        && let Some(at) = &mut ar.texture_atlas
    {
        at.index = if furnace_state.is_some_and(|f| f.cook_ticks > 0) {
            hud_icons::ARROW_FULL
        } else {
            hud_icons::ARROW_EMPTY
        };
    }

    let craft_out = match_crafting_grid(&player.inventory.craft_grid, player.inventory.craft_size)
        .map(|(_, s)| s);

    let read_slot = |kind: SlotKind| -> Option<ItemStack> {
        match kind {
            SlotKind::Inv(i) => player.inventory.slots[i],
            SlotKind::Craft(i) => player.inventory.craft_grid[i],
            SlotKind::CraftOutput => craft_out,
            SlotKind::FurnaceInput => furnace_state.and_then(|f| f.input),
            SlotKind::FurnaceFuel => furnace_state.and_then(|f| f.fuel),
            SlotKind::FurnaceOutput => furnace_state.and_then(|f| f.output),
        }
    };

    for (sk, mut img, mut node) in &mut icons_q {
        if let SlotKind::Craft(i) = sk.0
            && !is_table
            && (i % 3 == 2 || i / 3 == 2)
        {
            node.display = Display::None;
            continue;
        }
        if let Some(st) = read_slot(sk.0) {
            node.display = Display::Flex;
            if let Some(at) = &mut img.texture_atlas {
                at.index = item_sprite_index(st.item);
            }
        } else {
            node.display = Display::None;
        }
    }
    for (sk, mut txt) in &mut counts_q {
        txt.0 = match read_slot(sk.0) {
            Some(st) if st.count > 1 => st.count.to_string(),
            _ => String::new(),
        };
    }
}

fn update_floating_cursor_and_tooltip(
    session: Res<GameSession>,
    mut inv_ui: ResMut<InventoryUiState>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    mut cur_root_q: Query<&mut Node, With<FloatingCursorRoot>>,
    mut cur_icon_q: Query<&mut ImageNode, With<FloatingCursorIcon>>,
    mut cur_cnt_q: Query<&mut Text, With<FloatingCursorCount>>,
    mut tip_root_q: Query<&mut Node, (With<HoverTooltipRoot>, Without<FloatingCursorRoot>)>,
    mut tip_text_q: Query<&mut Text, (With<HoverTooltipText>, Without<FloatingCursorCount>)>,
) {
    let show_inv = session.screen == AppScreen::Playing
        && matches!(
            session.ui_mode,
            UiMode::Inventory | UiMode::CraftingTable | UiMode::Furnace(_)
        );

    if let Ok(win) = window_q.single()
        && let Some(pos) = win.cursor_position()
    {
        inv_ui.pointer_pos = pos;
    }
    let p = inv_ui.pointer_pos;

    if let Ok(mut n) = cur_root_q.single_mut() {
        if show_inv && let Some(st) = inv_ui.cursor_stack {
            n.display = Display::Flex;
            n.left = Val::Px(p.x - 19.0);
            n.top = Val::Px(p.y - 19.0);
            if let Ok(mut img) = cur_icon_q.single_mut()
                && let Some(at) = &mut img.texture_atlas
            {
                at.index = item_sprite_index(st.item);
            }
            if let Ok(mut t) = cur_cnt_q.single_mut() {
                t.0 = if st.count > 1 {
                    st.count.to_string()
                } else {
                    String::new()
                };
            }
        } else {
            n.display = Display::None;
        }
    }

    if let Ok(mut n) = tip_root_q.single_mut() {
        if show_inv
            && inv_ui.cursor_stack.is_none()
            && let Some(label) = &inv_ui.hovered_label
        {
            n.display = Display::Flex;
            n.left = Val::Px(p.x + 14.0);
            n.top = Val::Px(p.y - 24.0);
            if let Ok(mut t) = tip_text_q.single_mut() {
                t.0 = label.clone();
            }
        } else {
            n.display = Display::None;
        }
    }
}
