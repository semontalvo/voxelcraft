//! Sistemas RPG de VoxelCraft v2.0.0: durabilidad, armaduras, encantamientos, yunque,
//! efectos de poción, experiencia y logros. Totalmente independiente de la GPU.

use serde::{Deserialize, Serialize};

use crate::block::{ToolKind, ToolTier};
use crate::inventory::{Inventory, ItemId, ItemStack};

// ---------------------------------------------------------------------------
// Encantamientos
// ---------------------------------------------------------------------------

/// Niveles de encantamiento de una pila (Copy + Eq para mantener `ItemStack: Copy`).
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct ItemEnchantments {
    #[serde(default)]
    pub efficiency: u8,
    #[serde(default)]
    pub unbreaking: u8,
    #[serde(default)]
    pub sharpness: u8,
    #[serde(default)]
    pub protection: u8,
    #[serde(default)]
    pub fortune: u8,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum EnchantKind {
    Efficiency,
    Unbreaking,
    Sharpness,
    Protection,
    Fortune,
}

impl EnchantKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Efficiency => "Eficiencia",
            Self::Unbreaking => "Irrompibilidad",
            Self::Sharpness => "Filo",
            Self::Protection => "Protección",
            Self::Fortune => "Fortuna",
        }
    }
}

impl ItemEnchantments {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn level(&self, kind: EnchantKind) -> u8 {
        match kind {
            EnchantKind::Efficiency => self.efficiency,
            EnchantKind::Unbreaking => self.unbreaking,
            EnchantKind::Sharpness => self.sharpness,
            EnchantKind::Protection => self.protection,
            EnchantKind::Fortune => self.fortune,
        }
    }

    pub fn set(&mut self, kind: EnchantKind, level: u8) {
        let level = level.min(5);
        match kind {
            EnchantKind::Efficiency => self.efficiency = level,
            EnchantKind::Unbreaking => self.unbreaking = level,
            EnchantKind::Sharpness => self.sharpness = level,
            EnchantKind::Protection => self.protection = level,
            EnchantKind::Fortune => self.fortune = level,
        }
    }

    pub fn total_levels(&self) -> u32 {
        (self.efficiency + self.unbreaking + self.sharpness + self.protection + self.fortune) as u32
    }

    /// Líneas de texto (`"Eficiencia III"`) para mostrar en el tooltip.
    pub fn lines(&self) -> Vec<String> {
        const ALL: [EnchantKind; 5] = [
            EnchantKind::Efficiency,
            EnchantKind::Unbreaking,
            EnchantKind::Sharpness,
            EnchantKind::Protection,
            EnchantKind::Fortune,
        ];
        ALL.iter()
            .filter(|k| self.level(**k) > 0)
            .map(|k| format!("{} {}", k.name(), roman(self.level(*k))))
            .collect()
    }
}

pub fn roman(n: u8) -> &'static str {
    match n {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        _ => "V",
    }
}

/// Encantamientos aplicables a un ítem.
pub fn applicable_enchants(item: ItemId) -> Vec<EnchantKind> {
    let Some((kind, _, _)) = item.def().tool else {
        return Vec::new();
    };
    match kind {
        ToolKind::Pickaxe => vec![EnchantKind::Efficiency, EnchantKind::Unbreaking, EnchantKind::Fortune],
        ToolKind::Axe | ToolKind::Shovel | ToolKind::Hoe => vec![EnchantKind::Efficiency, EnchantKind::Unbreaking],
        ToolKind::Sword => vec![EnchantKind::Sharpness, EnchantKind::Unbreaking],
        ToolKind::Armor => vec![EnchantKind::Protection, EnchantKind::Unbreaking],
        ToolKind::Shears => vec![EnchantKind::Efficiency, EnchantKind::Unbreaking],
        ToolKind::Shield => vec![EnchantKind::Unbreaking],
        ToolKind::None => Vec::new(),
    }
}

