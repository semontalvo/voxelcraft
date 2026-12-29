//! Analizador de comandos de consola (`/help`, `/gamemode`, `/tp`, `/time`, `/weather`,
//! `/give`, `/locate`, `/summon`, `/xp`, `/effect`, `/lan`, `/seed`, `/clear`).

use serde::{Deserialize, Serialize};

use crate::block::BLOCK_COUNT;
use crate::entities::MobKind;
use crate::inventory::ItemId;
use crate::rpg::EffectKind;

/// Clima dinámico del Overworld.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum WeatherKind {
    #[default]
    Clear,
    Rain,
    Thunder,
}

impl WeatherKind {
    pub const fn name_es(self) -> &'static str {
        match self {
            Self::Clear => "despejado",
            Self::Rain => "lluvia",
            Self::Thunder => "tormenta",
        }
    }
}

/// Objetivo de `/locate`.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum LocateTarget {
    Village,
    Dungeon,
    Stronghold,
}

/// Acción de `/effect`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum EffectCommand {
    Clear,
    Apply { kind: EffectKind, seconds: f32 },
}

/// Acción de `/lan`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LanCommand {
    Host(u16),
    Join { host: String, port: u16 },
    Off,
    Status,
}

/// Comando reconocido listo para ser ejecutado por `voxel_game`.
#[derive(Clone, Debug, PartialEq)]
pub enum ParsedCommand {
    Help,
    Gamemode { creative: bool },
    Teleport { x: f32, y: f32, z: f32 },
    TimeSet(u64),
    Weather(WeatherKind),
    Give { item: ItemId, count: u8 },
    Locate(LocateTarget),
    Summon(MobKind),
    Xp { add_levels: bool, amount: u32 },
    Effect(EffectCommand),
    Lan(LanCommand),
    Seed,
    ClearInventory,
}

