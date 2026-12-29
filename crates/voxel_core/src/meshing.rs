//! Mallador Greedy 2D por subchunk con snapshot `18×18×18`, culling de caras ocultas,
//! ambient occlusion suave por vértice, flip de diagonal y tintes por bioma.
//!
//! Las regiones planas con el mismo pase, textura, altura y color/luz uniforme se
//! fusionan en rectángulos `w × h`. Los vértices emiten coordenadas locales `0..w × 0..h`
//! en `uvs` (`ATTRIBUTE_UV_0`) y el origen del tile en `uvs_b` (`ATTRIBUTE_UV_1`),
//! permitiendo repetición pixel-perfect dentro del atlas `16×16` mediante `voxel_atlas.wesl`.

use crate::atlas::tile_origin_uv;
use crate::block::{BlockId, BlockShape, RenderPass, shape_boxes};
use crate::chunk::{BiomeId, VoxelWorldData};
use crate::lighting::light_level_to_brightness;
use crate::{CHUNK_SIZE, SECTION_SIZE, column_index, section_to_world_y};

const PADDED: usize = 18;
const PADDED_VOL: usize = PADDED * PADDED * PADDED;

#[inline]
const fn pidx(x: usize, y: usize, z: usize) -> usize {
    y * PADDED * PADDED + z * PADDED + x
}

/// Captura inmutable `Send + Sync` de un subchunk `16×16×16` más un borde de 1 bloque en los 6 lados.
pub struct SectionSnapshot {
    pub chunk_pos: (i32, i32),
    pub section_y: usize,
    pub blocks: Box<[BlockId; PADDED_VOL]>,
    pub light: Box<[u8; PADDED_VOL]>,
    pub biomes: [BiomeId; CHUNK_SIZE * CHUNK_SIZE],
}

impl SectionSnapshot {
    /// Captura un snapshot si el subchunk contiene al menos un bloque distinto de aire.
    pub fn capture(world: &VoxelWorldData, cx: i32, cz: i32, sy: usize) -> Option<Self> {
        let chunk = world.get_chunk(cx, cz)?;
        if chunk.sections[sy].is_empty() {
            return None;
        }

        let base_wx = cx * CHUNK_SIZE as i32;
        let base_wz = cz * CHUNK_SIZE as i32;
        let base_wy = section_to_world_y(sy, 0);

        let mut blocks = Box::new([BlockId::AIR; PADDED_VOL]);
        let mut light = Box::new([0xF0u8; PADDED_VOL]);

        for py in 0..PADDED {
            let wy = base_wy + py as i32 - 1;
            for pz in 0..PADDED {
                let wz = base_wz + pz as i32 - 1;
                for px in 0..PADDED {
                    let wx = base_wx + px as i32 - 1;
                    let i = pidx(px, py, pz);
                    blocks[i] = world.get_block(wx, wy, wz);
                    let (s, b) = world.get_light(wx, wy, wz);
                    light[i] = (s << 4) | (b & 0x0F);
                }
            }
        }

        Some(Self {
            chunk_pos: (cx, cz),
            section_y: sy,
            blocks,
            light,
            biomes: chunk.biomes,
        })
    }

    #[inline]
    fn block(&self, px: usize, py: usize, pz: usize) -> BlockId {
        self.blocks[pidx(px, py, pz)]
    }

    #[inline]
    fn light(&self, px: usize, py: usize, pz: usize) -> (u8, u8) {
        let raw = self.light[pidx(px, py, pz)];
        (raw >> 4, raw & 0x0F)
    }

    #[inline]
    fn is_occluding_ao(&self, px: usize, py: usize, pz: usize) -> bool {
        self.block(px, py, pz).def().is_opaque
    }
}