/// Oferta de la mesa de encantamientos.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct EnchantOffer {
    /// Niveles de experiencia que cuesta (1, 2 o 3).
    pub level_cost: u32,
    pub kind: EnchantKind,
    pub level: u8,
}

#[inline]
fn mix(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

/// Genera las 3 ofertas (la oferta `i` necesita `5·i` estanterías cercanas).
pub fn generate_enchant_offers(seed: u64, item: ItemId, bookshelves: u8) -> [Option<EnchantOffer>; 3] {
    let kinds = applicable_enchants(item);
    let mut out = [None, None, None];
    if kinds.is_empty() {
        return out;
    }
    for (i, slot) in out.iter_mut().enumerate() {
        if bookshelves < (i as u8) * 5 {
            continue;
        }
        let h = mix(seed ^ ((item.0 as u64) << 16) ^ (i as u64 + 1) * 0x9E37_79B9);
        let kind = kinds[(h % kinds.len() as u64) as usize];
        let max_level = if kind == EnchantKind::Fortune || kind == EnchantKind::Sharpness { 3 } else { 4 };
        let level = (1 + i as u8 + ((h >> 8) % 2) as u8).min(max_level);
        *slot = Some(EnchantOffer { level_cost: i as u32 + 1, kind, level });
    }
    out
}

/// Aplica una oferta a la pila (fusionando con el máximo nivel).
pub fn apply_enchant(stack: &mut ItemStack, offer: EnchantOffer) {
    let cur = stack.enchants.level(offer.kind);
    stack.enchants.set(offer.kind, cur.max(offer.level));
}

// ---------------------------------------------------------------------------
// Durabilidad y armadura
// ---------------------------------------------------------------------------

/// Ranura de armadura.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum ArmorSlot {
    Head = 0,
    Chest = 1,
    Legs = 2,
    Feet = 3,
}

impl ArmorSlot {
    pub const ALL: [Self; 4] = [Self::Head, Self::Chest, Self::Legs, Self::Feet];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Head => "Casco",
            Self::Chest => "Peto",
            Self::Legs => "Pantalones",
            Self::Feet => "Botas",
        }
    }
}

/// `(ranura, puntos de defensa)` de una pieza de armadura.
pub fn armor_info(item: ItemId) -> Option<(ArmorSlot, u8)> {
    let (kind, tier, _) = item.def().tool?;
    if kind != ToolKind::Armor {
        return None;
    }
    let slot = match item.0 {
        175 | 179 | 183 => ArmorSlot::Head,
        176 | 180 | 184 => ArmorSlot::Chest,
        177 | 181 | 185 => ArmorSlot::Legs,
        _ => ArmorSlot::Feet,
    };
    let table: [u8; 4] = match tier {
        ToolTier::Wood | ToolTier::Hand => [1, 3, 2, 1], // cuero
        ToolTier::Stone | ToolTier::Iron => [2, 6, 5, 2],
        ToolTier::Diamond => [3, 8, 6, 3],
    };
    Some((slot, table[slot as usize]))
}

/// Daño de durabilidad aplicado a una ranura. Respeta Irrompibilidad. Devuelve `true` si se rompió.
pub fn damage_stack(slot: &mut Option<ItemStack>, amount: u16, roll: u32) -> bool {
    let Some(stack) = slot.as_mut() else {
        return false;
    };
    let Some(dur) = stack.durability.as_mut() else {
        return false;
    };
    let unb = stack.enchants.unbreaking as u32;
    if unb > 0 && roll % (unb + 1) != 0 {
        return false;
    }
    if *dur <= amount {
        *slot = None;
        return true;
    }
    *dur -= amount;
    false
}

/// Fracción de daño que bloquea una armadura: 4 % por punto (máx. 80 %) + 4 % por nivel de Protección.
pub fn damage_multiplier(armor_points: u32, protection_levels: u32) -> f32 {
    let frac = (armor_points.min(20) as f32 * 0.04 + protection_levels.min(16) as f32 * 0.04).min(0.8);
    1.0 - frac
}

