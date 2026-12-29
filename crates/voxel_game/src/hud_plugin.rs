use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use voxel_core::DimensionId;
use voxel_core::item_atlas::{hud_icons, item_sprite_index};
use voxel_core::{section_to_world_y, world_to_chunk, y_to_section};

use crate::atlas_plugin::VoxelMaterials;
use crate::atmosphere_plugin::WorldClock;
use crate::entities_plugin::{EndCrystalEntity, VoidDragonEntity};
use crate::state::{AppScreen, GameConfig, GameMode, GameSession, Player, UiMode, WorldProgress};
use crate::world_plugin::WorldResource;

#[derive(Component)]
struct HudRoot;

#[derive(Component)]
struct CrosshairPart;

#[derive(Component)]
struct MiningBarRoot;

#[derive(Component)]
struct MiningBarFill;

#[derive(Component)]
struct BossBarRoot;

#[derive(Component)]
struct BossBarLabel;

#[derive(Component)]
struct BossBarFill;

#[derive(Component)]
struct DimensionBadge;

#[derive(Component)]
struct EffectsBadgeText;

#[derive(Component)]
struct LocatorBarRoot;

#[derive(Component)]
struct LocatorBarText;

#[derive(Component)]
struct AdvToastRoot;

#[derive(Component)]
struct AdvToastText;

#[derive(Component)]
struct SignPreviewText;

#[derive(Component)]
struct StatusBannerText;

#[derive(Component)]
struct ArmorRow;

#[derive(Component)]
struct ArmorIcon(usize);

#[derive(Component)]
struct HeartIcon(usize);

#[derive(Component)]
struct FoodIcon(usize);

#[derive(Component)]
struct BubbleRow;

#[derive(Component)]
struct BubbleIcon(usize);

#[derive(Component)]
struct XpBarFill;

#[derive(Component)]
struct XpLevelText;

#[derive(Component)]
struct HotbarSlotBorder(usize);

#[derive(Component)]
struct HotbarSlotIcon(usize);

#[derive(Component)]
struct HotbarSlotCount(usize);

#[derive(Component)]
struct SelectedItemLabel;

#[derive(Component)]
struct DebugHudText;

#[derive(Component)]
struct AdvancementsModal;

#[derive(Component)]
struct AdvRowText(u8);

#[derive(Component)]
struct ChatPanelRoot;

#[derive(Component)]
struct ChatLogText;

#[derive(Component)]
struct ChatInputText;

#[derive(Component)]
struct SignEditRoot;

#[derive(Component)]
struct SignEditInputText;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud).add_systems(
            Update,
            (
                handle_chat_and_sign_input,
                update_hud_visibility,
                update_hotbar_and_icons,
                update_advancements_and_chat_ui,
                update_boss_bar,
                update_debug_hud,
            )
                .chain(),
        );
    }
}

