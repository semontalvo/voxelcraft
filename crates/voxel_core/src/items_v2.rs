//! Ítems, armaduras y recetas añadidos en v2.0.0 (archivo generado por `tools/gen_items_v2.py`).
use crate::block::{BlockId, ToolKind, ToolTier};
use crate::inventory::{ItemDef, ItemId, Recipe, RecipePattern};

impl ItemId {
    pub const GUNPOWDER: Self = Self(147);
    pub const STRING: Self = Self(148);
    pub const LEATHER: Self = Self(149);
    pub const BONE: Self = Self(150);
    pub const BONE_MEAL: Self = Self(151);
    pub const BOOK: Self = Self(152);
    pub const EMERALD: Self = Self(153);
    pub const WHEAT: Self = Self(154);
    pub const WHEAT_SEEDS: Self = Self(155);
    pub const CARROT: Self = Self(156);
    pub const GOLDEN_CARROT: Self = Self(157);
    pub const GOLDEN_APPLE: Self = Self(158);
    pub const RAW_MUTTON: Self = Self(159);
    pub const COOKED_MUTTON: Self = Self(160);
    pub const ROTTEN_FLESH: Self = Self(161);
    pub const GLASS_BOTTLE: Self = Self(162);
    pub const POTION_HEALING: Self = Self(163);
    pub const POTION_REGEN: Self = Self(164);
    pub const POTION_SPEED: Self = Self(165);
    pub const POTION_STRENGTH: Self = Self(166);
    pub const POTION_FIRE_RES: Self = Self(167);
    pub const POTION_NIGHT: Self = Self(168);
    pub const COMPASS: Self = Self(169);
    pub const SHIELD: Self = Self(170);
    pub const SHEARS: Self = Self(171);
    pub const LEATHER_HELMET: Self = Self(175);
    pub const LEATHER_CHESTPLATE: Self = Self(176);
    pub const LEATHER_LEGGINGS: Self = Self(177);
    pub const LEATHER_BOOTS: Self = Self(178);
    pub const IRON_HELMET: Self = Self(179);
    pub const IRON_CHESTPLATE: Self = Self(180);
    pub const IRON_LEGGINGS: Self = Self(181);
    pub const IRON_BOOTS: Self = Self(182);
    pub const DIAMOND_HELMET: Self = Self(183);
    pub const DIAMOND_CHESTPLATE: Self = Self(184);
    pub const DIAMOND_LEGGINGS: Self = Self(185);
    pub const DIAMOND_BOOTS: Self = Self(186);
    pub const WOOD_HOE: Self = Self(136);
    pub const STONE_HOE: Self = Self(137);
    pub const IRON_HOE: Self = Self(138);
    pub const DIAMOND_HOE: Self = Self(139);
}

// Ítems-bloque de v2.0.0 (comparten id con `BlockId`).
impl ItemId {
    pub const CHEST: Self = Self(BlockId::CHEST.0);
    pub const BED: Self = Self(BlockId::BED.0);
    pub const OAK_DOOR_CLOSED: Self = Self(BlockId::OAK_DOOR_CLOSED.0);
    pub const LADDER: Self = Self(BlockId::LADDER.0);
    pub const OAK_SLAB: Self = Self(BlockId::OAK_SLAB.0);
    pub const STONE_BRICK_SLAB: Self = Self(BlockId::STONE_BRICK_SLAB.0);
    pub const OAK_STAIRS: Self = Self(BlockId::OAK_STAIRS.0);
    pub const STONE_BRICK_STAIRS: Self = Self(BlockId::STONE_BRICK_STAIRS.0);
    pub const SIGN: Self = Self(BlockId::SIGN.0);
    pub const TNT: Self = Self(BlockId::TNT.0);
    pub const BOOKSHELF: Self = Self(BlockId::BOOKSHELF.0);
    pub const WOOL_WHITE: Self = Self(BlockId::WOOL_WHITE.0);
    pub const ENCHANTING_TABLE: Self = Self(BlockId::ENCHANTING_TABLE.0);
    pub const ANVIL: Self = Self(BlockId::ANVIL.0);
    pub const BREWING_STAND: Self = Self(BlockId::BREWING_STAND.0);
    pub const EMERALD_ORE: Self = Self(BlockId::EMERALD_ORE.0);
    pub const MOB_SPAWNER: Self = Self(BlockId::MOB_SPAWNER.0);
    pub const REDSTONE_TORCH: Self = Self(BlockId::REDSTONE_TORCH.0);
    pub const LEVER_OFF: Self = Self(BlockId::LEVER_OFF.0);
    pub const STONE_BUTTON: Self = Self(BlockId::STONE_BUTTON.0);
    pub const PRESSURE_PLATE: Self = Self(BlockId::PRESSURE_PLATE.0);
    pub const REDSTONE_LAMP_OFF: Self = Self(BlockId::REDSTONE_LAMP_OFF.0);
    pub const PISTON: Self = Self(BlockId::PISTON.0);
    pub const HOPPER: Self = Self(BlockId::HOPPER.0);
    pub const FARMLAND: Self = Self(BlockId::FARMLAND.0);
}

