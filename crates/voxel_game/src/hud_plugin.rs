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
struct StatusBannerText;

#[derive(Component)]
struct HeartIcon(usize);

#[derive(Component)]
struct FoodIcon(usize);

#[derive(Component)]
struct BubbleRow;

#[derive(Component)]
struct BubbleIcon(usize);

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

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud).add_systems(
            Update,
            (
                update_hud_visibility,
                update_hotbar_and_icons,
                update_boss_bar,
                update_debug_hud,
            ),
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

            // 2. Barra de minado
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

            // 3. Barra de Jefe (Dragón del Vacío) arriba al centro
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(12.0),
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

            // 4. Etiqueta de dimensión (arriba derecha)
            hud.spawn((
                Text::new("Mundo Principal"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.96, 1.0)),
                BackgroundColor(Color::srgba(0.05, 0.07, 0.11, 0.60)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(10.0),
                    right: Val::Px(12.0),
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                Pickable::IGNORE,
                DimensionBadge,
            ));

            // 5. Banner temporal de estado (arriba al centro bajo barra de jefe)
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(54.0),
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

            // 7. Contenedor inferior: nombre de ítem, burbujas, corazones/muslos y hotbar 32×32
            hud.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(12.0),
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(5.0),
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
        });
}

fn update_hud_visibility(
    session: Res<GameSession>,
    mut root_q: Query<&mut Node, With<HudRoot>>,
    mut cross_q: Query<&mut Node, (With<CrosshairPart>, Without<HudRoot>)>,
) {
    let show_hud = session.screen == AppScreen::Playing;
    if let Ok(mut n) = root_q.single_mut() {
        n.display = if show_hud { Display::Flex } else { Display::None };
    }
    let show_cross = show_hud && session.ui_mode == UiMode::Playing;
    for mut n in &mut cross_q {
        n.display = if show_cross { Display::Flex } else { Display::None };
    }
}

fn update_hotbar_and_icons(
    session: Res<GameSession>,
    progress: Res<WorldProgress>,
    player_q: Query<&Player>,
    mut mining_root_q: Query<&mut Node, With<MiningBarRoot>>,
    mut mining_fill_q: Query<&mut Node, (With<MiningBarFill>, Without<MiningBarRoot>)>,
    mut dim_q: Query<&mut Text, With<DimensionBadge>>,
    mut banner_q: Query<&mut Text, (With<StatusBannerText>, Without<DimensionBadge>)>,
    mut sel_label_q: Query<
        &mut Text,
        (
            With<SelectedItemLabel>,
            Without<DimensionBadge>,
            Without<StatusBannerText>,
        ),
    >,
    mut hearts_q: Query<(&HeartIcon, &mut ImageNode)>,
    mut foods_q: Query<(&FoodIcon, &mut ImageNode), Without<HeartIcon>>,
    mut bubble_row_q: Query<
        &mut Node,
        (With<BubbleRow>, Without<MiningBarRoot>, Without<MiningBarFill>),
    >,
    mut bubbles_q: Query<(&BubbleIcon, &mut ImageNode), (Without<HeartIcon>, Without<FoodIcon>)>,
    mut slot_border_q: Query<(&HotbarSlotBorder, &mut BorderColor)>,
    mut slot_icon_q: Query<
        (&HotbarSlotIcon, &mut ImageNode, &mut Node),
        (
            Without<HeartIcon>,
            Without<FoodIcon>,
            Without<BubbleIcon>,
            Without<MiningBarRoot>,
            Without<MiningBarFill>,
            Without<BubbleRow>,
        ),
    >,
    mut slot_count_q: Query<
        (&HotbarSlotCount, &mut Text),
        (
            Without<DimensionBadge>,
            Without<StatusBannerText>,
            Without<SelectedItemLabel>,
        ),
    >,
) {
    if session.screen != AppScreen::Playing {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };

    if let Ok(mut t) = dim_q.single_mut() {
        t.0 = format!(
            "{}  |  {}",
            progress.dimension.name(),
            if session.game_mode == GameMode::Creative {
                "Creativo"
            } else {
                "Supervivencia"
            }
        );
    }

    if let Ok(mut t) = banner_q.single_mut() {
        t.0 = session
            .status_banner
            .as_ref()
            .map(|(m, _)| m.clone())
            .unwrap_or_default();
    }

    if let Ok(mut node) = mining_root_q.single_mut() {
        node.display = if player.break_progress > 0.01 {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut fill) = mining_fill_q.single_mut() {
        fill.width = Val::Percent((player.break_progress * 100.0).clamp(0.0, 100.0));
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
    if let Ok(mut n) = bubble_row_q.single_mut() {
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

    // Hotbar
    for (b, mut border) in &mut slot_border_q {
        *border = if b.0 == player.inventory.selected_hotbar {
            BorderColor::all(Color::srgb(0.98, 0.90, 0.42))
        } else {
            BorderColor::all(Color::srgb(0.36, 0.38, 0.42))
        };
    }
    for (s, mut img, mut node) in &mut slot_icon_q {
        if let Some(stack) = player.inventory.slots[s.0] {
            node.display = Display::Flex;
            if let Some(atlas) = &mut img.texture_atlas {
                atlas.index = item_sprite_index(stack.item);
            }
        } else {
            node.display = Display::None;
        }
    }
    for (c, mut text) in &mut slot_count_q {
        text.0 = match player.inventory.slots[c.0] {
            Some(st) if st.count > 1 => st.count.to_string(),
            _ => String::new(),
        };
    }
    if let Ok(mut label) = sel_label_q.single_mut() {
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
        "VoxelCraft v1.0.0 — Rust + Bevy\n\
         FPS: {fps:.1} | Chunks: {} | Mallas: {} | Dist: {}\n\
         Dim: {} | Cámara: {}\n\
         XYZ: {px:.1} / {py:.1} / {pz:.1} | Chunk: ({cx}, {cz}) | SecY: {section_y}\n\
         Bioma: {biome} | Luz cielo/bloque: {sky_l}/{blk_l}\n\
         Santuario: ({}, {}, {}) | Día {} ({})\n\
         Atlas 32×32: {} ext | F5 cámara | F9 texturas | F11 pantalla completa",
        world.data.chunks.len(),
        world.active_meshes,
        config.render_distance,
        progress.dimension.name(),
        session.perspective.name(),
        sh[0],
        sh[1],
        sh[2],
        clock.day(),
        clock.clock_label(),
        voxel_mats.overrides_loaded,
    );
}
