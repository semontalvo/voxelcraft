# VoxelCraft v2.0.0 — Audio 3D, Clima, RPG, Aldeas, Redstone, Add-Ons y Multijugador LAN (Rust + Bevy)

Videojuego sandbox voxel de alto rendimiento escrito en **Rust** (`edition 2024`) sobre **Bevy `0.20.1`**, con arte pixel-art **`32×32` 100% original**, audio y música procedural 3D, clima dinámico, progresión RPG completa, aldeas, mazmorras, redstone, consola de comandos, **Add-Ons JSON**, **multijugador LAN (UDP)** y campaña completa de **3 dimensiones hasta El Final**.

---

## Los 8 pilares de VoxelCraft v2.0.0

1. **Audio 3D espacial y música procedural**: 27 efectos de sonido (`SFX`) sintetizados en WAV PCM 16-bit (pasos por superficie, rotura/colocación, explosiones, arco, encantamientos, yunque, trueno, portal, UI y criaturas) + 4 pistas musicales ambientales en bucle (`Menú`, `Overworld`, `Inframundo`, `Jefe del Fin`). Volumen maestro y música ajustables desde el menú.
2. **Partículas, cámara y clima dinámico**: partículas 3D en combate/minería/explosiones/polvo de hueso, sacudida de cámara (*trauma*), ciclo meteorológico (**Despejado / Lluvia / Tormenta** con relámpagos y 72 gotas dinámicas) y **luna con 8 fases**.
3. **Bloques funcionales y construcción**: **94 bloques registrados** (`98` tiles `32×32`), incluyendo **cofre** (27 ranuras), **cama** (punto de reaparición y saltar la noche), **puerta de roble**, **escaleras de mano**, **losas**, **escalones**, **cartel** editable, **TNT** encendible con pedernal/redstone (explosión en cadena), mesa de encantamientos, yunque, tolva y cultivos.
4. **Profundidad RPG**: **durabilidad** visible con barra de color, **Irrompibilidad**, **armaduras** de cuero/hierro/diamante con render 3D en el personaje y barra de defensa, **escudo** en mano secundaria (`F` para intercambiar, clic derecho sostenido para bloquear), **experiencia (XP)** con orbes físicos, **Mesa de Encantamientos** (detecta hasta 15 estanterías alrededor: *Eficiencia, Irrompibilidad, Filo, Protección, Fortuna*), **Yunque** (reparar y fusionar encantamientos), **6 pociones** con efectos activos (*Regeneración, Velocidad, Fuerza, Resistencia al fuego, Visión nocturna, Curación*), **barra localizadora/brújula** (`B`) y marcador de última muerte (`X`).
5. **Mundo vivo**: agricultura completa (azada → tierra de cultivo → hidratación → trigo y zanahorias + **polvo de hueso**), **12 mobs articulados con pieles `64×64`** (Cerdo, Vaca, **Oveja** esquilable, **Lobo** domesticable con huesos que defiende al jugador, **Aldeano** comerciante, Zombi, **Creeper** explosivo, **Esqueleto** arquero, **Araña**, Slime, Acechador del Vacío y Espíritu Ígneo), **aldeas** deterministas (con pozo, casas, huerto y cofres), **mazmorras subterráneas** con **generador de monstruos** y botín encantado.
6. **Guía al jugador y comandos**: **14 logros** con notificación dorada (*toast*) y panel (`L`), más **consola de chat y `/comandos`** (`T` o `/`).
7. **Redstone y automatización**: **polvo de redstone**, **antorcha de redstone**, **palanca**, **botón**, **placa de presión**, **lámpara de redstone**, **pistón vertical**, **tolva** (transfiere ítems entre cofres/hornos) y **detonación de TNT**.
8. **Multijugador LAN y Add-Ons JSON**:
   - **LAN (`UDP 25566`)**: menú *Multijugador LAN* para alojar mundo, buscar partidas en red local o unirse por IP directa (`IP:PUERTO`). Sincroniza semilla, clima/hora, jugadores 3D remotos (20 Hz), ediciones de bloques y chat.
   - **Add-Ons JSON**: carpeta `addons/` con `ejemplo_addon.json` (3 recetas extra). Añade archivos `.json` propios para registrar nuevas recetas automáticamente al iniciar.

---

## Controles

