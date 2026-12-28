use std::time::Instant;

use image::{ImageBuffer, Rgba};
use voxel_core::atlas::{ATLAS_PX, load_atlas_with_pack, tile_origin_uv};
use voxel_core::block::{BlockId, tiles};
use voxel_core::chunk::{ChunkColumn, SectionStorage, VoxelWorldData};
use voxel_core::entities::{
    DroppedItemSim, MobKind, MobSim, apply_mob_hit, can_pickup_item, ray_intersects_aabb,
    step_dropped_item, step_mob, weapon_attack_damage,
};
use voxel_core::furnace::{FurnaceState, SMELT_TICKS};
use voxel_core::inventory::{
    Inventory, ItemId, ItemStack, RECIPES, calculate_break_time,
};
use voxel_core::lighting::{propagate_chunk_lighting, update_light_at};
use voxel_core::meshing::{SectionSnapshot, mesh_section};
use voxel_core::persistence::{WorldMeta, decode_chunk, encode_chunk};
use voxel_core::physics::{MoveInput, PlayerBody, raycast_voxel, step_player_physics};
use voxel_core::simulation::{PendingUpdates, tick_world_simulation};
use voxel_core::worldgen::WorldGenerator;
use voxel_core::{
    MIN_Y, section_to_world_y, world_to_chunk, world_to_local_xz, y_to_section,
};

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[test]
fn euclidean_coords_and_negative_values() {
    assert_eq!(world_to_chunk(0, 0), (0, 0));
    assert_eq!(world_to_chunk(-1, -1), (-1, -1));
    assert_eq!(world_to_chunk(-16, -17), (-1, -2));
    assert_eq!(world_to_local_xz(-1, -1), (15, 15));
    assert_eq!(world_to_local_xz(-16, 17), (0, 1));
    assert_eq!(y_to_section(-64), Some((0, 0)));
    assert_eq!(y_to_section(319), Some((23, 15)));
    assert_eq!(y_to_section(-65), None);
    assert_eq!(y_to_section(320), None);
    assert_eq!(section_to_world_y(0, 0), -64);
    assert_eq!(section_to_world_y(23, 15), 319);
}

#[test]
fn section_uniform_promotion_and_compaction() {
    let mut col = ChunkColumn::new(0, 0);
    assert!(matches!(col.sections[0].blocks, SectionStorage::Uniform(BlockId::AIR)));
    col.set_block(4, MIN_Y, 4, BlockId::STONE);
    assert!(matches!(col.sections[0].blocks, SectionStorage::Dense(_)));
    assert_eq!(col.sections[0].non_air_count, 1);

    col.set_block(4, MIN_Y, 4, BlockId::AIR);
    col.try_compact_all();
    assert!(matches!(col.sections[0].blocks, SectionStorage::Uniform(BlockId::AIR)));
    assert_eq!(col.sections[0].non_air_count, 0);
}

#[test]
fn worldgen_is_deterministic_and_has_bedrock() {
    let world_gen = WorldGenerator::new(42_1337);
    let c1 = world_gen.generate_chunk(0, 0);
    let c2 = world_gen.generate_chunk(0, 0);
    assert_eq!(c1.biomes, c2.biomes);
    assert_eq!(c1.heightmap, c2.heightmap);
    for z in 0..16 {
        for x in 0..16 {
            assert_eq!(c1.get_block(x, MIN_Y, z), BlockId::BEDROCK);
            assert_eq!(c1.get_block(x, 64, z), c2.get_block(x, 64, z));
        }
    }
}

