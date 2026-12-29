//! Texturas pixel-art `64×64` RGBA8 para el personaje y todas las criaturas/jefe.
//!
//! Cada piel organiza 4 cuadrantes `32×32` en la hoja `64×64`:
//! - `(0, 0)`  → Cara / Cabeza frontal (`HEAD_FRONT`)
//! - `(32, 0)` → Cabeza lateral / trasera / superior (`HEAD_SIDE`)
//! - `(0, 32)` → Cuerpo / Torso (`BODY`)
//! - `(32, 32)` → Extremidades / Alas / Detalles (`LIMB`)

use crate::atlas::AtlasBuildResult;

pub const SKIN_PX: u32 = 64;

/// Identificador de piel texturizada.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum SkinKind {
    Player,
    Pig,
    Cow,
    Zombie,
    Slime,
    VoidStalker,
    BlazeSpirit,
    VoidDragon,
    EndCrystal,
    Creeper,
    Skeleton,
    Spider,
    Sheep,
    SheepSheared,
    Wolf,
    WolfTamed,
    Villager,
}

impl SkinKind {
    pub const ALL: &[SkinKind] = &[
        Self::Player,
        Self::Pig,
        Self::Cow,
        Self::Zombie,
        Self::Slime,
        Self::VoidStalker,
        Self::BlazeSpirit,
        Self::VoidDragon,
        Self::EndCrystal,
        Self::Creeper,
        Self::Skeleton,
        Self::Spider,
        Self::Sheep,
        Self::SheepSheared,
        Self::Wolf,
        Self::WolfTamed,
        Self::Villager,
    ];
}

/// Región UV dentro de una piel `64×64`.
#[derive(Copy, Clone, Debug)]
pub enum SkinRegion {
    HeadFront,
    HeadSide,
    Body,
    Limb,
}

impl SkinRegion {
    /// Rectángulo `(u0, v0, u1, v1)` con ligero inset para evitar sangrado.
    pub const fn uv_rect(self) -> [f32; 4] {
        let e = 0.008;
        match self {
            Self::HeadFront => [e, e, 0.5 - e, 0.5 - e],
            Self::HeadSide => [0.5 + e, e, 1.0 - e, 0.5 - e],
            Self::Body => [e, 0.5 + e, 0.5 - e, 1.0 - e],
            Self::Limb => [0.5 + e, 0.5 + e, 1.0 - e, 1.0 - e],
        }
    }
}

