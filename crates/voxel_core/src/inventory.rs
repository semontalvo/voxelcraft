//! Inventario, ítems, herramientas, tiempos de minado y recetas de crafteo 2×2 / 3×3.

use serde::{Deserialize, Serialize};

use crate::block::{BlockId, ToolKind, ToolTier};

/// Identificador de ítem. Los primeros IDs (`1..=39`) coinciden 1:1 con `BlockId`.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
pub struct ItemId(pub u16);

impl ItemId {
    // Bloques colocables (coinciden con BlockId)
    pub const COBBLESTONE: Self = Self(BlockId::COBBLESTONE.0);
    pub const DEEPSLATE: Self = Self(BlockId::DEEPSLATE.0);
    pub const DIRT: Self = Self(BlockId::DIRT.0);
    pub const GRASS_BLOCK: Self = Self(BlockId::GRASS_BLOCK.0);
    pub const SAND: Self = Self(BlockId::SAND.0);
    pub const GRAVEL: Self = Self(BlockId::GRAVEL.0);
    pub const CLAY: Self = Self(BlockId::CLAY.0);
    pub const OAK_LOG: Self = Self(BlockId::OAK_LOG.0);
    pub const OAK_PLANKS: Self = Self(BlockId::OAK_PLANKS.0);
    pub const OAK_LEAVES: Self = Self(BlockId::OAK_LEAVES.0);
    pub const BIRCH_LOG: Self = Self(BlockId::BIRCH_LOG.0);
    pub const BIRCH_PLANKS: Self = Self(BlockId::BIRCH_PLANKS.0);
    pub const SPRUCE_LOG: Self = Self(BlockId::SPRUCE_LOG.0);
    pub const CACTUS: Self = Self(BlockId::CACTUS.0);
    pub const GLASS: Self = Self(BlockId::GLASS.0);
    pub const CRAFTING_TABLE: Self = Self(BlockId::CRAFTING_TABLE.0);
    pub const FURNACE: Self = Self(BlockId::FURNACE.0);
    pub const TORCH: Self = Self(BlockId::TORCH.0);
    pub const GLOWSTONE: Self = Self(BlockId::GLOWSTONE.0);
    pub const BRICKS: Self = Self(BlockId::BRICKS.0);
    pub const STONE_BRICKS: Self = Self(BlockId::STONE_BRICKS.0);
    pub const SNOW_BLOCK: Self = Self(BlockId::SNOW_BLOCK.0);
    pub const STONE: Self = Self(BlockId::STONE.0);
    pub const OBSIDIAN: Self = Self(BlockId::OBSIDIAN.0);
    pub const NETHERRACK: Self = Self(BlockId::NETHERRACK.0);
    pub const NETHER_BRICKS: Self = Self(BlockId::NETHER_BRICKS.0);
    pub const SOUL_SAND: Self = Self(BlockId::SOUL_SAND.0);
    pub const END_STONE: Self = Self(BlockId::END_STONE.0);
    pub const END_PORTAL_FRAME: Self = Self(BlockId::END_PORTAL_FRAME.0);
    pub const DRAGON_EGG: Self = Self(BlockId::DRAGON_EGG.0);
    pub const MOSSY_STONE_BRICKS: Self = Self(BlockId::MOSSY_STONE_BRICKS.0);
    pub const MAGMA_BLOCK: Self = Self(BlockId::MAGMA_BLOCK.0);

    // Materiales y comida (100+)
    pub const STICK: Self = Self(100);
    pub const COAL: Self = Self(101);
    pub const RAW_IRON: Self = Self(102);
    pub const IRON_INGOT: Self = Self(103);
    pub const GOLD_INGOT: Self = Self(104);
    pub const DIAMOND: Self = Self(105);
    pub const APPLE: Self = Self(106);
    pub const BREAD: Self = Self(107);
    pub const REDSTONE: Self = Self(108);
    pub const RAW_GOLD: Self = Self(109);
    pub const CHARCOAL: Self = Self(110);
    pub const BRICK: Self = Self(111);
    pub const RAW_BEEF: Self = Self(112);
    pub const COOKED_BEEF: Self = Self(113);
    pub const BUCKET: Self = Self(114);
    pub const WATER_BUCKET: Self = Self(115);
    pub const LAVA_BUCKET: Self = Self(116);
    pub const RAW_PORK: Self = Self(117);
    pub const COOKED_PORK: Self = Self(118);
    pub const FLINT: Self = Self(119);
    pub const FLINT_AND_STEEL: Self = Self(140);
    pub const VOID_PEARL: Self = Self(141);
    pub const BLAZE_ROD: Self = Self(142);
    pub const BLAZE_POWDER: Self = Self(143);
    pub const VOID_EYE: Self = Self(144);
    pub const BOW: Self = Self(145);
    pub const ARROW: Self = Self(146);

    // Herramientas (120+)
    pub const WOOD_PICKAXE: Self = Self(120);
    pub const WOOD_AXE: Self = Self(121);
    pub const WOOD_SHOVEL: Self = Self(122);
    pub const WOOD_SWORD: Self = Self(123);

    pub const STONE_PICKAXE: Self = Self(124);
    pub const STONE_AXE: Self = Self(125);
    pub const STONE_SHOVEL: Self = Self(126);
    pub const STONE_SWORD: Self = Self(127);

    pub const IRON_PICKAXE: Self = Self(128);
    pub const IRON_AXE: Self = Self(129);
    pub const IRON_SHOVEL: Self = Self(130);
    pub const IRON_SWORD: Self = Self(131);

    pub const DIAMOND_PICKAXE: Self = Self(132);
    pub const DIAMOND_AXE: Self = Self(133);
    pub const DIAMOND_SHOVEL: Self = Self(134);
    pub const DIAMOND_SWORD: Self = Self(135);