#[test]
fn bfs_lighting_adds_and_removes_torch_cleanly() {
    let mut world = VoxelWorldData::new();
    let mut col = ChunkColumn::new(0, 0);
    for y in 10..=16 {
        for z in 2..=10 {
            for x in 2..=10 {
                let wall = y == 10 || y == 16 || x == 2 || x == 10 || z == 2 || z == 10;
                if wall {
                    col.set_block(x, y, z, BlockId::STONE);
                }
            }
        }
    }
    col.recompute_heightmap_and_skylight();
    world.insert_chunk(col);
    propagate_chunk_lighting(&mut world, 0, 0);

    assert_eq!(world.get_light(6, 12, 6), (0, 0));

    world.set_block(6, 12, 6, BlockId::TORCH);
    update_light_at(&mut world, 6, 12, 6, BlockId::AIR, BlockId::TORCH);
    assert_eq!(world.get_light(6, 12, 6).1, 14);
    assert_eq!(world.get_light(7, 12, 6).1, 13);
    assert_eq!(world.get_light(8, 12, 6).1, 12);

    world.set_block(6, 12, 6, BlockId::AIR);
    update_light_at(&mut world, 6, 12, 6, BlockId::TORCH, BlockId::AIR);
    assert_eq!(world.get_light(6, 12, 6).1, 0);
    assert_eq!(world.get_light(7, 12, 6).1, 0);
    assert_eq!(world.get_light(8, 12, 6).1, 0);
}

#[test]
fn mesher_winding_uv_culling_water_and_ao() {
    let mut world = VoxelWorldData::new();
    let mut col = ChunkColumn::new(0, 0);
    col.set_block(5, 64, 5, BlockId::GRASS_BLOCK);
    col.recompute_heightmap_and_skylight();
    world.insert_chunk(col);

    let (sy, _) = y_to_section(64).unwrap();
    let snap = SectionSnapshot::capture(&world, 0, 0, sy).unwrap();
    let out = mesh_section(&snap);
    assert_eq!(out.opaque.positions.len(), 24);
    assert_eq!(out.opaque.indices.len(), 36);

    for tri in out.opaque.indices.chunks_exact(3) {
        let p0 = out.opaque.positions[tri[0] as usize];
        let p1 = out.opaque.positions[tri[1] as usize];
        let p2 = out.opaque.positions[tri[2] as usize];
        let n = out.opaque.normals[tri[0] as usize];
        let face_n = cross(sub(p1, p0), sub(p2, p0));
        assert!(dot(face_n, n) > 0.0, "winding inválido para normal {n:?}");
    }

    // Verifica UV_0 local (v=1 abajo, v=0 arriba) y UV_1 origen del tile GRASS_SIDE.
    let expected_origin = tile_origin_uv(tiles::GRASS_SIDE);
    let mut checked_side = false;
    for i in (0..out.opaque.positions.len()).step_by(4) {
        if out.opaque.normals[i] == [0.0, 0.0, 1.0] {
            assert!((out.opaque.uvs[i][1] - 1.0).abs() < 1e-5);
            assert!((out.opaque.uvs[i + 2][1] - 0.0).abs() < 1e-5);
            assert_eq!(out.opaque.uvs_b[i], expected_origin);
            checked_side = true;
        }
    }
    assert!(checked_side);

    // Dos bloques adyacentes de tipos distintos (grass + stone) => 10 caras = 40 verts
    world.set_block(6, 64, 5, BlockId::STONE);
    let snap2 = SectionSnapshot::capture(&world, 0, 0, sy).unwrap();
    let out2 = mesh_section(&snap2);
    assert_eq!(out2.opaque.positions.len(), 40);

    // Culling entre chunks vecinos (borde x=15 con chunk (1,0) x=0)
    let mut col_b = ChunkColumn::new(1, 0);
    col_b.set_block(0, 64, 5, BlockId::STONE);
    world.set_block(15, 64, 5, BlockId::STONE);
    world.insert_chunk(col_b);
    let snap_border = SectionSnapshot::capture(&world, 0, 0, sy).unwrap();
    let out_border = mesh_section(&snap_border);
    assert_eq!(out_border.opaque.positions.len(), 60);

    // Agua: dos bloques adyacentes con Greedy Meshing fusionan la cara superior 2x1, a altura +0.875
    world.set_block(10, 64, 10, BlockId::WATER);
    world.set_block(11, 64, 10, BlockId::WATER);
    let snap_w = SectionSnapshot::capture(&world, 0, 0, sy).unwrap();
    let out_w = mesh_section(&snap_w);
    assert!(out_w.water.positions.len() <= 24, "greedy debe fusionar caras de agua (got {})", out_w.water.positions.len());
    let max_y = out_w.water.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
    assert!((max_y - 0.875).abs() < 1e-4, "agua debe estar en y+0.875, got {max_y}");

    // AO en esquina cóncava
    world.set_block(2, 64, 2, BlockId::STONE);
    world.set_block(2, 65, 3, BlockId::STONE);
    world.set_block(3, 65, 2, BlockId::STONE);
    let snap_ao = SectionSnapshot::capture(&world, 0, 0, sy).unwrap();
    let out_ao = mesh_section(&snap_ao);
    let min_col = out_ao.opaque.colors.iter().map(|c| c[0]).fold(f32::MAX, f32::min);
    assert!(min_col < 0.75, "AO debe oscurecer esquinas cóncavas (min={min_col})");
}