impl Inventory {
    /// Puntos totales de armadura equipada.
    pub fn total_armor_points(&self) -> u32 {
        self.armor
            .iter()
            .flatten()
            .filter_map(|s| armor_info(s.item).map(|(_, p)| p as u32))
            .sum()
    }

    pub fn total_protection_levels(&self) -> u32 {
        self.armor.iter().flatten().map(|s| s.enchants.protection as u32).sum()
    }

    /// Reduce el daño recibido según armadura y desgasta cada pieza. Devuelve el daño final.
    pub fn absorb_damage(&mut self, raw: f32, roll: u32) -> f32 {
        let mult = damage_multiplier(self.total_armor_points(), self.total_protection_levels());
        for (i, slot) in self.armor.iter_mut().enumerate() {
            damage_stack(slot, (raw / 4.0).ceil().max(1.0) as u16, roll.wrapping_add(i as u32 * 7));
        }
        raw * mult
    }

    /// Equipa una pieza de armadura desde `slot_idx` si es válida; devuelve `true` si se equipó.
    pub fn equip_from_slot(&mut self, slot_idx: usize) -> bool {
        let Some(Some(stack)) = self.slots.get(slot_idx).copied() else {
            return false;
        };
        let Some((aslot, _)) = armor_info(stack.item) else {
            return false;
        };
        let prev = self.armor[aslot as usize].take();
        self.armor[aslot as usize] = Some(stack);
        self.slots[slot_idx] = prev;
        true
    }
}

// ---------------------------------------------------------------------------
// Yunque
// ---------------------------------------------------------------------------

fn repair_material(item: ItemId) -> Option<ItemId> {
    let (kind, tier, _) = item.def().tool?;
    if matches!(kind, ToolKind::Shield) {
        return Some(ItemId::OAK_PLANKS);
    }
    if matches!(kind, ToolKind::Shears) {
        return Some(ItemId::IRON_INGOT);
    }
    let armor_leather = kind == ToolKind::Armor && tier == ToolTier::Wood;
    if armor_leather {
        return Some(ItemId::LEATHER);
    }
    Some(match tier {
        ToolTier::Wood | ToolTier::Hand => ItemId::OAK_PLANKS,
        ToolTier::Stone => ItemId::COBBLESTONE,
        ToolTier::Iron => ItemId::IRON_INGOT,
        ToolTier::Diamond => ItemId::DIAMOND,
    })
}

/// Combina `a` (objetivo) con `b` (sacrificio o material). Devuelve `(resultado, coste en niveles)`.
pub fn apply_anvil_action(a: &ItemStack, b: &ItemStack) -> Option<(ItemStack, u32)> {
    let max = a.item.def().tool.map(|t| t.2)?;
    let mut out = *a;
    let mut cost = 1u32;
    if b.item == a.item {
        // Fusión de dos ítems iguales: suma durabilidad (+12 %) y encantamientos.
        let cur = a.durability.unwrap_or(max) as u32 + b.durability.unwrap_or(max) as u32 + max as u32 * 12 / 100;
        out.durability = Some(cur.min(max as u32) as u16);
        for k in [EnchantKind::Efficiency, EnchantKind::Unbreaking, EnchantKind::Sharpness, EnchantKind::Protection, EnchantKind::Fortune] {
            let la = a.enchants.level(k);
            let lb = b.enchants.level(k);
            let merged = if la == lb && la > 0 { la + 1 } else { la.max(lb) };
            out.enchants.set(k, merged.min(5));
            if lb > 0 {
                cost += lb as u32;
            }
        }
    } else if Some(b.item) == repair_material(a.item) {
        let cur = a.durability.unwrap_or(max);
        if cur >= max {
            return None;
        }
        let per_unit = (max as u32 / 4).max(1);
        let units = b.count.max(1) as u32;
        let need = (max - cur) as u32;
        let used = need.div_ceil(per_unit).min(units);
        out.durability = Some((cur as u32 + used * per_unit).min(max as u32) as u16);
        cost += used;
    } else {
        return None;
    }
    cost += a.enchants.total_levels();
    Some((out, cost.min(30)))
}

