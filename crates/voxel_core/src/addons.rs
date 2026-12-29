//! Sistema de Add-Ons JSON inspirado en Minecraft Bedrock Script/Behavior Packs.
//! Permite añadir recetas personalizadas, mensaje de bienvenida e ítems iniciales sin recompilar.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::commands::item_by_name;
use crate::inventory::{ItemId, Recipe, RecipePattern, install_extra_recipes};

/// Receta definida en JSON dentro de `<data_root>/addons/*.json`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AddonRecipeDef {
    pub name: String,
    pub output: String,
    #[serde(default = "default_one")]
    pub output_count: u8,
    #[serde(default)]
    pub requires_3x3: bool,
    /// Lista de ingredientes `[("cobblestone", 8), ...]` (se trata como receta sin forma).
    pub ingredients: Vec<(String, u8)>,
}

fn default_one() -> u8 {
    1
}

/// Esquema de un paquete Add-On JSON.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AddonPack {
    pub name: String,
    #[serde(default = "default_ver")]
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub welcome_message: Option<String>,
    #[serde(default)]
    pub starter_items: Vec<(String, u8)>,
    #[serde(default)]
    pub recipes: Vec<AddonRecipeDef>,
}

fn default_ver() -> String {
    "1.0.0".into()
}

/// Resumen en memoria de todos los Add-Ons cargados al iniciar el juego.
#[derive(Clone, Debug, Default)]
pub struct AddonRegistry {
    pub packs_loaded: usize,
    pub recipes_added: usize,
    pub welcome_messages: Vec<String>,
    pub starter_items: Vec<(ItemId, u8)>,
    pub pack_names: Vec<String>,
}

fn leak_str(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Convierte un [`AddonRecipeDef`] en [`Recipe`] resolviendo nombres de ítem.
fn compile_recipe(def: &AddonRecipeDef) -> Option<Recipe> {
    let output = item_by_name(&def.output)?;
    let mut flat = Vec::new();
    let mut totals = Vec::new();
    for (iname, qty) in &def.ingredients {
        let item = item_by_name(iname)?;
        let q = (*qty).clamp(1, 9);
        totals.push((item, q));
        for _ in 0..q {
            flat.push(item);
        }
    }
    if flat.is_empty() || flat.len() > 9 {
        return None;
    }
    let flat_leak: &'static [ItemId] = Box::leak(flat.into_boxed_slice());
    let totals_leak: &'static [(ItemId, u8)] = Box::leak(totals.into_boxed_slice());
    let requires_3x3 = def.requires_3x3 || flat_leak.len() > 4;
    Some(Recipe {
        name: leak_str(def.name.clone()),
        output,
        output_count: def.output_count.clamp(1, 64),
        requires_3x3,
        pattern: RecipePattern::Shapeless(flat_leak),
        totals: totals_leak,
    })
}

/// Escribe un Add-On de ejemplo documentado en español (`ejemplo_addon.json`).
pub fn write_example_addon(dir: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = dir.join("ejemplo_addon.json");
    let sample = AddonPack {
        name: "Paquete de Ejemplo VoxelCraft".into(),
        version: "2.0.0".into(),
        author: "VoxelCraft Team".into(),
        description: "Add-On JSON de demostración con recetas extra. Puedes duplicar este archivo para crear los tuyos.".into(),
        welcome_message: Some("Add-On de ejemplo activo (3 recetas bonus)".into()),
        starter_items: vec![("torch".into(), 4)],
        recipes: vec![
            AddonRecipeDef {
                name: "Diamante sintético (Add-On)".into(),
                output: "diamond".into(),
                output_count: 1,
                requires_3x3: true,
                ingredients: vec![("coal".into(), 4), ("iron_ingot".into(), 2)],
            },
            AddonRecipeDef {
                name: "Manzana dorada real (Add-On)".into(),
                output: "golden_apple".into(),
                output_count: 1,
                requires_3x3: false,
                ingredients: vec![("apple".into(), 1), ("gold_ingot".into(), 2)],
            },
            AddonRecipeDef {
                name: "Lote de TNT (Add-On)".into(),
                output: "tnt".into(),
                output_count: 2,
                requires_3x3: false,
                ingredients: vec![("gunpowder".into(), 2), ("sand".into(), 2)],
            },
        ],
    };
    let json = serde_json::to_string_pretty(&sample)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(&path, json)?;
    Ok(path)
}

/// Carga todos los `*.json` dentro de `dir`, y registra recetas extra en `RECIPES` si `register` es true.
pub fn load_addons_from_dir(dir: &Path, register_global: bool) -> AddonRegistry {
    let mut reg = AddonRegistry::default();
    let Ok(entries) = fs::read_dir(dir) else {
        return reg;
    };
    let mut extra_recipes: Vec<Recipe> = Vec::new();
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    paths.sort();

    for path in paths {
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let Ok(pack) = serde_json::from_slice::<AddonPack>(&bytes) else {
            continue;
        };
        reg.packs_loaded += 1;
        reg.pack_names.push(pack.name);
        if let Some(msg) = pack.welcome_message {
            reg.welcome_messages.push(msg);
        }
        for (iname, qty) in pack.starter_items {
            if let Some(it) = item_by_name(&iname) {
                reg.starter_items.push((it, qty.clamp(1, 64)));
            }
        }
        for rdef in &pack.recipes {
            if let Some(r) = compile_recipe(rdef) {
                extra_recipes.push(r);
                reg.recipes_added += 1;
            }
        }
    }

    if register_global && !extra_recipes.is_empty() {
        install_extra_recipes(extra_recipes);
    }
    reg
}