#[test]
fn greedy_meshing_merges_flat_planes_and_preserves_winding() {
    let mut world = VoxelWorldData::new();
    let mut col = ChunkColumn::new(0, 0);
    // Plataforma plana 4x4 de piedra -> debe emitir solo 6 quads totales (uno por cada cara de la caja!).
    for z in 4..8 {
        for x in 4..8 {
            col.set_block(x, 64, z, BlockId::STONE);
        }
    }
    col.recompute_heightmap_and_skylight();
    world.insert_chunk(col);

    let (sy, _) = y_to_section(64).unwrap();
    let snap = SectionSnapshot::capture(&world, 0, 0, sy).unwrap();
    let out = mesh_section(&snap);

    // Con luz solar sin propagar lateralmente bajo la losa:
    // +Y y -Y deben fusionarse en 1 solo quad 4x4 cada uno (vs 16 quads sin greedy).
    let mut top_quads = 0usize;
    let mut bottom_quads = 0usize;
    let mut found_top_uv = false;
    for i in (0..out.opaque.positions.len()).step_by(4) {
        if out.opaque.normals[i] == [0.0, 1.0, 0.0] {
            top_quads += 1;
            let max_u = out.opaque.uvs[i..i + 4].iter().map(|u| u[0]).fold(0.0f32, f32::max);
            let max_v = out.opaque.uvs[i..i + 4].iter().map(|u| u[1]).fold(0.0f32, f32::max);
            assert!((max_u - 4.0).abs() < 1e-4);
            assert!((max_v - 4.0).abs() < 1e-4);
            found_top_uv = true;
        } else if out.opaque.normals[i] == [0.0, -1.0, 0.0] {
            bottom_quads += 1;
        }
    }
    assert_eq!(top_quads, 1, "la cara superior 4x4 debe fusionarse en 1 solo quad");
    assert!(bottom_quads <= 13, "la cara inferior debe fusionar su interior sombreado 2x2 (got {bottom_quads})");
    assert!(found_top_uv);
    let total_quads = out.opaque.indices.len() / 6;
    assert!(total_quads <= 32, "greedy debe reducir drásticamente respecto a 48 quads (got {total_quads})");

    // Winding CCW en todos los triángulos fusionados
    for tri in out.opaque.indices.chunks_exact(3) {
        let p0 = out.opaque.positions[tri[0] as usize];
        let p1 = out.opaque.positions[tri[1] as usize];
        let p2 = out.opaque.positions[tri[2] as usize];
        let n = out.opaque.normals[tri[0] as usize];
        assert!(dot(cross(sub(p1, p0), sub(p2, p0)), n) > 0.0);
    }

    // Pared vertical 4x4 bajo luz uniforme (todos los vértices +Z con sky=15) -> 1 quad 4x4.
    let mut wall_world = VoxelWorldData::new();
    let mut wcol = ChunkColumn::new(0, 0);
    for y in 65..69 {
        for x in 4..8 {
            wcol.set_block(x, y, 5, BlockId::STONE);
        }
    }
    wcol.recompute_heightmap_and_skylight();
    wall_world.insert_chunk(wcol);
    let wsnap = SectionSnapshot::capture(&wall_world, 0, 0, sy).unwrap();
    let wout = mesh_section(&wsnap);
    let front_quads = (0..wout.opaque.positions.len())
        .step_by(4)
        .filter(|&i| wout.opaque.normals[i] == [0.0, 0.0, 1.0])
        .count();
    assert_eq!(front_quads, 1, "la pared vertical 4x4 iluminada uniformemente debe fusionarse en 1 quad");
}

