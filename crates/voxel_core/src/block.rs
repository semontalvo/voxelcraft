//! Registro de bloques y propiedades físicas/visuales estilo Minecraft Wiki.

use serde::{Deserialize, Serialize};

/// Identificador compacto de bloque (`u16` permite hasta 65,536 tipos).
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
pub struct BlockId(pub u16);

impl BlockId {
    pub const AIR: Self = Self(0);
    pub const BEDROCK: Self = Self(1);
    pub const STONE: Self = Self(2);
    pub const COBBLESTONE: Self = Self(3);
    pub const DEEPSLATE: Self = Self(4);
    pub const DIRT: Self = Self(5);
    pub const GRASS_BLOCK: Self = Self(6);
    pub const SAND: Self = Self(7);
    pub const GRAVEL: Self = Self(8);
    pub const CLAY: Self = Self(9);
    pub const OAK_LOG: Self = Self(10);
    pub const OAK_PLANKS: Self = Self(11);
    pub const OAK_LEAVES: Self = Self(12);
    pub const BIRCH_LOG: Self = Self(13);
    pub const BIRCH_PLANKS: Self = Self(14);
    pub const BIRCH_LEAVES: Self = Self(15);
    pub const SPRUCE_LOG: Self = Self(16);
    pub const SPRUCE_LEAVES: Self = Self(17);
    pub const CACTUS: Self = Self(18);
    pub const WATER: Self = Self(19);
    pub const LAVA: Self = Self(20);
    pub const COAL_ORE: Self = Self(21);
    pub const IRON_ORE: Self = Self(22);
    pub const GOLD_ORE: Self = Self(23);
    pub const DIAMOND_ORE: Self = Self(24);
    pub const REDSTONE_ORE: Self = Self(25);
    pub const GLASS: Self = Self(26);
    pub const CRAFTING_TABLE: Self = Self(27);
    pub const FURNACE: Self = Self(28);
    pub const TORCH: Self = Self(29);
    pub const GLOWSTONE: Self = Self(30);
    pub const BRICKS: Self = Self(31);
    pub const STONE_BRICKS: Self = Self(32);
    pub const SNOW_BLOCK: Self = Self(33);
    pub const ICE: Self = Self(34);
    pub const TALL_GRASS: Self = Self(35);
    pub const POPPY: Self = Self(36);
    pub const DANDELION: Self = Self(37);
    pub const DEAD_BUSH: Self = Self(38);
    pub const OAK_SAPLING: Self = Self(39);
    pub const OBSIDIAN: Self = Self(40);
    pub const FURNACE_LIT: Self = Self(41);
    pub const NETHERRACK: Self = Self(42);
    pub const NETHER_BRICKS: Self = Self(43);
    pub const SOUL_SAND: Self = Self(44);
    pub const NETHER_PORTAL: Self = Self(45);
    pub const FIRE: Self = Self(46);
    pub const END_STONE: Self = Self(47);
    pub const END_PORTAL_FRAME: Self = Self(48);
    pub const END_PORTAL_FRAME_LIT: Self = Self(49);
    pub const END_PORTAL: Self = Self(50);
    pub const DRAGON_EGG: Self = Self(51);
    pub const MOSSY_STONE_BRICKS: Self = Self(52);
    pub const MAGMA_BLOCK: Self = Self(53);

    #[inline]
    pub const fn is_air(self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub fn def(self) -> &'static BlockDef {
        let idx = self.0 as usize;
        if idx < BLOCK_DEFS.len() {
            &BLOCK_DEFS[idx]
        } else {
            &BLOCK_DEFS[0]
        }
    }
}

/// Pase de renderizado separado por material para reducir cambios de estado en GPU.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum RenderPass {
    None,
    Opaque,
    Cutout,
    Water,
    Emissive,
}

/// Geometría generada por el mallador para cada bloque.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum BlockShape {
    Empty,
    FullCube,
    Cross,
    Torch,
    Liquid,
}

/// Tipo de herramienta preferida para minar un bloque.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum ToolKind {
    None,
    Pickaxe,
    Axe,
    Shovel,
    Sword,
}

