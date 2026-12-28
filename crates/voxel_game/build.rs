use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=windows/voxelcraft.rc");
    println!("cargo:rerun-if-changed=../../installer/voxelcraft.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env != "gnu" {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR faltante"));
    let res_obj = out_dir.join("voxelcraft_res.o");

    let windres = if env::var("HOST").as_deref() == env::var("TARGET").as_deref() {
        "windres"
    } else {
        "x86_64-w64-mingw32-windres"
    };

    let status = Command::new(windres)
        .args([
            "-i",
            "windows/voxelcraft.rc",
            "-O",
            "coff",
            "-o",
            res_obj.to_str().expect("ruta OUT_DIR inválida"),
        ])
        .status()
        .unwrap_or_else(|e| panic!("no se pudo ejecutar {windres}: {e}"));

    assert!(status.success(), "{windres} falló con código {status}");
    println!("cargo:rustc-link-arg={}", res_obj.display());
}