#[test]
fn physics_gravity_jump_sneak_edge_and_raycast() {
    let mut world = VoxelWorldData::new();
    let mut col = ChunkColumn::new(0, 0);
    for z in 4..=8 {
        for x in 4..=8 {
            col.set_block(x, 60, z, BlockId::STONE);
        }
    }
    col.set_block(5, 62, 10, BlockId::STONE);
    world.insert_chunk(col);

    let mut body = PlayerBody {
        pos: [6.5, 66.0, 6.5],
        ..Default::default()
    };
    let mut total_dmg = 0.0;
    for _ in 0..120 {
        total_dmg += step_player_physics(&mut body, MoveInput::default(), &world, 1.0 / 60.0);
    }
    assert!(body.on_ground);
    assert!((body.pos[1] - 61.0).abs() < 1e-3);
    assert!(total_dmg >= 1.0);

    let start_y = body.pos[1];
    let mut peak_y = start_y;
    for i in 0..45 {
        step_player_physics(
            &mut body,
            MoveInput {
                jump: i == 0,
                ..Default::default()
            },
            &world,
            1.0 / 60.0,
        );
        peak_y = peak_y.max(body.pos[1]);
    }
    assert!(peak_y - start_y > 1.15);

    body.pos = [8.5, 61.0, 6.5];
    body.on_ground = true;
    for _ in 0..60 {
        step_player_physics(
            &mut body,
            MoveInput {
                wish_x: 1.0,
                sneak: true,
                ..Default::default()
            },
            &world,
            1.0 / 60.0,
        );
    }
    assert!(body.pos[0] < 9.35);

    let hit = raycast_voxel(&world, [5.5, 62.5, 6.0], [0.0, 0.0, 1.0], 8.0).unwrap();
    assert_eq!(hit.block, [5, 62, 10]);
    assert_eq!(hit.normal, [0, 0, -1]);
    assert_eq!(hit.place_pos(), [5, 62, 9]);
}

