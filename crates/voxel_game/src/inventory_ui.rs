use bevy::picking::events::{PointerClick, PointerOut, PointerOver};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use voxel_core::audio_synth::SfxId;
use voxel_core::inventory::{
    CREATIVE_CATALOG, ItemStack, RECIPES, click_item_slot, match_crafting_grid,
};
use voxel_core::item_atlas::{hud_icons, item_sprite_index};

use crate::atlas_plugin::VoxelMaterials;
use crate::state::{
    AppScreen, GameMode, GameSession, InventoryUiState, PlaySfxMessage, Player, UiMode,
    WorldProgress,
};
use crate::world_plugin::WorldResource;

const SLOT_SIZE: f32 = 44.0;
const ICON_SIZE: f32 = 34.0;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum SlotKind {
    Inv(usize),
    Armor(usize),
    Offhand,
    Craft(usize),
    CraftOutput,
    FurnaceInput,
    FurnaceFuel,
    FurnaceOutput,
    Chest(usize),
    EnchantInput,
    AnvilA,
    AnvilB,
    AnvilOut,
}

#[derive(Component)]
struct InvSlot(SlotKind);

#[derive(Component)]
struct SlotIcon(SlotKind);

#[derive(Component)]
struct SlotCount(SlotKind);

#[derive(Component)]
struct SlotDurBg(SlotKind);

#[derive(Component)]
struct SlotDurFill(SlotKind);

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
struct InvChestSection;

#[derive(Component)]
struct InvEnchantSection;

#[derive(Component)]
struct InvAnvilSection;

#[derive(Component)]
struct InvTradingSection;

#[derive(Component)]
struct InvFurnaceFlame;

#[derive(Component)]
struct InvFurnaceArrow;

#[derive(Component)]
struct EnchantInfoText;

#[derive(Component)]
struct EnchantOfferButton(usize);

#[derive(Component)]
struct EnchantOfferText(usize);

#[derive(Component)]
struct AnvilCostText;

#[derive(Component)]
struct TradeButton(usize);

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
            // Barra de durabilidad en la base del slot
            s.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(2.0),
                    left: Val::Px(4.0),
                    width: Val::Px(SLOT_SIZE - 12.0),
                    height: Val::Px(3.0),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.06, 0.06, 0.85)),
                Pickable::IGNORE,
                SlotDurBg(kind),
            ))
            .with_children(|b| {
                b.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.28, 0.90, 0.30)),
                    Pickable::IGNORE,
                    SlotDurFill(kind),
                ));
            });
        });
}