/// Definición de ítems v2.0.0 (devuelve `None` si el id no pertenece a este módulo).
pub(crate) fn item_def_v2(id: ItemId) -> Option<ItemDef> {
    Some(match id {
        ItemId::GUNPOWDER => ItemDef { id, name: "Pólvora", max_stack: 64, place_block: None, tool: None, food_restore: None, preview_color: [84, 84, 88, 255], atlas_tile: None },
        ItemId::STRING => ItemDef { id, name: "Hilo", max_stack: 64, place_block: None, tool: None, food_restore: None, preview_color: [236, 236, 236, 255], atlas_tile: None },
        ItemId::LEATHER => ItemDef { id, name: "Cuero", max_stack: 64, place_block: None, tool: None, food_restore: None, preview_color: [154, 96, 52, 255], atlas_tile: None },
        ItemId::BONE => ItemDef { id, name: "Hueso", max_stack: 64, place_block: None, tool: None, food_restore: None, preview_color: [232, 230, 214, 255], atlas_tile: None },
        ItemId::BONE_MEAL => ItemDef { id, name: "Polvo de hueso", max_stack: 64, place_block: None, tool: None, food_restore: None, preview_color: [244, 244, 236, 255], atlas_tile: None },
        ItemId::BOOK => ItemDef { id, name: "Libro", max_stack: 64, place_block: None, tool: None, food_restore: None, preview_color: [150, 52, 40, 255], atlas_tile: None },
        ItemId::EMERALD => ItemDef { id, name: "Esmeralda", max_stack: 64, place_block: None, tool: None, food_restore: None, preview_color: [52, 214, 104, 255], atlas_tile: None },
        ItemId::WHEAT => ItemDef { id, name: "Trigo", max_stack: 64, place_block: None, tool: None, food_restore: None, preview_color: [220, 188, 84, 255], atlas_tile: None },
        ItemId::WHEAT_SEEDS => ItemDef { id, name: "Semillas de trigo", max_stack: 64, place_block: Some(BlockId::WHEAT_0), tool: None, food_restore: None, preview_color: [120, 170, 60, 255], atlas_tile: None },
        ItemId::CARROT => ItemDef { id, name: "Zanahoria", max_stack: 64, place_block: Some(BlockId::CARROT_0), tool: None, food_restore: Some((3, 3.6f32)), preview_color: [238, 134, 28, 255], atlas_tile: None },
        ItemId::GOLDEN_CARROT => ItemDef { id, name: "Zanahoria dorada", max_stack: 64, place_block: None, tool: None, food_restore: Some((6, 14.4f32)), preview_color: [250, 200, 60, 255], atlas_tile: None },
        ItemId::GOLDEN_APPLE => ItemDef { id, name: "Manzana dorada", max_stack: 64, place_block: None, tool: None, food_restore: Some((4, 9.6f32)), preview_color: [250, 210, 60, 255], atlas_tile: None },
        ItemId::RAW_MUTTON => ItemDef { id, name: "Cordero crudo", max_stack: 64, place_block: None, tool: None, food_restore: Some((2, 1.2f32)), preview_color: [210, 104, 100, 255], atlas_tile: None },
        ItemId::COOKED_MUTTON => ItemDef { id, name: "Cordero asado", max_stack: 64, place_block: None, tool: None, food_restore: Some((6, 9.6f32)), preview_color: [150, 92, 60, 255], atlas_tile: None },
        ItemId::ROTTEN_FLESH => ItemDef { id, name: "Carne podrida", max_stack: 64, place_block: None, tool: None, food_restore: Some((4, 0.8f32)), preview_color: [120, 140, 80, 255], atlas_tile: None },
        ItemId::GLASS_BOTTLE => ItemDef { id, name: "Botella de cristal", max_stack: 64, place_block: None, tool: None, food_restore: None, preview_color: [190, 226, 240, 255], atlas_tile: None },
        ItemId::POTION_HEALING => ItemDef { id, name: "Poción de curación", max_stack: 1, place_block: None, tool: None, food_restore: None, preview_color: [230, 60, 90, 255], atlas_tile: None },
        ItemId::POTION_REGEN => ItemDef { id, name: "Poción de regeneración", max_stack: 1, place_block: None, tool: None, food_restore: None, preview_color: [240, 120, 200, 255], atlas_tile: None },
        ItemId::POTION_SPEED => ItemDef { id, name: "Poción de velocidad", max_stack: 1, place_block: None, tool: None, food_restore: None, preview_color: [120, 200, 240, 255], atlas_tile: None },
        ItemId::POTION_STRENGTH => ItemDef { id, name: "Poción de fuerza", max_stack: 1, place_block: None, tool: None, food_restore: None, preview_color: [170, 40, 40, 255], atlas_tile: None },
        ItemId::POTION_FIRE_RES => ItemDef { id, name: "Poción de resistencia al fuego", max_stack: 1, place_block: None, tool: None, food_restore: None, preview_color: [250, 150, 40, 255], atlas_tile: None },
        ItemId::POTION_NIGHT => ItemDef { id, name: "Poción de visión nocturna", max_stack: 1, place_block: None, tool: None, food_restore: None, preview_color: [60, 60, 190, 255], atlas_tile: None },
        ItemId::COMPASS => ItemDef { id, name: "Brújula", max_stack: 1, place_block: None, tool: None, food_restore: None, preview_color: [200, 200, 210, 255], atlas_tile: None },
        ItemId::SHIELD => crate::inventory::tool_def(id, "Escudo", ToolKind::Shield, ToolTier::Wood, 336, [150, 110, 60, 255]),
        ItemId::SHEARS => crate::inventory::tool_def(id, "Tijeras", ToolKind::Shears, ToolTier::Iron, 238, [210, 214, 222, 255]),
        ItemId::LEATHER_HELMET => crate::inventory::tool_def(id, "Casco de cuero", ToolKind::Armor, ToolTier::Wood, 55, [154, 96, 52, 255]),
        ItemId::LEATHER_CHESTPLATE => crate::inventory::tool_def(id, "Peto de cuero", ToolKind::Armor, ToolTier::Wood, 80, [154, 96, 52, 255]),
        ItemId::LEATHER_LEGGINGS => crate::inventory::tool_def(id, "Pantalones de cuero", ToolKind::Armor, ToolTier::Wood, 75, [154, 96, 52, 255]),
        ItemId::LEATHER_BOOTS => crate::inventory::tool_def(id, "Botas de cuero", ToolKind::Armor, ToolTier::Wood, 65, [154, 96, 52, 255]),
        ItemId::IRON_HELMET => crate::inventory::tool_def(id, "Casco de hierro", ToolKind::Armor, ToolTier::Iron, 165, [220, 224, 232, 255]),
        ItemId::IRON_CHESTPLATE => crate::inventory::tool_def(id, "Peto de hierro", ToolKind::Armor, ToolTier::Iron, 240, [220, 224, 232, 255]),
        ItemId::IRON_LEGGINGS => crate::inventory::tool_def(id, "Pantalones de hierro", ToolKind::Armor, ToolTier::Iron, 225, [220, 224, 232, 255]),
        ItemId::IRON_BOOTS => crate::inventory::tool_def(id, "Botas de hierro", ToolKind::Armor, ToolTier::Iron, 195, [220, 224, 232, 255]),
        ItemId::DIAMOND_HELMET => crate::inventory::tool_def(id, "Casco de diamante", ToolKind::Armor, ToolTier::Diamond, 363, [86, 236, 224, 255]),
        ItemId::DIAMOND_CHESTPLATE => crate::inventory::tool_def(id, "Peto de diamante", ToolKind::Armor, ToolTier::Diamond, 528, [86, 236, 224, 255]),
        ItemId::DIAMOND_LEGGINGS => crate::inventory::tool_def(id, "Pantalones de diamante", ToolKind::Armor, ToolTier::Diamond, 495, [86, 236, 224, 255]),
        ItemId::DIAMOND_BOOTS => crate::inventory::tool_def(id, "Botas de diamante", ToolKind::Armor, ToolTier::Diamond, 429, [86, 236, 224, 255]),
        ItemId::WOOD_HOE => crate::inventory::tool_def(id, "Azada de madera", ToolKind::Hoe, ToolTier::Wood, 59, [168, 130, 76, 255]),
        ItemId::STONE_HOE => crate::inventory::tool_def(id, "Azada de piedra", ToolKind::Hoe, ToolTier::Stone, 131, [145, 148, 154, 255]),
        ItemId::IRON_HOE => crate::inventory::tool_def(id, "Azada de hierro", ToolKind::Hoe, ToolTier::Iron, 250, [220, 224, 232, 255]),
        ItemId::DIAMOND_HOE => crate::inventory::tool_def(id, "Azada de diamante", ToolKind::Hoe, ToolTier::Diamond, 1561, [86, 236, 224, 255]),
        _ => return None,
    })
}