fn setup_hud(mut commands: Commands, voxel_mats: Res<VoxelMaterials>) {
    let atlas_img = voxel_mats.item_atlas_image.clone();
    let atlas_layout = voxel_mats.item_atlas_layout.clone();

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: Display::None,
                ..default()
            },
            Pickable::IGNORE,
            HudRoot,
        ))
        .with_children(|hud| {
            // 1. Mira central
            hud.spawn((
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
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.88)),
                Pickable::IGNORE,
                CrosshairPart,
            ));
            hud.spawn((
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
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.88)),
                Pickable::IGNORE,
                CrosshairPart,
            ));

            // 2. Barra de minado y vista previa de cartel
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.0),
                    top: Val::Percent(50.0),
                    width: Val::Px(80.0),
                    height: Val::Px(6.0),
                    margin: UiRect {
                        left: Val::Px(-40.0),
                        top: Val::Px(18.0),
                        ..default()
                    },
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.05, 0.05, 0.78)),
                Pickable::IGNORE,
                MiningBarRoot,
            ))
            .with_children(|p| {
                p.spawn((
                    Node {
                        width: Val::Percent(0.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.95, 0.84, 0.28)),
                    Pickable::IGNORE,
                    MiningBarFill,
                ));
            });

            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(54.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|w| {
                w.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.98, 0.90, 0.62)),
                    Pickable::IGNORE,
                    SignPreviewText,
                ));
            });

            // 2b. Barra localizadora / brújula superior (B para mostrar/ocultar)
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(8.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                LocatorBarRoot,
            ))
            .with_children(|wrap| {
                wrap.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.96, 0.96, 0.98)),
                    BackgroundColor(Color::srgba(0.05, 0.07, 0.12, 0.62)),
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    Pickable::IGNORE,
                    LocatorBarText,
                ));
            });

            // 3. Barra de Jefe (Dragón del Vacío) arriba al centro
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(36.0),
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(4.0),
                    display: Display::None,
                    ..default()
                },
                Pickable::IGNORE,
                BossBarRoot,
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Dragón del Vacío"),
                    TextFont {
                        font_size: FontSize::Px(15.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.94, 0.64, 1.0)),
                    Pickable::IGNORE,
                    BossBarLabel,
                ));
                b.spawn((
                    Node {
                        width: Val::Px(420.0),
                        height: Val::Px(12.0),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.18, 0.06, 0.24)),
                    BackgroundColor(Color::srgba(0.10, 0.04, 0.14, 0.88)),
                    Pickable::IGNORE,
                ))
                .with_children(|track| {
                    track.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.76, 0.20, 0.94)),
                        Pickable::IGNORE,
                        BossBarFill,
                    ));
                });
            });

            // 4. Etiqueta de dimensión + pociones activas (arriba derecha)
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(10.0),
                    right: Val::Px(12.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: Val::Px(5.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|tr| {
                tr.spawn((
                    Text::new("Mundo Principal"),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.92, 0.96, 1.0)),
                    BackgroundColor(Color::srgba(0.05, 0.07, 0.11, 0.60)),
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    Pickable::IGNORE,
                    DimensionBadge,
                ));
                tr.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.76, 0.95, 1.0)),
                    BackgroundColor(Color::srgba(0.06, 0.08, 0.16, 0.56)),
                    Pickable::IGNORE,
                    EffectsBadgeText,
                ));
            });

            // 4b. Toast dorado de logro desbloqueado
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(64.0),
                    right: Val::Px(16.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    display: Display::None,
                    ..default()
                },
                BorderColor::all(Color::srgb(0.98, 0.84, 0.30)),
                BackgroundColor(Color::srgba(0.14, 0.12, 0.08, 0.94)),
                Pickable::IGNORE,
                AdvToastRoot,
            ))
            .with_children(|t| {
                t.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.92, 0.44)),
                    Pickable::IGNORE,
                    AdvToastText,
                ));
            });

            // 5. Banner temporal de estado
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(74.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|wrap| {
                wrap.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.96, 0.68)),
                    Pickable::IGNORE,
                    StatusBannerText,
                ));
            });

            // 6. Panel F3 de depuración (arriba izquierda)
            hud.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.68)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(10.0),
                    left: Val::Px(10.0),
                    padding: UiRect::all(Val::Px(8.0)),
                    display: Display::None,
                    ..default()
                },
                Pickable::IGNORE,
                DebugHudText,
            ));

            // 7. Contenedor inferior: nombre de ítem, burbujas, armadura, corazones/muslos, XP y hotbar
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(12.0),
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(4.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|root| {
                root.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.98, 0.88)),
                    Pickable::IGNORE,
                    SelectedItemLabel,
                ));

                // Burbujas de oxígeno (solo bajo el agua)
                root.spawn((
                    Node {
                        width: Val::Px(460.0),
                        justify_content: JustifyContent::FlexEnd,
                        column_gap: Val::Px(2.0),
                        display: Display::None,
                        ..default()
                    },
                    Pickable::IGNORE,
                    BubbleRow,
                ))
                .with_children(|row| {
                    for i in 0..10 {
                        row.spawn((
                            ImageNode::from_atlas_image(
                                atlas_img.clone(),
                                TextureAtlas {
                                    layout: atlas_layout.clone(),
                                    index: hud_icons::BUBBLE_FULL,
                                },
                            ),
                            Node {
                                width: Val::Px(18.0),
                                height: Val::Px(18.0),
                                ..default()
                            },
                            Pickable::IGNORE,
                            BubbleIcon(i),
                        ));
                    }
                });

                // Fila de 10 iconos de armadura (solo si defensa > 0)
                root.spawn((
                    Node {
                        width: Val::Px(460.0),
                        justify_content: JustifyContent::FlexStart,
                        column_gap: Val::Px(1.0),
                        display: Display::None,
                        ..default()
                    },
                    Pickable::IGNORE,
                    ArmorRow,
                ))
                .with_children(|ar| {
                    for i in 0..10 {
                        ar.spawn((
                            ImageNode::from_atlas_image(
                                atlas_img.clone(),
                                TextureAtlas {
                                    layout: atlas_layout.clone(),
                                    index: hud_icons::ARMOR_EMPTY,
                                },
                            ),
                            Node {
                                width: Val::Px(17.0),
                                height: Val::Px(17.0),
                                ..default()
                            },
                            Pickable::IGNORE,
                            ArmorIcon(i),
                        ));
                    }
                });

                // Fila de 10 corazones (izquierda) + 10 muslos de hambre (derecha)
                root.spawn((
                    Node {
                        width: Val::Px(460.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|bars| {
                    bars.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(1.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|hp| {
                        for i in 0..10 {
                            hp.spawn((
                                ImageNode::from_atlas_image(
                                    atlas_img.clone(),
                                    TextureAtlas {
                                        layout: atlas_layout.clone(),
                                        index: hud_icons::HEART_FULL,
                                    },
                                ),
                                Node {
                                    width: Val::Px(19.0),
                                    height: Val::Px(19.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                                HeartIcon(i),
                            ));
                        }
                    });
                    bars.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(1.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|fd| {
                        for i in 0..10 {
                            fd.spawn((
                                ImageNode::from_atlas_image(
                                    atlas_img.clone(),
                                    TextureAtlas {
                                        layout: atlas_layout.clone(),
                                        index: hud_icons::FOOD_FULL,
                                    },
                                ),
                                Node {
                                    width: Val::Px(19.0),
                                    height: Val::Px(19.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                                FoodIcon(i),
                            ));
                        }
                    });
                });

                // Barra de experiencia verde + nivel
                root.spawn((
                    Node {
                        width: Val::Px(460.0),
                        height: Val::Px(8.0),
                        border: UiRect::all(Val::Px(1.0)),
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.08, 0.14, 0.08)),
                    BackgroundColor(Color::srgba(0.06, 0.10, 0.06, 0.85)),
                    Pickable::IGNORE,
                ))
                .with_children(|xp| {
                    xp.spawn((
                        Node {
                            width: Val::Percent(0.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.45, 0.96, 0.30)),
                        Pickable::IGNORE,
                        XpBarFill,
                    ));
                    xp.spawn((
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.62, 1.0, 0.42)),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(47.0),
                            top: Val::Px(-14.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                        XpLevelText,
                    ));
                });

                // Hotbar de 9 slots con íconos reales 32×32
                root.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(3.0),
                        padding: UiRect::all(Val::Px(4.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.24, 0.25, 0.28)),
                    BackgroundColor(Color::srgba(0.10, 0.11, 0.13, 0.85)),
                    Pickable::IGNORE,
                ))
                .with_children(|bar| {
                    for i in 0..9 {
                        bar.spawn((
                            Node {
                                width: Val::Px(48.0),
                                height: Val::Px(48.0),
                                border: UiRect::all(Val::Px(2.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BorderColor::all(Color::srgb(0.36, 0.38, 0.42)),
                            BackgroundColor(Color::srgba(0.22, 0.23, 0.26, 0.88)),
                            Pickable::IGNORE,
                            HotbarSlotBorder(i),
                        ))
                        .with_children(|slot| {
                            slot.spawn((
                                ImageNode::from_atlas_image(
                                    atlas_img.clone(),
                                    TextureAtlas {
                                        layout: atlas_layout.clone(),
                                        index: 1,
                                    },
                                ),
                                Node {
                                    width: Val::Px(34.0),
                                    height: Val::Px(34.0),
                                    display: Display::None,
                                    ..default()
                                },
                                Pickable::IGNORE,
                                HotbarSlotIcon(i),
                            ));
                            slot.spawn((
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(12.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                Node {
                                    position_type: PositionType::Absolute,
                                    bottom: Val::Px(1.0),
                                    right: Val::Px(4.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                                HotbarSlotCount(i),
                            ));
                        });
                    }
                });
            });

            // 8. Modal de Logros (tecla L)
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.72)),
                GlobalZIndex(25),
                AdvancementsModal,
            ))
            .with_children(|bg| {
                bg.spawn((
                    Node {
                        width: Val::Px(560.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(18.0)),
                        row_gap: Val::Px(5.0),
                        border: UiRect::all(Val::Px(3.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.86, 0.74, 0.28)),
                    BackgroundColor(Color::srgba(0.12, 0.13, 0.17, 0.96)),
                ))
                .with_children(|p| {
                    p.spawn((
                        Text::new("Logros de VoxelCraft (L / ESC para cerrar)"),
                        TextFont { font_size: FontSize::Px(18.0), ..default() },
                        TextColor(Color::srgb(1.0, 0.88, 0.36)),
                    ));
                    for id in voxel_core::rpg::AdvancementId::ALL {
                        p.spawn((
                            Text::new(""),
                            TextFont { font_size: FontSize::Px(12.0), ..default() },
                            TextColor(Color::srgb(0.88, 0.92, 0.96)),
                            AdvRowText(id as u8),
                        ));
                    }
                });
            });

            // 9. Consola de Chat y /comandos (T o /)
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(78.0),
                    left: Val::Px(18.0),
                    width: Val::Px(620.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(10.0)),
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(2.0)),
                    display: Display::None,
                    ..default()
                },
                BorderColor::all(Color::srgb(0.55, 0.62, 0.74)),
                BackgroundColor(Color::srgba(0.04, 0.05, 0.09, 0.86)),
                GlobalZIndex(30),
                ChatPanelRoot,
            ))
            .with_children(|cp| {
                cp.spawn((
                    Text::new(""),
                    TextFont { font_size: FontSize::Px(12.0), ..default() },
                    TextColor(Color::srgb(0.90, 0.94, 0.98)),
                    ChatLogText,
                ));
                cp.spawn((
                    Text::new("> _"),
                    TextFont { font_size: FontSize::Px(13.0), ..default() },
                    TextColor(Color::srgb(1.0, 0.92, 0.50)),
                    ChatInputText,
                ));
            });

            // 10. Editor inline de Carteles
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
                GlobalZIndex(30),
                SignEditRoot,
            ))
            .with_children(|bg| {
                bg.spawn((
                    Node {
                        width: Val::Px(420.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(18.0)),
                        row_gap: Val::Px(10.0),
                        border: UiRect::all(Val::Px(3.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.68, 0.52, 0.30)),
                    BackgroundColor(Color::srgba(0.42, 0.30, 0.16, 0.96)),
                ))
                .with_children(|p| {
                    p.spawn((
                        Text::new("Editar Cartel (Enter para guardar • Esc cancelar)"),
                        TextFont { font_size: FontSize::Px(13.0), ..default() },
                        TextColor(Color::WHITE),
                    ));
                    p.spawn((
                        Text::new("_"),
                        TextFont { font_size: FontSize::Px(16.0), ..default() },
                        TextColor(Color::srgb(1.0, 0.96, 0.72)),
                        SignEditInputText,
                    ));
                });
            });
        });
}

