//! Cofres, tablas de botín deterministas, intercambios con aldeanos y explosiones TNT/Creeper.

use serde::{Deserialize, Serialize};

use crate::block::BlockId;
use crate::chunk::VoxelWorldData;
use crate::inventory::{Inventory, ItemId, ItemStack};
use crate::rpg::{EnchantKind, EnchantOffer, apply_enchant};
use crate::simulation::replace_block_and_light;

/// Cantidad de casillas de un cofre estándar.
pub const CHEST_SLOTS: usize = 27;

/// Estado persistente de un cofre colocado en el mundo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChestState {
    pub slots: Vec<Option<ItemStack>>,
    #[serde(default)]
    pub loot_seeded: bool,
}

impl Default for ChestState {
    fn default() -> Self {
        Self {
            slots: vec![None; CHEST_SLOTS],
            loot_seeded: false,
        }
    }
}

impl ChestState {
    pub fn empty() -> Self {
        Self::default()
    }

    /// Vacía todas las pilas (para soltarlas al romper el cofre).
    pub fn drain_all(&mut self) -> Vec<ItemStack> {
        let mut out = Vec::new();
        for slot in &mut self.slots {
            if let Some(s) = slot.take() {
                out.push(s);
            }
        }
        out
    }

    /// Intenta insertar `stack` en el cofre; devuelve el sobrante si no cupo todo.
    pub fn try_insert(&mut self, mut stack: ItemStack) -> Option<ItemStack> {
        let max = stack.item.def().max_stack;
        if max > 1 && stack.enchants.is_empty() {
            for slot in self.slots.iter_mut().flatten() {
                if slot.item == stack.item && slot.enchants.is_empty() && slot.count < max {
                    let take = (max - slot.count).min(stack.count);
                    slot.count += take;
                    stack.count -= take;
                    if stack.count == 0 {
                        return None;
                    }
                }
            }
        }
        for slot in &mut self.slots {
            if slot.is_none() {
                let take = max.min(stack.count);
                let mut placed = stack;
                placed.count = take;
                *slot = Some(placed);
                stack.count -= take;
                if stack.count == 0 {
                    return None;
                }
            }
        }
        Some(stack)
    }

    /// Extrae 1 unidad del primer slot no vacío (usado por tolvas).
    pub fn take_one(&mut self) -> Option<ItemStack> {
        for slot in &mut self.slots {
            if let Some(s) = slot.as_mut() {
                let mut one = *s;
                one.count = 1;
                if s.count <= 1 {
                    *slot = None;
                } else {
                    s.count -= 1;
                }
                return Some(one);
            }
        }
        None
    }
}