    /// Mapea el bloque minado al ítem que suelta (teniendo en cuenta herramientas mínimas).
    pub fn drop_for_block(block: BlockId, held: Option<ItemId>) -> Option<(ItemId, u8)> {
        let def = block.def();
        if block.is_air() || def.is_fluid || block == BlockId::BEDROCK {
            return None;
        }
        let tier = held
            .and_then(|i| i.def().tool)
            .map(|(_, t, _)| t)
            .unwrap_or(ToolTier::Hand);
        let kind = held
            .and_then(|i| i.def().tool)
            .map(|(k, _, _)| k)
            .unwrap_or(ToolKind::None);

        if def.min_harvest_tier > ToolTier::Hand
            && (kind != def.preferred_tool || tier < def.min_harvest_tier)
        {
            return None;
        }

        match block {
            BlockId::GRASS_BLOCK => Some((Self::DIRT, 1)),
            BlockId::STONE => Some((Self::COBBLESTONE, 1)),
            BlockId::DEEPSLATE => Some((Self::DEEPSLATE, 1)),
            BlockId::COAL_ORE => Some((Self::COAL, 1)),
            BlockId::IRON_ORE => Some((Self::RAW_IRON, 1)),
            BlockId::GOLD_ORE => Some((Self::RAW_GOLD, 1)),
            BlockId::DIAMOND_ORE => Some((Self::DIAMOND, 1)),
            BlockId::REDSTONE_ORE => Some((Self::REDSTONE, 4)),
            BlockId::FURNACE_LIT => Some((Self::FURNACE, 1)),
            BlockId::OBSIDIAN => Some((Self::OBSIDIAN, 1)),
            BlockId::DRAGON_EGG => Some((Self::DRAGON_EGG, 1)),
            BlockId::NETHER_PORTAL
            | BlockId::END_PORTAL
            | BlockId::END_PORTAL_FRAME
            | BlockId::END_PORTAL_FRAME_LIT
            | BlockId::FIRE
            | BlockId::GLASS
            | BlockId::ICE
            | BlockId::TALL_GRASS
            | BlockId::DEAD_BUSH => None,
            BlockId::OAK_LEAVES => Some((Self::APPLE, 1)),
            BlockId::OAK_DOOR_OPEN => Some((Self(BlockId::OAK_DOOR_CLOSED.0), 1)),
            BlockId::LEVER_ON => Some((Self(BlockId::LEVER_OFF.0), 1)),
            BlockId::STONE_BUTTON_ON => Some((Self(BlockId::STONE_BUTTON.0), 1)),
            BlockId::PRESSURE_PLATE_ON => Some((Self(BlockId::PRESSURE_PLATE.0), 1)),
            BlockId::REDSTONE_LAMP_ON => Some((Self(BlockId::REDSTONE_LAMP_OFF.0), 1)),
            BlockId::REDSTONE_WIRE_OFF | BlockId::REDSTONE_WIRE_ON => Some((Self::REDSTONE, 1)),
            BlockId::PISTON_EXTENDED => Some((Self(BlockId::PISTON.0), 1)),
            BlockId::PISTON_HEAD | BlockId::MOB_SPAWNER => None,
            BlockId::FARMLAND | BlockId::FARMLAND_WET => Some((Self::DIRT, 1)),
            BlockId::WHEAT_0 | BlockId::WHEAT_1 => Some((Self::WHEAT_SEEDS, 1)),
            BlockId::WHEAT_2 => Some((Self::WHEAT, 1)),
            BlockId::CARROT_0 => Some((Self::CARROT, 1)),
            BlockId::CARROT_1 => Some((Self::CARROT, 2)),
            BlockId::EMERALD_ORE => Some((Self::EMERALD, 1)),
            BlockId::BOOKSHELF => Some((Self::BOOK, 3)),
            _ => Some((Self(block.0), 1)),
        }
    }

    pub fn def(self) -> ItemDef {
        // Bloques estándar 1..=BLOCK_COUNT-1
        if (self.0 as usize) < crate::block::BLOCK_COUNT && self.0 > 0 {
            let bdef = BlockId(self.0).def();
            return ItemDef {
                id: self,
                name: bdef.display_name,
                max_stack: 64,
                place_block: Some(bdef.id),
                tool: None,
                food_restore: None,
                preview_color: block_preview_color(bdef.id),
                atlas_tile: Some(bdef.tiles.side),
            };
        }

        match self {
            Self::STICK => ItemDef {
                id: self,
                name: "Palo",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [148, 108, 62, 255],
                atlas_tile: None,
            },
            Self::COAL => ItemDef {
                id: self,
                name: "Carbón",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [42, 42, 46, 255],
                atlas_tile: None,
            },
            Self::RAW_IRON => ItemDef {
                id: self,
                name: "Hierro bruto",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [204, 172, 146, 255],
                atlas_tile: None,
            },
            Self::IRON_INGOT => ItemDef {
                id: self,
                name: "Lingote de hierro",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [220, 224, 230, 255],
                atlas_tile: None,
            },
            Self::GOLD_INGOT => ItemDef {
                id: self,
                name: "Lingote de oro",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [248, 214, 72, 255],
                atlas_tile: None,
            },
            Self::DIAMOND => ItemDef {
                id: self,
                name: "Diamante",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [86, 236, 224, 255],
                atlas_tile: None,
            },
            Self::REDSTONE => ItemDef {
                id: self,
                name: "Polvo de redstone",
                max_stack: 64,
                place_block: Some(BlockId::REDSTONE_WIRE_OFF),
                tool: None,
                food_restore: None,
                preview_color: [220, 42, 32, 255],
                atlas_tile: None,
            },
            Self::RAW_GOLD => ItemDef {
                id: self,
                name: "Oro bruto",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [228, 186, 56, 255],
                atlas_tile: None,
            },
            Self::CHARCOAL => ItemDef {
                id: self,
                name: "Carbón vegetal",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [62, 56, 52, 255],
                atlas_tile: None,
            },
            Self::BRICK => ItemDef {
                id: self,
                name: "Ladrillo",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [176, 82, 62, 255],
                atlas_tile: None,
            },
            Self::RAW_BEEF => ItemDef {
                id: self,
                name: "Carne cruda",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: Some((3, 1.8)),
                preview_color: [198, 72, 72, 255],
                atlas_tile: None,
            },
            Self::COOKED_BEEF => ItemDef {
                id: self,
                name: "Filete asado",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: Some((8, 12.8)),
                preview_color: [132, 76, 48, 255],
                atlas_tile: None,
            },
            Self::BUCKET => ItemDef {
                id: self,
                name: "Cubo vacío",
                max_stack: 16,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [188, 194, 204, 255],
                atlas_tile: None,
            },
            Self::WATER_BUCKET => ItemDef {
                id: self,
                name: "Cubo con agua",
                max_stack: 1,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [62, 134, 232, 255],
                atlas_tile: None,
            },
            Self::LAVA_BUCKET => ItemDef {
                id: self,
                name: "Cubo con lava",
                max_stack: 1,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [244, 120, 26, 255],
                atlas_tile: None,
            },
            Self::RAW_PORK => ItemDef {
                id: self,
                name: "Chuleta cruda",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: Some((3, 1.8)),
                preview_color: [236, 146, 152, 255],
                atlas_tile: None,
            },
            Self::COOKED_PORK => ItemDef {
                id: self,
                name: "Chuleta asada",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: Some((8, 12.8)),
                preview_color: [192, 134, 82, 255],
                atlas_tile: None,
            },
            Self::FLINT => ItemDef {
                id: self,
                name: "Pedernal",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [68, 70, 76, 255],
                atlas_tile: None,
            },
            Self::FLINT_AND_STEEL => ItemDef {
                id: self,
                name: "Pedernal y acero",
                max_stack: 1,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [198, 204, 214, 255],
                atlas_tile: None,
            },
            Self::VOID_PEARL => ItemDef {
                id: self,
                name: "Perla del Vacío",
                max_stack: 16,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [34, 156, 142, 255],
                atlas_tile: None,
            },
            Self::BLAZE_ROD => ItemDef {
                id: self,
                name: "Vara ígnea",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [255, 198, 42, 255],
                atlas_tile: None,
            },
            Self::BLAZE_POWDER => ItemDef {
                id: self,
                name: "Polvo ígneo",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [250, 156, 30, 255],
                atlas_tile: None,
            },
            Self::VOID_EYE => ItemDef {
                id: self,
                name: "Ojo del Vacío",
                max_stack: 16,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [48, 212, 168, 255],
                atlas_tile: None,
            },
            Self::BOW => ItemDef {
                id: self,
                name: "Arco",
                max_stack: 1,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [148, 102, 54, 255],
                atlas_tile: None,
            },
            Self::ARROW => ItemDef {
                id: self,
                name: "Flecha",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [204, 206, 214, 255],
                atlas_tile: None,
            },
            Self::APPLE => ItemDef {
                id: self,
                name: "Manzana",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: Some((4, 2.4)),
                preview_color: [212, 46, 46, 255],
                atlas_tile: None,
            },
            Self::BREAD => ItemDef {
                id: self,
                name: "Pan",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: Some((5, 6.0)),
                preview_color: [204, 154, 74, 255],
                atlas_tile: None,
            },
            Self::WOOD_PICKAXE => tool_def(self, "Pico de madera", ToolKind::Pickaxe, ToolTier::Wood, 59, [168, 130, 76, 255]),
            Self::WOOD_AXE => tool_def(self, "Hacha de madera", ToolKind::Axe, ToolTier::Wood, 59, [168, 130, 76, 255]),
            Self::WOOD_SHOVEL => tool_def(self, "Pala de madera", ToolKind::Shovel, ToolTier::Wood, 59, [168, 130, 76, 255]),
            Self::WOOD_SWORD => tool_def(self, "Espada de madera", ToolKind::Sword, ToolTier::Wood, 59, [168, 130, 76, 255]),
            Self::STONE_PICKAXE => tool_def(self, "Pico de piedra", ToolKind::Pickaxe, ToolTier::Stone, 131, [145, 148, 154, 255]),
            Self::STONE_AXE => tool_def(self, "Hacha de piedra", ToolKind::Axe, ToolTier::Stone, 131, [145, 148, 154, 255]),
            Self::STONE_SHOVEL => tool_def(self, "Pala de piedra", ToolKind::Shovel, ToolTier::Stone, 131, [145, 148, 154, 255]),
            Self::STONE_SWORD => tool_def(self, "Espada de piedra", ToolKind::Sword, ToolTier::Stone, 131, [145, 148, 154, 255]),
            Self::IRON_PICKAXE => tool_def(self, "Pico de hierro", ToolKind::Pickaxe, ToolTier::Iron, 250, [220, 224, 232, 255]),
            Self::IRON_AXE => tool_def(self, "Hacha de hierro", ToolKind::Axe, ToolTier::Iron, 250, [220, 224, 232, 255]),
            Self::IRON_SHOVEL => tool_def(self, "Pala de hierro", ToolKind::Shovel, ToolTier::Iron, 250, [220, 224, 232, 255]),
            Self::IRON_SWORD => tool_def(self, "Espada de hierro", ToolKind::Sword, ToolTier::Iron, 250, [220, 224, 232, 255]),
            Self::DIAMOND_PICKAXE => tool_def(self, "Pico de diamante", ToolKind::Pickaxe, ToolTier::Diamond, 1561, [86, 236, 224, 255]),
            Self::DIAMOND_AXE => tool_def(self, "Hacha de diamante", ToolKind::Axe, ToolTier::Diamond, 1561, [86, 236, 224, 255]),
            Self::DIAMOND_SHOVEL => tool_def(self, "Pala de diamante", ToolKind::Shovel, ToolTier::Diamond, 1561, [86, 236, 224, 255]),
            Self::DIAMOND_SWORD => tool_def(self, "Espada de diamante", ToolKind::Sword, ToolTier::Diamond, 1561, [86, 236, 224, 255]),
            _ if crate::items_v2::item_def_v2(self).is_some() => crate::items_v2::item_def_v2(self).unwrap(),
            _ => ItemDef {
                id: self,
                name: "Objeto",
                max_stack: 64,
                place_block: None,
                tool: None,
                food_restore: None,
                preview_color: [255, 0, 255, 255],
                atlas_tile: None,
            },
        }
    }
}