/// Busca un ítem por clave en inglés/español o número de ID.
pub fn item_by_name(query: &str) -> Option<ItemId> {
    let q = query.trim().to_ascii_lowercase().replace('-', "_");
    if let Ok(id) = q.parse::<u16>() {
        if id > 0 {
            return Some(ItemId(id));
        }
    }
    let id = match q.as_str() {
        "stick" | "palo" => ItemId::STICK,
        "coal" | "carbon" => ItemId::COAL,
        "iron" | "iron_ingot" | "hierro" => ItemId::IRON_INGOT,
        "gold" | "gold_ingot" | "oro" => ItemId::GOLD_INGOT,
        "diamond" | "diamante" => ItemId::DIAMOND,
        "emerald" | "esmeralda" => ItemId::EMERALD,
        "redstone" => ItemId::REDSTONE,
        "apple" | "manzana" => ItemId::APPLE,
        "golden_apple" | "manzana_dorada" => ItemId::GOLDEN_APPLE,
        "bread" | "pan" => ItemId::BREAD,
        "carrot" | "zanahoria" => ItemId::CARROT,
        "golden_carrot" | "zanahoria_dorada" => ItemId::GOLDEN_CARROT,
        "wheat" | "trigo" => ItemId::WHEAT,
        "seeds" | "wheat_seeds" | "semillas" => ItemId::WHEAT_SEEDS,
        "bone" | "hueso" => ItemId::BONE,
        "bone_meal" | "polvo_hueso" => ItemId::BONE_MEAL,
        "book" | "libro" => ItemId::BOOK,
        "gunpowder" | "polvora" => ItemId::GUNPOWDER,
        "string" | "hilo" => ItemId::STRING,
        "leather" | "cuero" => ItemId::LEATHER,
        "arrow" | "flecha" => ItemId::ARROW,
        "bow" | "arco" => ItemId::BOW,
        "shield" | "escudo" => ItemId::SHIELD,
        "shears" | "tijeras" => ItemId::SHEARS,
        "compass" | "brujula" => ItemId::COMPASS,
        "bucket" | "cubo" => ItemId::BUCKET,
        "water_bucket" | "cubo_agua" => ItemId::WATER_BUCKET,
        "lava_bucket" | "cubo_lava" => ItemId::LAVA_BUCKET,
        "flint_and_steel" | "mechero" => ItemId::FLINT_AND_STEEL,
        "void_eye" | "ojo_vacio" => ItemId::VOID_EYE,
        "void_pearl" | "perla_vacio" => ItemId::VOID_PEARL,
        "blaze_rod" | "vara_ignea" => ItemId::BLAZE_ROD,
        "blaze_powder" | "polvo_igneo" => ItemId::BLAZE_POWDER,
        "glass_bottle" | "botella" => ItemId::GLASS_BOTTLE,
        "potion_healing" | "curacion" => ItemId::POTION_HEALING,
        "potion_regen" | "regeneracion" => ItemId::POTION_REGEN,
        "potion_speed" | "velocidad" => ItemId::POTION_SPEED,
        "potion_strength" | "fuerza" => ItemId::POTION_STRENGTH,
        "potion_fire_res" | "fuego" => ItemId::POTION_FIRE_RES,
        "potion_night" | "vision_nocturna" => ItemId::POTION_NIGHT,
        "diamond_sword" | "espada_diamante" => ItemId::DIAMOND_SWORD,
        "diamond_pickaxe" | "pico_diamante" => ItemId::DIAMOND_PICKAXE,
        "diamond_axe" | "hacha_diamante" => ItemId::DIAMOND_AXE,
        "diamond_shovel" | "pala_diamante" => ItemId::DIAMOND_SHOVEL,
        "diamond_hoe" | "azada_diamante" => ItemId::DIAMOND_HOE,
        "iron_sword" | "espada_hierro" => ItemId::IRON_SWORD,
        "iron_pickaxe" | "pico_hierro" => ItemId::IRON_PICKAXE,
        "diamond_helmet" => ItemId::DIAMOND_HELMET,
        "diamond_chestplate" => ItemId::DIAMOND_CHESTPLATE,
        "diamond_leggings" => ItemId::DIAMOND_LEGGINGS,
        "diamond_boots" => ItemId::DIAMOND_BOOTS,
        "iron_helmet" => ItemId::IRON_HELMET,
        "iron_chestplate" => ItemId::IRON_CHESTPLATE,
        "iron_leggings" => ItemId::IRON_LEGGINGS,
        "iron_boots" => ItemId::IRON_BOOTS,
        "leather_helmet" => ItemId::LEATHER_HELMET,
        "leather_chestplate" => ItemId::LEATHER_CHESTPLATE,
        "leather_leggings" => ItemId::LEATHER_LEGGINGS,
        "leather_boots" => ItemId::LEATHER_BOOTS,
        _ => {
            // Buscar en nombres de bloques registrados (`chest`, `tnt`, `obsidian`, ...).
            for id in 1..BLOCK_COUNT {
                let def = crate::block::BlockId(id as u16).def();
                if def.key == q {
                    return Some(ItemId(id as u16));
                }
            }
            return None;
        }
    };
    Some(id)
}

/// Busca una especie de mob por nombre (español o inglés).
pub fn mob_by_name(query: &str) -> Option<MobKind> {
    match query.trim().to_ascii_lowercase().as_str() {
        "pig" | "cerdo" => Some(MobKind::Pig),
        "cow" | "vaca" => Some(MobKind::Cow),
        "sheep" | "oveja" => Some(MobKind::Sheep),
        "wolf" | "lobo" => Some(MobKind::Wolf),
        "villager" | "aldeano" => Some(MobKind::Villager),
        "zombie" | "zombi" => Some(MobKind::Zombie),
        "creeper" => Some(MobKind::Creeper),
        "skeleton" | "esqueleto" => Some(MobKind::Skeleton),
        "spider" | "arana" | "araña" => Some(MobKind::Spider),
        "slime" => Some(MobKind::Slime),
        "void_stalker" | "stalker" | "acechador" => Some(MobKind::VoidStalker),
        "blaze" | "blaze_spirit" | "igneo" => Some(MobKind::BlazeSpirit),
        _ => None,
    }
}