/// Cuántas unidades de `b` consume `apply_anvil_action` (1 para fusión, material usado para reparar).
pub fn anvil_units_consumed(a: &ItemStack, b: &ItemStack) -> u8 {
    if b.item == a.item {
        return 1;
    }
    let max = a.item.def().tool.map(|t| t.2).unwrap_or(1) as u32;
    let cur = a.durability.unwrap_or(max as u16) as u32;
    let per_unit = (max / 4).max(1);
    (max.saturating_sub(cur)).div_ceil(per_unit).min(b.count as u32).max(1) as u8
}

// ---------------------------------------------------------------------------
// Efectos de estado
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum EffectKind {
    Regeneration,
    Speed,
    Strength,
    FireResistance,
    NightVision,
}

impl EffectKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Regeneration => "Regeneración",
            Self::Speed => "Velocidad",
            Self::Strength => "Fuerza",
            Self::FireResistance => "Resistencia al fuego",
            Self::NightVision => "Visión nocturna",
        }
    }
    pub const fn badge(self) -> &'static str {
        match self {
            Self::Regeneration => "+",
            Self::Speed => ">>",
            Self::Strength => "!",
            Self::FireResistance => "F",
            Self::NightVision => "O",
        }
    }
    pub const fn color(self) -> [u8; 3] {
        match self {
            Self::Regeneration => [240, 100, 190],
            Self::Speed => [110, 200, 240],
            Self::Strength => [200, 60, 50],
            Self::FireResistance => [250, 150, 40],
            Self::NightVision => [90, 90, 220],
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ActiveEffect {
    pub kind: EffectKind,
    pub remaining: f32,
    pub amplifier: u8,
}

/// Resultado de beber una poción: `Instant(hp)` o un efecto temporal.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum PotionResult {
    InstantHeal(f32),
    Effect(EffectKind, f32, u8),
}

pub fn potion_effect(item: ItemId) -> Option<PotionResult> {
    Some(match item {
        ItemId::POTION_HEALING => PotionResult::InstantHeal(8.0),
        ItemId::POTION_REGEN => PotionResult::Effect(EffectKind::Regeneration, 45.0, 0),
        ItemId::POTION_SPEED => PotionResult::Effect(EffectKind::Speed, 180.0, 0),
        ItemId::POTION_STRENGTH => PotionResult::Effect(EffectKind::Strength, 180.0, 0),
        ItemId::POTION_FIRE_RES => PotionResult::Effect(EffectKind::FireResistance, 180.0, 0),
        ItemId::POTION_NIGHT => PotionResult::Effect(EffectKind::NightVision, 180.0, 0),
        _ => return None,
    })
}

pub fn add_effect(effects: &mut Vec<ActiveEffect>, kind: EffectKind, secs: f32, amp: u8) {
    if let Some(e) = effects.iter_mut().find(|e| e.kind == kind) {
        e.remaining = e.remaining.max(secs);
        e.amplifier = e.amplifier.max(amp);
    } else {
        effects.push(ActiveEffect { kind, remaining: secs, amplifier: amp });
    }
}

/// Avanza los efectos; devuelve los puntos de vida regenerados en `dt`.
pub fn tick_effects(effects: &mut Vec<ActiveEffect>, dt: f32) -> f32 {
    let mut heal = 0.0;
    for e in effects.iter_mut() {
        e.remaining -= dt;
        if e.kind == EffectKind::Regeneration {
            heal += dt * 0.4 * (e.amplifier as f32 + 1.0);
        }
    }
    effects.retain(|e| e.remaining > 0.0);
    heal
}

pub fn has_effect(effects: &[ActiveEffect], kind: EffectKind) -> bool {
    effects.iter().any(|e| e.kind == kind)
}

pub fn speed_multiplier(effects: &[ActiveEffect]) -> f32 {
    effects
        .iter()
        .find(|e| e.kind == EffectKind::Speed)
        .map(|e| 1.0 + 0.2 * (e.amplifier as f32 + 1.0))
        .unwrap_or(1.0)
}

pub fn strength_bonus(effects: &[ActiveEffect]) -> f32 {
    effects
        .iter()
        .find(|e| e.kind == EffectKind::Strength)
        .map(|e| 3.0 * (e.amplifier as f32 + 1.0))
        .unwrap_or(0.0)
}

// ---------------------------------------------------------------------------
// Experiencia
// ---------------------------------------------------------------------------

/// Puntos de experiencia necesarios para pasar del nivel `level` al siguiente.
pub fn xp_to_next_level(level: u32) -> u32 {
    match level {
        0..=15 => 2 * level + 7,
        16..=30 => 5 * level - 38,
        _ => 9 * level - 158,
    }
}

/// Suma experiencia, devolviendo `(nivel, puntos)` actualizados.
pub fn add_xp(mut level: u32, mut points: u32, amount: u32) -> (u32, u32) {
    points += amount;
    while points >= xp_to_next_level(level) {
        points -= xp_to_next_level(level);
        level += 1;
    }
    (level, points)
}

// ---------------------------------------------------------------------------
// Logros
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
#[repr(u8)]
pub enum AdvancementId {
    FirstSteps = 0,
    StoneAge,
    Hardware,
    Diamonds,
    Enchanter,
    Farmer,
    Tamer,
    MonsterHunter,
    Trader,
    DungeonDelver,
    Engineer,
    Alchemist,
    Nether,
    TheEnd,
}

impl AdvancementId {
    pub const ALL: [Self; 14] = [
        Self::FirstSteps,
        Self::StoneAge,
        Self::Hardware,
        Self::Diamonds,
        Self::Enchanter,
        Self::Farmer,
        Self::Tamer,
        Self::MonsterHunter,
        Self::Trader,
        Self::DungeonDelver,
        Self::Engineer,
        Self::Alchemist,
        Self::Nether,
        Self::TheEnd,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::FirstSteps => "Primeros pasos",
            Self::StoneAge => "Edad de piedra",
            Self::Hardware => "Adquisición de hardware",
            Self::Diamonds => "¡Diamantes!",
            Self::Enchanter => "Encantador",
            Self::Farmer => "Granjero",
            Self::Tamer => "Mejor amigo",
            Self::MonsterHunter => "Cazador de monstruos",
            Self::Trader => "Buen trato",
            Self::DungeonDelver => "Explorador de mazmorras",
            Self::Engineer => "Ingeniero",
            Self::Alchemist => "Alquimista",
            Self::Nether => "Descenso al Infierno",
            Self::TheEnd => "El fin... ¿o no?",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::FirstSteps => "Recoge madera de un árbol.",
            Self::StoneAge => "Consigue adoquín con un pico.",
            Self::Hardware => "Funde un lingote de hierro en el horno.",
            Self::Diamonds => "Consigue un diamante.",
            Self::Enchanter => "Encanta un objeto en la mesa de encantamientos.",
            Self::Farmer => "Cosecha trigo o zanahorias maduras.",
            Self::Tamer => "Doma un lobo con huesos.",
            Self::MonsterHunter => "Derrota a una criatura hostil.",
            Self::Trader => "Comercia con un aldeano.",
            Self::DungeonDelver => "Abre el cofre de una mazmorra.",
            Self::Engineer => "Activa una lámpara de redstone o un pistón.",
            Self::Alchemist => "Bebe una poción.",
            Self::Nether => "Entra en el Infierno.",
            Self::TheEnd => "Derrota al Dragón del Vacío.",
        }
    }

    pub fn from_index(i: u8) -> Option<Self> {
        Self::ALL.get(i as usize).copied()
    }
}

/// Desbloquea un logro; `true` si es nuevo.
pub fn unlock_advancement(list: &mut Vec<u8>, id: AdvancementId) -> bool {
    let v = id as u8;
    if list.contains(&v) {
        false
    } else {
        list.push(v);
        true
    }
}