#[test]
fn inventory_mining_times_and_crafting() {
    let stone_hand = calculate_break_time(BlockId::STONE, None, false).unwrap();
    let stone_wood = calculate_break_time(BlockId::STONE, Some(ItemId::WOOD_PICKAXE), false).unwrap();
    let stone_diamond = calculate_break_time(BlockId::STONE, Some(ItemId::DIAMOND_PICKAXE), false).unwrap();
    assert!(stone_hand > stone_wood);
    assert!(stone_wood > stone_diamond);
    assert!(calculate_break_time(BlockId::BEDROCK, Some(ItemId::DIAMOND_PICKAXE), false).is_none());
    assert!(calculate_break_time(BlockId::BEDROCK, None, true).is_some());

    // Obsidiana solo suelta ítem con pico de diamante
    assert_eq!(ItemId::drop_for_block(BlockId::OBSIDIAN, Some(ItemId::IRON_PICKAXE)), None);
    assert_eq!(
        ItemId::drop_for_block(BlockId::OBSIDIAN, Some(ItemId::DIAMOND_PICKAXE)),
        Some((ItemId::OBSIDIAN, 1))
    );

    let mut inv = Inventory::empty();
    inv.add_item(ItemId::OAK_LOG, 2);
    inv.craft_grid[0] = Some(ItemStack::new(ItemId::OAK_LOG, 1));
    let crafted = inv.craft_once().unwrap();
    assert_eq!(crafted.item, ItemId::OAK_PLANKS);
    assert_eq!(crafted.count, 4);

    let planks_recipe = RECIPES.iter().find(|r| r.output == ItemId::OAK_PLANKS).unwrap();
    assert!(inv.craft_recipe_from_inventory(planks_recipe, false));
    let table_recipe = RECIPES.iter().find(|r| r.output == ItemId::CRAFTING_TABLE).unwrap();
    assert!(inv.craft_recipe_from_inventory(table_recipe, false));
    assert_eq!(inv.count_item(ItemId::CRAFTING_TABLE), 1);

    // Cubo vacío (3x3)
    inv.add_item(ItemId::IRON_INGOT, 3);
    let bucket_recipe = RECIPES.iter().find(|r| r.output == ItemId::BUCKET).unwrap();
    assert!(inv.craft_recipe_from_inventory(bucket_recipe, true));
    assert_eq!(inv.count_item(ItemId::BUCKET), 1);
}

#[test]
fn simulation_sand_gravity_and_water_flow() {
    let mut world = VoxelWorldData::new();
    let mut col = ChunkColumn::new(0, 0);
    for z in 0..16 {
        for x in 0..16 {
            col.set_block(x, 10, z, BlockId::STONE);
        }
    }
    col.set_block(5, 13, 5, BlockId::SAND);
    col.set_block(10, 11, 10, BlockId::WATER);
    world.insert_chunk(col);

    let mut pending = PendingUpdates::new();
    pending.push([5, 13, 5]);
    pending.push([10, 11, 10]);

    for _ in 0..10 {
        tick_world_simulation(&mut world, &mut pending, 64);
    }

    assert_eq!(world.get_block(5, 13, 5), BlockId::AIR);
    assert_eq!(world.get_block(5, 11, 5), BlockId::SAND);
    assert_eq!(world.get_block(11, 11, 10), BlockId::WATER);
    assert_eq!(world.get_block(9, 11, 10), BlockId::WATER);
}

#[test]
fn lava_flow_and_water_interaction_obsidian_cobblestone_stone() {
    let mut world = VoxelWorldData::new();
    let mut col = ChunkColumn::new(0, 0);
    for z in 0..16 {
        for x in 0..16 {
            col.set_block(x, 10, z, BlockId::STONE);
        }
    }
    // Caso 1: Agua toca fuente de lava (nivel 7) -> OBSIDIANA
    col.set_block(2, 11, 2, BlockId::WATER);
    col.set_block(3, 11, 2, BlockId::LAVA);
    // Caso 2: Agua toca lava en movimiento (nivel 5) -> ADOQUÍN
    col.set_block(6, 11, 2, BlockId::WATER);
    col.set_block(7, 11, 2, BlockId::LAVA);
    // Caso 3: Lava cae sobre agua -> PIEDRA
    col.set_block(10, 11, 6, BlockId::WATER);
    col.set_block(10, 12, 6, BlockId::LAVA);
    // Caso 4: Alcance horizontal de lava en superficie (<= 3 bloques)
    col.set_block(8, 11, 12, BlockId::LAVA);
    world.insert_chunk(col);
    world.set_fluid_level(7, 11, 2, 5);

    let mut pending = PendingUpdates::new();
    pending.push([2, 11, 2]);
    pending.push([6, 11, 2]);
    pending.push_lava([10, 12, 6]);
    pending.push_lava([8, 11, 12]);

    for _ in 0..24 {
        tick_world_simulation(&mut world, &mut pending, 64);
    }

    assert_eq!(world.get_block(3, 11, 2), BlockId::OBSIDIAN);
    assert_eq!(world.get_block(7, 11, 2), BlockId::COBBLESTONE);
    assert_eq!(world.get_block(10, 11, 6), BlockId::STONE);
    // Lava fluye hasta 3 bloques desde x=8 (alcanza 11, NO 12)
    assert_eq!(world.get_block(11, 11, 12), BlockId::LAVA);
    assert_eq!(world.get_block(12, 11, 12), BlockId::AIR);
}

