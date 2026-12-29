# VoxelCraft v1.0.0 — Edición Completa (Rust + Bevy)

Videojuego sandbox voxel de alto rendimiento escrito en **Rust** (`edition 2024`) sobre **Bevy `0.20.1`**, con arte pixel-art procedural **`32×32` 100% original**, menús completos, inventario gráfico interactivo, personaje y criaturas articuladas texturizadas, pantalla completa y **campaña completa con 3 dimensiones y Final**.

---

## Novedades principales de v1.0.0

- **Ícono integrado en ventana y barra de tareas**: embebido en Windows tanto para compilaciones **MSVC** (`rc.exe`) como **MinGW** (`windres`), y aplicado en tiempo de ejecución vía `winit` (`set_window_icon` / `set_taskbar_icon`).
- **Menú Principal, Selector de Mundos, Ajustes y Pausa**:
  - Fondo 3D panorámico animado en vivo.
  - **Jugar** (lista mundos guardados o crea uno nuevo con semilla personalizable y modo Supervivencia/Creativo).
  - **Ajustes** persistentes (`settings.json`): **Pantalla completa (`F11`)**, distancia de visión (`4–16`), FOV (`60°–110°`), sensibilidad del ratón, perspectiva de cámara (`F5`) y recarga de texture pack (`F9`).
  - **Salir del juego** (con guardado automático).
- **Pixel-art `32×32` renovado (`512×512`)**: 62 tiles de bloques detallados (relieve, biseles, vetas orgánicas, menas con facetas, agua cáustica, magma, obsidiana, ladrillos infernales, piedra del Fin y portales).
- **Inventario gráfico estilo clásico (`E`), Mesa de trabajo (`3×3`) y Horno gráfico**:
  - Íconos **`32×32` reales** en todos los slots (cubos isométricos 3D para bloques y sprites pixel-art para herramientas, armas, comida y objetos).
  - Interacción real con ratón: **clic izquierdo** (mover/apilar/intercambiar), **clic derecho** (tomar mitad / dejar 1), **`Shift + clic`** (transferencia rápida), ícono flotante en cursor y *tooltip* oscuro.
  - **Libro de Recetas** con íconos y **Catálogo Creativo** completo.
  - Horno gráfico con llama animada y flecha de fundición.
- **Personaje y mobs articulados con pieles `64×64`**:
  - Avatar del jugador visible en 3ª persona (`F5`) + mano/ítem 3D en 1ª persona con animación de caminar y golpe.
  - 6 especies articuladas: **Cerdo**, **Vaca**, **Zombi** (se quema al sol), **Slime**, **Acechador del Vacío** (*Void Stalker*) y **Espíritu Ígneo** (*Blaze Spirit* que dispara bolas de fuego).
  - **Drops físicos texturizados** (mini-bloques 3D e ítems flotantes).
- **Campaña completa hasta El Final (3 Dimensiones)**:
  1. **Mundo Principal** (*Overworld*): recolecta madera, piedra, hierro, diamantes y **obsidiana** (agua + lava).
  2. **El Inframundo** (*Nether*): construye un marco rectangular de **obsidiana** (mínimo `4×5`) y enciéndelo con **Pedernal y Acero** (`Lingote de hierro + Pedernal`; el pedernal se fabrica con `2 Grava`). Entra al portal morado para llegar a El Inframundo, busca la **Fortaleza Infernal** y derrota **Espíritus Ígneos** para obtener **Varas Ígneas → Polvo Ígneo**.
  3. **Santuario del Fin**: derrota **Acechadores del Vacío** (de noche o en El Inframundo/Fin) para conseguir **Perlas del Vacío** y combina `Perla del Vacío + Polvo Ígneo` para fabricar **Ojos del Vacío**. Lánzalos al aire con **Click Der.** para seguir su dirección hasta la torre de ladrillos musgosos del Santuario subterráneo.
  4. **El Fin**: coloca **6 Ojos del Vacío** en los marcos vacíos del anillo del portal y salta adentro. Destruye los **6 Cristales del Vacío** sobre los pilares de obsidiana (cuerpo a cuerpo o con **Arco y Flechas**) y derrota al **Dragón del Vacío**.
  5. **Pantalla Final**: al derrotar al Dragón aparecerán el **Huevo del Dragón** y el **Portal de Retorno** en el centro. Entra al portal para ver el **Poema del Final**, tus estadísticas y el logro *¡Cazador del Vacío!*.

---

## Controles

| Acción | Tecla / Botón |
|---|---|
| Moverse | `W A S D` |
| Saltar / Nadar / Volar | `Espacio` (doble toque en Creativo) |
| Agacharse / Correr | `Shift` / `Ctrl` |
| Golpear / Minar | `Click Izquierdo` |
| Colocar / Abrir mesa u horno / Usar ítem / Comer / Arco | `Click Derecho` |
| Inventario gráfico (`2×2` + Libro de Recetas) | `E` |
| Soltar ítem al suelo | `Q` |
| Seleccionar slot hotbar | `1–9` o rueda del ratón |
| Alternar Pantalla Completa | `F11` |
| Cambiar cámara (1ª / 3ª espalda / 3ª frente) | `F5` |
| Panel técnico de depuración | `F3` |
| Guardar mundo manualmente | `F6` |
| Invocar enemigo (Shift+F7: Vaca) | `F7` |
| Recargar Texture Pack `32×32` externo | `F9` |
| Velocidad ciclo día/noche (`1×` / `25×`) | `T` |
| Alternar Supervivencia / Creativo | `G` |
| Pausa / Cerrar menú | `Esc` |

---

## Instalación y compilación

- **Instalador Windows (`VoxelCraft-Setup-1.0.0.exe`)**: instalación por usuario en `%LOCALAPPDATA%\Programs\VoxelCraft` (sin permisos de administrador), accesos directos con ícono propio, modo diagnóstico (`VoxelCraft-Debug.bat`) y desinstalador. Conserva intactos tus mundos en `%APPDATA%\VoxelCraft\saves`.
- **Portable Windows (`VoxelCraft-1.0.0-Windows-Portable.zip`)**: descomprime y ejecuta `VoxelCraft.exe`. Incluye `portable.flag` para guardar mundos y ajustes junto al ejecutable.
- **Compilar desde código fuente**:
  ```bash
  cargo test -p voxel_core
  cargo run --release -p voxel_game
  ```
- **Texture packs personalizados**: coloca PNGs (`32×32` o escalables) en `texture_packs/active/blocks/<nombre>.png` usando como referencia la plantilla en `texture_packs/template/blocks/` y pulsa **`F9`** en el juego.