pub(crate) const fn tool_def(
    id: ItemId,
    name: &'static str,
    kind: ToolKind,
    tier: ToolTier,
    durability: u16,
    color: [u8; 4],
) -> ItemDef {
    ItemDef {
        id,
        name,
        max_stack: 1,
        place_block: None,
        tool: Some((kind, tier, durability)),
        food_restore: None,
        preview_color: color,
        atlas_tile: None,
    }
}

fn block_preview_color(id: BlockId) -> [u8; 4] {
    match id {
        BlockId::GRASS_BLOCK => [106, 168, 68, 255],
        BlockId::DIRT => [134, 96, 67, 255],
        BlockId::STONE => [128, 128, 130, 255],
        BlockId::COBBLESTONE => [114, 114, 116, 255],
        BlockId::DEEPSLATE => [76, 78, 84, 255],
        BlockId::SAND => [218, 206, 148, 255],
        BlockId::GRAVEL => [138, 132, 130, 255],
        BlockId::CLAY => [156, 164, 180, 255],
        BlockId::OAK_LOG => [114, 86, 52, 255],
        BlockId::OAK_PLANKS => [168, 132, 80, 255],
        BlockId::OAK_LEAVES => [72, 136, 46, 255],
        BlockId::BIRCH_LOG => [216, 212, 204, 255],
        BlockId::BIRCH_PLANKS => [198, 180, 128, 255],
        BlockId::SPRUCE_LOG => [64, 46, 28, 255],
        BlockId::CACTUS => [76, 134, 52, 255],
        BlockId::GLASS => [198, 232, 244, 210],
        BlockId::CRAFTING_TABLE => [152, 102, 54, 255],
        BlockId::FURNACE => [118, 118, 122, 255],
        BlockId::FURNACE_LIT => [214, 112, 42, 255],
        BlockId::OBSIDIAN => [36, 22, 54, 255],
        BlockId::TORCH => [255, 204, 86, 255],
        BlockId::GLOWSTONE => [246, 212, 114, 255],
        BlockId::BRICKS => [168, 86, 68, 255],
        BlockId::STONE_BRICKS => [132, 132, 136, 255],
        BlockId::SNOW_BLOCK => [242, 246, 252, 255],
        BlockId::ICE => [156, 204, 244, 210],
        _ => [160, 160, 160, 255],
    }
}

/// Metadatos de un ítem.
#[derive(Copy, Clone, Debug)]
pub struct ItemDef {
    pub id: ItemId,
    pub name: &'static str,
    pub max_stack: u8,
    pub place_block: Option<BlockId>,
    pub tool: Option<(ToolKind, ToolTier, u16)>,
    pub food_restore: Option<(u8, f32)>,
    pub preview_color: [u8; 4],
    pub atlas_tile: Option<u16>,
}

/// Pila de ítems en un slot de inventario.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ItemStack {
    pub item: ItemId,
    pub count: u8,
    pub durability: Option<u16>,
    #[serde(default)]
    pub enchants: crate::rpg::ItemEnchantments,
}