#[test]
fn furnace_smelts_iron_and_toggles_lit_state() {
    let mut f = FurnaceState {
        input: Some(ItemStack::new(ItemId::RAW_IRON, 1)),
        fuel: Some(ItemStack::new(ItemId::COAL, 1)),
        ..Default::default()
    };
    assert!(!f.is_lit());
    let flipped_on = f.tick();
    assert!(flipped_on);
    assert!(f.is_lit());

    for _ in 1..SMELT_TICKS {
        f.tick();
    }
    assert_eq!(f.output, Some(ItemStack::new(ItemId::IRON_INGOT, 1)));
    assert!(f.input.is_none());

    // Cubo de lava se convierte en cubo vacío al usarse como combustible
    let mut fl = FurnaceState {
        input: Some(ItemStack::new(ItemId::RAW_GOLD, 1)),
        fuel: Some(ItemStack::new(ItemId::LAVA_BUCKET, 1)),
        ..Default::default()
    };
    fl.tick();
    assert_eq!(fl.fuel, Some(ItemStack::new(ItemId::BUCKET, 1)));
    assert!(fl.is_lit());
}

#[test]
fn mobs_ai_sunlight_burn_combat_and_physical_drops() {
    let mut world = VoxelWorldData::new();
    let mut col = ChunkColumn::new(0, 0);
    for z in 0..16 {
        for x in 0..16 {
            col.set_block(x, 60, z, BlockId::GRASS_BLOCK);
        }
    }
    col.recompute_heightmap_and_skylight();
    world.insert_chunk(col);

    // Zombi persigue al jugador y se quema bajo el sol
    let mut z = MobSim::new(MobKind::Zombie, [5.5, 61.0, 5.5]);
    let start_hp = z.health;
    for i in 0..30 {
        step_mob(&mut z, [10.5, 61.0, 5.5], true, &world, 1.0 / 30.0, i);
    }
    assert!(z.pos[0] > 6.5, "zombi debe perseguir hacia +X: x={}", z.pos[0]);
    assert!(z.health < start_hp, "zombi debe quemarse con la luz solar");

    // Raycast melee y knockback con espada de diamante
    let (min, max) = z.aabb();
    let hit = ray_intersects_aabb([z.pos[0] - 2.0, z.pos[1] + 1.0, z.pos[2]], [1.0, 0.0, 0.0], 3.6, min, max);
    assert!(hit.is_some());
    let dmg = weapon_attack_damage(Some(ItemId::DIAMOND_SWORD));
    assert_eq!(dmg, 7.0);
    let mut killed = false;
    for _ in 0..4 {
        killed |= apply_mob_hit(&mut z, dmg, [1.0, 0.0, 0.0]);
    }
    assert!(killed && z.dead);

    // Ítem físico cae al suelo y se puede recoger tras pickup_delay
    let mut item = DroppedItemSim::new([5.5, 63.0, 5.5], [0.0, 0.0, 0.0], ItemStack::new(ItemId::RAW_BEEF, 1));
    for _ in 0..45 {
        step_dropped_item(&mut item, &world, 1.0 / 30.0);
    }
    assert!((item.pos[1] - 61.02).abs() < 0.2, "drop debe reposar sobre suelo: y={}", item.pos[1]);
    assert!(can_pickup_item(&item, [5.5, 61.0, 5.5]));
}

