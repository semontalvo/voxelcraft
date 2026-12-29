#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="2.0.0"
TARGET="x86_64-pc-windows-gnu"
EXE_SRC="$ROOT/target/$TARGET/release/voxel_game.exe"
STAGING="$ROOT/dist/staging"
PORTABLE_STAGE="$ROOT/dist/portable/VoxelCraft-$VERSION-Windows-Portable"

echo "==> 1/5 Compilando voxel_game para $TARGET (release)..."
cd "$ROOT"
cargo build --release --target "$TARGET" -p voxel_game

echo "==> 2/5 Preparando carpeta staging..."
rm -rf "$STAGING" "$PORTABLE_STAGE"
mkdir -p "$STAGING/texture_packs/template" "$STAGING/addons" "$ROOT/dist"

cp "$EXE_SRC" "$STAGING/VoxelCraft.exe"
cp "$ROOT/README.md" "$STAGING/README.md"
cp "$ROOT/installer/VoxelCraft-Debug.bat" "$STAGING/VoxelCraft-Debug.bat"

echo "==> 3/5 Auditando DLLs requeridas..."
DLLS="$(x86_64-w64-mingw32-objdump -p "$STAGING/VoxelCraft.exe" | awk '/DLL Name:/ {print $3}' | sort -u)"
echo "$DLLS"
for runtime_dll in libgcc_s_seh-1.dll libstdc++-6.dll libwinpthread-1.dll; do
    if echo "$DLLS" | grep -iq "^${runtime_dll}$"; then
        FOUND="$(find /usr/lib/gcc/x86_64-w64-mingw32 /usr/x86_64-w64-mingw32/lib -name "$runtime_dll" 2>/dev/null | head -n 1 || true)"
        if [ -n "$FOUND" ]; then
            echo "    Incluyendo $runtime_dll desde $FOUND"
            cp "$FOUND" "$STAGING/$runtime_dll"
        fi
    fi
done

echo "==> 4/5 Exportando plantilla de Texture Pack 32×32 y Add-On de ejemplo..."
cargo run --release -p voxel_core --bin export_assets -- --export-template-pack "$STAGING/texture_packs/template" --export-ico "$ROOT/installer/voxelcraft.ico" --export-example-addon "$STAGING/addons"

echo "==> 5/5 Generando instalador NSIS y ZIP portable..."
makensis -V2 "$ROOT/installer/voxelcraft.nsi"

mkdir -p "$PORTABLE_STAGE"
cp -r "$STAGING/"* "$PORTABLE_STAGE/"
: > "$PORTABLE_STAGE/portable.flag"
rm -f "$ROOT/dist/VoxelCraft-$VERSION-Windows-Portable.zip"
(cd "$ROOT/dist/portable" && zip -qr "$ROOT/dist/VoxelCraft-$VERSION-Windows-Portable.zip" "VoxelCraft-$VERSION-Windows-Portable")

echo ""
echo "Listo:"
ls -lh "$ROOT/dist/VoxelCraft-Setup-$VERSION.exe" "$ROOT/dist/VoxelCraft-$VERSION-Windows-Portable.zip"