fn setup_inventory_ui(mut commands: Commands, voxel_mats: Res<VoxelMaterials>) {
    let img = &voxel_mats.item_atlas_image;
    let layout = &voxel_mats.item_atlas_layout;

    // Overlay principal del inventario / mesa / horno / cofre / encantamientos / yunque / aldeano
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
                    max_height: Val::Px(500.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(10.0)),
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(3.0)),
                    overflow: Overflow::clip(),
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
                    column_gap: Val::Px(3.0),
                    row_gap: Val::Px(3.0),
                    ..default()
                })
                .with_children(|grid| {
                    for (idx, recipe) in RECIPES.iter().enumerate() {
                        grid.spawn((
                            Node {
                                width: Val::Px(30.0),
                                height: Val::Px(30.0),
                                border: UiRect::all(Val::Px(1.0)),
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
                                    width: Val::Px(24.0),
                                    height: Val::Px(24.0),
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
                    width: Val::Px(270.0),
                    max_height: Val::Px(500.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(10.0)),
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(3.0)),
                    overflow: Overflow::clip(),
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
                    column_gap: Val::Px(2.0),
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|grid| {
                    for (idx, &item) in CREATIVE_CATALOG.iter().enumerate() {
                        grid.spawn((
                            Node {
                                width: Val::Px(28.0),
                                height: Val::Px(28.0),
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
                                    width: Val::Px(22.0),
                                    height: Val::Px(22.0),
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
                    width: Val::Px(520.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(14.0)),
                    row_gap: Val::Px(8.0),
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

                // Sección superior 1: Armadura + Retrato + Mano sec. + Progreso + Crafteo 2×2 / 3×3
                panel
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            padding: UiRect::bottom(Val::Px(4.0)),
                            ..default()
                        },
                        InvCraftSection,
                    ))
                    .with_children(|top| {
                        // Columna vertical de 4 ranuras de armadura
                        top.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            ..default()
                        })
                        .with_children(|ar| {
                            for i in 0..4 {
                                spawn_slot(ar, SlotKind::Armor(i), img, layout);
                            }
                        });

                        // Retrato, mano secundaria (escudo) y progreso
                        top.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|id_box| {
                            id_box
                                .spawn((
                                    Node {
                                        width: Val::Px(68.0),
                                        height: Val::Px(68.0),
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
                                            width: Val::Px(56.0),
                                            height: Val::Px(56.0),
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ));
                                });
                            id_box.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|r| {
                                spawn_slot(r, SlotKind::Offhand, img, layout);
                                r.spawn((
                                    Text::new(""),
                                    TextFont {
                                        font_size: FontSize::Px(10.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.16, 0.16, 0.18)),
                                    InvProgressText,
                                ));
                            });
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
                                    width: Val::Px(26.0),
                                    height: Val::Px(26.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                            spawn_slot(craft, SlotKind::CraftOutput, img, layout);
                        });
                    });

                // Sección superior 2: Horno gráfico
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

                // Sección superior 3: Cofre 3×9 (27 ranuras)
                panel
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            align_items: AlignItems::Center,
                            padding: UiRect::bottom(Val::Px(6.0)),
                            display: Display::None,
                            ..default()
                        },
                        InvChestSection,
                    ))
                    .with_children(|ch| {
                        for r in 0..3 {
                            ch.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(3.0),
                                ..default()
                            })
                            .with_children(|row| {
                                for c in 0..9 {
                                    spawn_slot(row, SlotKind::Chest(r * 9 + c), img, layout);
                                }
                            });
                        }
                    });

                // Sección superior 4: Mesa de encantamientos
                panel
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: Val::Px(14.0),
                            padding: UiRect::all(Val::Px(8.0)),
                            display: Display::None,
                            ..default()
                        },
                        InvEnchantSection,
                    ))
                    .with_children(|en| {
                        en.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|l| {
                            spawn_slot(l, SlotKind::EnchantInput, img, layout);
                            l.spawn((
                                Text::new("Estanterías: 0/15"),
                                TextFont {
                                    font_size: FontSize::Px(11.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.24, 0.14, 0.42)),
                                EnchantInfoText,
                            ));
                        });
                        en.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            flex_grow: 1.0,
                            ..default()
                        })
                        .with_children(|col| {
                            for i in 0..3 {
                                col.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                                        border: UiRect::all(Val::Px(2.0)),
                                        ..default()
                                    },
                                    BorderColor::all(Color::srgb(0.32, 0.20, 0.48)),
                                    BackgroundColor(Color::srgb(0.22, 0.16, 0.34)),
                                    EnchantOfferButton(i),
                                ))
                                .observe(on_enchant_offer_click)
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new("Oferta..."),
                                        TextFont {
                                            font_size: FontSize::Px(12.0),
                                            ..default()
                                        },
                                        TextColor(Color::srgb(0.92, 0.86, 1.0)),
                                        Pickable::IGNORE,
                                        EnchantOfferText(i),
                                    ));
                                });
                            }
                        });
                    });

                // Sección superior 5: Yunque
                panel
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(8.0),
                            padding: UiRect::all(Val::Px(10.0)),
                            display: Display::None,
                            ..default()
                        },
                        InvAnvilSection,
                    ))
                    .with_children(|av| {
                        av.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|r| {
                            spawn_slot(r, SlotKind::AnvilA, img, layout);
                            r.spawn((
                                Text::new("+"),
                                TextFont { font_size: FontSize::Px(22.0), ..default() },
                                TextColor(Color::srgb(0.18, 0.18, 0.20)),
                            ));
                            spawn_slot(r, SlotKind::AnvilB, img, layout);
                            r.spawn((
                                Text::new("="),
                                TextFont { font_size: FontSize::Px(22.0), ..default() },
                                TextColor(Color::srgb(0.18, 0.18, 0.20)),
                            ));
                            spawn_slot(r, SlotKind::AnvilOut, img, layout);
                        });
                        av.spawn((
                            Text::new("Coloca herramienta/armadura + material o copia"),
                            TextFont { font_size: FontSize::Px(12.0), ..default() },
                            TextColor(Color::srgb(0.16, 0.34, 0.14)),
                            AnvilCostText,
                        ));
                    });

                // Sección superior 6: Comercio con aldeano (8 ofertas)
                panel
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(6.0),
                            row_gap: Val::Px(5.0),
                            padding: UiRect::all(Val::Px(6.0)),
                            display: Display::None,
                            ..default()
                        },
                        InvTradingSection,
                    ))
                    .with_children(|tr| {
                        for (idx, trade) in voxel_core::containers::VILLAGER_TRADES.iter().enumerate() {
                            tr.spawn((
                                Node {
                                    width: Val::Px(236.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                                    border: UiRect::all(Val::Px(2.0)),
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BorderColor::all(Color::srgb(0.28, 0.44, 0.28)),
                                BackgroundColor(Color::srgb(0.24, 0.36, 0.26)),
                                TradeButton(idx),
                            ))
                            .observe(on_trade_click)
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(trade.label),
                                    TextFont { font_size: FontSize::Px(11.0), ..default() },
                                    TextColor(Color::WHITE),
                                    Pickable::IGNORE,
                                ));
                            });
                        }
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