#[test]
fn persistence_lz4_chunk_and_meta_roundtrip() {
    let world_gen = WorldGenerator::new(9876);
    let mut col = world_gen.generate_chunk(-2, 3);
    col.set_block(3, 80, 7, BlockId::GLOWSTONE);

    let encoded = encode_chunk(&col);
    assert!(encoded.len() < 30_000, "compresión LZ4 inesperadamente grande: {}", encoded.len());
    let decoded = decode_chunk(&encoded).unwrap();
    assert_eq!(decoded.pos, (-2, 3));
    assert_eq!(decoded.get_block(3, 80, 7), BlockId::GLOWSTONE);
    assert_eq!(decoded.biomes, col.biomes);

    let mut meta = WorldMeta::new("prueba".into(), 9876);
    meta.furnaces.push(([1, 64, 2], FurnaceState {
        input: Some(ItemStack::new(ItemId::RAW_IRON, 3)),
        ..Default::default()
    }));
    let json = serde_json::to_string(&meta).unwrap();
    let parsed: WorldMeta = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.seed, 9876);
    assert_eq!(parsed.furnaces.len(), 1);
}

#[test]
fn procedural_atlas_and_external_pack_override() {
    let atlas = load_atlas_with_pack(None);
    assert_eq!(atlas.width, ATLAS_PX);
    assert_eq!(atlas.height, ATLAS_PX);
    assert_eq!(atlas.rgba.len(), (ATLAS_PX * ATLAS_PX * 4) as usize);
    assert_eq!(atlas.overrides_loaded, 0);
    let dirt_idx = ((2 * 16 + 4) * 4) as usize;
    assert_eq!(atlas.rgba[dirt_idx + 3], 255);

    let tmp_dir = std::env::temp_dir().join("voxelcraft_test_pack");
    let blocks_dir = tmp_dir.join("blocks");
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&blocks_dir).unwrap();
    let custom = ImageBuffer::from_pixel(16, 16, Rgba([255u8, 0, 128, 255]));
    custom.save(blocks_dir.join("dirt.png")).unwrap();

    let overridden = load_atlas_with_pack(Some(&tmp_dir));
    assert_eq!(overridden.overrides_loaded, 1);
    assert_eq!(&overridden.rgba[dirt_idx..dirt_idx + 4], &[255, 0, 128, 255]);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn benchmark_generate_light_and_mesh_3x3() {
    let world_gen = WorldGenerator::new(2026);
    let mut world = VoxelWorldData::new();

    let t0 = Instant::now();
    for cz in -1..=1 {
        for cx in -1..=1 {
            let col = world_gen.generate_chunk(cx, cz);
            world.insert_chunk(col);
        }
    }
    let gen_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t1 = Instant::now();
    for cz in -1..=1 {
        for cx in -1..=1 {
            propagate_chunk_lighting(&mut world, cx, cz);
        }
    }
    let light_ms = t1.elapsed().as_secs_f64() * 1000.0;

    let t2 = Instant::now();
    let mut total_quads = 0usize;
    for cz in -1..=1 {
        for cx in -1..=1 {
            for sy in 0..24 {
                if let Some(snap) = SectionSnapshot::capture(&world, cx, cz, sy) {
                    let mesh = mesh_section(&snap);
                    total_quads += (mesh.opaque.indices.len()
                        + mesh.cutout.indices.len()
                        + mesh.water.indices.len()
                        + mesh.emissive.indices.len())
                        / 6;
                }
            }
        }
    }
    let mesh_ms = t2.elapsed().as_secs_f64() * 1000.0;

    eprintln!(
        "3x3 greedy benchmark: gen={gen_ms:.1}ms, light={light_ms:.1}ms, mesh={mesh_ms:.1}ms, quads={total_quads}"
    );
    assert!(total_quads > 500, "se esperaban cientos/miles de quads en 3x3 chunks");
}