#[inline]
fn h2(seed: u32, x: u32, y: u32) -> u32 {
    let mut n = seed
        .wrapping_add(x.wrapping_mul(374_761_393))
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

#[inline]
fn clamp_c(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}

#[inline]
fn jitter(base: [u8; 3], seed: u32, x: u32, y: u32, amt: i32, a: u8) -> [u8; 4] {
    let d = (h2(seed, x, y) % ((amt * 2 + 1) as u32)) as i32 - amt;
    [
        clamp_c(base[0] as i32 + d),
        clamp_c(base[1] as i32 + d),
        clamp_c(base[2] as i32 + d),
        a,
    ]
}

fn fill_quad(rgba: &mut [u8], qx: u32, qy: u32, mut f: impl FnMut(u32, u32) -> [u8; 4]) {
    for y in 0..32 {
        for x in 0..32 {
            let idx = (((qy + y) * SKIN_PX + (qx + x)) * 4) as usize;
            rgba[idx..idx + 4].copy_from_slice(&f(x, y));
        }
    }
}

/// Genera una piel `64×64` RGBA8 detallada para `kind`.
pub fn build_skin(kind: SkinKind) -> Vec<u8> {
    let mut rgba = vec![0u8; (SKIN_PX * SKIN_PX * 4) as usize];

    match kind {
        SkinKind::Player => {
            // Rostro aventurero (cabello castaño, ojos azules, nariz, sonrisa)
            fill_quad(&mut rgba, 0, 0, |x, y| {
                if y < 8 || (y < 12 && (x < 4 || x > 27)) {
                    jitter([86, 54, 34], 10, x, y, 10, 255)
                } else if (y >= 13 && y <= 17) && ((x >= 5 && x <= 11) || (x >= 20 && x <= 26)) {
                    if (x >= 8 && x <= 11) || (x >= 20 && x <= 23) {
                        jitter([42, 114, 186], 11, x, y, 8, 255)
                    } else {
                        [248, 248, 252, 255]
                    }
                } else if y >= 18 && y <= 21 && x >= 14 && x <= 17 {
                    jitter([198, 138, 104], 12, x, y, 6, 255)
                } else if y >= 23 && y <= 25 && x >= 11 && x <= 20 {
                    [138, 76, 58, 255]
                } else {
                    jitter([232, 178, 140], 13, x, y, 8, 255)
                }
            });
            // Cabello lateral/trasero
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([82, 52, 32], 14, x, y, 12, 255));
            // Torso (túnica turquesa + cuello V + cinturón cuero)
            fill_quad(&mut rgba, 0, 32, |x, y| {
                if y < 4 && x >= 11 && x <= 20 {
                    jitter([228, 174, 136], 15, x, y, 6, 255)
                } else if y >= 24 && y <= 28 {
                    if x >= 13 && x <= 18 {
                        [224, 192, 82, 255] // hebilla dorada
                    } else {
                        jitter([84, 54, 34], 16, x, y, 8, 255)
                    }
                } else {
                    jitter([34, 156, 168], 17, x, y, 14, 255)
                }
            });
            // Extremidades (pantalón azul marino + bota oscura abajo)
            fill_quad(&mut rgba, 32, 32, |x, y| {
                if y >= 24 {
                    jitter([68, 62, 60], 18, x, y, 8, 255)
                } else {
                    jitter([56, 72, 148], 19, x, y, 10, 255)
                }
            });
        }
        SkinKind::Pig => {
            fill_quad(&mut rgba, 0, 0, |x, y| {
                // Ojos separados
                if (y >= 11 && y <= 14) && ((x >= 3 && x <= 7) || (x >= 24 && x <= 28)) {
                    if (x >= 5 && x <= 7) || (x >= 24 && x <= 26) {
                        [22, 18, 22, 255]
                    } else {
                        [250, 248, 250, 255]
                    }
                } else if (x >= 9 && x <= 22) && (y >= 17 && y <= 26) {
                    // Hocico rosado con fosas nasales
                    if (y >= 20 && y <= 23) && ((x >= 11 && x <= 13) || (x >= 18 && x <= 20)) {
                        [116, 56, 62, 255]
                    } else {
                        jitter([248, 178, 184], 20, x, y, 8, 255)
                    }
                } else {
                    jitter([242, 152, 162], 21, x, y, 12, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([236, 144, 156], 22, x, y, 12, 255));
            fill_quad(&mut rgba, 0, 32, |x, y| jitter([238, 146, 156], 23, x, y, 14, 255));
            fill_quad(&mut rgba, 32, 32, |x, y| {
                if y >= 26 {
                    jitter([128, 78, 82], 24, x, y, 6, 255)
                } else {
                    jitter([232, 140, 150], 25, x, y, 10, 255)
                }
            });
        }
        SkinKind::Cow => {
            fill_quad(&mut rgba, 0, 0, |x, y| {
                if y < 6 && (x < 6 || x > 25) {
                    jitter([204, 198, 188], 30, x, y, 8, 255) // cuernos
                } else if (y >= 11 && y <= 14) && ((x >= 4 && x <= 8) || (x >= 23 && x <= 27)) {
                    [20, 18, 22, 255]
                } else if y >= 18 && y <= 28 && x >= 7 && x <= 24 {
                    if (y >= 21 && y <= 24) && ((x >= 10 && x <= 12) || (x >= 19 && x <= 21)) {
                        [52, 38, 36, 255]
                    } else {
                        jitter([226, 206, 204], 31, x, y, 8, 255)
                    }
                } else {
                    jitter([98, 66, 44], 32, x, y, 12, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([92, 62, 42], 33, x, y, 12, 255));
            // Pelaje marrón con manchas crema grandes
            fill_quad(&mut rgba, 0, 32, |x, y| {
                let spot1 = (x as i32 - 9).pow(2) + (y as i32 - 11).pow(2) < 42;
                let spot2 = (x as i32 - 23).pow(2) + (y as i32 - 22).pow(2) < 38;
                if spot1 || spot2 {
                    jitter([232, 226, 214], 34, x, y, 10, 255)
                } else {
                    jitter([96, 66, 44], 35, x, y, 12, 255)
                }
            });
            fill_quad(&mut rgba, 32, 32, |x, y| {
                if y >= 26 {
                    jitter([48, 36, 30], 36, x, y, 6, 255)
                } else {
                    jitter([106, 74, 52], 37, x, y, 10, 255)
                }
            });
        }
        SkinKind::Zombie => {
            fill_quad(&mut rgba, 0, 0, |x, y| {
                if y < 6 {
                    jitter([42, 68, 42], 40, x, y, 10, 255)
                } else if (y >= 13 && y <= 16) && ((x >= 5 && x <= 11) || (x >= 20 && x <= 26)) {
                    [16, 22, 16, 255] // ojos hundidos oscuros
                } else if y >= 21 && y <= 24 && x >= 11 && x <= 20 {
                    [44, 72, 42, 255]
                } else {
                    jitter([82, 134, 76], 41, x, y, 14, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([72, 120, 66], 42, x, y, 14, 255));
            fill_quad(&mut rgba, 0, 32, |x, y| {
                if y >= 24 || (x == 16 && y > 10) {
                    jitter([42, 86, 86], 43, x, y, 10, 255)
                } else {
                    jitter([56, 122, 122], 44, x, y, 14, 255)
                }
            });
            fill_quad(&mut rgba, 32, 32, |x, y| {
                if y < 10 {
                    jitter([78, 128, 72], 45, x, y, 12, 255)
                } else {
                    jitter([58, 66, 118], 46, x, y, 10, 255)
                }
            });
        }
        SkinKind::Slime => {
            fill_quad(&mut rgba, 0, 0, |x, y| {
                if (y >= 10 && y <= 15) && ((x >= 6 && x <= 11) || (x >= 20 && x <= 25)) {
                    [22, 44, 22, 255]
                } else if y >= 20 && y <= 23 && x >= 13 && x <= 18 {
                    [22, 44, 22, 255]
                } else {
                    jitter([76, 206, 82], 50, x, y, 14, 240)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([92, 224, 96], 51, x, y, 16, 220));
            fill_quad(&mut rgba, 0, 32, |x, y| jitter([72, 198, 78], 52, x, y, 14, 245));
            fill_quad(&mut rgba, 32, 32, |x, y| jitter([116, 242, 118], 53, x, y, 14, 150));
        }
        SkinKind::VoidStalker => {
            fill_quad(&mut rgba, 0, 0, |x, y| {
                if (y >= 13 && y <= 16) && ((x >= 3 && x <= 11) || (x >= 20 && x <= 28)) {
                    if (x >= 6 && x <= 9) || (x >= 22 && x <= 25) {
                        [246, 164, 255, 255]
                    } else {
                        [188, 52, 246, 255]
                    }
                } else {
                    jitter([18, 16, 24], 60, x, y, 6, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([16, 14, 22], 61, x, y, 6, 255));
            fill_quad(&mut rgba, 0, 32, |x, y| jitter([20, 16, 28], 62, x, y, 8, 255));
            fill_quad(&mut rgba, 32, 32, |x, y| jitter([24, 18, 34], 63, x, y, 8, 255));
        }
        SkinKind::BlazeSpirit => {
            fill_quad(&mut rgba, 0, 0, |x, y| {
                if (y >= 12 && y <= 16) && ((x >= 6 && x <= 11) || (x >= 20 && x <= 25)) {
                    [255, 252, 200, 255]
                } else if y < 6 {
                    jitter([255, 232, 82], 70, x, y, 12, 255)
                } else {
                    jitter([238, 134, 22], 71, x, y, 18, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([244, 156, 28], 72, x, y, 18, 255));
            fill_quad(&mut rgba, 0, 32, |x, y| jitter([255, 212, 56], 73, x, y, 18, 255));
            fill_quad(&mut rgba, 32, 32, |x, y| {
                if y < 10 {
                    jitter([255, 248, 136], 74, x, y, 10, 255)
                } else {
                    jitter([218, 92, 18], 75, x, y, 14, 255)
                }
            });
        }
        SkinKind::VoidDragon => {
            // Rostro del dragón con ojos magenta incandescentes
            fill_quad(&mut rgba, 0, 0, |x, y| {
                if (y >= 10 && y <= 15) && ((x >= 4 && x <= 10) || (x >= 21 && x <= 27)) {
                    [246, 112, 255, 255]
                } else if y >= 22 && y <= 26 && (x % 4 == 0) {
                    [210, 204, 214, 255] // colmillos
                } else {
                    jitter([28, 26, 34], 80, x, y, 8, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([42, 38, 50], 81, x, y, 10, 255));
            // Cuerpo escamado carbón con placas dorsales plateadas
            fill_quad(&mut rgba, 0, 32, |x, y| {
                if x >= 12 && x <= 19 && y % 6 < 3 {
                    jitter([128, 126, 138], 82, x, y, 10, 255)
                } else {
                    jitter([24, 22, 30], 83, x, y, 8, 255)
                }
            });
            // Membrana alar púrpura oscuro
            fill_quad(&mut rgba, 32, 32, |x, y| {
                if y < 5 || x < 4 {
                    jitter([76, 74, 86], 84, x, y, 10, 255)
                } else {
                    jitter([56, 34, 72], 85, x, y, 12, 255)
                }
            });
        }
        SkinKind::EndCrystal => {
            fill_quad(&mut rgba, 0, 0, |x, y| {
                let d = (x as i32 - 16).abs() + (y as i32 - 16).abs();
                if d < 10 {
                    [255, 198, 255, 255]
                } else if d < 18 {
                    [212, 62, 242, 255]
                } else {
                    [114, 34, 152, 255]
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| {
                if x < 3 || x > 28 || y < 3 || y > 28 {
                    [216, 222, 236, 255]
                } else {
                    [0, 0, 0, 0]
                }
            });
            fill_quad(&mut rgba, 0, 32, |x, y| jitter([232, 86, 252], 90, x, y, 16, 255));
            fill_quad(&mut rgba, 32, 32, |x, y| jitter([206, 214, 228], 91, x, y, 12, 255));
        }
        SkinKind::Creeper => {
            // Rostro verde musgo camuflado con ojos/boca oscuros característicos
            fill_quad(&mut rgba, 0, 0, |x, y| {
                let eye = (9..15).contains(&y) && ((6..12).contains(&x) || (20..26).contains(&x));
                let mouth = ((15..20).contains(&y) && (12..20).contains(&x))
                    || ((20..26).contains(&y) && ((10..15).contains(&x) || (17..22).contains(&x)));
                if eye || mouth {
                    [16, 26, 16, 255]
                } else {
                    jitter([82, 166, 70], 100, x / 2, y / 2, 28, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([78, 158, 66], 101, x / 2, y / 2, 28, 255));
            fill_quad(&mut rgba, 0, 32, |x, y| jitter([74, 154, 64], 102, x / 2, y / 2, 30, 255));
            fill_quad(&mut rgba, 32, 32, |x, y| {
                if y >= 26 {
                    jitter([40, 74, 38], 103, x, y, 14, 255)
                } else {
                    jitter([76, 156, 66], 104, x / 2, y / 2, 26, 255)
                }
            });
        }
        SkinKind::Skeleton => {
            fill_quad(&mut rgba, 0, 0, |x, y| {
                let eye = (12..17).contains(&y) && ((5..11).contains(&x) || (21..27).contains(&x));
                let nose = (18..21).contains(&y) && (14..18).contains(&x);
                let jaw = (23..26).contains(&y) && (8..24).contains(&x) && x % 4 != 0;
                if eye || nose || jaw {
                    [34, 34, 38, 255]
                } else {
                    jitter([216, 214, 204], 110, x, y, 12, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([204, 202, 192], 111, x, y, 14, 255));
            fill_quad(&mut rgba, 0, 32, |x, y| {
                let rib = y % 6 < 3 && (4..28).contains(&x) || (14..18).contains(&x);
                if rib {
                    jitter([214, 212, 200], 112, x, y, 10, 255)
                } else {
                    [42, 42, 48, 255]
                }
            });
            fill_quad(&mut rgba, 32, 32, |x, y| jitter([208, 206, 194], 113, x, y, 12, 255));
        }
        SkinKind::Spider => {
            fill_quad(&mut rgba, 0, 0, |x, y| {
                let big_eye = (12..16).contains(&y) && ((5..10).contains(&x) || (22..27).contains(&x));
                let small_eye = (18..20).contains(&y) && ((8..11).contains(&x) || (21..24).contains(&x));
                if big_eye || small_eye {
                    [236, 36, 40, 255]
                } else {
                    jitter([42, 34, 36], 120, x, y, 10, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([38, 32, 34], 121, x, y, 10, 255));
            fill_quad(&mut rgba, 0, 32, |x, y| {
                let band = (x + y) % 12 < 2;
                jitter(if band { [62, 42, 42] } else { [36, 30, 32] }, 122, x, y, 8, 255)
            });
            fill_quad(&mut rgba, 32, 32, |x, y| jitter([48, 38, 36], 123, x, y, 12, 255));
        }
        SkinKind::Sheep | SkinKind::SheepSheared => {
            let sheared = kind == SkinKind::SheepSheared;
            fill_quad(&mut rgba, 0, 0, |x, y| {
                if !sheared && y < 6 {
                    jitter([236, 236, 230], 130, x, y, 8, 255)
                } else if (11..14).contains(&y) && ((5..9).contains(&x) || (23..27).contains(&x)) {
                    [26, 24, 28, 255]
                } else if y >= 18 && (9..23).contains(&x) {
                    jitter([234, 194, 184], 131, x, y, 8, 255)
                } else {
                    jitter([216, 178, 166], 132, x, y, 10, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| {
                jitter(if sheared { [214, 176, 164] } else { [234, 234, 228] }, 133, x, y, 10, 255)
            });
            fill_quad(&mut rgba, 0, 32, |x, y| {
                if sheared {
                    jitter([224, 186, 174], 134, x, y, 10, 255)
                } else {
                    jitter([238, 238, 232], 135, x / 2, y / 2, 12, 255)
                }
            });
            fill_quad(&mut rgba, 32, 32, |x, y| {
                if y >= 25 {
                    jitter([92, 74, 68], 136, x, y, 8, 255)
                } else {
                    jitter([216, 180, 168], 137, x, y, 10, 255)
                }
            });
        }
        SkinKind::Wolf | SkinKind::WolfTamed => {
            let tamed = kind == SkinKind::WolfTamed;
            fill_quad(&mut rgba, 0, 0, |x, y| {
                if y < 6 && (x < 7 || x > 24) {
                    jitter([142, 140, 136], 140, x, y, 10, 255)
                } else if (11..15).contains(&y) && ((6..10).contains(&x) || (22..26).contains(&x)) {
                    [28, 24, 24, 255]
                } else if (18..25).contains(&y) && (11..21).contains(&x) {
                    if y <= 21 && (14..18).contains(&x) {
                        [24, 22, 24, 255]
                    } else {
                        jitter([224, 220, 212], 141, x, y, 8, 255)
                    }
                } else {
                    jitter([174, 172, 166], 142, x, y, 12, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([156, 154, 148], 143, x, y, 12, 255));
            fill_quad(&mut rgba, 0, 32, |x, y| {
                if tamed && y < 6 {
                    jitter([224, 42, 42], 144, x, y, 10, 255) // collar rojo
                } else {
                    jitter([168, 166, 160], 145, x, y, 14, 255)
                }
            });
            fill_quad(&mut rgba, 32, 32, |x, y| jitter([148, 144, 138], 146, x, y, 10, 255));
        }
        SkinKind::Villager => {
            fill_quad(&mut rgba, 0, 0, |x, y| {
                if (9..12).contains(&y) && (6..26).contains(&x) {
                    [62, 40, 26, 255] // ceja uniceja
                } else if (12..16).contains(&y) && ((6..11).contains(&x) || (21..26).contains(&x)) {
                    [44, 146, 78, 255] // ojos verdes
                } else if (16..24).contains(&y) && (13..19).contains(&x) {
                    jitter([184, 130, 96], 150, x, y, 8, 255) // nariz grande
                } else {
                    jitter([210, 156, 118], 151, x, y, 10, 255)
                }
            });
            fill_quad(&mut rgba, 32, 0, |x, y| jitter([198, 144, 108], 152, x, y, 10, 255));
            fill_quad(&mut rgba, 0, 32, |x, y| {
                if (20..24).contains(&y) {
                    if (13..19).contains(&x) {
                        [44, 212, 98, 255] // hebilla esmeralda
                    } else {
                        jitter([72, 46, 28], 153, x, y, 8, 255)
                    }
                } else {
                    jitter([136, 92, 54], 154, x, y, 12, 255)
                }
            });
            fill_quad(&mut rgba, 32, 32, |x, y| jitter([116, 76, 44], 155, x, y, 10, 255));
        }
    }

    rgba
}

/// Construye una hoja `320×256` (`5×4` pieles `64×64`) para inspección visual rápida.
pub fn build_skins_contact_sheet() -> AtlasBuildResult {
    let cols = 5u32;
    let rows = (SkinKind::ALL.len() as u32).div_ceil(cols);
    let w = SKIN_PX * cols;
    let h = SKIN_PX * rows;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for (i, &kind) in SkinKind::ALL.iter().enumerate() {
        let skin = build_skin(kind);
        let ox = (i as u32 % cols) * SKIN_PX;
        let oy = (i as u32 / cols) * SKIN_PX;
        for y in 0..SKIN_PX {
            for x in 0..SKIN_PX {
                let src = ((y * SKIN_PX + x) * 4) as usize;
                let dst = (((oy + y) * w + (ox + x)) * 4) as usize;
                rgba[dst..dst + 4].copy_from_slice(&skin[src..src + 4]);
            }
        }
    }
    AtlasBuildResult {
        width: w,
        height: h,
        rgba,
        overrides_loaded: 0,
    }
}