impl ItemStack {
    pub fn new(item: ItemId, count: u8) -> Self {
        let durability = item.def().tool.map(|(_, _, d)| d);
        Self {
            item,
            count: count.min(item.def().max_stack),
            durability,
            enchants: crate::rpg::ItemEnchantments::default(),
        }
    }
}

/// Calcula el tiempo en segundos para romper un bloque según dureza y herramienta (Minecraft Wiki).
/// Devuelve `None` si el bloque es irrompible en modo supervivencia.
pub fn calculate_break_time(block: BlockId, held: Option<ItemId>, creative: bool) -> Option<f32> {
    calculate_break_time_ex(block, held.map(|i| ItemStack::new(i, 1)).as_ref(), creative)
}

/// Igual que [`calculate_break_time`] pero considera encantamientos (Eficiencia) y tijeras.
pub fn calculate_break_time_ex(block: BlockId, held: Option<&ItemStack>, creative: bool) -> Option<f32> {
    if creative {
        return Some(0.05);
    }
    let def = block.def();
    if def.hardness < 0.0 || def.is_fluid {
        return None;
    }
    if def.hardness == 0.0 {
        return Some(0.02);
    }

    let (tool_kind, tool_tier) = held
        .and_then(|i| i.item.def().tool)
        .map(|(k, t, _)| (k, t))
        .unwrap_or((ToolKind::None, ToolTier::Hand));

    let is_preferred = def.preferred_tool != ToolKind::None && tool_kind == def.preferred_tool;
    let can_harvest = def.min_harvest_tier == ToolTier::Hand
        || (is_preferred && tool_tier >= def.min_harvest_tier);

    let mut speed = if is_preferred { tool_tier.speed_multiplier() } else { 1.0 };
    if tool_kind == ToolKind::Shears
        && matches!(
            block,
            BlockId::OAK_LEAVES | BlockId::BIRCH_LEAVES | BlockId::SPRUCE_LEAVES | BlockId::WOOL_WHITE
        )
    {
        speed = 5.0;
    }
    if (is_preferred || tool_kind == ToolKind::Shears)
        && let Some(st) = held
        && st.enchants.efficiency > 0
    {
        speed += (st.enchants.efficiency as f32).powi(2) + 1.0;
    }
    let penalty = if can_harvest { 1.5 } else { 5.0 };
    Some((def.hardness * penalty / speed).max(0.05))
}

/// Cantidad de drops con Fortuna (menas) y tijeras (hojas/lana).
pub fn drop_for_block_ex(block: BlockId, held: Option<&ItemStack>, roll: u32) -> Option<(ItemId, u8)> {
    let item = held.map(|s| s.item);
    let shears = held.is_some_and(|s| s.item == ItemId::SHEARS);
    if shears && matches!(block, BlockId::OAK_LEAVES | BlockId::BIRCH_LEAVES | BlockId::SPRUCE_LEAVES) {
        return Some((ItemId(block.0), 1));
    }
    let (it, mut n) = ItemId::drop_for_block(block, item)?;
    let fortune = held.map(|s| s.enchants.fortune as u32).unwrap_or(0);
    if fortune > 0
        && matches!(
            block,
            BlockId::COAL_ORE | BlockId::DIAMOND_ORE | BlockId::EMERALD_ORE | BlockId::REDSTONE_ORE
        )
    {
        n = n.saturating_add((roll % (fortune + 1)) as u8 * n.max(1));
    }
    Some((it, n))
}

/// Inventario estilo Minecraft: 36 slots (`0..9` hotbar, `9..36` mochila) + rejilla de crafteo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inventory {
    pub slots: Vec<Option<ItemStack>>,
    pub selected_hotbar: usize,
    pub craft_grid: [Option<ItemStack>; 9],
    pub craft_size: usize,
    /// Armadura equipada: casco, peto, pantalones, botas.
    #[serde(default)]
    pub armor: [Option<ItemStack>; 4],
    /// Mano secundaria (escudo, antorchas...).
    #[serde(default)]
    pub offhand: Option<ItemStack>,
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new_starter()
    }
}

impl Inventory {
    pub fn empty() -> Self {
        Self {
            slots: vec![None; 36],
            selected_hotbar: 0,
            craft_grid: [None; 9],
            craft_size: 2,
            armor: [None; 4],
            offhand: None,
        }
    }

    /// Kit inicial para supervivencia: herramientas, espada, antorchas, mesa, adoquín y pan.
    pub fn new_starter() -> Self {
        let mut inv = Self::empty();
        inv.slots[0] = Some(ItemStack::new(ItemId::WOOD_PICKAXE, 1));
        inv.slots[1] = Some(ItemStack::new(ItemId::WOOD_AXE, 1));
        inv.slots[2] = Some(ItemStack::new(ItemId::WOOD_SHOVEL, 1));
        inv.slots[3] = Some(ItemStack::new(ItemId::WOOD_SWORD, 1));
        inv.slots[4] = Some(ItemStack::new(ItemId::OAK_PLANKS, 16));
        inv.slots[5] = Some(ItemStack::new(ItemId::TORCH, 16));
        inv.slots[6] = Some(ItemStack::new(ItemId::CRAFTING_TABLE, 1));
        inv.slots[7] = Some(ItemStack::new(ItemId::FURNACE, 1));
        inv.slots[8] = Some(ItemStack::new(ItemId::BREAD, 8));
        inv.slots[9] = Some(ItemStack::new(ItemId::COBBLESTONE, 16));
        inv.slots[10] = Some(ItemStack::new(ItemId::GLASS, 12));
        inv.slots[11] = Some(ItemStack::new(ItemId::COAL, 8));
        inv.slots[12] = Some(ItemStack::new(ItemId::RAW_IRON, 4));
        inv
    }

    /// Kit rápido de bloques y cubos para modo creativo.
    pub fn populate_creative_hotbar(&mut self) {
        self.slots[0] = Some(ItemStack::new(ItemId::GRASS_BLOCK, 64));
        self.slots[1] = Some(ItemStack::new(ItemId::STONE, 64));
        self.slots[2] = Some(ItemStack::new(ItemId::OAK_PLANKS, 64));
        self.slots[3] = Some(ItemStack::new(ItemId::OBSIDIAN, 64));
        self.slots[4] = Some(ItemStack::new(ItemId::FURNACE, 64));
        self.slots[5] = Some(ItemStack::new(ItemId::WATER_BUCKET, 1));
        self.slots[6] = Some(ItemStack::new(ItemId::LAVA_BUCKET, 1));
        self.slots[7] = Some(ItemStack::new(ItemId::TORCH, 64));
        self.slots[8] = Some(ItemStack::new(ItemId::DIAMOND_SWORD, 1));
        self.slots[9] = Some(ItemStack::new(ItemId::BRICKS, 64));
        self.slots[10] = Some(ItemStack::new(ItemId::GLASS, 64));
        self.slots[11] = Some(ItemStack::new(ItemId::GLOWSTONE, 64));
    }

