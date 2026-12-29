//! Estado y lógica de fundición del horno (200 ticks = 10 s por ítem, 20 TPS).

use serde::{Deserialize, Serialize};

use crate::inventory::{ItemId, ItemStack};

/// Duración de fundición estándar de Minecraft (10 segundos a 20 TPS).
pub const SMELT_TICKS: u16 = 200;

/// Resultado de fundir `input` en el horno.
pub const fn smelt_output(input: ItemId) -> Option<ItemId> {
    match input {
        ItemId::RAW_IRON => Some(ItemId::IRON_INGOT),
        ItemId::RAW_GOLD => Some(ItemId::GOLD_INGOT),
        ItemId::SAND => Some(ItemId::GLASS),
        ItemId::COBBLESTONE => Some(ItemId::STONE),
        ItemId::CLAY => Some(ItemId::BRICK),
        ItemId::OAK_LOG | ItemId::BIRCH_LOG | ItemId::SPRUCE_LOG => Some(ItemId::CHARCOAL),
        ItemId::RAW_BEEF => Some(ItemId::COOKED_BEEF),
        ItemId::RAW_PORK => Some(ItemId::COOKED_PORK),
        ItemId::RAW_MUTTON => Some(ItemId::COOKED_MUTTON),
        ItemId::EMERALD_ORE => Some(ItemId::EMERALD),
        ItemId::NETHERRACK => Some(ItemId::BRICK),
        _ => None,
    }
}

/// Duración en ticks (20 TPS) de cada combustible.
pub const fn fuel_burn_ticks(fuel: ItemId) -> Option<u16> {
    match fuel {
        ItemId::COAL | ItemId::CHARCOAL => Some(1600),
        ItemId::OAK_PLANKS
        | ItemId::BIRCH_PLANKS
        | ItemId::OAK_LOG
        | ItemId::BIRCH_LOG
        | ItemId::SPRUCE_LOG
        | ItemId::CHEST
        | ItemId::BOOKSHELF
        | ItemId::LADDER
        | ItemId::OAK_STAIRS => Some(300),
        ItemId::OAK_DOOR_CLOSED | ItemId::SIGN => Some(200),
        ItemId::OAK_SLAB => Some(150),
        ItemId::STICK => Some(100),
        ItemId::LAVA_BUCKET => Some(20_000),
        _ => None,
    }
}

/// Estado persistente de un horno colocado en el mundo.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FurnaceState {
    pub input: Option<ItemStack>,
    pub fuel: Option<ItemStack>,
    pub output: Option<ItemStack>,
    pub burn_ticks_remaining: u16,
    pub burn_ticks_total: u16,
    pub cook_ticks: u16,
}

impl FurnaceState {
    #[inline]
    pub fn is_lit(&self) -> bool {
        self.burn_ticks_remaining > 0
    }

    #[inline]
    pub fn cook_progress(&self) -> f32 {
        (self.cook_ticks as f32 / SMELT_TICKS as f32).clamp(0.0, 1.0)
    }

    #[inline]
    pub fn burn_progress(&self) -> f32 {
        if self.burn_ticks_total == 0 {
            0.0
        } else {
            (self.burn_ticks_remaining as f32 / self.burn_ticks_total as f32).clamp(0.0, 1.0)
        }
    }

    /// Comprueba si la entrada actual puede fundirse y cabe en el slot de salida.
    pub fn can_smelt(&self) -> bool {
        let Some(input) = self.input else {
            return false;
        };
        let Some(result) = smelt_output(input.item) else {
            return false;
        };
        match self.output {
            None => true,
            Some(out) => out.item == result && out.count < result.def().max_stack,
        }
    }

    /// Avanza 1 tick (20 TPS). Devuelve `true` si cambió el estado encendido/apagado.
    pub fn tick(&mut self) -> bool {
        let was_lit = self.is_lit();

        if self.burn_ticks_remaining > 0 {
            self.burn_ticks_remaining -= 1;
        }

        if self.can_smelt() {
            if self.burn_ticks_remaining == 0
                && let Some(fuel_stack) = self.fuel
                && let Some(burn) = fuel_burn_ticks(fuel_stack.item)
            {
                self.burn_ticks_remaining = burn;
                self.burn_ticks_total = burn;
                if fuel_stack.item == ItemId::LAVA_BUCKET {
                    // Al consumir un cubo de lava, devuelve un cubo vacío.
                    self.fuel = Some(ItemStack::new(ItemId::BUCKET, 1));
                } else if fuel_stack.count <= 1 {
                    self.fuel = None;
                } else if let Some(fs) = &mut self.fuel {
                    fs.count -= 1;
                }
            }

            if self.burn_ticks_remaining > 0 {
                self.cook_ticks += 1;
                if self.cook_ticks >= SMELT_TICKS {
                    self.cook_ticks = 0;
                    self.finish_one_smelt();
                }
            } else {
                self.cook_ticks = self.cook_ticks.saturating_sub(2);
            }
        } else {
            self.cook_ticks = 0;
        }

        was_lit != self.is_lit()
    }

    fn finish_one_smelt(&mut self) {
        let Some(input) = self.input else {
            return;
        };
        let Some(result) = smelt_output(input.item) else {
            return;
        };
        if input.count <= 1 {
            self.input = None;
        } else if let Some(inp) = &mut self.input {
            inp.count -= 1;
        }
        match &mut self.output {
            None => self.output = Some(ItemStack::new(result, 1)),
            Some(out) => out.count += 1,
        }
    }

    /// Devuelve y vacía todas las pilas almacenadas (al romper el horno).
    pub fn drain_all(&mut self) -> Vec<ItemStack> {
        let mut drops = Vec::new();
        if let Some(s) = self.input.take() {
            drops.push(s);
        }
        if let Some(s) = self.fuel.take() {
            drops.push(s);
        }
        if let Some(s) = self.output.take() {
            drops.push(s);
        }
        self.burn_ticks_remaining = 0;
        self.burn_ticks_total = 0;
        self.cook_ticks = 0;
        drops
    }
}