/// Texto breve de ayuda en español para `/help`.
pub const HELP_TEXT: &str = "Comandos: /gamemode <0|1>, /tp <x> <y> <z>, /time set <day|night|noon|n>, /weather <clear|rain|thunder>, /give <item> [n], /locate <aldea|mazmorra|santuario>, /summon <mob>, /xp <add|level> <n>, /effect <regen|speed|strength|fire_res|night|clear> [s], /lan <host [puerto]|join <ip[:puerto]>|off|status>, /seed, /clear";

/// Analiza una línea de comando que comienza con `/`.
pub fn parse_command(input: &str) -> Result<ParsedCommand, String> {
    let trimmed = input.trim();
    let without_slash = trimmed.strip_prefix('/').unwrap_or(trimmed);
    let parts: Vec<&str> = without_slash.split_whitespace().collect();
    if parts.is_empty() {
        return Err("Comando vacío. Usa /help.".into());
    }
    let cmd = parts[0].to_ascii_lowercase();
    match cmd.as_str() {
        "help" | "ayuda" => Ok(ParsedCommand::Help),
        "seed" | "semilla" => Ok(ParsedCommand::Seed),
        "clear" | "limpiar" => Ok(ParsedCommand::ClearInventory),
        "gamemode" | "gm" => {
            let arg = parts.get(1).ok_or("Uso: /gamemode <0|1|supervivencia|creativo>")?;
            match arg.to_ascii_lowercase().as_str() {
                "0" | "s" | "survival" | "supervivencia" => Ok(ParsedCommand::Gamemode { creative: false }),
                "1" | "c" | "creative" | "creativo" => Ok(ParsedCommand::Gamemode { creative: true }),
                _ => Err("Modo desconocido. Usa 0/supervivencia o 1/creativo.".into()),
            }
        }
        "tp" => {
            if parts.len() < 4 {
                return Err("Uso: /tp <x> <y> <z>".into());
            }
            let x = parts[1].parse::<f32>().map_err(|_| "Coordenada X inválida")?;
            let y = parts[2].parse::<f32>().map_err(|_| "Coordenada Y inválida")?;
            let z = parts[3].parse::<f32>().map_err(|_| "Coordenada Z inválida")?;
            Ok(ParsedCommand::Teleport { x, y, z })
        }
        "time" | "hora" => {
            let val = if parts.len() >= 3 && parts[1].eq_ignore_ascii_case("set") {
                parts[2]
            } else {
                parts.get(1).copied().ok_or("Uso: /time set <day|night|noon|0..24000>")?
            };
            let ticks = match val.to_ascii_lowercase().as_str() {
                "day" | "dia" | "día" => 1000,
                "noon" | "mediodia" | "mediodía" => 6000,
                "sunset" | "atardecer" => 12000,
                "night" | "noche" => 14000,
                "midnight" | "medianoche" => 18000,
                other => other.parse::<u64>().map_err(|_| "Hora inválida (day|night|noon|0..24000)")?,
            };
            Ok(ParsedCommand::TimeSet(ticks))
        }
        "weather" | "clima" => {
            let w = parts.get(1).ok_or("Uso: /weather <clear|rain|thunder>")?;
            match w.to_ascii_lowercase().as_str() {
                "clear" | "despejado" | "sol" => Ok(ParsedCommand::Weather(WeatherKind::Clear)),
                "rain" | "lluvia" => Ok(ParsedCommand::Weather(WeatherKind::Rain)),
                "thunder" | "tormenta" => Ok(ParsedCommand::Weather(WeatherKind::Thunder)),
                _ => Err("Clima inválido. Usa clear, rain o thunder.".into()),
            }
        }
        "give" | "dar" => {
            let name = parts.get(1).ok_or("Uso: /give <item> [cantidad]")?;
            let item = item_by_name(name).ok_or_else(|| format!("Ítem desconocido: '{name}'"))?;
            let count = parts
                .get(2)
                .map(|s| s.parse::<u8>().map_err(|_| "Cantidad inválida (1..64)"))
                .transpose()?
                .unwrap_or(1)
                .clamp(1, item.def().max_stack.max(1));
            Ok(ParsedCommand::Give { item, count })
        }
        "locate" | "ubicar" => {
            let t = parts.get(1).ok_or("Uso: /locate <aldea|mazmorra|santuario>")?;
            match t.to_ascii_lowercase().as_str() {
                "village" | "aldea" => Ok(ParsedCommand::Locate(LocateTarget::Village)),
                "dungeon" | "mazmorra" => Ok(ParsedCommand::Locate(LocateTarget::Dungeon)),
                "stronghold" | "santuario" => Ok(ParsedCommand::Locate(LocateTarget::Stronghold)),
                _ => Err("Estructura inválida. Usa aldea, mazmorra o santuario.".into()),
            }
        }
        "summon" | "invocar" => {
            let name = parts.get(1).ok_or("Uso: /summon <mob>")?;
            let mob = mob_by_name(name).ok_or_else(|| format!("Criatura desconocida: '{name}'"))?;
            Ok(ParsedCommand::Summon(mob))
        }
        "xp" => {
            if parts.len() < 3 {
                return Err("Uso: /xp <add|level> <cantidad>".into());
            }
            let add_levels = match parts[1].to_ascii_lowercase().as_str() {
                "add" => false,
                "level" | "nivel" => true,
                _ => return Err("Usa /xp add <n> o /xp level <n>.".into()),
            };
            let amount = parts[2].parse::<u32>().map_err(|_| "Cantidad de XP inválida")?;
            Ok(ParsedCommand::Xp { add_levels, amount })
        }
        "effect" | "efecto" => {
            let name = parts.get(1).ok_or("Uso: /effect <regen|speed|strength|fire_res|night|clear> [segs]")?;
            let low = name.to_ascii_lowercase();
            if low == "clear" || low == "limpiar" {
                return Ok(ParsedCommand::Effect(EffectCommand::Clear));
            }
            let kind = match low.as_str() {
                "regen" | "regeneration" | "regeneracion" => EffectKind::Regeneration,
                "speed" | "velocidad" => EffectKind::Speed,
                "strength" | "fuerza" => EffectKind::Strength,
                "fire_res" | "fire" | "fuego" => EffectKind::FireResistance,
                "night" | "night_vision" | "vision" => EffectKind::NightVision,
                _ => return Err("Efecto desconocido (regen|speed|strength|fire_res|night|clear).".into()),
            };
            let seconds = parts
                .get(2)
                .map(|s| s.parse::<f32>().map_err(|_| "Duración inválida"))
                .transpose()?
                .unwrap_or(60.0)
                .clamp(1.0, 600.0);
            Ok(ParsedCommand::Effect(EffectCommand::Apply { kind, seconds }))
        }
        "lan" => {
            let sub = parts.get(1).copied().unwrap_or("status").to_ascii_lowercase();
            match sub.as_str() {
                "host" | "abrir" => {
                    let port = parts
                        .get(2)
                        .map(|s| s.parse::<u16>().map_err(|_| "Puerto inválido"))
                        .transpose()?
                        .unwrap_or(crate::net_lan::DEFAULT_LAN_PORT);
                    Ok(ParsedCommand::Lan(LanCommand::Host(port)))
                }
                "join" | "unirse" => {
                    let addr = parts.get(2).ok_or("Uso: /lan join <ip[:puerto]>")?;
                    let (host, port) = if let Some((h, p)) = addr.rsplit_once(':') {
                        let port = p.parse::<u16>().map_err(|_| "Puerto inválido")?;
                        (h.to_string(), port)
                    } else {
                        ((*addr).to_string(), crate::net_lan::DEFAULT_LAN_PORT)
                    };
                    Ok(ParsedCommand::Lan(LanCommand::Join { host, port }))
                }
                "off" | "cerrar" => Ok(ParsedCommand::Lan(LanCommand::Off)),
                "status" | "estado" => Ok(ParsedCommand::Lan(LanCommand::Status)),
                _ => Err("Uso: /lan <host [puerto]|join <ip[:puerto]>|off|status>".into()),
            }
        }
        _ => Err(format!("Comando desconocido: '/{cmd}'. Usa /help.")),
    }
}