fn update_hud_visibility(
    session: Res<GameSession>,
    mut root_q: Query<&mut Node, With<HudRoot>>,
    mut cross_q: Query<&mut Node, (With<CrosshairPart>, Without<HudRoot>)>,
    mut adv_q: Query<&mut Node, (With<AdvancementsModal>, Without<HudRoot>, Without<CrosshairPart>)>,
    mut chat_q: Query<&mut Node, (With<ChatPanelRoot>, Without<HudRoot>, Without<CrosshairPart>, Without<AdvancementsModal>)>,
    mut sign_q: Query<&mut Node, (With<SignEditRoot>, Without<HudRoot>, Without<CrosshairPart>, Without<AdvancementsModal>, Without<ChatPanelRoot>)>,
) {
    let show_hud = session.screen == AppScreen::Playing;
    if let Ok(mut n) = root_q.single_mut() {
        n.display = if show_hud { Display::Flex } else { Display::None };
    }
    let show_cross = show_hud && session.ui_mode == UiMode::Playing;
    for mut n in &mut cross_q {
        n.display = if show_cross { Display::Flex } else { Display::None };
    }
    if let Ok(mut n) = adv_q.single_mut() {
        n.display = if show_hud && session.ui_mode == UiMode::Advancements {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut n) = chat_q.single_mut() {
        n.display = if show_hud && session.ui_mode == UiMode::Chat {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut n) = sign_q.single_mut() {
        n.display = if show_hud && matches!(session.ui_mode, UiMode::SignEdit(_)) {
            Display::Flex
        } else {
            Display::None
        };
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct HudTextQueries<'w, 's> {
    dim_q: Query<'w, 's, &'static mut Text, With<DimensionBadge>>,
    banner_q: Query<'w, 's, &'static mut Text, (With<StatusBannerText>, Without<DimensionBadge>)>,
    sel_label_q: Query<'w, 's, &'static mut Text, (With<SelectedItemLabel>, Without<DimensionBadge>, Without<StatusBannerText>)>,
    xp_lvl_q: Query<'w, 's, &'static mut Text, (With<XpLevelText>, Without<DimensionBadge>, Without<StatusBannerText>, Without<SelectedItemLabel>)>,
    effects_q: Query<'w, 's, &'static mut Text, (With<EffectsBadgeText>, Without<DimensionBadge>, Without<StatusBannerText>, Without<SelectedItemLabel>, Without<XpLevelText>)>,
    sign_prev_q: Query<'w, 's, &'static mut Text, (With<SignPreviewText>, Without<DimensionBadge>, Without<StatusBannerText>, Without<SelectedItemLabel>, Without<XpLevelText>, Without<EffectsBadgeText>)>,
    toast_q: Query<'w, 's, &'static mut Text, (With<AdvToastText>, Without<DimensionBadge>, Without<StatusBannerText>, Without<SelectedItemLabel>, Without<XpLevelText>, Without<EffectsBadgeText>, Without<SignPreviewText>)>,
    locator_q: Query<'w, 's, &'static mut Text, (With<LocatorBarText>, Without<DimensionBadge>, Without<StatusBannerText>, Without<SelectedItemLabel>, Without<XpLevelText>, Without<EffectsBadgeText>, Without<SignPreviewText>, Without<AdvToastText>)>,
    slot_count_q: Query<'w, 's, (&'static HotbarSlotCount, &'static mut Text), (Without<DimensionBadge>, Without<StatusBannerText>, Without<SelectedItemLabel>, Without<XpLevelText>, Without<EffectsBadgeText>, Without<SignPreviewText>, Without<AdvToastText>, Without<LocatorBarText>)>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct HudBarNodes<'w, 's> {
    mining_root_q: Query<'w, 's, &'static mut Node, With<MiningBarRoot>>,
    mining_fill_q: Query<'w, 's, &'static mut Node, (With<MiningBarFill>, Without<MiningBarRoot>)>,
    armor_row_q: Query<'w, 's, &'static mut Node, (With<ArmorRow>, Without<MiningBarRoot>, Without<MiningBarFill>)>,
    bubble_row_q: Query<'w, 's, &'static mut Node, (With<BubbleRow>, Without<MiningBarRoot>, Without<MiningBarFill>, Without<ArmorRow>)>,
    xp_fill_q: Query<'w, 's, &'static mut Node, (With<XpBarFill>, Without<MiningBarRoot>, Without<MiningBarFill>, Without<ArmorRow>, Without<BubbleRow>)>,
    toast_root_q: Query<'w, 's, &'static mut Node, (With<AdvToastRoot>, Without<MiningBarRoot>, Without<MiningBarFill>, Without<ArmorRow>, Without<BubbleRow>, Without<XpBarFill>)>,
    locator_root_q: Query<'w, 's, &'static mut Node, (With<LocatorBarRoot>, Without<MiningBarRoot>, Without<MiningBarFill>, Without<ArmorRow>, Without<BubbleRow>, Without<XpBarFill>, Without<AdvToastRoot>)>,
    slot_icon_q: Query<'w, 's, (&'static HotbarSlotIcon, &'static mut ImageNode, &'static mut Node), (Without<HeartIcon>, Without<FoodIcon>, Without<BubbleIcon>, Without<ArmorIcon>, Without<MiningBarRoot>, Without<MiningBarFill>, Without<ArmorRow>, Without<BubbleRow>, Without<XpBarFill>, Without<AdvToastRoot>, Without<LocatorBarRoot>)>,
}

fn update_hotbar_and_icons(
    session: Res<GameSession>,
    progress: Res<WorldProgress>,
    world: Res<WorldResource>,
    settings: Res<crate::window_plugin::AppSettings>,
    lan: Res<crate::lan_plugin::LanState>,
    player_q: Query<&Player>,
    mut hearts_q: Query<(&HeartIcon, &mut ImageNode)>,
    mut foods_q: Query<(&FoodIcon, &mut ImageNode), Without<HeartIcon>>,
    mut armor_q: Query<(&ArmorIcon, &mut ImageNode), (Without<HeartIcon>, Without<FoodIcon>)>,
    mut bubbles_q: Query<(&BubbleIcon, &mut ImageNode), (Without<HeartIcon>, Without<FoodIcon>, Without<ArmorIcon>)>,
    mut slot_border_q: Query<(&HotbarSlotBorder, &mut BorderColor)>,
    mut txts: HudTextQueries,
    mut bars: HudBarNodes,
) {
    if session.screen != AppScreen::Playing {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };

    if let Ok(mut t) = txts.dim_q.single_mut() {
        let w = match session.weather {
            voxel_core::commands::WeatherKind::Clear => "",
            voxel_core::commands::WeatherKind::Rain => "  |  Lluvia",
            voxel_core::commands::WeatherKind::Thunder => "  |  Tormenta",
        };
        t.0 = format!(
            "{}  |  {}{w}",
            progress.dimension.name(),
            if session.game_mode == GameMode::Creative {
                "Creativo"
            } else {
                "Supervivencia"
            }
        );
    }

    if let Ok(mut t) = txts.banner_q.single_mut() {
        t.0 = session
            .status_banner
            .as_ref()
            .map(|(m, _)| m.clone())
            .unwrap_or_default();
    }

    if let Ok(mut node) = bars.mining_root_q.single_mut() {
        node.display = if player.break_progress > 0.01 {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut fill) = bars.mining_fill_q.single_mut() {
        fill.width = Val::Percent((player.break_progress * 100.0).clamp(0.0, 100.0));
    }

    // 10 iconos de armadura (visibles solo si tiene defensa > 0)
    let armor_pts = player.inventory.total_armor_points();
    if let Ok(mut n) = bars.armor_row_q.single_mut() {
        n.display = if armor_pts > 0 { Display::Flex } else { Display::None };
    }
    for (a, mut img) in &mut armor_q {
        let th = (a.0 as u32) * 2;
        let idx = if armor_pts >= th + 2 {
            hud_icons::ARMOR_FULL
        } else if armor_pts >= th + 1 {
            hud_icons::ARMOR_HALF
        } else {
            hud_icons::ARMOR_EMPTY
        };
        if let Some(atlas) = &mut img.texture_atlas {
            atlas.index = idx;
        }
    }

    // 10 corazones
    for (h, mut img) in &mut hearts_q {
        let th = (h.0 as f32) * 2.0;
        let idx = if player.health >= th + 2.0 {
            hud_icons::HEART_FULL
        } else if player.health >= th + 1.0 {
            hud_icons::HEART_HALF
        } else {
            hud_icons::HEART_EMPTY
        };
        if let Some(atlas) = &mut img.texture_atlas {
            atlas.index = idx;
        }
    }
    // 10 muslos
    for (f, mut img) in &mut foods_q {
        let th = (9 - f.0) as f32 * 2.0;
        let idx = if player.hunger >= th + 2.0 {
            hud_icons::FOOD_FULL
        } else if player.hunger >= th + 1.0 {
            hud_icons::FOOD_HALF
        } else {
            hud_icons::FOOD_EMPTY
        };
        if let Some(atlas) = &mut img.texture_atlas {
            atlas.index = idx;
        }
    }
    // 10 burbujas
    if let Ok(mut n) = bars.bubble_row_q.single_mut() {
        n.display = if player.body.eye_in_water {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (b, mut img) in &mut bubbles_q {
        let idx = if player.air >= (9 - b.0) as f32 + 0.5 {
            hud_icons::BUBBLE_FULL
        } else {
            hud_icons::BUBBLE_POP
        };
        if let Some(atlas) = &mut img.texture_atlas {
            atlas.index = idx;
        }
    }

    // Barra de experiencia
    let needed = voxel_core::rpg::xp_to_next_level(progress.xp_level).max(1) as f32;
    let xp_pct = (progress.xp_points as f32 / needed * 100.0).clamp(0.0, 100.0);
    if let Ok(mut fill) = bars.xp_fill_q.single_mut() {
        fill.width = Val::Percent(xp_pct);
    }
    if let Ok(mut lvl) = txts.xp_lvl_q.single_mut() {
        lvl.0 = if progress.xp_level > 0 {
            format!("Nv. {}", progress.xp_level)
        } else {
            String::new()
        };
    }

    // Pociones activas
    if let Ok(mut ef) = txts.effects_q.single_mut() {
        if session.active_effects.is_empty() {
            ef.0.clear();
        } else {
            ef.0 = session
                .active_effects
                .iter()
                .map(|e| format!("[{}] {} ({:.0}s)", e.kind.badge(), e.kind.name(), e.remaining))
                .collect::<Vec<_>>()
                .join("\n");
        }
    }

    // Vista previa de cartel al apuntar
    if let Ok(mut sp) = txts.sign_prev_q.single_mut() {
        sp.0 = player
            .target_block
            .filter(|p| world.data.get_block(p[0], p[1], p[2]) == voxel_core::block::BlockId::SIGN)
            .and_then(|p| progress.signs.iter().find(|(sp, _)| *sp == p))
            .map(|(_, text)| format!("Cartel: \"{text}\""))
            .unwrap_or_default();
    }

    // Toast de logro desbloqueado
    if let Ok(mut tr) = bars.toast_root_q.single_mut() {
        if let Some((adv, _)) = session.advancement_toast {
            tr.display = Display::Flex;
            if let Ok(mut tt) = txts.toast_q.single_mut() {
                tt.0 = format!("★ ¡Logro desbloqueado!\n{}", adv.title());
            }
        } else {
            tr.display = Display::None;
        }
    }

    // Barra localizadora superior (tecla B)
    if let Ok(mut lr) = bars.locator_root_q.single_mut() {
        let show_loc = settings.0.show_locator_bar && session.ui_mode == UiMode::Playing;
        lr.display = if show_loc { Display::Flex } else { Display::None };
        if show_loc && let Ok(mut lt) = txts.locator_q.single_mut() {
            let deg = (-player.yaw.to_degrees()).rem_euclid(360.0);
            let cardinal = match deg {
                337.5..=360.0 | 0.0..22.5 => "N",
                22.5..67.5 => "NE",
                67.5..112.5 => "E",
                112.5..157.5 => "SE",
                157.5..202.5 => "S",
                202.5..247.5 => "SO",
                247.5..292.5 => "O",
                _ => "NO",
            };
            let px = player.body.pos[0];
            let pz = player.body.pos[2];
            let mut marks = vec![format!("{cardinal} {:.0}°", deg)];
            if progress.dimension == DimensionId::Overworld {
                let vc = voxel_core::worldgen::nearest_village_center(world.generator.seed, px as i32, pz as i32);
                let vd = ((vc[0] as f32 - px).hypot(vc[2] as f32 - pz)).round() as i32;
                marks.push(format!("Aldea:{vd}m"));
                let sh = progress.stronghold_pos;
                let sd = ((sh[0] as f32 - px).hypot(sh[2] as f32 - pz)).round() as i32;
                marks.push(format!("Fin:{sd}m"));
            }
            if let Some(bed) = progress.respawn_pos {
                let bd = ((bed[0] - px).hypot(bed[2] - pz)).round() as i32;
                marks.push(format!("Cama:{bd}m"));
            }
            if let Some((dp, dim)) = progress.last_death_pos
                && dim == progress.dimension
            {
                let dd = ((dp[0] - px).hypot(dp[2] - pz)).round() as i32;
                marks.push(format!("X:{dd}m"));
            }
            if !lan.remote_positions.is_empty() {
                marks.push(format!("LAN:{} jug", lan.remote_positions.len()));
            }
            lt.0 = marks.join("   •   ");
        }
    }

    // Hotbar
    for (b, mut border) in &mut slot_border_q {
        *border = if b.0 == player.inventory.selected_hotbar {
            BorderColor::all(Color::srgb(0.98, 0.90, 0.42))
        } else {
            BorderColor::all(Color::srgb(0.36, 0.38, 0.42))
        };
    }
    for (s, mut img, mut node) in &mut bars.slot_icon_q {
        if let Some(stack) = player.inventory.slots[s.0] {
            node.display = Display::Flex;
            if let Some(atlas) = &mut img.texture_atlas {
                atlas.index = item_sprite_index(stack.item);
            }
        } else {
            node.display = Display::None;
        }
    }
    for (c, mut text) in &mut txts.slot_count_q {
        text.0 = match player.inventory.slots[c.0] {
            Some(st) if st.count > 1 => st.count.to_string(),
            _ => String::new(),
        };
    }
    if let Ok(mut label) = txts.sel_label_q.single_mut() {
        label.0 = player
            .inventory
            .selected_stack()
            .map(|st| match st.durability {
                Some(d) => format!("{} ({d})", st.item.def().name),
                None => st.item.def().name.to_string(),
            })
            .unwrap_or_default();
    }
}

fn update_advancements_and_chat_ui(
    session: Res<GameSession>,
    progress: Res<WorldProgress>,
    mut adv_items_q: Query<(&AdvRowText, &mut Text)>,
    mut chat_log_q: Query<&mut Text, (With<ChatLogText>, Without<AdvRowText>)>,
    mut chat_in_q: Query<&mut Text, (With<ChatInputText>, Without<AdvRowText>, Without<ChatLogText>)>,
    mut sign_in_q: Query<&mut Text, (With<SignEditInputText>, Without<AdvRowText>, Without<ChatLogText>, Without<ChatInputText>)>,
) {
    if session.ui_mode == UiMode::Advancements {
        for (row, mut txt) in &mut adv_items_q {
            if let Some(id) = voxel_core::rpg::AdvancementId::from_index(row.0) {
                let done = progress.unlocked_advancements.contains(&row.0);
                txt.0 = format!(
                    "{} {} — {}",
                    if done { "★" } else { "○" },
                    id.title(),
                    id.description()
                );
            }
        }
    }
    if session.ui_mode == UiMode::Chat {
        if let Ok(mut log) = chat_log_q.single_mut() {
            let start = session.chat_log.len().saturating_sub(10);
            log.0 = session.chat_log[start..].join("\n");
        }
        if let Ok(mut inp) = chat_in_q.single_mut() {
            inp.0 = format!("> {}_", session.chat_input);
        }
    }
    if matches!(session.ui_mode, UiMode::SignEdit(_))
        && let Ok(mut sinp) = sign_in_q.single_mut()
    {
        sinp.0 = format!("{}_", session.sign_input);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct ChatCmdCtx<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    session: ResMut<'w, GameSession>,
    progress: ResMut<'w, WorldProgress>,
    world: Res<'w, WorldResource>,
    clock: ResMut<'w, WorldClock>,
    settings: Res<'w, crate::window_plugin::AppSettings>,
    config: Res<'w, GameConfig>,
    lan: ResMut<'w, crate::lan_plugin::LanState>,
    player_q: Query<'w, 's, &'static mut Player>,
    cursor_q: Query<'w, 's, &'static mut bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
    mob_writer: MessageWriter<'w, crate::entities_plugin::SpawnMobMessage>,
    lan_writer: MessageWriter<'w, crate::state::LanBroadcastMessage>,
}

fn execute_chat_command(line: &str, ctx: &mut ChatCmdCtx) {
    use voxel_core::commands::{EffectCommand, LanCommand, LocateTarget, ParsedCommand, parse_command};
    match parse_command(line) {
        Err(err) => ctx.session.push_chat(format!("Error: {err}")),
        Ok(ParsedCommand::Help) => {
            for l in voxel_core::commands::HELP_TEXT.lines() {
                ctx.session.push_chat(l.to_string());
            }
        }
        Ok(ParsedCommand::Gamemode { creative }) => {
            ctx.session.game_mode = if creative { GameMode::Creative } else { GameMode::Survival };
            if let Ok(mut p) = ctx.player_q.single_mut() {
                if creative {
                    p.inventory.populate_creative_hotbar();
                } else {
                    p.body.flying = false;
                }
            }
            ctx.session.push_chat(format!(
                "Modo cambiado a {}",
                if creative { "Creativo" } else { "Supervivencia" }
            ));
        }
        Ok(ParsedCommand::Teleport { x, y, z }) => {
            if let Ok(mut p) = ctx.player_q.single_mut() {
                p.body.pos = [x, y, z];
                p.body.vel = [0.0; 3];
            }
            ctx.session.push_chat(format!("Teletransportado a ({x:.1}, {y:.1}, {z:.1})"));
        }
        Ok(ParsedCommand::TimeSet(ticks)) => {
            ctx.clock.ticks = ticks;
            ctx.session.push_chat(format!("Hora fijada a {ticks} ticks."));
        }
        Ok(ParsedCommand::Weather(w)) => {
            ctx.session.weather = w;
            ctx.session.weather_timer = 180.0;
            ctx.lan_writer.write(crate::state::LanBroadcastMessage {
                packet: voxel_core::net_lan::LanPacket::TimeWeather {
                    ticks: ctx.clock.ticks,
                    weather: w,
                },
            });
            ctx.session.push_chat(format!("Clima fijado: {}", w.name_es()));
        }
        Ok(ParsedCommand::Give { item, count }) => {
            if let Ok(mut p) = ctx.player_q.single_mut() {
                p.inventory.add_item(item, count);
                ctx.session.push_chat(format!("Entregado: {} ×{count}", item.def().name));
            }
        }
        Ok(ParsedCommand::Locate(target)) => {
            let ppos = ctx.player_q.single().map(|p| p.body.pos).unwrap_or([0.0; 3]);
            let (label, pos) = match target {
                LocateTarget::Village => (
                    "Aldea",
                    voxel_core::worldgen::nearest_village_center(ctx.world.generator.seed, ppos[0] as i32, ppos[2] as i32),
                ),
                LocateTarget::Dungeon => (
                    "Mazmorra",
                    voxel_core::worldgen::nearest_dungeon_center(ctx.world.generator.seed, ppos[0] as i32, ppos[2] as i32),
                ),
                LocateTarget::Stronghold => ("Santuario del Fin", ctx.progress.stronghold_pos),
            };
            ctx.session.push_chat(format!("{label} más cercana: ({}, {}, {})", pos[0], pos[1], pos[2]));
        }
        Ok(ParsedCommand::Summon(kind)) => {
            if let Ok(p) = ctx.player_q.single() {
                let fwd = Quat::from_rotation_y(p.yaw) * -Vec3::Z;
                let pos = [p.body.pos[0] + fwd.x * 4.0, p.body.pos[1] + 0.5, p.body.pos[2] + fwd.z * 4.0];
                ctx.mob_writer.write(crate::entities_plugin::SpawnMobMessage { kind, pos });
                ctx.session.push_chat(format!("Invocado: {}", kind.name()));
            }
        }
        Ok(ParsedCommand::Xp { add_levels, amount }) => {
            if add_levels {
                ctx.progress.xp_level += amount;
            } else {
                ctx.progress.grant_xp(amount);
            }
            ctx.session.push_chat(format!("XP actual: Nv. {} ({} pts)", ctx.progress.xp_level, ctx.progress.xp_points));
        }
        Ok(ParsedCommand::Effect(eff)) => match eff {
            EffectCommand::Clear => {
                ctx.session.active_effects.clear();
                ctx.session.push_chat("Efectos eliminados.");
            }
            EffectCommand::Apply { kind, seconds } => {
                voxel_core::rpg::add_effect(&mut ctx.session.active_effects, kind, seconds, 0);
                ctx.session.push_chat(format!("Aplicado {} ({seconds:.0}s).", kind.name()));
            }
        },
        Ok(ParsedCommand::Lan(lan_cmd)) => match lan_cmd {
            LanCommand::Host(port) => match ctx.lan.host(port, ctx.config.world_name.clone(), ctx.settings.0.player_name.clone()) {
                Ok(p) => ctx.session.push_chat(format!("Anfitrión LAN abierto en puerto UDP {p}.")),
                Err(e) => ctx.session.push_chat(e),
            },
            LanCommand::Join { host, port } => match ctx.lan.join(&format!("{host}:{port}"), ctx.settings.0.player_name.clone()) {
                Ok(()) => ctx.session.push_chat(format!("Conectando a {host}:{port}...")),
                Err(e) => ctx.session.push_chat(e),
            },
            LanCommand::Off => {
                ctx.lan.disconnect();
                ctx.session.push_chat("LAN desconectado.");
            }
            LanCommand::Status => {
                let s = ctx.lan.status_text();
                ctx.session.push_chat(s);
            }
        },
        Ok(ParsedCommand::Seed) => {
            ctx.session.push_chat(format!("Semilla del mundo: {}", ctx.world.generator.seed));
        }
        Ok(ParsedCommand::ClearInventory) => {
            if let Ok(mut p) = ctx.player_q.single_mut() {
                for slot in &mut p.inventory.slots {
                    *slot = None;
                }
                ctx.session.push_chat("Inventario vaciado.");
            }
        }
    }
}

fn handle_chat_and_sign_input(
    mut key_ev: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut ctx: ChatCmdCtx,
    mut skip_open_char: Local<bool>,
) {
    if ctx.session.screen != AppScreen::Playing {
        key_ev.clear();
        return;
    }

    // Abrir consola con T o /
    if ctx.session.ui_mode == UiMode::Playing {
        if ctx.keys.just_pressed(KeyCode::KeyT) {
            ctx.session.ui_mode = UiMode::Chat;
            ctx.session.chat_input.clear();
            ctx.session.cursor_locked = false;
            crate::player_plugin::set_cursor_locked(&mut ctx.cursor_q, false);
            *skip_open_char = true;
            key_ev.clear();
            return;
        }
        if ctx.keys.just_pressed(KeyCode::Slash) {
            ctx.session.ui_mode = UiMode::Chat;
            ctx.session.chat_input = "/".into();
            ctx.session.cursor_locked = false;
            crate::player_plugin::set_cursor_locked(&mut ctx.cursor_q, false);
            *skip_open_char = true;
            key_ev.clear();
            return;
        }
        key_ev.clear();
        return;
    }

    if ctx.session.ui_mode != UiMode::Chat && !matches!(ctx.session.ui_mode, UiMode::SignEdit(_)) {
        key_ev.clear();
        return;
    }

    for ev in key_ev.read() {
        if ev.state != bevy::input::ButtonState::Pressed {
            continue;
        }
        if *skip_open_char {
            *skip_open_char = false;
            continue;
        }
        match ev.key_code {
            KeyCode::Enter => {
                if ctx.session.ui_mode == UiMode::Chat {
                    let line = ctx.session.chat_input.trim().to_string();
                    ctx.session.chat_input.clear();
                    if !line.is_empty() {
                        if line.starts_with('/') {
                            execute_chat_command(&line, &mut ctx);
                        } else {
                            let msg = format!("<{}> {line}", ctx.settings.0.player_name);
                            ctx.session.push_chat(msg.clone());
                            ctx.lan_writer.write(crate::state::LanBroadcastMessage {
                                packet: voxel_core::net_lan::LanPacket::Chat {
                                    sender: ctx.settings.0.player_name.clone(),
                                    text: line,
                                },
                            });
                        }
                    }
                } else if let UiMode::SignEdit(pos) = ctx.session.ui_mode {
                    let text = ctx.session.sign_input.trim().to_string();
                    if let Some((_, s)) = ctx.progress.signs.iter_mut().find(|(p, _)| *p == pos) {
                        *s = text;
                    } else {
                        ctx.progress.signs.push((pos, text));
                    }
                    ctx.session.notify("Cartel guardado");
                }
                ctx.session.ui_mode = UiMode::Playing;
                ctx.session.cursor_locked = true;
                crate::player_plugin::set_cursor_locked(&mut ctx.cursor_q, true);
                return;
            }
            KeyCode::Backspace => {
                if ctx.session.ui_mode == UiMode::Chat {
                    ctx.session.chat_input.pop();
                } else {
                    ctx.session.sign_input.pop();
                }
            }
            _ => {
                if let Some(txt) = &ev.text {
                    let filtered: String = txt.chars().filter(|c| !c.is_control()).collect();
                    if !filtered.is_empty() {
                        if ctx.session.ui_mode == UiMode::Chat && ctx.session.chat_input.len() < 120 {
                            ctx.session.chat_input.push_str(&filtered);
                        } else if matches!(ctx.session.ui_mode, UiMode::SignEdit(_)) && ctx.session.sign_input.len() < 64 {
                            ctx.session.sign_input.push_str(&filtered);
                        }
                    }
                }
            }
        }
    }
}

fn update_boss_bar(
    session: Res<GameSession>,
    progress: Res<WorldProgress>,
    dragons_q: Query<&VoidDragonEntity>,
    crystals_q: Query<&EndCrystalEntity>,
    mut root_q: Query<&mut Node, With<BossBarRoot>>,
    mut fill_q: Query<&mut Node, (With<BossBarFill>, Without<BossBarRoot>)>,
    mut label_q: Query<&mut Text, With<BossBarLabel>>,
) {
    let show = session.screen == AppScreen::Playing
        && progress.dimension == DimensionId::End
        && !progress.dragon_defeated;
    if let Ok(mut n) = root_q.single_mut() {
        n.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        return;
    }
    if let Ok(dragon) = dragons_q.single() {
        let pct = (dragon.0.health / dragon.0.max_health * 100.0).clamp(0.0, 100.0);
        if let Ok(mut f) = fill_q.single_mut() {
            f.width = Val::Percent(pct);
        }
        let alive_c = crystals_q.iter().filter(|c| c.sim.alive).count();
        if let Ok(mut t) = label_q.single_mut() {
            t.0 = format!(
                "Dragón del Vacío — {:.0}/{:.0} HP  |  Cristales: {alive_c}",
                dragon.0.health, dragon.0.max_health
            );
        }
    }
}

fn update_debug_hud(
    diagnostics: Res<DiagnosticsStore>,
    session: Res<GameSession>,
    config: Res<GameConfig>,
    clock: Res<WorldClock>,
    progress: Res<WorldProgress>,
    world: Res<WorldResource>,
    voxel_mats: Res<VoxelMaterials>,
    lan: Res<crate::lan_plugin::LanState>,
    player_q: Query<&Player>,
    mut text_q: Query<(&mut Text, &mut Node), With<DebugHudText>>,
) {
    let Ok((mut text, mut node)) = text_q.single_mut() else {
        return;
    };
    if session.screen != AppScreen::Playing || !session.show_debug {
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
    let [px, py, pz] = player.body.pos;
    let wx = px.floor() as i32;
    let wy = py.floor() as i32;
    let wz = pz.floor() as i32;
    let (cx, cz) = world_to_chunk(wx, wz);
    let (sky_l, blk_l) = world.data.get_light(wx, wy, wz);
    let biome = world
        .data
        .get_chunk(cx, cz)
        .map(|c| c.get_biome(wx.rem_euclid(16) as usize, wz.rem_euclid(16) as usize).name())
        .unwrap_or("—");
    let section_y = y_to_section(wy).map(|(sy, _)| section_to_world_y(sy, 0)).unwrap_or(0);
    let sh = progress.stronghold_pos;

    text.0 = format!(
        "VoxelCraft v2.0.0 — Rust + Bevy\n\
         FPS: {fps:.1} | Chunks: {} | Mallas: {} | Dist: {}\n\
         Dim: {} | Cámara: {} | Clima: {}\n\
         XYZ: {px:.1} / {py:.1} / {pz:.1} | Chunk: ({cx}, {cz}) | SecY: {section_y}\n\
         Bioma: {biome} | Luz cielo/bloque: {sky_l}/{blk_l} | XP Nv.{}\n\
         Santuario: ({}, {}, {}) | Día {} ({}) | Add-Ons: {}\n\
         LAN: {}\n\
         Atlas 32×32: {} ext | T/[/] chat | L logros | B brújula | F7 mob | F8 tiempo | F11 full",
        world.data.chunks.len(),
        world.active_meshes,
        config.render_distance,
        progress.dimension.name(),
        session.perspective.name(),
        session.weather.name_es(),
        progress.xp_level,
        sh[0],
        sh[1],
        sh[2],
        clock.day(),
        clock.clock_label(),
        session.addons_loaded,
        lan.status_text(),
        voxel_mats.overrides_loaded,
    );
}