/// Nivel de material de herramienta.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
pub enum ToolTier {
    Hand = 0,
    Wood = 1,
    Stone = 2,
    Iron = 3,
    Diamond = 4,
}

impl ToolTier {
    /// Multiplicador de velocidad de minado según Minecraft Wiki.
    #[inline]
    pub const fn speed_multiplier(self) -> f32 {
        match self {
            Self::Hand => 1.0,
            Self::Wood => 2.0,
            Self::Stone => 4.0,
            Self::Iron => 6.0,
            Self::Diamond => 8.0,
        }
    }
}

/// Índices de tile dentro del atlas `16×16` para cada cara.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct FaceTiles {
    pub top: u16,
    pub bottom: u16,
    pub side: u16,
}

impl FaceTiles {
    pub const fn uniform(tile: u16) -> Self {
        Self {
            top: tile,
            bottom: tile,
            side: tile,
        }
    }

    pub const fn pillar(end: u16, side: u16) -> Self {
        Self {
            top: end,
            bottom: end,
            side,
        }
    }

    pub const fn distinct(top: u16, bottom: u16, side: u16) -> Self {
        Self { top, bottom, side }
    }
}

/// Definición estática completa de un tipo de bloque.
#[derive(Copy, Clone, Debug)]
pub struct BlockDef {
    pub id: BlockId,
    pub key: &'static str,
    pub display_name: &'static str,
    pub shape: BlockShape,
    pub render_pass: RenderPass,
    pub is_solid: bool,
    pub is_opaque: bool,
    pub is_replaceable: bool,
    pub has_gravity: bool,
    pub is_fluid: bool,
    pub light_emission: u8,
    pub light_opacity: u8,
    pub hardness: f32,
    pub preferred_tool: ToolKind,
    pub min_harvest_tier: ToolTier,
    pub tiles: FaceTiles,
    pub tint_top: bool,
    pub tint_all: bool,
}

/// Índices de tiles del atlas procedural `16×16`.
pub mod tiles {
    pub const GRASS_TOP: u16 = 0;
    pub const GRASS_SIDE: u16 = 1;
    pub const DIRT: u16 = 2;
    pub const STONE: u16 = 3;
    pub const COBBLESTONE: u16 = 4;
    pub const DEEPSLATE: u16 = 5;
    pub const BEDROCK: u16 = 6;
    pub const SAND: u16 = 7;
    pub const GRAVEL: u16 = 8;
    pub const CLAY: u16 = 9;
    pub const OAK_LOG_SIDE: u16 = 10;
    pub const OAK_LOG_TOP: u16 = 11;
    pub const OAK_PLANKS: u16 = 12;
    pub const OAK_LEAVES: u16 = 13;
    pub const BIRCH_LOG_SIDE: u16 = 14;
    pub const BIRCH_LOG_TOP: u16 = 15;
    pub const BIRCH_PLANKS: u16 = 16;
    pub const BIRCH_LEAVES: u16 = 17;
    pub const SPRUCE_LOG_SIDE: u16 = 18;
    pub const SPRUCE_LOG_TOP: u16 = 19;
    pub const SPRUCE_LEAVES: u16 = 20;
    pub const CACTUS_SIDE: u16 = 21;
    pub const CACTUS_TOP: u16 = 22;
    pub const WATER: u16 = 23;
    pub const LAVA: u16 = 24;
    pub const COAL_ORE: u16 = 25;
    pub const IRON_ORE: u16 = 26;
    pub const GOLD_ORE: u16 = 27;
    pub const DIAMOND_ORE: u16 = 28;
    pub const REDSTONE_ORE: u16 = 29;
    pub const GLASS: u16 = 30;
    pub const CRAFTING_TABLE_TOP: u16 = 31;
    pub const CRAFTING_TABLE_SIDE: u16 = 32;
    pub const FURNACE_FRONT: u16 = 33;
    pub const FURNACE_SIDE: u16 = 34;
    pub const FURNACE_TOP: u16 = 35;
    pub const TORCH: u16 = 36;
    pub const GLOWSTONE: u16 = 37;
    pub const BRICKS: u16 = 38;
    pub const STONE_BRICKS: u16 = 39;
    pub const SNOW: u16 = 40;
    pub const ICE: u16 = 41;
    pub const TALL_GRASS: u16 = 42;
    pub const POPPY: u16 = 43;
    pub const DANDELION: u16 = 44;
    pub const DEAD_BUSH: u16 = 45;
    pub const OAK_SAPLING: u16 = 46;
    pub const OBSIDIAN: u16 = 47;
    pub const FURNACE_FRONT_LIT: u16 = 48;
    pub const NETHERRACK: u16 = 49;
    pub const NETHER_BRICKS: u16 = 50;
    pub const SOUL_SAND: u16 = 51;
    pub const NETHER_PORTAL: u16 = 52;
    pub const FIRE: u16 = 53;
    pub const END_STONE: u16 = 54;
    pub const END_PORTAL_FRAME_TOP: u16 = 55;
    pub const END_PORTAL_FRAME_SIDE: u16 = 56;
    pub const END_PORTAL_FRAME_LIT_TOP: u16 = 57;
    pub const END_PORTAL: u16 = 58;
    pub const DRAGON_EGG: u16 = 59;
    pub const MOSSY_STONE_BRICKS: u16 = 60;
    pub const MAGMA_BLOCK: u16 = 61;
}