/// Recetas v2.0.0.
pub static RECIPES_V2: &[Recipe] = &[
    Recipe { name: "Cofre", output: ItemId::CHEST, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), None, Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS)] }, totals: &[(ItemId::OAK_PLANKS, 8)] },
    Recipe { name: "Cama", output: ItemId::BED, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 2, cells: &[Some(ItemId::WOOL_WHITE), Some(ItemId::WOOL_WHITE), Some(ItemId::WOOL_WHITE), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS)] }, totals: &[(ItemId::WOOL_WHITE, 3), (ItemId::OAK_PLANKS, 3)] },
    Recipe { name: "Puerta de roble ×3", output: ItemId::OAK_DOOR_CLOSED, output_count: 3, requires_3x3: true, pattern: RecipePattern::Shaped { width: 2, height: 3, cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS)] }, totals: &[(ItemId::OAK_PLANKS, 6)] },
    Recipe { name: "Escalera de mano ×3", output: ItemId::LADDER, output_count: 3, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::STICK), None, Some(ItemId::STICK), Some(ItemId::STICK), Some(ItemId::STICK), Some(ItemId::STICK), Some(ItemId::STICK), None, Some(ItemId::STICK)] }, totals: &[(ItemId::STICK, 7)] },
    Recipe { name: "Losa de roble ×6", output: ItemId::OAK_SLAB, output_count: 6, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 1, cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS)] }, totals: &[(ItemId::OAK_PLANKS, 3)] },
    Recipe { name: "Losa de ladrillos de piedra ×6", output: ItemId::STONE_BRICK_SLAB, output_count: 6, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 1, cells: &[Some(ItemId::STONE_BRICKS), Some(ItemId::STONE_BRICKS), Some(ItemId::STONE_BRICKS)] }, totals: &[(ItemId::STONE_BRICKS, 3)] },
    Recipe { name: "Escaleras de roble ×4", output: ItemId::OAK_STAIRS, output_count: 4, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::OAK_PLANKS), None, None, Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), None, Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS)] }, totals: &[(ItemId::OAK_PLANKS, 6)] },
    Recipe { name: "Escaleras de ladrillos de piedra ×4", output: ItemId::STONE_BRICK_STAIRS, output_count: 4, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::STONE_BRICKS), None, None, Some(ItemId::STONE_BRICKS), Some(ItemId::STONE_BRICKS), None, Some(ItemId::STONE_BRICKS), Some(ItemId::STONE_BRICKS), Some(ItemId::STONE_BRICKS)] }, totals: &[(ItemId::STONE_BRICKS, 6)] },
    Recipe { name: "Cartel ×3", output: ItemId::SIGN, output_count: 3, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), None, Some(ItemId::STICK), None] }, totals: &[(ItemId::OAK_PLANKS, 6), (ItemId::STICK, 1)] },
    Recipe { name: "TNT", output: ItemId::TNT, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::GUNPOWDER), Some(ItemId::SAND), Some(ItemId::GUNPOWDER), Some(ItemId::SAND), Some(ItemId::GUNPOWDER), Some(ItemId::SAND), Some(ItemId::GUNPOWDER), Some(ItemId::SAND), Some(ItemId::GUNPOWDER)] }, totals: &[(ItemId::GUNPOWDER, 5), (ItemId::SAND, 4)] },
    Recipe { name: "Estantería", output: ItemId::BOOKSHELF, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::BOOK), Some(ItemId::BOOK), Some(ItemId::BOOK), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS)] }, totals: &[(ItemId::OAK_PLANKS, 6), (ItemId::BOOK, 3)] },
    Recipe { name: "Libro", output: ItemId::BOOK, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shapeless(&[ItemId::LEATHER, ItemId::WHEAT, ItemId::WHEAT, ItemId::WHEAT]), totals: &[(ItemId::LEATHER, 1), (ItemId::WHEAT, 3)] },
    Recipe { name: "Lana", output: ItemId::WOOL_WHITE, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shaped { width: 2, height: 2, cells: &[Some(ItemId::STRING), Some(ItemId::STRING), Some(ItemId::STRING), Some(ItemId::STRING)] }, totals: &[(ItemId::STRING, 4)] },
    Recipe { name: "Mesa de encantamientos", output: ItemId::ENCHANTING_TABLE, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[None, Some(ItemId::BOOK), None, Some(ItemId::DIAMOND), Some(ItemId::OBSIDIAN), Some(ItemId::DIAMOND), Some(ItemId::OBSIDIAN), Some(ItemId::OBSIDIAN), Some(ItemId::OBSIDIAN)] }, totals: &[(ItemId::BOOK, 1), (ItemId::DIAMOND, 2), (ItemId::OBSIDIAN, 4)] },
    Recipe { name: "Yunque", output: ItemId::ANVIL, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT)] }, totals: &[(ItemId::IRON_INGOT, 7)] },
    Recipe { name: "Soporte para pociones", output: ItemId::BREWING_STAND, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 2, cells: &[None, Some(ItemId::BLAZE_ROD), None, Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE)] }, totals: &[(ItemId::BLAZE_ROD, 1), (ItemId::COBBLESTONE, 3)] },
    Recipe { name: "Botón de piedra", output: ItemId::STONE_BUTTON, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shaped { width: 1, height: 1, cells: &[Some(ItemId::STONE)] }, totals: &[(ItemId::STONE, 1)] },
    Recipe { name: "Palanca", output: ItemId::LEVER_OFF, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shaped { width: 1, height: 2, cells: &[Some(ItemId::STICK), Some(ItemId::COBBLESTONE)] }, totals: &[(ItemId::STICK, 1), (ItemId::COBBLESTONE, 1)] },
    Recipe { name: "Placa de presión", output: ItemId::PRESSURE_PLATE, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shaped { width: 2, height: 1, cells: &[Some(ItemId::STONE), Some(ItemId::STONE)] }, totals: &[(ItemId::STONE, 2)] },
    Recipe { name: "Lámpara de redstone", output: ItemId::REDSTONE_LAMP_OFF, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[None, Some(ItemId::REDSTONE), None, Some(ItemId::REDSTONE), Some(ItemId::GLOWSTONE), Some(ItemId::REDSTONE), None, Some(ItemId::REDSTONE), None] }, totals: &[(ItemId::REDSTONE, 4), (ItemId::GLOWSTONE, 1)] },
    Recipe { name: "Antorcha de redstone", output: ItemId::REDSTONE_TORCH, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shaped { width: 1, height: 2, cells: &[Some(ItemId::REDSTONE), Some(ItemId::STICK)] }, totals: &[(ItemId::REDSTONE, 1), (ItemId::STICK, 1)] },
    Recipe { name: "Pistón", output: ItemId::PISTON, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::COBBLESTONE), Some(ItemId::IRON_INGOT), Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE), Some(ItemId::REDSTONE), Some(ItemId::COBBLESTONE)] }, totals: &[(ItemId::OAK_PLANKS, 3), (ItemId::COBBLESTONE, 4), (ItemId::IRON_INGOT, 1), (ItemId::REDSTONE, 1)] },
    Recipe { name: "Tolva", output: ItemId::HOPPER, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::CHEST), Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT), None] }, totals: &[(ItemId::IRON_INGOT, 5), (ItemId::CHEST, 1)] },
    Recipe { name: "Tijeras", output: ItemId::SHEARS, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shaped { width: 2, height: 2, cells: &[Some(ItemId::IRON_INGOT), None, None, Some(ItemId::IRON_INGOT)] }, totals: &[(ItemId::IRON_INGOT, 2)] },
    Recipe { name: "Brújula", output: ItemId::COMPASS, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[None, Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT), Some(ItemId::REDSTONE), Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT), None] }, totals: &[(ItemId::IRON_INGOT, 4), (ItemId::REDSTONE, 1)] },
    Recipe { name: "Escudo", output: ItemId::SHIELD, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::IRON_INGOT), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), None, Some(ItemId::OAK_PLANKS), None] }, totals: &[(ItemId::OAK_PLANKS, 6), (ItemId::IRON_INGOT, 1)] },
    Recipe { name: "Pan", output: ItemId::BREAD, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 1, cells: &[Some(ItemId::WHEAT), Some(ItemId::WHEAT), Some(ItemId::WHEAT)] }, totals: &[(ItemId::WHEAT, 3)] },
    Recipe { name: "Zanahoria dorada", output: ItemId::GOLDEN_CARROT, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT), Some(ItemId::CARROT), Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT)] }, totals: &[(ItemId::GOLD_INGOT, 8), (ItemId::CARROT, 1)] },
    Recipe { name: "Manzana dorada", output: ItemId::GOLDEN_APPLE, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT), Some(ItemId::APPLE), Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT), Some(ItemId::GOLD_INGOT)] }, totals: &[(ItemId::GOLD_INGOT, 8), (ItemId::APPLE, 1)] },
    Recipe { name: "Polvo de hueso ×3", output: ItemId::BONE_MEAL, output_count: 3, requires_3x3: false, pattern: RecipePattern::Shapeless(&[ItemId::BONE]), totals: &[(ItemId::BONE, 1)] },
    Recipe { name: "Botella de cristal ×3", output: ItemId::GLASS_BOTTLE, output_count: 3, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 2, cells: &[Some(ItemId::GLASS), None, Some(ItemId::GLASS), None, Some(ItemId::GLASS), None] }, totals: &[(ItemId::GLASS, 3)] },
    Recipe { name: "Azada de madera", output: ItemId::WOOD_HOE, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 2, height: 3, cells: &[Some(ItemId::OAK_PLANKS), Some(ItemId::OAK_PLANKS), None, Some(ItemId::STICK), None, Some(ItemId::STICK)] }, totals: &[(ItemId::OAK_PLANKS, 2), (ItemId::STICK, 2)] },
    Recipe { name: "Azada de piedra", output: ItemId::STONE_HOE, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 2, height: 3, cells: &[Some(ItemId::COBBLESTONE), Some(ItemId::COBBLESTONE), None, Some(ItemId::STICK), None, Some(ItemId::STICK)] }, totals: &[(ItemId::COBBLESTONE, 2), (ItemId::STICK, 2)] },
    Recipe { name: "Azada de hierro", output: ItemId::IRON_HOE, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 2, height: 3, cells: &[Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), None, Some(ItemId::STICK), None, Some(ItemId::STICK)] }, totals: &[(ItemId::IRON_INGOT, 2), (ItemId::STICK, 2)] },
    Recipe { name: "Azada de diamante", output: ItemId::DIAMOND_HOE, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 2, height: 3, cells: &[Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), None, Some(ItemId::STICK), None, Some(ItemId::STICK)] }, totals: &[(ItemId::DIAMOND, 2), (ItemId::STICK, 2)] },
    Recipe { name: "Casco de cuero", output: ItemId::LEATHER_HELMET, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 2, cells: &[Some(ItemId::LEATHER), Some(ItemId::LEATHER), Some(ItemId::LEATHER), Some(ItemId::LEATHER), None, Some(ItemId::LEATHER)] }, totals: &[(ItemId::LEATHER, 5)] },
    Recipe { name: "Peto de cuero", output: ItemId::LEATHER_CHESTPLATE, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::LEATHER), None, Some(ItemId::LEATHER), Some(ItemId::LEATHER), Some(ItemId::LEATHER), Some(ItemId::LEATHER), Some(ItemId::LEATHER), Some(ItemId::LEATHER), Some(ItemId::LEATHER)] }, totals: &[(ItemId::LEATHER, 8)] },
    Recipe { name: "Pantalones de cuero", output: ItemId::LEATHER_LEGGINGS, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::LEATHER), Some(ItemId::LEATHER), Some(ItemId::LEATHER), Some(ItemId::LEATHER), None, Some(ItemId::LEATHER), Some(ItemId::LEATHER), None, Some(ItemId::LEATHER)] }, totals: &[(ItemId::LEATHER, 7)] },
    Recipe { name: "Botas de cuero", output: ItemId::LEATHER_BOOTS, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 2, cells: &[Some(ItemId::LEATHER), None, Some(ItemId::LEATHER), Some(ItemId::LEATHER), None, Some(ItemId::LEATHER)] }, totals: &[(ItemId::LEATHER, 4)] },
    Recipe { name: "Casco de hierro", output: ItemId::IRON_HELMET, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 2, cells: &[Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT)] }, totals: &[(ItemId::IRON_INGOT, 5)] },
    Recipe { name: "Peto de hierro", output: ItemId::IRON_CHESTPLATE, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT)] }, totals: &[(ItemId::IRON_INGOT, 8)] },
    Recipe { name: "Pantalones de hierro", output: ItemId::IRON_LEGGINGS, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT)] }, totals: &[(ItemId::IRON_INGOT, 7)] },
    Recipe { name: "Botas de hierro", output: ItemId::IRON_BOOTS, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 2, cells: &[Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT), Some(ItemId::IRON_INGOT), None, Some(ItemId::IRON_INGOT)] }, totals: &[(ItemId::IRON_INGOT, 4)] },
    Recipe { name: "Casco de diamante", output: ItemId::DIAMOND_HELMET, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 2, cells: &[Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), None, Some(ItemId::DIAMOND)] }, totals: &[(ItemId::DIAMOND, 5)] },
    Recipe { name: "Peto de diamante", output: ItemId::DIAMOND_CHESTPLATE, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::DIAMOND), None, Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::DIAMOND)] }, totals: &[(ItemId::DIAMOND, 8)] },
    Recipe { name: "Pantalones de diamante", output: ItemId::DIAMOND_LEGGINGS, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 3, cells: &[Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), None, Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), None, Some(ItemId::DIAMOND)] }, totals: &[(ItemId::DIAMOND, 7)] },
    Recipe { name: "Botas de diamante", output: ItemId::DIAMOND_BOOTS, output_count: 1, requires_3x3: true, pattern: RecipePattern::Shaped { width: 3, height: 2, cells: &[Some(ItemId::DIAMOND), None, Some(ItemId::DIAMOND), Some(ItemId::DIAMOND), None, Some(ItemId::DIAMOND)] }, totals: &[(ItemId::DIAMOND, 4)] },
    Recipe { name: "Poción de curación", output: ItemId::POTION_HEALING, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shapeless(&[ItemId::GLASS_BOTTLE, ItemId::GOLDEN_APPLE]), totals: &[(ItemId::GLASS_BOTTLE, 1), (ItemId::GOLDEN_APPLE, 1)] },
    Recipe { name: "Poción de regeneración", output: ItemId::POTION_REGEN, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shapeless(&[ItemId::GLASS_BOTTLE, ItemId::APPLE]), totals: &[(ItemId::GLASS_BOTTLE, 1), (ItemId::APPLE, 1)] },
    Recipe { name: "Poción de velocidad", output: ItemId::POTION_SPEED, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shapeless(&[ItemId::GLASS_BOTTLE, ItemId::CARROT]), totals: &[(ItemId::GLASS_BOTTLE, 1), (ItemId::CARROT, 1)] },
    Recipe { name: "Poción de fuerza", output: ItemId::POTION_STRENGTH, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shapeless(&[ItemId::GLASS_BOTTLE, ItemId::BLAZE_POWDER]), totals: &[(ItemId::GLASS_BOTTLE, 1), (ItemId::BLAZE_POWDER, 1)] },
    Recipe { name: "Poción de resistencia al fuego", output: ItemId::POTION_FIRE_RES, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shapeless(&[ItemId::GLASS_BOTTLE, ItemId::MAGMA_BLOCK]), totals: &[(ItemId::GLASS_BOTTLE, 1), (ItemId::MAGMA_BLOCK, 1)] },
    Recipe { name: "Poción de visión nocturna", output: ItemId::POTION_NIGHT, output_count: 1, requires_3x3: false, pattern: RecipePattern::Shapeless(&[ItemId::GLASS_BOTTLE, ItemId::GOLDEN_CARROT]), totals: &[(ItemId::GLASS_BOTTLE, 1), (ItemId::GOLDEN_CARROT, 1)] },
];