#[derive(bevy::ecs::system::SystemParam)]
struct SlotClickCtx<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    session: ResMut<'w, GameSession>,
    progress: ResMut<'w, WorldProgress>,
    inv_ui: ResMut<'w, InventoryUiState>,
    world: ResMut<'w, WorldResource>,
    player_q: Query<'w, 's, &'static mut Player>,
    sfx: MessageWriter<'w, PlaySfxMessage>,
}

fn on_slot_click(
    click: On<PointerClick>,
    slots_q: Query<&InvSlot>,
    mut ctx: SlotClickCtx,
) {
    let Ok(slot_comp) = slots_q.get(click.entity) else {
        return;
    };
    let Ok(mut player) = ctx.player_q.single_mut() else {
        return;
    };
    let right_click = click.button == PointerButton::Secondary;
    let shift = ctx.keys.pressed(KeyCode::ShiftLeft) || ctx.keys.pressed(KeyCode::ShiftRight);

    match slot_comp.0 {
        SlotKind::Inv(i) => {
            if shift {
                if let UiMode::Furnace(pos) = ctx.session.ui_mode {
                    if let Some(st) = player.inventory.slots[i].take() {
                        let fs = ctx.world.furnaces.entry(pos).or_default();
                        if voxel_core::furnace::smelt_output(st.item).is_some() && fs.input.is_none() {
                            fs.input = Some(st);
                        } else if voxel_core::furnace::fuel_burn_ticks(st.item).is_some() && fs.fuel.is_none() {
                            fs.fuel = Some(st);
                        } else {
                            player.inventory.slots[i] = Some(st);
                        }
                    }
                } else if let UiMode::Chest(pos) = ctx.session.ui_mode {
                    if let Some(st) = player.inventory.slots[i].take() {
                        if let Some((_, chest)) = ctx.progress.chests.iter_mut().find(|(p, _)| *p == pos) {
                            player.inventory.slots[i] = chest.try_insert(st);
                        } else {
                            player.inventory.slots[i] = Some(st);
                        }
                    }
                } else if player.inventory.equip_from_slot(i) {
                    ctx.sfx.write(PlaySfxMessage::global(SfxId::UiClick));
                } else if let Some(st) = player.inventory.slots[i].take() {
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
            } else {
                click_item_slot(&mut player.inventory.slots[i], &mut ctx.inv_ui.cursor_stack, right_click);
            }
        }
        SlotKind::Armor(a) => {
            let valid = ctx.inv_ui.cursor_stack.is_none_or(|st| {
                voxel_core::rpg::armor_info(st.item).is_some_and(|(sl, _)| sl as usize == a)
            });
            if valid {
                click_item_slot(&mut player.inventory.armor[a], &mut ctx.inv_ui.cursor_stack, right_click);
            }
        }
        SlotKind::Offhand => {
            click_item_slot(&mut player.inventory.offhand, &mut ctx.inv_ui.cursor_stack, right_click);
        }
        SlotKind::Chest(ci) => {
            if let UiMode::Chest(pos) = ctx.session.ui_mode
                && let Some((_, chest)) = ctx.progress.chests.iter_mut().find(|(p, _)| *p == pos)
                && let Some(slot) = chest.slots.get_mut(ci)
            {
                if shift {
                    if let Some(st) = slot.take() {
                        let left = player.inventory.add_item(st.item, st.count);
                        if left > 0 {
                            *slot = Some(ItemStack { count: left, ..st });
                        }
                    }
                } else {
                    click_item_slot(slot, &mut ctx.inv_ui.cursor_stack, right_click);
                }
            }
        }
        SlotKind::EnchantInput => {
            let inv_ui = &mut *ctx.inv_ui;
            click_item_slot(&mut inv_ui.enchant_item, &mut inv_ui.cursor_stack, right_click);
        }
        SlotKind::AnvilA => {
            let inv_ui = &mut *ctx.inv_ui;
            click_item_slot(&mut inv_ui.anvil_a, &mut inv_ui.cursor_stack, right_click);
        }
        SlotKind::AnvilB => {
            let inv_ui = &mut *ctx.inv_ui;
            click_item_slot(&mut inv_ui.anvil_b, &mut inv_ui.cursor_stack, right_click);
        }
        SlotKind::AnvilOut => {
            if ctx.inv_ui.cursor_stack.is_none()
                && let (Some(a), Some(b)) = (ctx.inv_ui.anvil_a, ctx.inv_ui.anvil_b)
                && let Some((out, cost)) = voxel_core::rpg::apply_anvil_action(&a, &b)
            {
                let creative = ctx.session.game_mode == GameMode::Creative;
                if creative || ctx.progress.xp_level >= cost {
                    if !creative {
                        ctx.progress.xp_level -= cost;
                    }
                    let used = voxel_core::rpg::anvil_units_consumed(&a, &b);
                    ctx.inv_ui.anvil_a = None;
                    if b.count <= used {
                        ctx.inv_ui.anvil_b = None;
                    } else if let Some(bm) = ctx.inv_ui.anvil_b.as_mut() {
                        bm.count -= used;
                    }
                    ctx.inv_ui.cursor_stack = Some(out);
                    ctx.sfx.write(PlaySfxMessage::global(SfxId::AnvilUse));
                    ctx.session.notify(format!("Reparado/mejorado ({cost} niveles XP)"));
                } else {
                    ctx.session.notify(format!("Necesitas {cost} niveles de XP"));
                }
            }
        }
        SlotKind::Craft(i) => {
            click_item_slot(&mut player.inventory.craft_grid[i], &mut ctx.inv_ui.cursor_stack, right_click);
        }
        SlotKind::CraftOutput => {
            let side = player.inventory.craft_size;
            if let Some((_, out)) = match_crafting_grid(&player.inventory.craft_grid, side) {
                let can_take = match ctx.inv_ui.cursor_stack {
                    None => true,
                    Some(c) => {
                        c.item == out.item
                            && c.enchants == out.enchants
                            && c.item.def().max_stack >= c.count + out.count
                    }
                };
                if can_take {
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
                    match &mut ctx.inv_ui.cursor_stack {
                        None => ctx.inv_ui.cursor_stack = Some(out),
                        Some(c) => c.count += out.count,
                    }
                    ctx.sfx.write(PlaySfxMessage::global(SfxId::UiClick));
                }
            }
        }
        SlotKind::FurnaceInput => {
            if let UiMode::Furnace(pos) = ctx.session.ui_mode {
                let fs = ctx.world.furnaces.entry(pos).or_default();
                click_item_slot(&mut fs.input, &mut ctx.inv_ui.cursor_stack, right_click);
            }
        }
        SlotKind::FurnaceFuel => {
            if let UiMode::Furnace(pos) = ctx.session.ui_mode {
                let fs = ctx.world.furnaces.entry(pos).or_default();
                click_item_slot(&mut fs.fuel, &mut ctx.inv_ui.cursor_stack, right_click);
            }
        }
        SlotKind::FurnaceOutput => {
            if let UiMode::Furnace(pos) = ctx.session.ui_mode {
                let fs = ctx.world.furnaces.entry(pos).or_default();
                if let Some(out) = fs.output {
                    if out.item == voxel_core::inventory::ItemId::IRON_INGOT {
                        ctx.progress.unlock(voxel_core::rpg::AdvancementId::Hardware, &mut ctx.session);
                    }
                    if shift {
                        let left = player.inventory.add_item(out.item, out.count);
                        fs.output = if left == 0 {
                            None
                        } else {
                            Some(ItemStack::new(out.item, left))
                        };
                    } else if ctx.inv_ui.cursor_stack.is_none() {
                        ctx.inv_ui.cursor_stack = fs.output.take();
                    }
                }
            }
        }
    }
}

fn count_nearby_bookshelves(world: &WorldResource, pos: [i32; 3]) -> u8 {
    let mut n = 0u8;
    for dy in 0..=1 {
        for dz in -2i32..=2 {
            for dx in -2i32..=2 {
                if dx.abs() < 2 && dz.abs() < 2 {
                    continue;
                }
                if world.data.get_block(pos[0] + dx, pos[1] + dy, pos[2] + dz)
                    == voxel_core::block::BlockId::BOOKSHELF
                {
                    n = n.saturating_add(1);
                }
            }
        }
    }
    n.min(15)
}

fn on_enchant_offer_click(
    click: On<PointerClick>,
    btns: Query<&EnchantOfferButton>,
    world: Res<WorldResource>,
    mut session: ResMut<GameSession>,
    mut progress: ResMut<WorldProgress>,
    mut inv_ui: ResMut<InventoryUiState>,
    mut sfx: MessageWriter<PlaySfxMessage>,
) {
    let Ok(btn) = btns.get(click.entity) else {
        return;
    };
    let UiMode::Enchanting(pos) = session.ui_mode else {
        return;
    };
    let Some(mut item) = inv_ui.enchant_item else {
        return;
    };
    let shelves = count_nearby_bookshelves(&world, pos);
    let offers = voxel_core::rpg::generate_enchant_offers(world.generator.seed, item.item, shelves);
    let Some(offer) = offers.get(btn.0).copied().flatten() else {
        session.notify("Coloca más estanterías alrededor para desbloquear esta oferta");
        return;
    };
    let creative = session.game_mode == GameMode::Creative;
    if !creative && progress.xp_level < offer.level_cost {
        session.notify(format!("Necesitas {} niveles de XP", offer.level_cost));
        return;
    }
    if !creative {
        progress.xp_level -= offer.level_cost;
    }
    voxel_core::rpg::apply_enchant(&mut item, offer);
    inv_ui.enchant_item = Some(item);
    progress.unlock(voxel_core::rpg::AdvancementId::Enchanter, &mut session);
    sfx.write(PlaySfxMessage::global(SfxId::Enchant));
    session.notify(format!(
        "¡Encantado con {} {}!",
        offer.kind.name(),
        voxel_core::rpg::roman(offer.level)
    ));
}

fn on_trade_click(
    click: On<PointerClick>,
    btns: Query<&TradeButton>,
    mut session: ResMut<GameSession>,
    mut progress: ResMut<WorldProgress>,
    mut player_q: Query<&mut Player>,
    mut sfx: MessageWriter<PlaySfxMessage>,
) {
    let Ok(btn) = btns.get(click.entity) else {
        return;
    };
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };
    if voxel_core::containers::execute_trade(&mut player.inventory, btn.0) {
        progress.unlock(voxel_core::rpg::AdvancementId::Trader, &mut session);
        sfx.write(PlaySfxMessage::global(SfxId::OrbPickup));
        if let Some(t) = voxel_core::containers::VILLAGER_TRADES.get(btn.0) {
            session.notify(format!("Intercambio realizado: {}", t.label));
        }
    } else {
        session.notify("No tienes suficientes ítems para este intercambio");
    }
}