    #[inline]
    pub fn selected_stack(&self) -> Option<ItemStack> {
        self.slots.get(self.selected_hotbar).copied().flatten()
    }

    #[inline]
    pub fn selected_item(&self) -> Option<ItemId> {
        self.selected_stack().map(|s| s.item)
    }

    pub fn add_item(&mut self, item: ItemId, mut count: u8) -> u8 {
        let max_stack = item.def().max_stack;
        if max_stack > 1 {
            for stack in self.slots.iter_mut().flatten() {
                if stack.item == item && stack.count < max_stack {
                    let space = max_stack - stack.count;
                    let take = space.min(count);
                    stack.count += take;
                    count -= take;
                    if count == 0 {
                        return 0;
                    }
                }
            }
        }
        for slot in &mut self.slots {
            if slot.is_none() {
                let take = max_stack.min(count);
                *slot = Some(ItemStack::new(item, take));
                count -= take;
                if count == 0 {
                    return 0;
                }
            }
        }
        count
    }

    pub fn consume_selected(&mut self, amount: u8) -> bool {
        if let Some(Some(stack)) = self.slots.get_mut(self.selected_hotbar) {
            if stack.count <= amount {
                self.slots[self.selected_hotbar] = None;
            } else {
                stack.count -= amount;
            }
            return true;
        }
        false
    }

    pub fn damage_selected_tool(&mut self) {
        if let Some(Some(stack)) = self.slots.get_mut(self.selected_hotbar)
            && let Some(dur) = &mut stack.durability
        {
            if *dur <= 1 {
                self.slots[self.selected_hotbar] = None;
            } else {
                *dur -= 1;
            }
        }
    }

    pub fn count_item(&self, item: ItemId) -> u32 {
        self.slots
            .iter()
            .flatten()
            .filter(|s| s.item == item)
            .map(|s| s.count as u32)
            .sum()
    }

    pub fn remove_item(&mut self, item: ItemId, mut count: u8) -> bool {
        if self.count_item(item) < count as u32 {
            return false;
        }
        for slot in &mut self.slots {
            if let Some(stack) = slot
                && stack.item == item
            {
                let take = stack.count.min(count);
                stack.count -= take;
                count -= take;
                if stack.count == 0 {
                    *slot = None;
                }
                if count == 0 {
                    return true;
                }
            }
        }
        count == 0
    }

    /// Comprueba si el jugador posee todos los ingredientes para fabricar `recipe`.
    pub fn can_craft_recipe(&self, recipe: &Recipe, has_table: bool) -> bool {
        if recipe.requires_3x3 && !has_table {
            return false;
        }
        let mut needed: Vec<(ItemId, u8)> = Vec::new();
        for &(item, qty) in recipe.ingredient_totals() {
            if let Some(entry) = needed.iter_mut().find(|(id, _)| *id == item) {
                entry.1 += qty;
            } else {
                needed.push((item, qty));
            }
        }
        needed
            .iter()
            .all(|&(item, qty)| self.count_item(item) >= qty as u32)
    }

    /// Crafteo rápido desde el inventario (usado por la UI de botones de receta).
    pub fn craft_recipe_from_inventory(&mut self, recipe: &Recipe, has_table: bool) -> bool {
        if !self.can_craft_recipe(recipe, has_table) {
            return false;
        }
        for &(item, qty) in recipe.ingredient_totals() {
            self.remove_item(item, qty);
        }
        self.add_item(recipe.output, recipe.output_count);
        true
    }

    /// Evalúa la receta que coincide con el patrón actual en `craft_grid`.
    pub fn match_crafting_recipe(&self) -> Option<&'static Recipe> {
        let size = self.craft_size.clamp(2, 3);
        let mut grid = [None; 9];
        for r in 0..size {
            for c in 0..size {
                grid[r * 3 + c] = self.craft_grid[r * 3 + c].map(|s| s.item);
            }
        }
        RECIPES.iter().find(|r| r.matches_grid(&grid, size))
    }

    /// Ejecuta una iteración de crafteo sobre la rejilla `craft_grid`.
    pub fn craft_once(&mut self) -> Option<ItemStack> {
        let recipe = self.match_crafting_recipe()?;
        let size = self.craft_size.clamp(2, 3);
        for r in 0..size {
            for c in 0..size {
                if let Some(stack) = &mut self.craft_grid[r * 3 + c] {
                    if stack.count <= 1 {
                        self.craft_grid[r * 3 + c] = None;
                    } else {
                        stack.count -= 1;
                    }
                }
            }
        }
        Some(ItemStack::new(recipe.output, recipe.output_count))
    }
}

/// Patrón de receta (con forma o sin forma).
#[derive(Copy, Clone, Debug)]
pub enum RecipePattern {
    Shapeless(&'static [ItemId]),
    Shaped {
        width: usize,
        height: usize,
        cells: &'static [Option<ItemId>],
    },
}

/// Definición de receta estilo Minecraft.
#[derive(Copy, Clone, Debug)]
pub struct Recipe {
    pub name: &'static str,
    pub output: ItemId,
    pub output_count: u8,
    pub requires_3x3: bool,
    pub pattern: RecipePattern,
    pub totals: &'static [(ItemId, u8)],
}

impl Recipe {
    #[inline]
    pub fn ingredient_totals(&self) -> &'static [(ItemId, u8)] {
        self.totals
    }

    /// Comprueba si la rejilla `3×3` (con tamaño efectivo `size` = 2 o 3) coincide con la receta.
    pub fn matches_grid(&self, grid: &[Option<ItemId>; 9], size: usize) -> bool {
        if self.requires_3x3 && size < 3 {
            return false;
        }
        match self.pattern {
            RecipePattern::Shapeless(req) => {
                let mut present: Vec<ItemId> = grid.iter().copied().flatten().collect();
                if present.len() != req.len() {
                    return false;
                }
                let mut expected = req.to_vec();
                present.sort();
                expected.sort();
                present == expected
            }
            RecipePattern::Shaped {
                width,
                height,
                cells,
            } => {
                if width > size || height > size {
                    return false;
                }
                for oy in 0..=(size - height) {
                    for ox in 0..=(size - width) {
                        let mut ok = true;
                        for gy in 0..size {
                            for gx in 0..size {
                                let actual = grid[gy * 3 + gx];
                                let expected = if gx >= ox
                                    && gx < ox + width
                                    && gy >= oy
                                    && gy < oy + height
                                {
                                    cells[(gy - oy) * width + (gx - ox)]
                                } else {
                                    None
                                };
                                if actual != expected {
                                    ok = false;
                                    break;
                                }
                            }
                            if !ok {
                                break;
                            }
                        }
                        if ok {
                            return true;
                        }
                    }
                }
                false
            }
        }
    }
}

