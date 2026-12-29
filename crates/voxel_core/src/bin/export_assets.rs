//! Exportador rápido de assets procedurales `32×32` (atlas de bloques, hoja de ítems/UI,
//! hoja de pieles de personaje/mobs, plantilla `texture_packs/template` e ícono `.ico`).

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use voxel_core::atlas::{
    TILE_NAMES, export_atlas_png, export_template_pack, load_atlas_with_pack, write_ico_file,
};
use voxel_core::item_atlas::build_item_ui_atlas;
use voxel_core::mob_skins::build_skins_contact_sheet;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let mut atlas_out: Option<PathBuf> = None;
    let mut item_atlas_out: Option<PathBuf> = None;
    let mut skins_out: Option<PathBuf> = None;
    let mut template_out: Option<PathBuf> = None;
    let mut ico_out: Option<PathBuf> = None;
    let mut addon_out: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        let next = args.next();
        match arg.as_str() {
            "--export-atlas" => atlas_out = next.map(PathBuf::from),
            "--export-item-atlas" => item_atlas_out = next.map(PathBuf::from),
            "--export-skins-sheet" => skins_out = next.map(PathBuf::from),
            "--export-template-pack" => template_out = next.map(PathBuf::from),
            "--export-ico" => ico_out = next.map(PathBuf::from),
            "--export-example-addon" => addon_out = next.map(PathBuf::from),
            "--help" | "-h" => {
                println!(
                    "Uso: export_assets [--export-atlas <png>] [--export-item-atlas <png>] [--export-skins-sheet <png>] [--export-template-pack <dir>] [--export-ico <ico>] [--export-example-addon <dir>]"
                );
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("Error: argumento desconocido '{other}'");
                return ExitCode::FAILURE;
            }
        }
    }

    let atlas = load_atlas_with_pack(None);

    if let Some(path) = atlas_out {
        if let Err(err) = export_atlas_png(&atlas, &path) {
            eprintln!("Error exportando atlas: {err}");
            return ExitCode::FAILURE;
        }
        println!(
            "Atlas de bloques exportado: {} ({}×{})",
            path.display(),
            atlas.width,
            atlas.height
        );
    }

    if let Some(path) = item_atlas_out {
        let items = build_item_ui_atlas(&atlas);
        if let Err(err) = export_atlas_png(&items, &path) {
            eprintln!("Error exportando hoja de ítems: {err}");
            return ExitCode::FAILURE;
        }
        println!(
            "Hoja de ítems/UI exportada: {} ({}×{})",
            path.display(),
            items.width,
            items.height
        );
    }

    if let Some(path) = skins_out {
        let skins = build_skins_contact_sheet();
        if let Err(err) = export_atlas_png(&skins, &path) {
            eprintln!("Error exportando pieles: {err}");
            return ExitCode::FAILURE;
        }
        println!(
            "Hoja de pieles exportada: {} ({}×{})",
            path.display(),
            skins.width,
            skins.height
        );
    }

    if let Some(dir) = template_out {
        if let Err(err) = export_template_pack(&atlas, &dir) {
            eprintln!("Error exportando plantilla: {err}");
            return ExitCode::FAILURE;
        }
        println!(
            "Plantilla 32×32 exportada: {} ({} tiles)",
            dir.join("blocks").display(),
            TILE_NAMES.len()
        );
    }

    if let Some(path) = ico_out {
        if let Err(err) = write_ico_file(&path) {
            eprintln!("Error exportando icono .ico: {err}");
            return ExitCode::FAILURE;
        }
        println!("Ícono exportado: {}", path.display());
    }

    if let Some(dir) = addon_out {
        match voxel_core::addons::write_example_addon(&dir) {
            Ok(p) => println!("Add-On de ejemplo exportado: {}", p.display()),
            Err(err) => {
                eprintln!("Error exportando add-on de ejemplo: {err}");
                return ExitCode::FAILURE;
            }
        }
    }

    ExitCode::SUCCESS
}
