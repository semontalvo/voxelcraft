use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_windows_rc() -> Option<PathBuf> {
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let candidate = dir.join("rc.exe");
            if candidate.exists() {
                return Some(candidate);
            }
            let llvm = dir.join("llvm-rc.exe");
            if llvm.exists() {
                return Some(llvm);
            }
        }
    }
    if let Ok(sdk) = env::var("WindowsSdkDir")
        && let Ok(ver) = env::var("WindowsSDKVersion")
    {
        let p = Path::new(&sdk).join("bin").join(ver.trim_end_matches('\\')).join("x64").join("rc.exe");
        if p.exists() {
            return Some(p);
        }
    }
    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(kits_bin) {
        let mut versions: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("x64").join("rc.exe").exists())
            .collect();
        versions.sort();
        if let Some(latest) = versions.pop() {
            return Some(latest.join("x64").join("rc.exe"));
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=windows/voxelcraft.rc");
    println!("cargo:rerun-if-changed=../../installer/voxelcraft.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR faltante"));
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_env == "gnu" {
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
    } else if target_env == "msvc" {
        let rc = find_windows_rc().expect(
            "No se encontró rc.exe / llvm-rc.exe para incrustar el ícono de Windows en MSVC",
        );
        let res_file = out_dir.join("voxelcraft.res");
        let status = Command::new(&rc)
            .current_dir("windows")
            .args([
                "/nologo",
                "/fo",
                res_file.to_str().expect("ruta OUT_DIR inválida"),
                "voxelcraft.rc",
            ])
            .status()
            .unwrap_or_else(|e| panic!("no se pudo ejecutar {}: {e}", rc.display()));
        assert!(status.success(), "{} falló con código {status}", rc.display());
        println!("cargo:rustc-link-arg={}", res_file.display());
    }
}