/// Catálogo principal de 22 recetas esenciales de Minecraft.
pub static BASE_RECIPES: &[Recipe] = &[
    Recipe {
        name: "Tablones de roble ×4",
        output: ItemId::OAK_PLANKS,
        output_count: 4,
        requires_3x3: false,
        pattern: RecipePattern::Shapeless(&[ItemId::OAK_LOG]),
        totals: &[(ItemId::OAK_LOG, 1)],
    },
    Recipe {
        name: "Tablones de abedul ×4",
        output: ItemId::BIRCH_PLANKS,
        output_count: 4,
        requires_3x3: false,
        pattern: RecipePattern::Shapeless(&[ItemId::BIRCH_LOG]),
        totals: &[(ItemId::BIRCH_LOG, 1)],
    },
    Recipe {
        name: "Tablones de roble (abeto) ×4",
        output: ItemId::OAK_PLANKS,
        output_count: 4,
        requires_3x3: false,
        pattern: RecipePattern::Shapeless(&[ItemId::SPRUCE_LOG]),
        totals: &[(ItemId::SPRUCE_LOG, 1)],
    },
    Recipe {
        name: "Palos ×4",
        output: ItemId::STICK,
        output_count: 4,
        requires_3x3: false,
        pattern: RecipePattern::Shaped {
            width: 1,
            height: 2,
            cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS)],
        },
        totals: &[(ItemId::OAK_PLANKS, 2)],
    },
    Recipe {
        name: "Mesa de trabajo",
        output: ItemId::CRAFTING_TABLE,
        output_count: 1,
        requires_3x3: false,
        pattern: RecipePattern::Shaped {
            width: 2,
            height: 2,
            cells: &[
                Some(ItemId::OAK_PLANKS),
                Some(ItemId::OAK_PLANKS),
                Some(ItemId::OAK_PLANKS),
                Some(ItemId::OAK_PLANKS),
            ],
        },
        totals: &[(ItemId::OAK_PLANKS, 4)],
    },
    Recipe {
        name: "Antorchas ×4",
        output: ItemId::TORCH,
        output_count: 4,
        requires_3x3: false,
        pattern: RecipePattern::Shaped {
            width: 1,
            height: 2,
            cells: &[Some(ItemId::COAL), Some(ItemId::STICK)],
        },
        totals: &[(ItemId::COAL, 1), (ItemId::STICK, 1)],
    },
    Recipe {
        name: "Horno",
        output: ItemId::FURNACE,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 3,
            height: 3,
            cells: &[
                Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE),
                Some(ItemId::COBBLESTONE), None, Some(ItemId::COBBLESTONE),
                Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE),
            ],
        },
        totals: &[(ItemId::COBBLESTONE, 8)],
    },
    Recipe {
        name: "Ladrillos de piedra ×4",
        output: ItemId::STONE_BRICKS,
        output_count: 4,
        requires_3x3: false,
        pattern: RecipePattern::Shaped {
            width: 2,
            height: 2,
            cells: &[
                Some(ItemId::STONE), Some(ItemId::STONE),
                Some(ItemId::STONE), Some(ItemId::STONE),
            ],
        },
        totals: &[(ItemId::STONE, 4)],
    },
    Recipe {
        name: "Ladrillos ×1",
        output: ItemId::BRICKS,
        output_count: 1,
        requires_3x3: false,
        pattern: RecipePattern::Shaped {
            width: 2,
            height: 2,
            cells: &[
                Some(ItemId::CLAY), Some(ItemId::CLAY),
                Some(ItemId::CLAY), Some(ItemId::CLAY),
            ],
        },
        totals: &[(ItemId::CLAY, 4)],
    },
    Recipe {
        name: "Pico de madera",
        output: ItemId::WOOD_PICKAXE,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 3,
            height: 3,
            cells: &[
                Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS),
                None, Some(ItemId::STICK), None,
                None, Some(ItemId::STICK), None,
            ],
        },
        totals: &[(ItemId::OAK_PLANKS, 3), (ItemId::STICK, 2)],
    },
    Recipe {
        name: "Hacha de madera",
        output: ItemId::WOOD_AXE,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 2,
            height: 3,
            cells: &[
                Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS),
                Some(ItemId::OAK_PLANKS), Some(ItemId::STICK),
                None, Some(ItemId::STICK),
            ],
        },
        totals: &[(ItemId::OAK_PLANKS, 3), (ItemId::STICK, 2)],
    },
    Recipe {
        name: "Pala de madera",
        output: ItemId::WOOD_SHOVEL,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 1,
            height: 3,
            cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::STICK), Some(ItemId::STICK)],
        },
        totals: &[(ItemId::OAK_PLANKS, 1), (ItemId::STICK, 2)],
    },
    Recipe {
        name: "Espada de madera",
        output: ItemId::WOOD_SWORD,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 1,
            height: 3,
            cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::STICK)],
        },
        totals: &[(ItemId::OAK_PLANKS, 2), (ItemId::STICK, 1)],
    },
    Recipe {
        name: "Pico de piedra",
        output: ItemId::STONE_PICKAXE,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 3,
            height: 3,
            cells: &[
                Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE),
                None, Some(ItemId::STICK), None,
                None, Some(ItemId::STICK), None,
            ],
        },
        totals: &[(ItemId::COBBLESTONE, 3), (ItemId::STICK, 2)],
    },
    Recipe {
        name: "Hacha de piedra",
        output: ItemId::STONE_AXE,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 2,
            height: 3,
            cells: &[
                Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE),
                Some(ItemId::COBBLESTONE), Some(ItemId::STICK),
                None, Some(ItemId::STICK),
            ],
        },
        totals: &[(ItemId::COBBLESTONE, 3), (ItemId::STICK, 2)],
    },
    Recipe {
        name: "Pala de piedra",
        output: ItemId::STONE_SHOVEL,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 1,
            height: 3,
            cells: &[Some(ItemId::COBBLESTONE), Some(ItemId::STICK), Some(ItemId::STICK)],
        },
        totals: &[(ItemId::COBBLESTONE, 1), (ItemId::STICK, 2)],
    },
    Recipe {
        name: "Espada de piedra",
        output: ItemId::STONE_SWORD,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 1,
            height: 3,
            cells: &[Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE), Some(ItemId::STICK)],
        },
        totals: &[(ItemId::COBBLESTONE, 2), (ItemId::STICK, 1)],
    },
    Recipe {
        name: "Lingote de hierro",
        output: ItemId::IRON_INGOT,
        output_count: 1,
        requires_3x3: false,
        pattern: RecipePattern::Shapeless(&[ItemId::RAW_IRON, ItemId::COAL]),
        totals: &[(ItemId::RAW_IRON, 1), (ItemId::COAL, 1)],
    },
    Recipe {
        name: "Pico de hierro",
        output: ItemId::IRON_PICKAXE,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 3,
            height: 3,
            cells: &[
                Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT),
                None, Some(ItemId::STICK), None,
                None, Some(ItemId::STICK), None,
            ],
        },
        totals: &[(ItemId::IRON_INGOT, 3), (ItemId::STICK, 2)],
    },
    Recipe {
        name: "Pico de diamante",
        output: ItemId::DIAMOND_PICKAXE,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 3,
            height: 3,
            cells: &[
                Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::DIAMOND),
                None, Some(ItemId::STICK), None,
                None, Some(ItemId::STICK), None,
            ],
        },
        totals: &[(ItemId::DIAMOND, 3), (ItemId::STICK, 2)],
    },
    Recipe {
        name: "Espada de diamante",
        output: ItemId::DIAMOND_SWORD,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 1,
            height: 3,
            cells: &[Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::STICK)],
        },
        totals: &[(ItemId::DIAMOND, 2), (ItemId::STICK, 1)],
    },
    Recipe {
        name: "Cubo vacío",
        output: ItemId::BUCKET,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 3,
            height: 2,
            cells: &[
                Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT),
                None, Some(ItemId::IRON_INGOT), None,
            ],
        },
        totals: &[(ItemId::IRON_INGOT, 3)],
    },
    Recipe {
        name: "Bloque de ladrillos ×1",
        output: ItemId::BRICKS,
        output_count: 1,
        requires_3x3: false,
        pattern: RecipePattern::Shaped {
            width: 2,
            height: 2,
            cells: &[
                Some(ItemId::BRICK), Some(ItemId::BRICK),
                Some(ItemId::BRICK), Some(ItemId::BRICK),
            ],
        },
        totals: &[(ItemId::BRICK, 4)],
    },
    Recipe {
        name: "Antorchas (carbón veg.) ×4",
        output: ItemId::TORCH,
        output_count: 4,
        requires_3x3: false,
        pattern: RecipePattern::Shaped {
            width: 1,
            height: 2,
            cells: &[Some(ItemId::CHARCOAL), Some(ItemId::STICK)],
        },
        totals: &[(ItemId::CHARCOAL, 1), (ItemId::STICK, 1)],
    },
    Recipe {
        name: "Pedernal ×1",
        output: ItemId::FLINT,
        output_count: 1,
        requires_3x3: false,
        pattern: RecipePattern::Shapeless(&[ItemId::GRAVEL, ItemId::GRAVEL]),
        totals: &[(ItemId::GRAVEL, 2)],
    },
    Recipe {
        name: "Pedernal y acero",
        output: ItemId::FLINT_AND_STEEL,
        output_count: 1,
        requires_3x3: false,
        pattern: RecipePattern::Shapeless(&[ItemId::IRON_INGOT, ItemId::FLINT]),
        totals: &[(ItemId::IRON_INGOT, 1), (ItemId::FLINT, 1)],
    },
    Recipe {
        name: "Polvo ígneo ×2",
        output: ItemId::BLAZE_POWDER,
        output_count: 2,
        requires_3x3: false,
        pattern: RecipePattern::Shapeless(&[ItemId::BLAZE_ROD]),
        totals: &[(ItemId::BLAZE_ROD, 1)],
    },
    Recipe {
        name: "Ojo del Vacío",
        output: ItemId::VOID_EYE,
        output_count: 1,
        requires_3x3: false,
        pattern: RecipePattern::Shapeless(&[ItemId::VOID_PEARL, ItemId::BLAZE_POWDER]),
        totals: &[(ItemId::VOID_PEARL, 1), (ItemId::BLAZE_POWDER, 1)],
    },
    Recipe {
        name: "Arco",
        output: ItemId::BOW,
        output_count: 1,
        requires_3x3: true,
        pattern: RecipePattern::Shaped {
            width: 3,
            height: 3,
            cells: &[
                None, Some(ItemId::STICK), Some(ItemId::OAK_PLANKS),
                Some(ItemId::STICK), None, Some(ItemId::OAK_PLANKS),
                None, Some(ItemId::STICK), Some(ItemId::OAK_PLANKS),
            ],
        },
        totals: &[(ItemId::STICK, 3), (ItemId::OAK_PLANKS, 3)],
    },
    Recipe {
        name: "Flechas ×8",
        output: ItemId::ARROW,
        output_count: 8,
        requires_3x3: false,
        pattern: RecipePattern::Shaped {
            width: 1,
            height: 2,
            cells: &[Some(ItemId::FLINT), Some(ItemId::STICK)],
        },
        totals: &[(ItemId::FLINT, 1), (ItemId::STICK, 1)],
    },
    Recipe {
        name: "Ladrillos infernales ×4",
        output: ItemId::NETHER_BRICKS,
        output_count: 4,
        requires_3x3: false,
        pattern: RecipePattern::Shaped {
            width: 2,
            height: 2,
            cells: &[
                Some(ItemId::NETHERRACK), Some(ItemId::NETHERRACK),
                Some(ItemId::NETHERRACK), Some(ItemId::NETHERRACK),
            ],
        },
        totals: &[(ItemId::NETHERRACK, 4)],
    },
];