/// Búfer de vértices listo para convertir en `bevy::mesh::Mesh`.
#[derive(Clone, Debug, Default)]
pub struct MeshBuffers {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Coordenadas UV locales repetibles (`0..w × 0..h`) para `ATTRIBUTE_UV_0`.
    pub uvs: Vec<[f32; 2]>,
    /// Origen del tile en el atlas `16×16` para `ATTRIBUTE_UV_1`.
    pub uvs_b: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl MeshBuffers {
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    pub fn push_quad(
        &mut self,
        positions: [[f32; 3]; 4],
        normal: [f32; 3],
        uvs: [[f32; 2]; 4],
        uvs_b: [[f32; 2]; 4],
        colors: [[f32; 4]; 4],
        flip_diag: bool,
    ) {
        let base = self.positions.len() as u32;
        self.positions.extend_from_slice(&positions);
        self.normals.extend_from_slice(&[normal; 4]);
        self.uvs.extend_from_slice(&uvs);
        self.uvs_b.extend_from_slice(&uvs_b);
        self.colors.extend_from_slice(&colors);
        if flip_diag {
            self.indices
                .extend_from_slice(&[base + 1, base + 2, base + 3, base + 1, base + 3, base]);
        } else {
            self.indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}

/// Salida de mallado separada por pase de material.
#[derive(Clone, Debug, Default)]
pub struct SectionMeshOutput {
    pub opaque: MeshBuffers,
    pub cutout: MeshBuffers,
    pub water: MeshBuffers,
    pub emissive: MeshBuffers,
}

struct FaceDef {
    dir: [i32; 3],
    normal: [f32; 3],
    shade: f32,
    is_top: bool,
    is_bottom: bool,
}

// 6 direcciones verificadas con winding CCW hacia el exterior (sistema mano derecha Y-arriba).
const FACES: [FaceDef; 6] = [
    // 0: +X (Este): u = -Z, v = +Y
    FaceDef {
        dir: [1, 0, 0],
        normal: [1.0, 0.0, 0.0],
        shade: 0.76,
        is_top: false,
        is_bottom: false,
    },
    // 1: -X (Oeste): u = +Z, v = +Y
    FaceDef {
        dir: [-1, 0, 0],
        normal: [-1.0, 0.0, 0.0],
        shade: 0.76,
        is_top: false,
        is_bottom: false,
    },
    // 2: +Y (Arriba): u = +X, v = -Z
    FaceDef {
        dir: [0, 1, 0],
        normal: [0.0, 1.0, 0.0],
        shade: 1.00,
        is_top: true,
        is_bottom: false,
    },
    // 3: -Y (Abajo): u = +X, v = +Z
    FaceDef {
        dir: [0, -1, 0],
        normal: [0.0, -1.0, 0.0],
        shade: 0.56,
        is_top: false,
        is_bottom: true,
    },
    // 4: +Z (Sur): u = +X, v = +Y
    FaceDef {
        dir: [0, 0, 1],
        normal: [0.0, 0.0, 1.0],
        shade: 0.85,
        is_top: false,
        is_bottom: false,
    },
    // 5: -Z (Norte): u = -X, v = +Y
    FaceDef {
        dir: [0, 0, -1],
        normal: [0.0, 0.0, -1.0],
        shade: 0.85,
        is_top: false,
        is_bottom: false,
    },
];

/// Mapea `(face_idx, d, u, v)` a coordenadas locales de voxel `(lx, ly, lz)`.
#[inline]
const fn slice_to_local(face_idx: usize, d: usize, u: usize, v: usize) -> (usize, usize, usize) {
    match face_idx {
        0 => (d, v, 15 - u),      // +X
        1 => (d, v, u),           // -X
        2 => (u, d, 15 - v),      // +Y
        3 => (u, d, v),           // -Y
        4 => (u, v, d),           // +Z
        _ => (15 - u, v, d),      // -Z
    }
}

/// Esquinas CCW `[p0, p1, p2, p3]` de un rectángulo `w × h` en el plano `d`.
/// Para caras verticales `p2, p3` corresponden a `+Y` (arriba, `v_uv = 0`).
#[inline]
fn rect_positions(
    face_idx: usize,
    d: usize,
    u0: usize,
    v0: usize,
    w: usize,
    h: usize,
    top_h: f32,
) -> [[f32; 3]; 4] {
    let df = d as f32;
    let u = u0 as f32;
    let v = v0 as f32;
    let wf = w as f32;
    let hf = h as f32;
    match face_idx {
        // +X: x = d+1, u = -Z, v = +Y
        0 => {
            let y1 = if top_h < 0.99 { v + top_h } else { v + hf };
            [
                [df + 1.0, v, 16.0 - u],
                [df + 1.0, v, 16.0 - (u + wf)],
                [df + 1.0, y1, 16.0 - (u + wf)],
                [df + 1.0, y1, 16.0 - u],
            ]
        }
        // -X: x = d, u = +Z, v = +Y
        1 => {
            let y1 = if top_h < 0.99 { v + top_h } else { v + hf };
            [
                [df, v, u],
                [df, v, u + wf],
                [df, y1, u + wf],
                [df, y1, u],
            ]
        }
        // +Y: y = d + top_h, u = +X, v = -Z
        2 => [
            [u, df + top_h, 16.0 - v],
            [u + wf, df + top_h, 16.0 - v],
            [u + wf, df + top_h, 16.0 - (v + hf)],
            [u, df + top_h, 16.0 - (v + hf)],
        ],
        // -Y: y = d, u = +X, v = +Z
        3 => [
            [u, df, v],
            [u + wf, df, v],
            [u + wf, df, v + hf],
            [u, df, v + hf],
        ],
        // +Z: z = d+1, u = +X, v = +Y
        4 => {
            let y1 = if top_h < 0.99 { v + top_h } else { v + hf };
            [
                [u, v, df + 1.0],
                [u + wf, v, df + 1.0],
                [u + wf, y1, df + 1.0],
                [u, y1, df + 1.0],
            ]
        }
        // -Z: z = d, u = -X, v = +Y
        _ => {
            let y1 = if top_h < 0.99 { v + top_h } else { v + hf };
            [
                [16.0 - u, v, df],
                [16.0 - (u + wf), v, df],
                [16.0 - (u + wf), y1, df],
                [16.0 - u, y1, df],
            ]
        }
    }
}

/// Esquinas unitarias relativas al voxel `[0..1]^3` en el mismo orden `[p0..p3]` para cálculo de AO.
#[inline]
const fn unit_corners(face_idx: usize) -> [[f32; 3]; 4] {
    match face_idx {
        0 => [[1.0, 0.0, 1.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]],
        1 => [[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [0.0, 1.0, 0.0]],
        2 => [[0.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
        3 => [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
        4 => [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0]],
        _ => [[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
    }
}

#[inline]
fn vertex_ao_level(side1: bool, side2: bool, corner: bool) -> u8 {
    if side1 && side2 {
        0
    } else {
        3 - (side1 as u8 + side2 as u8 + corner as u8)
    }
}

#[inline]
fn ao_multiplier(level: u8) -> f32 {
    match level {
        0 => 0.44,
        1 => 0.62,
        2 => 0.80,
        _ => 1.00,
    }
}

fn compute_corner_light_and_ao(
    snap: &SectionSnapshot,
    px: usize,
    py: usize,
    pz: usize,
    dir: [i32; 3],
    corner: [f32; 3],
    use_ao: bool,
) -> (u8, f32, f32, f32) {
    let nx = px as i32 + dir[0];
    let ny = py as i32 + dir[1];
    let nz = pz as i32 + dir[2];

    let sx = if dir[0] == 0 {
        if corner[0] > 0.5 { 1 } else { -1 }
    } else {
        0
    };
    let sy = if dir[1] == 0 {
        if corner[1] > 0.5 { 1 } else { -1 }
    } else {
        0
    };
    let sz = if dir[2] == 0 {
        if corner[2] > 0.5 { 1 } else { -1 }
    } else {
        0
    };

    let (s1, s2, c_off) = if dir[0] != 0 {
        ([0, sy, 0], [0, 0, sz], [0, sy, sz])
    } else if dir[1] != 0 {
        ([sx, 0, 0], [0, 0, sz], [sx, 0, sz])
    } else {
        ([sx, 0, 0], [0, sy, 0], [sx, sy, 0])
    };

    let sample_occ = |off: [i32; 3]| -> bool {
        snap.is_occluding_ao(
            (nx + off[0]) as usize,
            (ny + off[1]) as usize,
            (nz + off[2]) as usize,
        )
    };

    let ao_level = if use_ao {
        vertex_ao_level(sample_occ(s1), sample_occ(s2), sample_occ(c_off))
    } else {
        3
    };

    let sample_offsets = [[0, 0, 0], s1, s2, c_off];
    let mut sky_sum = 0.0f32;
    let mut blk_sum = 0.0f32;
    let mut count = 0.0f32;
    for off in sample_offsets {
        let tx = (nx + off[0]) as usize;
        let ty = (ny + off[1]) as usize;
        let tz = (nz + off[2]) as usize;
        let b = snap.block(tx, ty, tz);
        if !b.def().is_opaque || off == [0, 0, 0] {
            let (sl, bl) = snap.light(tx, ty, tz);
            sky_sum += light_level_to_brightness(sl);
            blk_sum += light_level_to_brightness(bl);
            count += 1.0;
        }
    }
    let sky = if count > 0.0 { sky_sum / count } else { 1.0 };
    let blk = if count > 0.0 { blk_sum / count } else { 0.0 };

    (ao_level, sky.max(blk * 1.05), sky.max(blk * 0.88), sky.max(blk * 0.66))
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct GreedyFace {
    pass: RenderPass,
    tile: u16,
    /// `255` = altura completa `1.0`, `224` = líquido superior `0.875`.
    top_height_q: u8,
    ao_levels: [u8; 4],
    /// Color RGBA cuantizado a 0..255 para comparar fusión exacta.
    colors_q: [[u8; 4]; 4],
    uniform_color: bool,
}

impl GreedyFace {
    #[inline]
    fn can_merge_with(self, other: Self) -> bool {
        self.uniform_color
            && other.uniform_color
            && self.pass == other.pass
            && self.tile == other.tile
            && self.top_height_q == other.top_height_q
            && self.colors_q[0] == other.colors_q[0]
    }
}

#[inline]
fn quantize_color(c: [f32; 4]) -> [u8; 4] {
    [
        (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[3].clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

#[inline]
fn dequantize_color(q: [u8; 4]) -> [f32; 4] {
    [
        q[0] as f32 / 255.0,
        q[1] as f32 / 255.0,
        q[2] as f32 / 255.0,
        q[3] as f32 / 255.0,
    ]
}

#[inline]
fn target_buffer(out: &mut SectionMeshOutput, pass: RenderPass) -> Option<&mut MeshBuffers> {
    match pass {
        RenderPass::None => None,
        RenderPass::Opaque => Some(&mut out.opaque),
        RenderPass::Cutout => Some(&mut out.cutout),
        RenderPass::Water => Some(&mut out.water),
        RenderPass::Emissive => Some(&mut out.emissive),
    }
}

/// Genera las mallas de un subchunk `16×16×16` aplicando Greedy Meshing 2D en las 6 caras.
pub fn mesh_section(snap: &SectionSnapshot) -> SectionMeshOutput {
    let mut out = SectionMeshOutput::default();

    // --- 1. Greedy Meshing 2D para bloques cúbicos y líquidos ---
    for (face_idx, face) in FACES.iter().enumerate() {
        let corners = unit_corners(face_idx);
        for d in 0..SECTION_SIZE {
            let mut mask = [[None::<GreedyFace>; CHUNK_SIZE]; CHUNK_SIZE];
            let mut any_visible = false;

            for (v, row) in mask.iter_mut().enumerate() {
                for (u, cell) in row.iter_mut().enumerate() {
                    let (lx, ly, lz) = slice_to_local(face_idx, d, u, v);
                    let px = lx + 1;
                    let py = ly + 1;
                    let pz = lz + 1;

                    let block = snap.block(px, py, pz);
                    if block.is_air() {
                        continue;
                    }
                    let def = block.def();
                    if !matches!(def.shape, BlockShape::FullCube | BlockShape::Liquid) {
                        continue;
                    }
                    if def.render_pass == RenderPass::None {
                        continue;
                    }

                    let is_liquid = def.shape == BlockShape::Liquid;
                    let neighbor = snap.block(
                        (px as i32 + face.dir[0]) as usize,
                        (py as i32 + face.dir[1]) as usize,
                        (pz as i32 + face.dir[2]) as usize,
                    );
                    let n_def = neighbor.def();

                    // Culling de caras ocultas
                    let above_same = is_liquid && snap.block(px, py + 1, pz) == block;
                    if is_liquid {
                        if neighbor == block || (n_def.is_opaque && !face.is_top) {
                            continue;
                        }
                        if face.is_top && above_same {
                            continue;
                        }
                    } else if n_def.is_opaque
                        || ((block == BlockId::GLASS || block == BlockId::ICE) && neighbor == block)
                    {
                        continue;
                    }

                    let top_height_q = if is_liquid && !above_same { 224 } else { 255 };
                    let use_ao = !is_liquid && def.render_pass != RenderPass::Emissive;

                    let tile = if face.is_top {
                        def.tiles.top
                    } else if face.is_bottom {
                        def.tiles.bottom
                    } else {
                        def.tiles.side
                    };

                    let biome = snap.biomes[column_index(lx, lz)];
                    let tint = if def.tint_all {
                        biome.foliage_tint()
                    } else if def.tint_top && face.is_top {
                        biome.grass_tint()
                    } else {
                        [1.0, 1.0, 1.0]
                    };

                    let mut ao_levels = [3u8; 4];
                    let mut colors_q = [[255u8; 4]; 4];

                    for i in 0..4 {
                        let (ao, lr, lg, lb) = if def.render_pass == RenderPass::Emissive {
                            (3, 1.0, 1.0, 1.0)
                        } else {
                            compute_corner_light_and_ao(snap, px, py, pz, face.dir, corners[i], use_ao)
                        };
                        ao_levels[i] = ao;
                        let ao_f = ao_multiplier(ao);
                        let shade = if def.render_pass == RenderPass::Emissive {
                            1.0
                        } else {
                            face.shade
                        };
                        colors_q[i] = quantize_color([
                            tint[0] * shade * ao_f * lr,
                            tint[1] * shade * ao_f * lg,
                            tint[2] * shade * ao_f * lb,
                            1.0,
                        ]);
                    }

                    let uniform_color = colors_q[0] == colors_q[1]
                        && colors_q[1] == colors_q[2]
                        && colors_q[2] == colors_q[3];

                    *cell = Some(GreedyFace {
                        pass: def.render_pass,
                        tile,
                        top_height_q,
                        ao_levels,
                        colors_q,
                        uniform_color,
                    });
                    any_visible = true;
                }
            }

            if !any_visible {
                continue;
            }

            // Barrido Greedy sobre la máscara 16×16
            for v0 in 0..CHUNK_SIZE {
                let mut u0 = 0;
                while u0 < CHUNK_SIZE {
                    let Some(cell) = mask[v0][u0] else {
                        u0 += 1;
                        continue;
                    };

                    let mut w = 1usize;
                    let mut h = 1usize;

                    if cell.uniform_color {
                        while u0 + w < CHUNK_SIZE
                            && mask[v0][u0 + w].is_some_and(|n| cell.can_merge_with(n))
                        {
                            w += 1;
                        }
                        // No estirar verticalmente caras laterales de agua con altura reducida (0.875).
                        let allow_height_merge = face.is_top || face.is_bottom || cell.top_height_q == 255;
                        if allow_height_merge {
                            'expand: while v0 + h < CHUNK_SIZE {
                                for k in 0..w {
                                    if !mask[v0 + h][u0 + k].is_some_and(|n| cell.can_merge_with(n)) {
                                        break 'expand;
                                    }
                                }
                                h += 1;
                            }
                        }
                    }

                    for row in &mut mask[v0..v0 + h] {
                        for slot in &mut row[u0..u0 + w] {
                            *slot = None;
                        }
                    }

                    let Some(buf) = target_buffer(&mut out, cell.pass) else {
                        u0 += w;
                        continue;
                    };
                    let top_h = if cell.top_height_q == 224 { 0.875 } else { 1.0 };
                    let positions = rect_positions(face_idx, d, u0, v0, w, h, top_h);
                    let wf = w as f32;
                    let hf = h as f32;
                    let uvs = [[0.0, hf], [wf, hf], [wf, 0.0], [0.0, 0.0]];
                    let origin = tile_origin_uv(cell.tile);
                    let colors = cell.colors_q.map(dequantize_color);
                    let flip_diag = (cell.ao_levels[0] + cell.ao_levels[2])
                        <= (cell.ao_levels[1] + cell.ao_levels[3]);

                    buf.push_quad(positions, face.normal, uvs, [origin; 4], colors, flip_diag);
                    u0 += w;
                }
            }
        }
    }

    // --- 2. Geometrías especiales no fusionables (Cross y Torch) ---
    for ly in 0..SECTION_SIZE {
        let py = ly + 1;
        for lz in 0..CHUNK_SIZE {
            let pz = lz + 1;
            for lx in 0..CHUNK_SIZE {
                let px = lx + 1;
                let block = snap.block(px, py, pz);
                if block.is_air() {
                    continue;
                }
                let def = block.def();
                match def.shape {
                    BlockShape::Cross => {
                        let Some(buf) = target_buffer(&mut out, def.render_pass) else {
                            continue;
                        };
                        let fx = lx as f32;
                        let fy = ly as f32;
                        let fz = lz as f32;
                        let origin = tile_origin_uv(def.tiles.side);
                        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
                        let (sl, bl) = snap.light(px, py, pz);
                        let sky = light_level_to_brightness(sl);
                        let blk = light_level_to_brightness(bl);
                        let biome = snap.biomes[column_index(lx, lz)];
                        let tint = if def.tint_all {
                            biome.grass_tint()
                        } else {
                            [1.0, 1.0, 1.0]
                        };
                        let col = [
                            (tint[0] * sky.max(blk * 1.05)).clamp(0.0, 1.0),
                            (tint[1] * sky.max(blk * 0.88)).clamp(0.0, 1.0),
                            (tint[2] * sky.max(blk * 0.66)).clamp(0.0, 1.0),
                            1.0,
                        ];
                        let pad = 0.146;
                        buf.push_quad(
                            [
                                [fx + pad, fy, fz + pad],
                                [fx + 1.0 - pad, fy, fz + 1.0 - pad],
                                [fx + 1.0 - pad, fy + 0.92, fz + 1.0 - pad],
                                [fx + pad, fy + 0.92, fz + pad],
                            ],
                            [0.707, 0.0, -0.707],
                            uvs,
                            [origin; 4],
                            [col; 4],
                            false,
                        );
                        buf.push_quad(
                            [
                                [fx + 1.0 - pad, fy, fz + pad],
                                [fx + pad, fy, fz + 1.0 - pad],
                                [fx + pad, fy + 0.92, fz + 1.0 - pad],
                                [fx + 1.0 - pad, fy + 0.92, fz + pad],
                            ],
                            [0.707, 0.0, 0.707],
                            uvs,
                            [origin; 4],
                            [col; 4],
                            false,
                        );
                    }
                    BlockShape::Torch => {
                        let Some(buf) = target_buffer(&mut out, def.render_pass) else {
                            continue;
                        };
                        let fx = lx as f32;
                        let fy = ly as f32;
                        let fz = lz as f32;
                        let origin = tile_origin_uv(def.tiles.side);
                        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
                        let x0 = fx + 0.4375;
                        let x1 = fx + 0.5625;
                        let z0 = fz + 0.4375;
                        let z1 = fz + 0.5625;
                        let y0 = fy;
                        let y1 = fy + 0.625;
                        let col = [1.0, 0.95, 0.85, 1.0];
                        for (face_idx, face) in FACES.iter().enumerate() {
                            let positions = unit_corners(face_idx).map(|c| {
                                [
                                    if c[0] > 0.5 { x1 } else { x0 },
                                    if c[1] > 0.5 { y1 } else { y0 },
                                    if c[2] > 0.5 { z1 } else { z0 },
                                ]
                            });
                            buf.push_quad(positions, face.normal, uvs, [origin; 4], [col; 4], false);
                        }
                    }
                    BlockShape::Boxes => {
                        let Some(buf) = target_buffer(&mut out, def.render_pass) else {
                            continue;
                        };
                        let fx = lx as f32;
                        let fy = ly as f32;
                        let fz = lz as f32;
                        let (sl, bl) = snap.light(px, py, pz);
                        let sky = light_level_to_brightness(sl);
                        let blk = light_level_to_brightness(bl);
                        let lr = (sky.max(blk * 1.05)).clamp(0.0, 1.0);
                        let lg = (sky.max(blk * 0.88)).clamp(0.0, 1.0);
                        let lb = (sky.max(blk * 0.66)).clamp(0.0, 1.0);
                        // La escalera de mano se adosa a la pared sólida adyacente.
                        let ladder_box;
                        let boxes: &[[u8; 6]] = if block == BlockId::LADDER {
                            let solid = |dx: i32, dz: i32| {
                                snap.block((px as i32 + dx) as usize, py, (pz as i32 + dz) as usize)
                                    .def()
                                    .is_opaque
                            };
                            ladder_box = if solid(0, 1) {
                                [0, 0, 15, 16, 16, 16]
                            } else if solid(0, -1) {
                                [0, 0, 0, 16, 16, 1]
                            } else if solid(1, 0) {
                                [15, 0, 0, 16, 16, 16]
                            } else if solid(-1, 0) {
                                [0, 0, 0, 1, 16, 16]
                            } else {
                                [0, 0, 15, 16, 16, 16]
                            };
                            std::slice::from_ref(&ladder_box)
                        } else {
                            shape_boxes(block)
                        };
                        for b in boxes {
                            let (x0, y0, z0) = (b[0] as f32 / 16.0, b[1] as f32 / 16.0, b[2] as f32 / 16.0);
                            let (x1, y1, z1) = (b[3] as f32 / 16.0, b[4] as f32 / 16.0, b[5] as f32 / 16.0);
                            for (face_idx, face) in FACES.iter().enumerate() {
                                let tile = if face.is_top {
                                    def.tiles.top
                                } else if face.is_bottom {
                                    def.tiles.bottom
                                } else {
                                    def.tiles.side
                                };
                                let origin = tile_origin_uv(tile);
                                let shade = face.shade;
                                let col = [lr * shade, lg * shade, lb * shade, 1.0];
                                let corners = unit_corners(face_idx);
                                let mut positions = [[0.0f32; 3]; 4];
                                let mut uvs = [[0.0f32; 2]; 4];
                                for (i, c) in corners.iter().enumerate() {
                                    let wx = if c[0] > 0.5 { x1 } else { x0 };
                                    let wy = if c[1] > 0.5 { y1 } else { y0 };
                                    let wz = if c[2] > 0.5 { z1 } else { z0 };
                                    positions[i] = [fx + wx, fy + wy, fz + wz];
                                    let (u, v) = if face.normal[0].abs() > 0.5 {
                                        (wz, 1.0 - wy)
                                    } else if face.normal[2].abs() > 0.5 {
                                        (wx, 1.0 - wy)
                                    } else {
                                        (wx, wz)
                                    };
                                    uvs[i] = [u.clamp(0.0, 0.999), v.clamp(0.0, 0.999)];
                                }
                                buf.push_quad(positions, face.normal, uvs, [origin; 4], [col; 4], false);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    out
}