/// Tabla estática indexada directamente por `BlockId.0`.
pub static BLOCK_DEFS: &[BlockDef] = &[
    // 0: AIR
    BlockDef {
        id: BlockId::AIR,
        key: "air",
        display_name: "Aire",
        shape: BlockShape::Empty,
        render_pass: RenderPass::None,
        is_solid: false,
        is_opaque: false,
        is_replaceable: true,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 0,
        hardness: 0.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(0),
        tint_top: false,
        tint_all: false,
    },
    // 1: BEDROCK
    BlockDef {
        id: BlockId::BEDROCK,
        key: "bedrock",
        display_name: "Roca madre",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: -1.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Diamond,
        tiles: FaceTiles::uniform(tiles::BEDROCK),
        tint_top: false,
        tint_all: false,
    },
    // 2: STONE
    BlockDef {
        id: BlockId::STONE,
        key: "stone",
        display_name: "Piedra",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 1.5,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::STONE),
        tint_top: false,
        tint_all: false,
    },
    // 3: COBBLESTONE
    BlockDef {
        id: BlockId::COBBLESTONE,
        key: "cobblestone",
        display_name: "Adoquín",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 2.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::COBBLESTONE),
        tint_top: false,
        tint_all: false,
    },
    // 4: DEEPSLATE
    BlockDef {
        id: BlockId::DEEPSLATE,
        key: "deepslate",
        display_name: "Pizarra profunda",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 3.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::DEEPSLATE),
        tint_top: false,
        tint_all: false,
    },
    // 5: DIRT
    BlockDef {
        id: BlockId::DIRT,
        key: "dirt",
        display_name: "Tierra",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 0.5,
        preferred_tool: ToolKind::Shovel,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::DIRT),
        tint_top: false,
        tint_all: false,
    },
    // 6: GRASS_BLOCK
    BlockDef {
        id: BlockId::GRASS_BLOCK,
        key: "grass_block",
        display_name: "Bloque de césped",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 0.6,
        preferred_tool: ToolKind::Shovel,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::distinct(tiles::GRASS_TOP, tiles::DIRT, tiles::GRASS_SIDE),
        tint_top: true,
        tint_all: false,
    },
    // 7: SAND
    BlockDef {
        id: BlockId::SAND,
        key: "sand",
        display_name: "Arena",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: true,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 0.5,
        preferred_tool: ToolKind::Shovel,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::SAND),
        tint_top: false,
        tint_all: false,
    },
    // 8: GRAVEL
    BlockDef {
        id: BlockId::GRAVEL,
        key: "gravel",
        display_name: "Grava",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: true,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 0.6,
        preferred_tool: ToolKind::Shovel,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::GRAVEL),
        tint_top: false,
        tint_all: false,
    },
    // 9: CLAY
    BlockDef {
        id: BlockId::CLAY,
        key: "clay",
        display_name: "Arcilla",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 0.6,
        preferred_tool: ToolKind::Shovel,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::CLAY),
        tint_top: false,
        tint_all: false,
    },
    // 10: OAK_LOG
    BlockDef {
        id: BlockId::OAK_LOG,
        key: "oak_log",
        display_name: "Tronco de roble",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 2.0,
        preferred_tool: ToolKind::Axe,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::pillar(tiles::OAK_LOG_TOP, tiles::OAK_LOG_SIDE),
        tint_top: false,
        tint_all: false,
    },
    // 11: OAK_PLANKS
    BlockDef {
        id: BlockId::OAK_PLANKS,
        key: "oak_planks",
        display_name: "Tablones de roble",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 2.0,
        preferred_tool: ToolKind::Axe,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::OAK_PLANKS),
        tint_top: false,
        tint_all: false,
    },
    // 12: OAK_LEAVES
    BlockDef {
        id: BlockId::OAK_LEAVES,
        key: "oak_leaves",
        display_name: "Hojas de roble",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Cutout,
        is_solid: true,
        is_opaque: false,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 1,
        hardness: 0.2,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::OAK_LEAVES),
        tint_top: false,
        tint_all: true,
    },
    // 13: BIRCH_LOG
    BlockDef {
        id: BlockId::BIRCH_LOG,
        key: "birch_log",
        display_name: "Tronco de abedul",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 2.0,
        preferred_tool: ToolKind::Axe,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::pillar(tiles::BIRCH_LOG_TOP, tiles::BIRCH_LOG_SIDE),
        tint_top: false,
        tint_all: false,
    },
    // 14: BIRCH_PLANKS
    BlockDef {
        id: BlockId::BIRCH_PLANKS,
        key: "birch_planks",
        display_name: "Tablones de abedul",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 2.0,
        preferred_tool: ToolKind::Axe,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::BIRCH_PLANKS),
        tint_top: false,
        tint_all: false,
    },
    // 15: BIRCH_LEAVES
    BlockDef {
        id: BlockId::BIRCH_LEAVES,
        key: "birch_leaves",
        display_name: "Hojas de abedul",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Cutout,
        is_solid: true,
        is_opaque: false,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 1,
        hardness: 0.2,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::BIRCH_LEAVES),
        tint_top: false,
        tint_all: false,
    },
    // 16: SPRUCE_LOG
    BlockDef {
        id: BlockId::SPRUCE_LOG,
        key: "spruce_log",
        display_name: "Tronco de abeto",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 2.0,
        preferred_tool: ToolKind::Axe,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::pillar(tiles::SPRUCE_LOG_TOP, tiles::SPRUCE_LOG_SIDE),
        tint_top: false,
        tint_all: false,
    },
    // 17: SPRUCE_LEAVES
    BlockDef {
        id: BlockId::SPRUCE_LEAVES,
        key: "spruce_leaves",
        display_name: "Hojas de abeto",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Cutout,
        is_solid: true,
        is_opaque: false,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 1,
        hardness: 0.2,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::SPRUCE_LEAVES),
        tint_top: false,
        tint_all: false,
    },
    // 18: CACTUS
    BlockDef {
        id: BlockId::CACTUS,
        key: "cactus",
        display_name: "Cactus",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 0.4,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::pillar(tiles::CACTUS_TOP, tiles::CACTUS_SIDE),
        tint_top: false,
        tint_all: false,
    },
    // 19: WATER
    BlockDef {
        id: BlockId::WATER,
        key: "water",
        display_name: "Agua",
        shape: BlockShape::Liquid,
        render_pass: RenderPass::Water,
        is_solid: false,
        is_opaque: false,
        is_replaceable: true,
        has_gravity: false,
        is_fluid: true,
        light_emission: 0,
        light_opacity: 1,
        hardness: -1.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::WATER),
        tint_top: false,
        tint_all: false,
    },
    // 20: LAVA
    BlockDef {
        id: BlockId::LAVA,
        key: "lava",
        display_name: "Lava",
        shape: BlockShape::Liquid,
        render_pass: RenderPass::Emissive,
        is_solid: false,
        is_opaque: false,
        is_replaceable: true,
        has_gravity: false,
        is_fluid: true,
        light_emission: 15,
        light_opacity: 0,
        hardness: -1.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::LAVA),
        tint_top: false,
        tint_all: false,
    },
    // 21: COAL_ORE
    BlockDef {
        id: BlockId::COAL_ORE,
        key: "coal_ore",
        display_name: "Mena de carbón",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 3.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::COAL_ORE),
        tint_top: false,
        tint_all: false,
    },
    // 22: IRON_ORE
    BlockDef {
        id: BlockId::IRON_ORE,
        key: "iron_ore",
        display_name: "Mena de hierro",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 3.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Stone,
        tiles: FaceTiles::uniform(tiles::IRON_ORE),
        tint_top: false,
        tint_all: false,
    },
    // 23: GOLD_ORE
    BlockDef {
        id: BlockId::GOLD_ORE,
        key: "gold_ore",
        display_name: "Mena de oro",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 3.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Iron,
        tiles: FaceTiles::uniform(tiles::GOLD_ORE),
        tint_top: false,
        tint_all: false,
    },
    // 24: DIAMOND_ORE
    BlockDef {
        id: BlockId::DIAMOND_ORE,
        key: "diamond_ore",
        display_name: "Mena de diamante",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 3.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Iron,
        tiles: FaceTiles::uniform(tiles::DIAMOND_ORE),
        tint_top: false,
        tint_all: false,
    },
    // 25: REDSTONE_ORE
    BlockDef {
        id: BlockId::REDSTONE_ORE,
        key: "redstone_ore",
        display_name: "Mena de redstone",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 3.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Iron,
        tiles: FaceTiles::uniform(tiles::REDSTONE_ORE),
        tint_top: false,
        tint_all: false,
    },
    // 26: GLASS
    BlockDef {
        id: BlockId::GLASS,
        key: "glass",
        display_name: "Cristal",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Cutout,
        is_solid: true,
        is_opaque: false,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 0,
        hardness: 0.3,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::GLASS),
        tint_top: false,
        tint_all: false,
    },
    // 27: CRAFTING_TABLE
    BlockDef {
        id: BlockId::CRAFTING_TABLE,
        key: "crafting_table",
        display_name: "Mesa de trabajo",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 2.5,
        preferred_tool: ToolKind::Axe,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::distinct(
            tiles::CRAFTING_TABLE_TOP,
            tiles::OAK_PLANKS,
            tiles::CRAFTING_TABLE_SIDE,
        ),
        tint_top: false,
        tint_all: false,
    },
    // 28: FURNACE
    BlockDef {
        id: BlockId::FURNACE,
        key: "furnace",
        display_name: "Horno",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 3.5,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::distinct(tiles::FURNACE_TOP, tiles::FURNACE_TOP, tiles::FURNACE_FRONT),
        tint_top: false,
        tint_all: false,
    },
    // 29: TORCH
    BlockDef {
        id: BlockId::TORCH,
        key: "torch",
        display_name: "Antorcha",
        shape: BlockShape::Torch,
        render_pass: RenderPass::Emissive,
        is_solid: false,
        is_opaque: false,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 14,
        light_opacity: 0,
        hardness: 0.05,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::TORCH),
        tint_top: false,
        tint_all: false,
    },
    // 30: GLOWSTONE
    BlockDef {
        id: BlockId::GLOWSTONE,
        key: "glowstone",
        display_name: "Piedra luminosa",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Emissive,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 15,
        light_opacity: 15,
        hardness: 0.3,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::GLOWSTONE),
        tint_top: false,
        tint_all: false,
    },
    // 31: BRICKS
    BlockDef {
        id: BlockId::BRICKS,
        key: "bricks",
        display_name: "Ladrillos",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 2.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::BRICKS),
        tint_top: false,
        tint_all: false,
    },
    // 32: STONE_BRICKS
    BlockDef {
        id: BlockId::STONE_BRICKS,
        key: "stone_bricks",
        display_name: "Ladrillos de piedra",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 1.5,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::STONE_BRICKS),
        tint_top: false,
        tint_all: false,
    },
    // 33: SNOW_BLOCK
    BlockDef {
        id: BlockId::SNOW_BLOCK,
        key: "snow_block",
        display_name: "Bloque de nieve",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 0.2,
        preferred_tool: ToolKind::Shovel,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::SNOW),
        tint_top: false,
        tint_all: false,
    },
    // 34: ICE
    BlockDef {
        id: BlockId::ICE,
        key: "ice",
        display_name: "Hielo",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Water,
        is_solid: true,
        is_opaque: false,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 1,
        hardness: 0.5,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::ICE),
        tint_top: false,
        tint_all: false,
    },
    // 35: TALL_GRASS
    BlockDef {
        id: BlockId::TALL_GRASS,
        key: "tall_grass",
        display_name: "Hierba alta",
        shape: BlockShape::Cross,
        render_pass: RenderPass::Cutout,
        is_solid: false,
        is_opaque: false,
        is_replaceable: true,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 0,
        hardness: 0.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::TALL_GRASS),
        tint_top: false,
        tint_all: true,
    },
    // 36: POPPY
    BlockDef {
        id: BlockId::POPPY,
        key: "poppy",
        display_name: "Amapola",
        shape: BlockShape::Cross,
        render_pass: RenderPass::Cutout,
        is_solid: false,
        is_opaque: false,
        is_replaceable: true,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 0,
        hardness: 0.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::POPPY),
        tint_top: false,
        tint_all: false,
    },
    // 37: DANDELION
    BlockDef {
        id: BlockId::DANDELION,
        key: "dandelion",
        display_name: "Diente de león",
        shape: BlockShape::Cross,
        render_pass: RenderPass::Cutout,
        is_solid: false,
        is_opaque: false,
        is_replaceable: true,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 0,
        hardness: 0.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::DANDELION),
        tint_top: false,
        tint_all: false,
    },
    // 38: DEAD_BUSH
    BlockDef {
        id: BlockId::DEAD_BUSH,
        key: "dead_bush",
        display_name: "Arbusto muerto",
        shape: BlockShape::Cross,
        render_pass: RenderPass::Cutout,
        is_solid: false,
        is_opaque: false,
        is_replaceable: true,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 0,
        hardness: 0.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::DEAD_BUSH),
        tint_top: false,
        tint_all: false,
    },
    // 39: OAK_SAPLING
    BlockDef {
        id: BlockId::OAK_SAPLING,
        key: "oak_sapling",
        display_name: "Brote de roble",
        shape: BlockShape::Cross,
        render_pass: RenderPass::Cutout,
        is_solid: false,
        is_opaque: false,
        is_replaceable: true,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 0,
        hardness: 0.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::OAK_SAPLING),
        tint_top: false,
        tint_all: false,
    },
    // 40: OBSIDIAN
    BlockDef {
        id: BlockId::OBSIDIAN,
        key: "obsidian",
        display_name: "Obsidiana",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 50.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Diamond,
        tiles: FaceTiles::uniform(tiles::OBSIDIAN),
        tint_top: false,
        tint_all: false,
    },
    // 41: FURNACE_LIT
    BlockDef {
        id: BlockId::FURNACE_LIT,
        key: "furnace_lit",
        display_name: "Horno encendido",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 13,
        light_opacity: 15,
        hardness: 3.5,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::distinct(
            tiles::FURNACE_TOP,
            tiles::FURNACE_TOP,
            tiles::FURNACE_FRONT_LIT,
        ),
        tint_top: false,
        tint_all: false,
    },
    // 42: NETHERRACK
    BlockDef {
        id: BlockId::NETHERRACK,
        key: "netherrack",
        display_name: "Piedra infernal",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 0.4,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::NETHERRACK),
        tint_top: false,
        tint_all: false,
    },
    // 43: NETHER_BRICKS
    BlockDef {
        id: BlockId::NETHER_BRICKS,
        key: "nether_bricks",
        display_name: "Ladrillos infernales",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 2.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::NETHER_BRICKS),
        tint_top: false,
        tint_all: false,
    },
    // 44: SOUL_SAND
    BlockDef {
        id: BlockId::SOUL_SAND,
        key: "soul_sand",
        display_name: "Arena de almas",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 0.5,
        preferred_tool: ToolKind::Shovel,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::SOUL_SAND),
        tint_top: false,
        tint_all: false,
    },
    // 45: NETHER_PORTAL
    BlockDef {
        id: BlockId::NETHER_PORTAL,
        key: "nether_portal",
        display_name: "Portal del Inframundo",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Water,
        is_solid: false,
        is_opaque: false,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 11,
        light_opacity: 0,
        hardness: -1.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::NETHER_PORTAL),
        tint_top: false,
        tint_all: false,
    },
    // 46: FIRE
    BlockDef {
        id: BlockId::FIRE,
        key: "fire",
        display_name: "Fuego",
        shape: BlockShape::Cross,
        render_pass: RenderPass::Cutout,
        is_solid: false,
        is_opaque: false,
        is_replaceable: true,
        has_gravity: false,
        is_fluid: false,
        light_emission: 15,
        light_opacity: 0,
        hardness: 0.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::FIRE),
        tint_top: false,
        tint_all: false,
    },
    // 47: END_STONE
    BlockDef {
        id: BlockId::END_STONE,
        key: "end_stone",
        display_name: "Piedra del Fin",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 3.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::END_STONE),
        tint_top: false,
        tint_all: false,
    },
    // 48: END_PORTAL_FRAME
    BlockDef {
        id: BlockId::END_PORTAL_FRAME,
        key: "end_portal_frame",
        display_name: "Marco del Portal del Fin",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 1,
        light_opacity: 15,
        hardness: -1.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::distinct(
            tiles::END_PORTAL_FRAME_TOP,
            tiles::END_STONE,
            tiles::END_PORTAL_FRAME_SIDE,
        ),
        tint_top: false,
        tint_all: false,
    },
    // 49: END_PORTAL_FRAME_LIT
    BlockDef {
        id: BlockId::END_PORTAL_FRAME_LIT,
        key: "end_portal_frame_lit",
        display_name: "Marco del Fin activado",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 8,
        light_opacity: 15,
        hardness: -1.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::distinct(
            tiles::END_PORTAL_FRAME_LIT_TOP,
            tiles::END_STONE,
            tiles::END_PORTAL_FRAME_SIDE,
        ),
        tint_top: false,
        tint_all: false,
    },
    // 50: END_PORTAL
    BlockDef {
        id: BlockId::END_PORTAL,
        key: "end_portal",
        display_name: "Portal del Fin",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Emissive,
        is_solid: false,
        is_opaque: false,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 15,
        light_opacity: 0,
        hardness: -1.0,
        preferred_tool: ToolKind::None,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::END_PORTAL),
        tint_top: false,
        tint_all: false,
    },
    // 51: DRAGON_EGG
    BlockDef {
        id: BlockId::DRAGON_EGG,
        key: "dragon_egg",
        display_name: "Huevo del Dragón",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 6,
        light_opacity: 8,
        hardness: 3.0,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Hand,
        tiles: FaceTiles::uniform(tiles::DRAGON_EGG),
        tint_top: false,
        tint_all: false,
    },
    // 52: MOSSY_STONE_BRICKS
    BlockDef {
        id: BlockId::MOSSY_STONE_BRICKS,
        key: "mossy_stone_bricks",
        display_name: "Ladrillos musgosos",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Opaque,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 0,
        light_opacity: 15,
        hardness: 1.5,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::MOSSY_STONE_BRICKS),
        tint_top: false,
        tint_all: false,
    },
    // 53: MAGMA_BLOCK
    BlockDef {
        id: BlockId::MAGMA_BLOCK,
        key: "magma_block",
        display_name: "Bloque de magma",
        shape: BlockShape::FullCube,
        render_pass: RenderPass::Emissive,
        is_solid: true,
        is_opaque: true,
        is_replaceable: false,
        has_gravity: false,
        is_fluid: false,
        light_emission: 6,
        light_opacity: 15,
        hardness: 0.5,
        preferred_tool: ToolKind::Pickaxe,
        min_harvest_tier: ToolTier::Wood,
        tiles: FaceTiles::uniform(tiles::MAGMA_BLOCK),
        tint_top: false,
        tint_all: false,
    },
];

/// Cantidad total de bloques registrados.
pub const BLOCK_COUNT: usize = 54;
