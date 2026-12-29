//! Constructores de mallas 3D UV-mapeadas para personaje, mobs articulados,
//! jefe Dragón del Vacío, drops físicos e ítems en mano.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::prelude::*;
use voxel_core::atlas::tile_uv_rect;
use voxel_core::block::BlockId;
use voxel_core::inventory::ItemId;
use voxel_core::item_atlas::{ITEM_ATLAS_COLS, ITEM_ATLAS_PX, item_sprite_index};
use voxel_core::mob_skins::SkinRegion;

/// Crea una caja 3D centrada en `(0, 0, 0)` donde cada cara mapea limpiamente
/// a su cuadrante de la textura pixel-art `64×64` (`front` apunta a `-Z`, hacia donde mira el mob/jugador).
pub fn build_uv_box_mesh(
    size: Vec3,
    front: SkinRegion,
    side: SkinRegion,
    top_bottom: SkinRegion,
) -> Mesh {
    let hx = size.x * 0.5;
    let hy = size.y * 0.5;
    let hz = size.z * 0.5;

    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(24);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(24);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(24);
    let mut indices: Vec<u32> = Vec::with_capacity(36);

    let mut push_face = |v: [[f32; 3]; 4], n: [f32; 3], region: SkinRegion| {
        let [u0, v0, u1, v1] = region.uv_rect();
        let base = positions.len() as u32;
        positions.extend_from_slice(&v);
        normals.extend_from_slice(&[n; 4]);
        // v0 arriba, v1 abajo
        uvs.push([u0, v1]);
        uvs.push([u1, v1]);
        uvs.push([u1, v0]);
        uvs.push([u0, v0]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    // -Z (cara frontal / ojos mirando hacia adelante -Z)
    push_face(
        [[hx, -hy, -hz], [-hx, -hy, -hz], [-hx, hy, -hz], [hx, hy, -hz]],
        [0.0, 0.0, -1.0],
        front,
    );
    // +Z (espalda)
    push_face(
        [[-hx, -hy, hz], [hx, -hy, hz], [hx, hy, hz], [-hx, hy, hz]],
        [0.0, 0.0, 1.0],
        side,
    );
    // -X (izquierda)
    push_face(
        [[-hx, -hy, -hz], [-hx, -hy, hz], [-hx, hy, hz], [-hx, hy, -hz]],
        [-1.0, 0.0, 0.0],
        side,
    );
    // +X (derecha)
    push_face(
        [[hx, -hy, hz], [hx, -hy, -hz], [hx, hy, -hz], [hx, hy, hz]],
        [1.0, 0.0, 0.0],
        side,
    );
    // +Y (superior)
    push_face(
        [[-hx, hy, hz], [hx, hy, hz], [hx, hy, -hz], [-hx, hy, -hz]],
        [0.0, 1.0, 0.0],
        top_bottom,
    );
    // -Y (inferior)
    push_face(
        [[-hx, -hy, -hz], [hx, -hy, -hz], [hx, -hy, hz], [-hx, -hy, hz]],
        [0.0, -1.0, 0.0],
        top_bottom,
    );

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Crea un mini-cubo 3D texturizado con las caras reales (`top`, `bottom`, `side`) del atlas `512×512`.
pub fn build_block_mini_mesh(block: BlockId, size: f32) -> Mesh {
    let def = block.def();
    let h = size * 0.5;
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(24);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(24);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(24);
    let mut indices: Vec<u32> = Vec::with_capacity(36);

    let mut push_face = |v: [[f32; 3]; 4], n: [f32; 3], tile: u16| {
        let (u0, v0, u1, v1) = tile_uv_rect(tile);
        let base = positions.len() as u32;
        positions.extend_from_slice(&v);
        normals.extend_from_slice(&[n; 4]);
        uvs.push([u0, v1]);
        uvs.push([u1, v1]);
        uvs.push([u1, v0]);
        uvs.push([u0, v0]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    push_face([[h, -h, -h], [-h, -h, -h], [-h, h, -h], [h, h, -h]], [0.0, 0.0, -1.0], def.tiles.side);
    push_face([[-h, -h, h], [h, -h, h], [h, h, h], [-h, h, h]], [0.0, 0.0, 1.0], def.tiles.side);
    push_face([[-h, -h, -h], [-h, -h, h], [-h, h, h], [-h, h, -h]], [-1.0, 0.0, 0.0], def.tiles.side);
    push_face([[h, -h, h], [h, -h, -h], [h, h, -h], [h, h, h]], [1.0, 0.0, 0.0], def.tiles.side);
    push_face([[-h, h, h], [h, h, h], [h, h, -h], [-h, h, -h]], [0.0, 1.0, 0.0], def.tiles.top);
    push_face([[-h, -h, -h], [h, -h, -h], [h, -h, h], [-h, -h, h]], [0.0, -1.0, 0.0], def.tiles.bottom);

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Crea un quad de doble cara mapeado al sprite `32×32` del `item_atlas` para ítems/herramientas en 3D.
pub fn build_item_quad_mesh(item: ItemId, size: f32) -> Mesh {
    let idx = item_sprite_index(item);
    let col = (idx as u32 % ITEM_ATLAS_COLS) as f32;
    let row = (idx as u32 / ITEM_ATLAS_COLS) as f32;
    let step = 1.0 / ITEM_ATLAS_COLS as f32;
    let inset = 0.5 / ITEM_ATLAS_PX as f32;
    let u0 = col * step + inset;
    let v0 = row * step + inset;
    let u1 = (col + 1.0) * step - inset;
    let v1 = (row + 1.0) * step - inset;
    let h = size * 0.5;

    let positions = vec![
        // Frente (+Z)
        [-h, -h, 0.0],
        [h, -h, 0.0],
        [h, h, 0.0],
        [-h, h, 0.0],
        // Dorso (-Z)
        [h, -h, 0.0],
        [-h, -h, 0.0],
        [-h, h, 0.0],
        [h, h, 0.0],
    ];
    let normals = vec![
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
    ];
    let uvs = vec![
        [u0, v1],
        [u1, v1],
        [u1, v0],
        [u0, v0],
        [u0, v1],
        [u1, v1],
        [u1, v0],
        [u0, v0],
    ];
    let indices = vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7];

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