fn on_recipe_quick_click(
    click: On<PointerClick>,
    btns: Query<&RecipeQuickButton>,
    mut session: ResMut<GameSession>,
    mut player_q: Query<&mut Player>,
    mut sfx: MessageWriter<PlaySfxMessage>,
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
        sfx.write(PlaySfxMessage::global(SfxId::UiClick));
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

fn read_slot_stack(
    kind: SlotKind,
    player: &Player,
    session: &GameSession,
    progress: &WorldProgress,
    world: &WorldResource,
    inv_ui: &InventoryUiState,
) -> Option<ItemStack> {
    match kind {
        SlotKind::Inv(i) => player.inventory.slots[i],
        SlotKind::Armor(a) => player.inventory.armor[a],
        SlotKind::Offhand => player.inventory.offhand,
        SlotKind::Craft(i) => player.inventory.craft_grid[i],
        SlotKind::CraftOutput => {
            match_crafting_grid(&player.inventory.craft_grid, player.inventory.craft_size)
                .map(|(_, s)| s)
        }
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
        SlotKind::Chest(ci) => match session.ui_mode {
            UiMode::Chest(p) => progress
                .chests
                .iter()
                .find(|(cp, _)| *cp == p)
                .and_then(|(_, ch)| ch.slots.get(ci).copied().flatten()),
            _ => None,
        },
        SlotKind::EnchantInput => inv_ui.enchant_item,
        SlotKind::AnvilA => inv_ui.anvil_a,
        SlotKind::AnvilB => inv_ui.anvil_b,
        SlotKind::AnvilOut => {
            if let (Some(a), Some(b)) = (inv_ui.anvil_a, inv_ui.anvil_b) {
                voxel_core::rpg::apply_anvil_action(&a, &b).map(|(out, _)| out)
            } else {
                None
            }
        }
    }
}

fn on_slot_hover(
    ev: On<PointerOver>,
    slots_q: Query<&InvSlot>,
    session: Res<GameSession>,
    progress: Res<WorldProgress>,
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
    let stack = read_slot_stack(slot.0, player, &session, &progress, &world, &inv_ui);
    inv_ui.hovered_item = stack.map(|s| s.item);
    inv_ui.hovered_label = stack.map(|s| {
        let mut lines = vec![s.item.def().name.to_string()];
        for el in s.enchants.lines() {
            lines.push(el);
        }
        if let (Some(cur), Some((_, _, max))) = (s.durability, s.item.def().tool) {
            lines.push(format!("Durabilidad: {cur}/{max}"));
        }
        lines.join("\n")
    });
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

#[derive(bevy::ecs::system::SystemParam)]
struct InvSections<'w, 's> {
    craft_sec_q: Query<'w, 's, &'static mut Node, (With<InvCraftSection>, Without<InvOverlayRoot>)>,
    craft_row2_q: Query<'w, 's, &'static mut Node, (With<InvCraftRow2>, Without<InvOverlayRoot>, Without<InvCraftSection>)>,
    furn_sec_q: Query<'w, 's, &'static mut Node, (With<InvFurnaceSection>, Without<InvOverlayRoot>, Without<InvCraftSection>, Without<InvCraftRow2>)>,
    chest_sec_q: Query<'w, 's, &'static mut Node, (With<InvChestSection>, Without<InvOverlayRoot>, Without<InvCraftSection>, Without<InvCraftRow2>, Without<InvFurnaceSection>)>,
    enchant_sec_q: Query<'w, 's, &'static mut Node, (With<InvEnchantSection>, Without<InvOverlayRoot>, Without<InvCraftSection>, Without<InvCraftRow2>, Without<InvFurnaceSection>, Without<InvChestSection>)>,
    anvil_sec_q: Query<'w, 's, &'static mut Node, (With<InvAnvilSection>, Without<InvOverlayRoot>, Without<InvCraftSection>, Without<InvCraftRow2>, Without<InvFurnaceSection>, Without<InvChestSection>, Without<InvEnchantSection>)>,
    trade_sec_q: Query<'w, 's, &'static mut Node, (With<InvTradingSection>, Without<InvOverlayRoot>, Without<InvCraftSection>, Without<InvCraftRow2>, Without<InvFurnaceSection>, Without<InvChestSection>, Without<InvEnchantSection>, Without<InvAnvilSection>)>,
    rec_panel_q: Query<'w, 's, &'static mut Node, (With<InvRecipePanel>, Without<InvOverlayRoot>, Without<InvCraftSection>, Without<InvCraftRow2>, Without<InvFurnaceSection>, Without<InvChestSection>, Without<InvEnchantSection>, Without<InvAnvilSection>, Without<InvTradingSection>)>,
    crea_panel_q: Query<'w, 's, &'static mut Node, (With<InvCreativePanel>, Without<InvOverlayRoot>, Without<InvCraftSection>, Without<InvCraftRow2>, Without<InvFurnaceSection>, Without<InvChestSection>, Without<InvEnchantSection>, Without<InvAnvilSection>, Without<InvTradingSection>, Without<InvRecipePanel>)>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct InvSlotVisuals<'w, 's> {
    icons_q: Query<'w, 's, (&'static SlotIcon, &'static mut ImageNode, &'static mut Node), (Without<InvOverlayRoot>, Without<InvCraftSection>, Without<InvCraftRow2>, Without<InvFurnaceSection>, Without<InvChestSection>, Without<InvEnchantSection>, Without<InvAnvilSection>, Without<InvTradingSection>, Without<InvRecipePanel>, Without<InvCreativePanel>)>,
    counts_q: Query<'w, 's, (&'static SlotCount, &'static mut Text), (Without<InvTitleText>, Without<InvProgressText>, Without<EnchantOfferText>, Without<EnchantInfoText>, Without<AnvilCostText>)>,
    dur_bg_q: Query<'w, 's, (&'static SlotDurBg, &'static mut Node), (Without<InvOverlayRoot>, Without<InvCraftSection>, Without<InvCraftRow2>, Without<InvFurnaceSection>, Without<InvChestSection>, Without<InvEnchantSection>, Without<InvAnvilSection>, Without<InvTradingSection>, Without<InvRecipePanel>, Without<InvCreativePanel>, Without<SlotIcon>)>,
    dur_fill_q: Query<'w, 's, (&'static SlotDurFill, &'static mut Node, &'static mut BackgroundColor), (Without<InvOverlayRoot>, Without<InvCraftSection>, Without<InvCraftRow2>, Without<InvFurnaceSection>, Without<InvChestSection>, Without<InvEnchantSection>, Without<InvAnvilSection>, Without<InvTradingSection>, Without<InvRecipePanel>, Without<InvCreativePanel>, Without<SlotIcon>, Without<SlotDurBg>)>,
    flame_q: Query<'w, 's, &'static mut ImageNode, (With<InvFurnaceFlame>, Without<SlotIcon>)>,
    arrow_q: Query<'w, 's, &'static mut ImageNode, (With<InvFurnaceArrow>, Without<SlotIcon>, Without<InvFurnaceFlame>)>,
}

fn sync_inventory_ui(
    session: Res<GameSession>,
    progress: Res<WorldProgress>,
    world: Res<WorldResource>,
    inv_ui: Res<InventoryUiState>,
    player_q: Query<&Player>,
    mut root_q: Query<&mut Node, With<InvOverlayRoot>>,
    mut title_q: Query<&mut Text, With<InvTitleText>>,
    mut prog_q: Query<&mut Text, (With<InvProgressText>, Without<InvTitleText>)>,
    mut ench_info_q: Query<&mut Text, (With<EnchantInfoText>, Without<InvTitleText>, Without<InvProgressText>)>,
    mut ench_offers_q: Query<(&EnchantOfferText, &mut Text), (Without<InvTitleText>, Without<InvProgressText>, Without<EnchantInfoText>)>,
    mut anvil_cost_q: Query<&mut Text, (With<AnvilCostText>, Without<InvTitleText>, Without<InvProgressText>, Without<EnchantInfoText>, Without<EnchantOfferText>)>,
    mut secs: InvSections,
    mut vis: InvSlotVisuals,
) {
    let show = session.screen == AppScreen::Playing
        && matches!(
            session.ui_mode,
            UiMode::Inventory
                | UiMode::CraftingTable
                | UiMode::Furnace(_)
                | UiMode::Chest(_)
                | UiMode::Enchanting(_)
                | UiMode::Anvil
                | UiMode::Trading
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
    let is_chest = matches!(session.ui_mode, UiMode::Chest(_));
    let is_enchant = matches!(session.ui_mode, UiMode::Enchanting(_));
    let is_anvil = session.ui_mode == UiMode::Anvil;
    let is_trade = session.ui_mode == UiMode::Trading;
    let is_table = session.ui_mode == UiMode::CraftingTable;
    let is_craft = matches!(session.ui_mode, UiMode::Inventory | UiMode::CraftingTable);
    let is_creative = session.game_mode == GameMode::Creative && is_craft;

    if let Ok(mut t) = title_q.single_mut() {
        t.0 = if is_furnace {
            "Horno de Fundición".into()
        } else if is_chest {
            "Cofre (27 ranuras)".into()
        } else if is_enchant {
            "Mesa de Encantamientos".into()
        } else if is_anvil {
            "Yunque — Reparación y Fusión".into()
        } else if is_trade {
            "Comercio con Aldeano".into()
        } else if is_table {
            "Mesa de Trabajo (3×3)".into()
        } else if is_creative {
            "Inventario Creativo".into()
        } else {
            "Inventario, Armadura y Crafteo (2×2)".into()
        };
    }

    if let Ok(mut p) = prog_q.single_mut() {
        p.0 = format!(
            "Nivel XP: {}\nDefensa: {}\nInframundo: {}\nEl Fin: {}\nDragón: {}",
            progress.xp_level,
            player.inventory.total_armor_points(),
            if progress.visited_nether { "✓" } else { "—" },
            if progress.visited_end { "✓" } else { "—" },
            if progress.dragon_defeated { "✓" } else { "—" },
        );
    }

    let d = |b: bool| if b { Display::Flex } else { Display::None };
    if let Ok(mut n) = secs.craft_sec_q.single_mut() {
        n.display = d(is_craft);
    }
    if let Ok(mut n) = secs.craft_row2_q.single_mut() {
        n.display = d(is_table);
    }
    if let Ok(mut n) = secs.furn_sec_q.single_mut() {
        n.display = d(is_furnace);
    }
    if let Ok(mut n) = secs.chest_sec_q.single_mut() {
        n.display = d(is_chest);
    }
    if let Ok(mut n) = secs.enchant_sec_q.single_mut() {
        n.display = d(is_enchant);
    }
    if let Ok(mut n) = secs.anvil_sec_q.single_mut() {
        n.display = d(is_anvil);
    }
    if let Ok(mut n) = secs.trade_sec_q.single_mut() {
        n.display = d(is_trade);
    }
    if let Ok(mut n) = secs.rec_panel_q.single_mut() {
        n.display = d(is_craft && !is_creative);
    }
    if let Ok(mut n) = secs.crea_panel_q.single_mut() {
        n.display = d(is_creative);
    }

    // Horno indicadores
    let furnace_state = match session.ui_mode {
        UiMode::Furnace(pos) => world.furnaces.get(&pos),
        _ => None,
    };
    if let Ok(mut fl) = vis.flame_q.single_mut()
        && let Some(at) = &mut fl.texture_atlas
    {
        at.index = if furnace_state.is_some_and(|f| f.is_lit()) {
            hud_icons::FLAME_FULL
        } else {
            hud_icons::FLAME_EMPTY
        };
    }
    if let Ok(mut ar) = vis.arrow_q.single_mut()
        && let Some(at) = &mut ar.texture_atlas
    {
        at.index = if furnace_state.is_some_and(|f| f.cook_ticks > 0) {
            hud_icons::ARROW_FULL
        } else {
            hud_icons::ARROW_EMPTY
        };
    }

    // Mesa de encantamientos
    if let UiMode::Enchanting(pos) = session.ui_mode {
        let shelves = count_nearby_bookshelves(&world, pos);
        if let Ok(mut t) = ench_info_q.single_mut() {
            t.0 = format!("Estanterías: {shelves}/15  |  Tu nivel XP: {}", progress.xp_level);
        }
        let offers = inv_ui
            .enchant_item
            .map(|st| voxel_core::rpg::generate_enchant_offers(world.generator.seed, st.item, shelves))
            .unwrap_or([None, None, None]);
        for (ot, mut txt) in &mut ench_offers_q {
            txt.0 = match offers.get(ot.0).copied().flatten() {
                Some(o) => format!(
                    "{} {}  (Coste: {} niv)",
                    o.kind.name(),
                    voxel_core::rpg::roman(o.level),
                    o.level_cost
                ),
                None => format!("Oferta {} (requiere estanterías / ítem encantable)", ot.0 + 1),
            };
        }
    }

    // Yunque coste
    if is_anvil && let Ok(mut t) = anvil_cost_q.single_mut() {
        t.0 = if let (Some(a), Some(b)) = (inv_ui.anvil_a, inv_ui.anvil_b) {
            match voxel_core::rpg::apply_anvil_action(&a, &b) {
                Some((_, cost)) => format!("Coste: {cost} niv XP (tienes {})", progress.xp_level),
                None => "Combinación no compatible".into(),
            }
        } else {
            "Coloca herramienta/armadura + material o copia".into()
        };
    }

    for (sk, mut img, mut node) in &mut vis.icons_q {
        if let SlotKind::Craft(i) = sk.0
            && !is_table
            && (i % 3 == 2 || i / 3 == 2)
        {
            node.display = Display::None;
            continue;
        }
        if let Some(st) = read_slot_stack(sk.0, player, &session, &progress, &world, &inv_ui) {
            node.display = Display::Flex;
            if let Some(at) = &mut img.texture_atlas {
                at.index = item_sprite_index(st.item);
            }
        } else {
            node.display = Display::None;
        }
    }
    for (sk, mut txt) in &mut vis.counts_q {
        txt.0 = match read_slot_stack(sk.0, player, &session, &progress, &world, &inv_ui) {
            Some(st) if st.count > 1 => st.count.to_string(),
            _ => String::new(),
        };
    }
    // Barras de durabilidad
    for (sk, mut node) in &mut vis.dur_bg_q {
        let show_bar = read_slot_stack(sk.0, player, &session, &progress, &world, &inv_ui)
            .is_some_and(|st| matches!((st.durability, st.item.def().tool), (Some(c), Some((_, _, m))) if c < m));
        node.display = d(show_bar);
    }
    for (sk, mut node, mut bg) in &mut vis.dur_fill_q {
        if let Some(st) = read_slot_stack(sk.0, player, &session, &progress, &world, &inv_ui)
            && let (Some(c), Some((_, _, m))) = (st.durability, st.item.def().tool)
        {
            let pct = (c as f32 / m.max(1) as f32).clamp(0.0, 1.0);
            node.width = Val::Percent(pct * 100.0);
            bg.0 = if pct > 0.5 {
                Color::srgb(0.28, 0.90, 0.30)
            } else if pct > 0.25 {
                Color::srgb(0.95, 0.80, 0.22)
            } else {
                Color::srgb(0.94, 0.26, 0.22)
            };
        }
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
            UiMode::Inventory
                | UiMode::CraftingTable
                | UiMode::Furnace(_)
                | UiMode::Chest(_)
                | UiMode::Enchanting(_)
                | UiMode::Anvil
                | UiMode::Trading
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