| Acción | Tecla / Botón |
|---|---|
| Moverse | `W A S D` |
| Saltar / Nadar / Subir escaleras | `Espacio` (doble toque o `V` en Creativo para volar) |
| Agacharse / Correr | `Shift` / `Ctrl` |
| Golpear / Minar | `Click Izquierdo` |
| Colocar / Interactuar / Bloquear con escudo / Arco / Poción | `Click Derecho` |
| Inventario, armadura y crafteo (`2×2`) | `E` |
| Intercambiar mano principal ↔ mano secundaria (escudo) | `F` |
| Abrir chat / comandos | `T` o `/` |
| Panel de logros (14) | `L` |
| Mostrar/ocultar barra localizadora (brújula) | `B` |
| Soltar ítem al suelo | `Q` |
| Seleccionar slot hotbar | `1–9` o rueda del ratón |
| Alternar Pantalla Completa | `F11` |
| Cambiar cámara (1ª / 3ª espalda / 3ª frente) | `F5` |
| Panel técnico de depuración | `F3` |
| Guardar mundo manualmente | `F6` |
| Invocar mob (Shift+F7: Vaca) | `F7` |
| Velocidad ciclo día/noche (`1×` / `25×`) | `F8` |
| Recargar Texture Pack `32×32` externo | `F9` |
| Alternar Supervivencia / Creativo | `G` |
| Pausa / Cerrar menú o interfaz | `Esc` |

---

## Comandos de consola (`T` o `/`)

- `/help` — muestra la lista de comandos.
- `/gamemode <survival|creative>` (o `s`/`c`) — cambia el modo de juego.
- `/tp <x> <y> <z>` — teletransporta al jugador.
- `/time <day|night|ticks>` — ajusta la hora del mundo.
- `/weather <clear|rain|thunder>` — cambia el clima.
- `/give <item> [cantidad]` — entrega un ítem (alias en español e inglés).
- `/locate <village|dungeon|stronghold>` — localiza la estructura más cercana.
- `/summon <mob>` — invoca cualquier mob (`creeper`, `skeleton`, `wolf`, `villager`, etc.).
- `/xp <cantidad>` o `/xp <niveles>l` — suma experiencia o niveles.
- `/effect <regeneration|speed|strength|fire_resistance|night_vision|clear> [segundos]` — aplica o limpia efectos.
- `/lan <host [puerto]|join <ip[:puerto]>|off|status>` — gestiona partidas LAN.
- `/seed` — muestra la semilla del mundo.
- `/clear` — vacía el inventario.

---

## Multijugador LAN y Add-Ons JSON

- **Alojar partida**: entra en *Multijugador LAN → Alojar mundo y jugar (UDP 25566)*, o desde el menú de Pausa (`Esc → Abrir a LAN`).
- **Unirse**: *Multijugador LAN → Buscar partidas LAN* o `/lan join 192.168.1.X:25566` en el chat.
- **Add-Ons JSON**: coloca archivos `.json` en `%APPDATA%\VoxelCraft\addons\` (o `./addons/` en modo portable). Se incluye `addons/ejemplo_addon.json` como plantilla lista para copiar y modificar.

---

## Instalación y compilación

- **Instalador Windows (`VoxelCraft-Setup-2.0.0.exe`)**: instalación por usuario en `%LOCALAPPDATA%\Programs\VoxelCraft` (sin permisos de administrador), ícono propio en ventana/barra de tareas, plantilla de texture pack `32×32` (**98 PNGs**), `addons/ejemplo_addon.json`, modo diagnóstico (`VoxelCraft-Debug.bat`) y desinstalador. Conserva intactos los mundos en `%APPDATA%\VoxelCraft\saves`.
- **Portable Windows (`VoxelCraft-2.0.0-Windows-Portable.zip`)**: descomprime y ejecuta `VoxelCraft.exe`. Incluye `portable.flag` para guardar mundos, ajustes y Add-Ons junto al ejecutable.
- **Compilar desde código fuente**:
  ```bash
  cargo test -p voxel_core
  cargo run --release -p voxel_game
  ```
- **Texture packs personalizados**: coloca PNGs (`32×32` o escalables) en `texture_packs/active/blocks/<nombre>.png` usando la plantilla en `texture_packs/template/blocks/` y pulsa **`F9`** dentro del juego.