#[inline]
fn loot_hash(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

/// Rellena de forma determinista el cofre de una mazmorra subterránea la primera vez que se abre.
pub fn populate_dungeon_loot(chest: &mut ChestState, seed: u64, pos: [i32; 3]) {
    if chest.loot_seeded {
        return;
    }
    chest.loot_seeded = true;
    let base = seed
        ^ (pos[0] as u64).wrapping_mul(0x9E37_79B9)
        ^ (pos[1] as u64).wrapping_mul(0x85EB_CA6B)
        ^ (pos[2] as u64).wrapping_mul(0xC2B2_AE35);

    let pool: &[(ItemId, u8, u8)] = &[
        (ItemId::IRON_INGOT, 2, 5),
        (ItemId::GOLD_INGOT, 1, 4),
        (ItemId::EMERALD, 1, 3),
        (ItemId::BREAD, 2, 5),
        (ItemId::BONE, 2, 6),
        (ItemId::GUNPOWDER, 2, 5),
        (ItemId::ARROW, 6, 14),
        (ItemId::REDSTONE, 3, 8),
        (ItemId::WHEAT_SEEDS, 2, 5),
        (ItemId::STRING, 2, 4),
        (ItemId::BOOK, 1, 2),
        (ItemId::GOLDEN_APPLE, 1, 1),
    ];

    let count = 5 + (loot_hash(base) % 4) as usize;
    for i in 0..count {
        let h = loot_hash(base.wrapping_add(i as u64 * 131 + 17));
        let (item, min_q, max_q) = pool[(h % pool.len() as u64) as usize];
        let qty = min_q + ((h >> 12) % ((max_q - min_q + 1) as u64)) as u8;
        let slot_idx = ((h >> 24) % CHEST_SLOTS as u64) as usize;
        if chest.slots[slot_idx].is_none() {
            chest.slots[slot_idx] = Some(ItemStack::new(item, qty));
        } else {
            chest.try_insert(ItemStack::new(item, qty));
        }
    }

    // Siempre incluye una herramienta/espada de hierro encantada como recompensa destacada.
    let mut special = if loot_hash(base ^ 0xABCD).is_multiple_of(2) {
        ItemStack::new(ItemId::IRON_SWORD, 1)
    } else {
        ItemStack::new(ItemId::IRON_PICKAXE, 1)
    };
    let kind = if special.item == ItemId::IRON_SWORD {
        EnchantKind::Sharpness
    } else {
        EnchantKind::Efficiency
    };
    apply_enchant(
        &mut special,
        EnchantOffer {
            level_cost: 1,
            kind,
            level: 1 + (loot_hash(base ^ 0x777) % 2) as u8,
        },
    );
    chest.try_insert(special);
}

/// Rellena de forma determinista el cofre de una casa de aldea la primera vez que se abre.
pub fn populate_village_loot(chest: &mut ChestState, seed: u64, pos: [i32; 3]) {
    if chest.loot_seeded {
        return;
    }
    chest.loot_seeded = true;
    let base = seed
        ^ (pos[0] as u64).wrapping_mul(0x517C_C1B7)
        ^ (pos[2] as u64).wrapping_mul(0x2722_0A95);
    let pool: &[(ItemId, u8, u8)] = &[
        (ItemId::BREAD, 2, 6),
        (ItemId::APPLE, 2, 4),
        (ItemId::WHEAT, 3, 7),
        (ItemId::CARROT, 2, 5),
        (ItemId::EMERALD, 1, 3),
        (ItemId(BlockId::OAK_SAPLING.0), 1, 2),
        (ItemId::IRON_INGOT, 1, 3),
        (ItemId::LEATHER, 1, 3),
    ];
    let count = 4 + (loot_hash(base) % 3) as usize;
    for i in 0..count {
        let h = loot_hash(base.wrapping_add(i as u64 * 97 + 5));
        let (item, min_q, max_q) = pool[(h % pool.len() as u64) as usize];
        let qty = min_q + ((h >> 10) % ((max_q - min_q + 1) as u64)) as u8;
        let slot_idx = ((h >> 20) % CHEST_SLOTS as u64) as usize;
        if chest.slots[slot_idx].is_none() {
            chest.slots[slot_idx] = Some(ItemStack::new(item, qty));
        } else {
            chest.try_insert(ItemStack::new(item, qty));
        }
    }
}

/// Oferta comercial de un aldeano.
#[derive(Copy, Clone, Debug)]
pub struct VillagerTrade {
    pub label: &'static str,
    pub cost: ItemId,
    pub cost_count: u8,
    pub output: ItemId,
    pub output_count: u8,
}

/// 8 intercambios equilibrados en español.
pub const VILLAGER_TRADES: &[VillagerTrade] = &[
    VillagerTrade {
        label: "8 Trigo -> 1 Esmeralda",
        cost: ItemId::WHEAT,
        cost_count: 8,
        output: ItemId::EMERALD,
        output_count: 1,
    },
    VillagerTrade {
        label: "12 Carbón -> 1 Esmeralda",
        cost: ItemId::COAL,
        cost_count: 12,
        output: ItemId::EMERALD,
        output_count: 1,
    },
    VillagerTrade {
        label: "4 Hierro -> 1 Esmeralda",
        cost: ItemId::IRON_INGOT,
        cost_count: 4,
        output: ItemId::EMERALD,
        output_count: 1,
    },
    VillagerTrade {
        label: "1 Esmeralda -> 6 Panes",
        cost: ItemId::EMERALD,
        cost_count: 1,
        output: ItemId::BREAD,
        output_count: 6,
    },
    VillagerTrade {
        label: "1 Esmeralda -> 12 Flechas",
        cost: ItemId::EMERALD,
        cost_count: 1,
        output: ItemId::ARROW,
        output_count: 12,
    },
    VillagerTrade {
        label: "3 Esmeraldas -> 1 Poción de curación",
        cost: ItemId::EMERALD,
        cost_count: 3,
        output: ItemId::POTION_HEALING,
        output_count: 1,
    },
    VillagerTrade {
        label: "4 Esmeraldas -> 1 Manzana dorada",
        cost: ItemId::EMERALD,
        cost_count: 4,
        output: ItemId::GOLDEN_APPLE,
        output_count: 1,
    },
    VillagerTrade {
        label: "10 Esmeraldas -> 1 Pico de diamante",
        cost: ItemId::EMERALD,
        cost_count: 10,
        output: ItemId::DIAMOND_PICKAXE,
        output_count: 1,
    },
];

/// Intenta ejecutar un intercambio del catálogo `VILLAGER_TRADES`.
pub fn execute_trade(inv: &mut Inventory, trade_idx: usize) -> bool {
    let Some(trade) = VILLAGER_TRADES.get(trade_idx) else {
        return false;
    };
    if inv.count_item(trade.cost) < trade.cost_count as u32 {
        return false;
    }
    if !inv.remove_item(trade.cost, trade.cost_count) {
        return false;
    }
    inv.add_item(trade.output, trade.output_count);
    true
}

/// Resultado geométrico de una explosión de TNT o Creeper.
#[derive(Clone, Debug, Default)]
pub struct ExplosionResult {
    pub broken_blocks: Vec<([i32; 3], BlockId)>,
    pub chain_tnt: Vec<[i32; 3]>,
}

fn is_blast_immune(id: BlockId) -> bool {
    matches!(
        id,
        BlockId::BEDROCK
            | BlockId::OBSIDIAN
            | BlockId::END_PORTAL
            | BlockId::END_PORTAL_FRAME
            | BlockId::END_PORTAL_FRAME_LIT
            | BlockId::NETHER_PORTAL
            | BlockId::MOB_SPAWNER
    )
}

/// Detona una explosión esférica respetando resistencia a explosión y cadenas de TNT.
pub fn detonate_explosion(
    world: &mut VoxelWorldData,
    center: [f32; 3],
    radius: f32,
) -> ExplosionResult {
    let mut res = ExplosionResult::default();
    let r = radius.ceil() as i32;
    let cx = center[0].floor() as i32;
    let cy = center[1].floor() as i32;
    let cz = center[2].floor() as i32;

    for dy in -r..=r {
        for dz in -r..=r {
            for dx in -r..=r {
                let x = cx + dx;
                let y = cy + dy;
                let z = cz + dz;
                if y <= crate::MIN_Y || y >= crate::MAX_Y {
                    continue;
                }
                let dist = ((dx as f32).powi(2) + (dy as f32).powi(2) + (dz as f32).powi(2)).sqrt();
                if dist > radius {
                    continue;
                }
                let b = world.get_block(x, y, z);
                if b.is_air() || b.def().is_fluid || is_blast_immune(b) {
                    continue;
                }
                // Bloques muy duros (piedra/ladrillos) sobreviven en el borde exterior.
                if b.def().hardness >= 1.5 && dist > radius * 0.72 {
                    continue;
                }
                replace_block_and_light(world, [x, y, z], BlockId::AIR);
                if b == BlockId::TNT {
                    res.chain_tnt.push([x, y, z]);
                } else {
                    res.broken_blocks.push(([x, y, z], b));
                }
            }
        }
    }
    res
}