/// Evalúa una cuadrícula de crafteo real (`2×2` o `3×3`) contra `RECIPES`.
/// Devuelve `(índice_receta, pila_resultado)`.
pub fn match_crafting_grid(grid: &[Option<ItemStack>], side: usize) -> Option<(usize, ItemStack)> {
    let mut non_empty: Vec<(usize, usize, ItemId)> = Vec::new();
    for r in 0..side {
        for c in 0..side {
            let idx = r * 3 + c;
            if let Some(Some(st)) = grid.get(idx) {
                non_empty.push((c, r, st.item));
            }
        }
    }
    if non_empty.is_empty() {
        return None;
    }

    let min_c = non_empty.iter().map(|t| t.0).min()?;
    let max_c = non_empty.iter().map(|t| t.0).max()?;
    let min_r = non_empty.iter().map(|t| t.1).min()?;
    let max_r = non_empty.iter().map(|t| t.1).max()?;
    let w = max_c - min_c + 1;
    let h = max_r - min_r + 1;

    let mut cropped = vec![None; w * h];
    for &(c, r, item) in &non_empty {
        cropped[(r - min_r) * w + (c - min_c)] = Some(item);
    }

    let mut flat_items: Vec<ItemId> = non_empty.iter().map(|t| t.2).collect();
    flat_items.sort_unstable();

    for (idx, recipe) in RECIPES.iter().enumerate() {
        if recipe.requires_3x3 && side < 3 {
            continue;
        }
        match recipe.pattern {
            RecipePattern::Shapeless(req) => {
                if req.len() == flat_items.len() {
                    let mut sorted_req: Vec<ItemId> = req.to_vec();
                    sorted_req.sort_unstable();
                    if sorted_req == flat_items {
                        return Some((idx, ItemStack::new(recipe.output, recipe.output_count)));
                    }
                }
            }
            RecipePattern::Shaped {
                width,
                height,
                cells,
            } => {
                if width == w && height == h && cells == cropped.as_slice() {
                    return Some((idx, ItemStack::new(recipe.output, recipe.output_count)));
                }
                // Permitir espejo horizontal
                if width == w && height == h && width > 1 {
                    let mut mirrored = vec![None; w * h];
                    for ry in 0..h {
                        for rx in 0..w {
                            mirrored[ry * w + (w - 1 - rx)] = cropped[ry * w + rx];
                        }
                    }
                    if cells == mirrored.as_slice() {
                        return Some((idx, ItemStack::new(recipe.output, recipe.output_count)));
                    }
                }
            }
        }
    }
    None
}

