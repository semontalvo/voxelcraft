# VoxelCraft v0.2.0 (Rust + Bevy 0.20.1)

Videojuego voxel de escritorio nativo inspirado en las mecánicas documentadas en [Minecraft Wiki](https://minecraft.wiki/), diseñado desde cero con **Rust (edición 2024)** y **Bevy `0.20.1`** priorizando rendimiento, bajo consumo de memoria y arquitectura modular.

---

## Arquitectura del proyecto

El workspace se divide en dos crates independientes para separar la simulación pura del motor gráfico:

```text
voxelcraft/
├── Cargo.toml                  # Workspace v0.2.0, Bevy recortado, strip en release, thin-LTO
├── .cargo/config.toml          # Enlace estático MinGW-w64 para x86_64-pc-windows-gnu
├── .github/workflows/          # Flujo automático de instalador Windows (MSVC + NSIS)
├── installer/
│   ├── voxelcraft.ico          # Icono pixel-art isométrico multi-resolución
│   ├── voxelcraft.nsi          # Instalador NSIS en español (MUI2 + LZMA)
│   ├── VoxelCraft-Debug.bat    # Lanzador diagnóstico con registro en %APPDATA%
│   └── build_windows_installer.sh
├── crates/
│   ├── voxel_core/             # Motor lógico puro en Rust (sin GPU ni Bevy)
│   │   ├── src/lib.rs          # Constantes 16×384×16, Y=-64..319, coords euclidianas
│   │   ├── src/block.rs        # 42 bloques (incluye Obsidiana y Horno encendido)
│   │   ├── src/chunk.rs        # Subchunks Uniform/Dense, biomas, heightmap y fluidos
│   │   ├── src/worldgen.rs     # Generación determinista: biomas, cuevas 3D, menas y árboles
│   │   ├── src/lighting.rs     # Iluminación BFS 0–15 (cielo + bloque) con cola dual
│   │   ├── src/meshing.rs      # Greedy Meshing 2D, snapshot 18×18×18, AO suave y tintes
│   │   ├── src/physics.rs      # Física AABB, anti-caída, agua y raycast 3D DDA con fluidos
│   │   ├── src/inventory.rs    # 36 slots, herramientas, cubos, comida y 24 recetas
│   │   ├── src/furnace.rs      # Horno funcional (200 ticks, combustibles y cubo de lava)
│   │   ├── src/entities.rs     # Mobs con IA, quemadura solar, drops físicos y combate
│   │   ├── src/simulation.rs   # Agua, lava lenta y reacciones (Obsidiana/Adoquín/Piedra)
│   │   ├── src/persistence.rs  # Guardado atómico LZ4 + world.json (incluye hornos)
│   │   ├── src/atlas.rs        # Atlas pixel-art procedural 16×16 y cargador de packs
│   │   └── tests/core_tests.rs # 15 pruebas de integración y benchmark 3×3
│   └── voxel_game/             # Aplicación nativa de escritorio con Bevy 0.20.1
│       ├── build.rs            # Incrusta icono y metadatos VERSIONINFO en Windows
│       └── src/
│           ├── main.rs               # CLI, modo portable/%APPDATA% y 20 TPS (FixedUpdate)
│           ├── state.rs              # Estado global, modos Survival/Creative y Player
│           ├── voxel_atlas.wesl      # Shader WESL para repetición pixel-perfect en Greedy
│           ├── atlas_plugin.rs       # ExtendedMaterial compartido + recarga (F5)
│           ├── world_plugin.rs       # Carga/descarga en espiral y mallado paralelo
│           ├── atmosphere_plugin.rs  # Ciclo día/noche (24,000 ticks), sol y niebla
│           ├── entities_plugin.rs    # Mobs naturales, spawn F7, combate y drops físicos
│           ├── player_plugin.rs      # Cámara FPS, minado, cubos, horno, Q drop y combate
│           ├── simulation_plugin.rs  # 20 TPS, fundición de hornos, vida/hambre/oxígeno
│           └── hud_plugin.rs         # Hotbar, F3, Inventario, Horno y menú de Pausa
```

---

## Novedades de la Fase 2 (v0.2.0)

- **Greedy Meshing 2D + Shader WESL**: fusiona caras planas contiguas del mismo material/luz/color en rectángulos `w × h` usando `ATTRIBUTE_UV_0` repetible + `ATTRIBUTE_UV_1` para el origen del tile en [`voxel_atlas.wesl`](crates/voxel_game/src/voxel_atlas.wesl), reduciendo drásticamente triángulos y vértices sin sacrificar *Ambient Occlusion* suave.
- **Horno funcional con fundición (20 TPS)**: funde hierro bruto → lingote de hierro, oro bruto → lingote de oro, arena → cristal, adoquín → piedra, arcilla → ladrillo, troncos → carbón vegetal y carne cruda → filete asado. Emite luz (`FURNACE_LIT`, nivel 13) y se persiste en `world.json`. Los cubos de lava devuelven cubo vacío al usarse como combustible.
- **Lava lenta + reacciones con agua**:
  - Agua + fuente de lava → **Obsidiana** (solo extraíble con pico de diamante).
  - Agua + lava fluyendo → **Adoquín**.
  - Lava cayendo sobre agua → **Piedra**.
  - Cubo vacío recoge fuentes de agua/lava y las vierte de nuevo.
- **Mobs con IA, drops físicos y combate cuerpo a cuerpo**: cerdos y vacas (de día), zombis (se queman con luz solar) y slimes (de noche/oscuridad), con detección rayo-AABB, retroceso (*knockback*), daño por arma, suelta física de ítems con gravedad/rebote/recogida automática, tecla `Q` para soltar ítems y `F7` para invocar mobs de prueba.

---

## Controles

| Acción | Control |
|---|---|
| Moverse | `W`, `A`, `S`, `D` |
| Saltar / Nadar hacia arriba | `Espacio` (doble toque en Creativo alterna vuelo) |
| Agacharse (anti-caída en bordes) / Bajar volando | `Shift` |
| Correr (Sprint) | `Ctrl` |
| Minar bloque / Atacar mob | Clic izquierdo |
| Colocar bloque / Comer / Mesa `3×3` / Horno / Cubos | Clic derecho |
| Soltar 1 unidad del ítem seleccionado | `Q` |
| Seleccionar slot del hotbar | Teclas `1–9` o rueda del ratón |
| Inventario y crafteo `2×2` | `E` |
| Alternar Supervivencia / Creativo | `G` |
| Alternar vuelo (modo Creativo) | `F` |
| Invocar Zombi / Vaca de prueba | `F7` / `Shift + F7` |
| Panel de depuración estilo F3 | `F3` |
| Recargar texture pack externo en caliente | `F5` |
| Guardar mundo manualmente | `F6` (autoguarda cada 60 s y al salir) |
| Acelerar / normalizar ciclo día-noche (`1×` / `25×`) | `T` |
| Reducir / aumentar distancia de visión (4–16 chunks) | `[` / `]` |
| Pausa / liberar cursor | `Esc` |

---

## Instalador para Windows (`.exe`) y versión portable

- **Descarga directa**: ve a la pestaña **Releases** del repositorio en GitHub para bajar:
  - `VoxelCraft-Setup-0.2.0.exe` — Instalador NSIS en español para Windows 10/11 64-bit (sin privilegios de administrador y con enlace estático de MinGW).
  - `VoxelCraft-0.2.0-Windows-Portable.zip` — Versión portable (extraer y ejecutar `VoxelCraft.exe`).
- **Compilar instalador desde Linux**: `./installer/build_windows_installer.sh`
- **Compilar desde Windows**: instala NSIS (`makensis`) y ejecuta `cargo build --release -p voxel_game` + `makensis installer/voxelcraft.nsi`. También está configurado [`.github/workflows/windows-installer.yml`](.github/workflows/windows-installer.yml).
- **Guardado de mundos**:
  - Instalado: `%APPDATA%\VoxelCraft\saves\` (se conserva intacto al desinstalar).
  - Portable (`portable.flag` o `--portable`): carpeta `saves\` junto al `.exe`.
- **Diagnóstico**: abre **VoxelCraft (Modo Debug)** o `VoxelCraft-Debug.bat` para registrar logs en `%APPDATA%\VoxelCraft\voxelcraft.log`.

---

## Compilar y ejecutar desde código fuente

```bash
# Ejecutar en modo optimizado (recomendado)
cargo run --release -p voxel_game

# Opciones CLI
cargo run --release -p voxel_game -- --seed 12345 --world mi_aventura
cargo run --release -p voxel_game -- --pack ./mi_texture_pack
cargo run -p voxel_game -- --export-atlas atlas_preview.png
cargo run -p voxel_game -- --export-template-pack ./mi_pack

# Pruebas del núcleo lógico y benchmark Greedy 3×3
cargo test -p voxel_core -- --nocapture
```
