//! Exportador rápido de assets procedurales (`atlas.png` y plantilla `texture_packs/template`).
//!
//! Compila en ~1 segundo sin depender de Bevy ni de librerías gráficas.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use voxel_core::atlas::{TILE_NAMES, export_atlas_png, export_template_pack, load_atlas_with_pack};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let mut atlas_out: Option<PathBuf> = None;
    let mut template_out: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--export-atlas" => match args.next() {
                Some(path) => atlas_out = Some(PathBuf::from(path)),
                None => {
                    eprintln!("Error: falta ruta después de --export-atlas");
                    return ExitCode::FAILURE;
                }
            },
            "--export-template-pack" => match args.next() {
                Some(dir) => template_out = Some(PathBuf::from(dir)),
                None => {
                    eprintln!("Error: falta directorio después de --export-template-pack");
                    return ExitCode::FAILURE;
                }
            },
            "--help" | "-h" => {
                println!(
                    "Uso: export_assets [--export-atlas <archivo.png>] [--export-template-pack <dir>]"
                );
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("Error: argumento desconocido '{other}'");
                return ExitCode::FAILURE;
            }
        }
    }

    if atlas_out.is_none() && template_out.is_none() {
        eprintln!(
            "Error: indica al menos --export-atlas <archivo.png> o --export-template-pack <dir>"
        );
        return ExitCode::FAILURE;
    }

    let atlas = load_atlas_with_pack(None);

    if let Some(path) = atlas_out {
        if let Err(err) = export_atlas_png(&atlas, &path) {
            eprintln!("Error exportando atlas a {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
        println!(
            "Atlas exportado: {} ({}×{})",
            path.display(),
            atlas.width,
            atlas.height
        );
    }

    if let Some(dir) = template_out {
        if let Err(err) = export_template_pack(&atlas, &dir) {
            eprintln!(
                "Error exportando plantilla de texturas a {}: {err}",
                dir.display()
            );
            return ExitCode::FAILURE;
        }
        println!(
            "Plantilla exportada: {} ({} tiles)",
            dir.join("blocks").display(),
            TILE_NAMES.len()
        );
    }

    ExitCode::SUCCESS
}