/// Aplica un clic estilo Minecraft sobre un slot (`Option<ItemStack>`) usando un cursor flotante.
pub fn click_item_slot(
    slot: &mut Option<ItemStack>,
    cursor: &mut Option<ItemStack>,
    right_click: bool,
) {
    match (cursor.as_mut(), slot.as_mut()) {
        (None, None) => {}
        (None, Some(s)) => {
            if right_click && s.count > 1 {
                let take = s.count.div_ceil(2);
                *cursor = Some(ItemStack {
                    item: s.item,
                    count: take,
                    durability: s.durability,
                    enchants: s.enchants,
                });
                s.count -= take;
            } else {
                *cursor = slot.take();
            }
        }
        (Some(c), None) => {
            if right_click && c.count > 1 {
                *slot = Some(ItemStack {
                    item: c.item,
                    count: 1,
                    durability: c.durability,
                    enchants: c.enchants,
                });
                c.count -= 1;
            } else {
                *slot = cursor.take();
            }
        }
        (Some(c), Some(s)) => {
            if s.item == c.item && s.item.def().max_stack > 1 {
                let max = s.item.def().max_stack;
                let want = if right_click { 1 } else { c.count };
                let move_qty = want.min(max.saturating_sub(s.count));
                if move_qty > 0 {
                    s.count += move_qty;
                    if c.count <= move_qty {
                        *cursor = None;
                    } else {
                        c.count -= move_qty;
                    }
                }
            } else if !right_click {
                std::mem::swap(slot, cursor);
            }
        }
    }
}

/// Catálogo ordenado para el panel de ítems del modo Creativo.
pub const CREATIVE_CATALOG: &[ItemId] = &[
    ItemId::GRASS_BLOCK,
    ItemId::DIRT,
    ItemId::STONE,
    ItemId::COBBLESTONE,
    ItemId::DEEPSLATE,
    ItemId::SAND,
    ItemId::GRAVEL,
    ItemId::CLAY,
    ItemId::OAK_LOG,
    ItemId::OAK_PLANKS,
    ItemId::BIRCH_LOG,
    ItemId::BIRCH_PLANKS,
    ItemId::SPRUCE_LOG,
    ItemId::GLASS,
    ItemId::BRICKS,
    ItemId::STONE_BRICKS,
    ItemId::MOSSY_STONE_BRICKS,
    ItemId::SNOW_BLOCK,
    ItemId::OBSIDIAN,
    ItemId::NETHERRACK,
    ItemId::NETHER_BRICKS,
    ItemId::SOUL_SAND,
    ItemId::MAGMA_BLOCK,
    ItemId::GLOWSTONE,
    ItemId::END_STONE,
    ItemId::END_PORTAL_FRAME,
    ItemId::DRAGON_EGG,
    ItemId::CRAFTING_TABLE,
    ItemId::FURNACE,
    ItemId::TORCH,
    ItemId::FLINT_AND_STEEL,
    ItemId::VOID_EYE,
    ItemId::VOID_PEARL,
    ItemId::BLAZE_ROD,
    ItemId::BLAZE_POWDER,
    ItemId::WATER_BUCKET,
    ItemId::LAVA_BUCKET,
    ItemId::BUCKET,
    ItemId::BOW,
    ItemId::ARROW,
    ItemId::DIAMOND_SWORD,
    ItemId::DIAMOND_PICKAXE,
    ItemId::DIAMOND_AXE,
    ItemId::DIAMOND_SHOVEL,
    ItemId::IRON_INGOT,
    ItemId::GOLD_INGOT,
    ItemId::DIAMOND,
    ItemId::COAL,
    ItemId::COOKED_BEEF,
    ItemId::COOKED_PORK,
    ItemId::BREAD,
    ItemId::APPLE,
    ItemId::CHEST,
    ItemId::BED,
    ItemId::OAK_DOOR_CLOSED,
    ItemId::LADDER,
    ItemId::OAK_SLAB,
    ItemId::STONE_BRICK_SLAB,
    ItemId::OAK_STAIRS,
    ItemId::STONE_BRICK_STAIRS,
    ItemId::SIGN,
    ItemId::TNT,
    ItemId::BOOKSHELF,
    ItemId::WOOL_WHITE,
    ItemId::ENCHANTING_TABLE,
    ItemId::ANVIL,
    ItemId::BREWING_STAND,
    ItemId::EMERALD_ORE,
    ItemId::REDSTONE,
    ItemId::REDSTONE_TORCH,
    ItemId::LEVER_OFF,
    ItemId::STONE_BUTTON,
    ItemId::PRESSURE_PLATE,
    ItemId::REDSTONE_LAMP_OFF,
    ItemId::PISTON,
    ItemId::HOPPER,
    ItemId::IRON_HOE,
    ItemId::DIAMOND_HOE,
    ItemId::SHEARS,
    ItemId::SHIELD,
    ItemId::COMPASS,
    ItemId::WHEAT_SEEDS,
    ItemId::WHEAT,
    ItemId::CARROT,
    ItemId::GOLDEN_CARROT,
    ItemId::GOLDEN_APPLE,
    ItemId::BONE,
    ItemId::BONE_MEAL,
    ItemId::BOOK,
    ItemId::EMERALD,
    ItemId::GUNPOWDER,
    ItemId::STRING,
    ItemId::LEATHER,
    ItemId::GLASS_BOTTLE,
    ItemId::POTION_HEALING,
    ItemId::POTION_REGEN,
    ItemId::POTION_SPEED,
    ItemId::POTION_STRENGTH,
    ItemId::POTION_FIRE_RES,
    ItemId::POTION_NIGHT,
    ItemId::LEATHER_HELMET,
    ItemId::LEATHER_CHESTPLATE,
    ItemId::LEATHER_LEGGINGS,
    ItemId::LEATHER_BOOTS,
    ItemId::IRON_HELMET,
    ItemId::IRON_CHESTPLATE,
    ItemId::IRON_LEGGINGS,
    ItemId::IRON_BOOTS,
    ItemId::DIAMOND_HELMET,
    ItemId::DIAMOND_CHESTPLATE,
    ItemId::DIAMOND_LEGGINGS,
    ItemId::DIAMOND_BOOTS,
];

static EXTRA_RECIPES: std::sync::OnceLock<Vec<Recipe>> = std::sync::OnceLock::new();

/// Registra recetas adicionales (Add-Ons JSON). Debe llamarse antes del primer uso de `RECIPES`.
pub fn install_extra_recipes(extra: Vec<Recipe>) {
    let _ = EXTRA_RECIPES.set(extra);
}

/// Catálogo completo: recetas base + v2.0.0 + Add-Ons instalados.
pub static RECIPES: std::sync::LazyLock<Vec<Recipe>> = std::sync::LazyLock::new(|| {
    let mut v: Vec<Recipe> = BASE_RECIPES.to_vec();
    v.extend_from_slice(crate::items_v2::RECIPES_V2);
    if let Some(extra) = EXTRA_RECIPES.get() {
        v.extend_from_slice(extra);
    }
    v
});
