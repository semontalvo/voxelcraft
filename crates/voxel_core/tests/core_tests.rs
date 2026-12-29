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
    let dirt_idx = ((2 * 32 + 4) * 4) as usize;
    assert_eq!(atlas.rgba[dirt_idx + 3], 255);

    let tmp_dir = std::env::temp_dir().join("voxelcraft_test_pack");
    let blocks_dir = tmp_dir.join("blocks");
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&blocks_dir).unwrap();
    let custom = ImageBuffer::from_pixel(32, 32, Rgba([255u8, 0, 128, 255]));
    custom.save(blocks_dir.join("dirt.png")).unwrap();

    let overridden = load_atlas_with_pack(Some(&tmp_dir));
    assert_eq!(overridden.overrides_loaded, 1);
    assert_eq!(&overridden.rgba[dirt_idx..dirt_idx + 4], &[255, 0, 128, 255]);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn item_atlas_and_mob_skins_have_valid_dimensions_and_pixels() {
    use voxel_core::item_atlas::{
        ITEM_ATLAS_COLS, ITEM_ATLAS_PX, build_item_ui_atlas, hud_icons, item_sprite_index,
    };
    use voxel_core::mob_skins::{SKIN_PX, SkinKind, build_skin, build_skins_contact_sheet};

    let blocks = load_atlas_with_pack(None);
    assert_eq!(blocks.width, 512);
    let items = build_item_ui_atlas(&blocks);
    assert_eq!(items.width, ITEM_ATLAS_PX);
    assert_eq!(items.rgba.len(), (ITEM_ATLAS_PX * ITEM_ATLAS_PX * 4) as usize);

    // Verificar que bloques, herramientas, pociones, armaduras e íconos HUD tienen píxeles opacos.
    for cell in [
        item_sprite_index(ItemId::GRASS_BLOCK),
        item_sprite_index(ItemId::CHEST),
        item_sprite_index(ItemId::DIAMOND_SWORD),
        item_sprite_index(ItemId::DIAMOND_CHESTPLATE),
        item_sprite_index(ItemId::POTION_HEALING),
        item_sprite_index(ItemId::VOID_EYE),
        hud_icons::HEART_FULL,
        hud_icons::ARMOR_FULL,
        hud_icons::PLAYER_PORTRAIT,
        hud_icons::XP_ORB,
    ] {
        let ox = (cell as u32 % ITEM_ATLAS_COLS) * 32;
        let oy = (cell as u32 / ITEM_ATLAS_COLS) * 32;
        let mut opaque = 0;
        for y in 0..32 {
            for x in 0..32 {
                let idx = (((oy + y) * ITEM_ATLAS_PX + (ox + x)) * 4) as usize;
                if items.rgba[idx + 3] > 200 {
                    opaque += 1;
                }
            }
        }
        assert!(opaque > 80, "celda {cell} tiene muy pocos píxeles opacos: {opaque}");
    }

    for &kind in SkinKind::ALL {
        let skin = build_skin(kind);
        assert_eq!(skin.len(), (SKIN_PX * SKIN_PX * 4) as usize);
    }
    let sheet = build_skins_contact_sheet();
    assert_eq!(sheet.width, SKIN_PX * 5);
}

#[test]
fn crafting_grid_matches_shaped_and_shapeless_recipes() {
    use voxel_core::inventory::{click_item_slot, match_crafting_grid};

    // Tablones + Palos en cuadrícula 2×2
    let mut g = [None; 9];
    g[0] = Some(ItemStack::new(ItemId::OAK_LOG, 1));
    let (_, out) = match_crafting_grid(&g, 2).expect("tronco debe dar tablones");
    assert_eq!(out.item, ItemId::OAK_PLANKS);
    assert_eq!(out.count, 4);

    // Ojo del Vacío (shapeless)
    let mut eye_g = [None; 9];
    eye_g[0] = Some(ItemStack::new(ItemId::VOID_PEARL, 1));
    eye_g[4] = Some(ItemStack::new(ItemId::BLAZE_POWDER, 1));
    let (_, out) = match_crafting_grid(&eye_g, 2).expect("perla + polvo ígneo -> ojo del vacío");
    assert_eq!(out.item, ItemId::VOID_EYE);

    // Pico de piedra en 3×3 (no debe coincidir en 2×2)
    let mut pick = [None; 9];
    pick[0] = Some(ItemStack::new(ItemId::COBBLESTONE, 1));
    pick[1] = Some(ItemStack::new(ItemId::COBBLESTONE, 1));
    pick[2] = Some(ItemStack::new(ItemId::COBBLESTONE, 1));
    pick[4] = Some(ItemStack::new(ItemId::STICK, 1));
    pick[7] = Some(ItemStack::new(ItemId::STICK, 1));
    assert!(match_crafting_grid(&pick, 2).is_none());
    let (_, out) = match_crafting_grid(&pick, 3).expect("pico de piedra 3x3");
    assert_eq!(out.item, ItemId::STONE_PICKAXE);

    // Interacción clic izquierdo / derecho
    let mut slot = Some(ItemStack::new(ItemId::COBBLESTONE, 5));
    let mut cursor = None;
    click_item_slot(&mut slot, &mut cursor, true);
    assert_eq!(cursor.unwrap().count, 3);
    assert_eq!(slot.unwrap().count, 2);
}

#[test]
fn nether_and_end_portals_and_dimensions_work() {
    use voxel_core::DimensionId;
    use voxel_core::portal::{
        activate_end_return_portal, try_activate_end_portal, try_ignite_nether_portal,
    };
    use voxel_core::worldgen::{end_pillar_tops, stronghold_center};

    let mut world = VoxelWorldData::new();
    world.insert_chunk(ChunkColumn::new(0, 0));

    // Marco 4×5 de obsidiana en XY
    for y in 64..=68 {
        for x in 4..=7 {
            if y == 64 || y == 68 || x == 4 || x == 7 {
                world.set_block(x, y, 4, BlockId::OBSIDIAN);
            }
        }
    }
    let ignited = try_ignite_nether_portal(&mut world, [5, 65, 4]);
    assert_eq!(ignited.unwrap().len(), 6);
    assert_eq!(world.get_block(5, 65, 4), BlockId::NETHER_PORTAL);

    // Anillo 5×5 del Portal del Fin
    for dz in -2i32..=2 {
        for dx in -2i32..=2 {
            let on_ring = dx.abs() == 2 || dz.abs() == 2;
            let is_corner = dx.abs() == 2 && dz.abs() == 2;
            if on_ring && !is_corner {
                world.set_block(8 + dx, 42, 8 + dz, BlockId::END_PORTAL_FRAME_LIT);
            }
        }
    }
    let end_p = try_activate_end_portal(&mut world, [10, 42, 8]);
    assert_eq!(end_p.unwrap().len(), 9);
    assert_eq!(world.get_block(8, 42, 8), BlockId::END_PORTAL);

    // Generación de las 3 dimensiones
    let world_gen = WorldGenerator::new(2026_1228);
    let sh = stronghold_center(2026_1228);
    assert!((sh[0] as f32).hypot(sh[2] as f32) >= 175.0);
    let nether_col = world_gen.generate_chunk_for_dim(DimensionId::Nether, 0, 0);
    assert_eq!(nether_col.get_block(8, 0, 8), BlockId::BEDROCK);
    assert_eq!(nether_col.get_block(8, 127, 8), BlockId::BEDROCK);
    assert_eq!(nether_col.get_block(8, 47, 8), BlockId::NETHER_BRICKS);

    let end_col = world_gen.generate_chunk_for_dim(DimensionId::End, 0, 0);
    assert_eq!(end_col.get_block(0, 64, 0), BlockId::BEDROCK);
    assert_eq!(end_pillar_tops().len(), 6);

    // Activar portal de retorno en El Fin
    let mut end_world = VoxelWorldData::new();
    end_world.insert_chunk(end_col);
    activate_end_return_portal(&mut end_world);
    assert_eq!(end_world.get_block(0, 68, 0), BlockId::DRAGON_EGG);
    assert_eq!(end_world.get_block(1, 64, 0), BlockId::END_PORTAL);
}

#[test]
fn void_dragon_heals_from_crystal_and_can_be_defeated() {
    use voxel_core::entities::{DragonPhase, EndCrystalSim, VoidDragonSim, step_void_dragon};

    let crystals = vec![EndCrystalSim::new([28, 82, 0], 0.0)];
    let mut dragon = VoidDragonSim::default();
    dragon.health = 150.0;
    let _ = step_void_dragon(&mut dragon, &crystals, [0.0, 65.0, 30.0], 0.05);
    assert_eq!(dragon.linked_crystal, Some(0));
    assert!(dragon.health > 150.0, "el dragón debe curarse del cristal vivo");

    assert!(dragon.apply_hit(200.0));
    assert_eq!(dragon.phase, DragonPhase::Defeated);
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

#[test]
fn v2_blocks_slab_step_up_and_ladder_climbing() {
    let mut world = VoxelWorldData::new();
    world.insert_chunk(ChunkColumn::new(0, 0));
    for z in 0..16 {
        for x in 0..16 {
            world.set_block(x, 60, z, BlockId::STONE);
        }
    }
    assert_eq!(voxel_core::block::BLOCK_COUNT, 94);
    assert_eq!(voxel_core::block::BLOCK_DEFS.len(), 94);

    // Losa de roble en (6, 61, 5): aterrizar sobre y = 61.5
    world.set_block(6, 61, 5, BlockId::OAK_SLAB);
    let mut body = PlayerBody {
        pos: [6.5, 64.0, 5.5],
        ..Default::default()
    };
    for _ in 0..90 {
        step_player_physics(&mut body, MoveInput::default(), &world, 1.0 / 60.0);
    }
    assert!(body.on_ground && (body.pos[1] - 61.5).abs() < 0.02, "y={}", body.pos[1]);

    // Auto step-up desde (5.5, 61.0, 5.5) hacia la losa en (6, 61, 5)
    let mut walker = PlayerBody {
        pos: [5.5, 61.0, 5.5],
        on_ground: true,
        ..Default::default()
    };
    let mut peak_y = walker.pos[1];
    for _ in 0..45 {
        step_player_physics(
            &mut walker,
            MoveInput { wish_x: 1.0, ..Default::default() },
            &world,
            1.0 / 60.0,
        );
        peak_y = peak_y.max(walker.pos[1]);
    }
    assert!(peak_y >= 61.48, "step-up falló: peak_y={peak_y}, end={:?}", walker.pos);

    // Escalera de mano en (9, 61..64, 9)
    for y in 61..=64 {
        world.set_block(9, y, 9, BlockId::LADDER);
    }
    let mut climber = PlayerBody {
        pos: [9.5, 61.0, 9.5],
        ..Default::default()
    };
    for _ in 0..60 {
        step_player_physics(
            &mut climber,
            MoveInput { jump: true, ..Default::default() },
            &world,
            1.0 / 60.0,
        );
    }
    assert!(climber.pos[1] > 62.5, "subida por escalera falló: {}", climber.pos[1]);
}

#[test]
fn v2_rpg_armor_enchants_anvil_potions_xp_and_advancements() {
    use voxel_core::rpg::{
        AdvancementId, EffectKind, EnchantKind, add_effect, add_xp, apply_anvil_action,
        apply_enchant, damage_stack, generate_enchant_offers, potion_effect, tick_effects,
        unlock_advancement,
    };

    // Armadura + reducción de daño
    let mut inv = Inventory::empty();
    inv.armor[0] = Some(ItemStack::new(ItemId::DIAMOND_HELMET, 1));
    inv.armor[1] = Some(ItemStack::new(ItemId::DIAMOND_CHESTPLATE, 1));
    assert_eq!(inv.total_armor_points(), 11);
    let reduced = inv.absorb_damage(10.0, 3);
    assert!(reduced < 6.0 && reduced > 4.0, "daño reducido inesperado: {reduced}");

    // Irrompibilidad
    let mut tool = Some(ItemStack::new(ItemId::IRON_PICKAXE, 1));
    let start_dur = tool.unwrap().durability.unwrap();
    let mut enchanted = tool.unwrap();
    enchanted.enchants.set(EnchantKind::Unbreaking, 2);
    tool = Some(enchanted);
    damage_stack(&mut tool, 1, 1); // 1 % 3 != 0 => no gasta durabilidad
    assert_eq!(tool.unwrap().durability.unwrap(), start_dur);

    // Encantamientos con estanterías
    let offers_0 = generate_enchant_offers(42, ItemId::IRON_PICKAXE, 0);
    assert!(offers_0[0].is_some() && offers_0[2].is_none());
    let offers_15 = generate_enchant_offers(42, ItemId::IRON_PICKAXE, 15);
    assert!(offers_15[2].is_some());
    let mut pick = ItemStack::new(ItemId::IRON_PICKAXE, 1);
    apply_enchant(&mut pick, offers_15[0].unwrap());
    assert!(!pick.enchants.is_empty());

    // Yunque: reparar con lingotes y fusionar dos picos
    let mut damaged = ItemStack::new(ItemId::IRON_PICKAXE, 1);
    damaged.durability = Some(100);
    let mat = ItemStack::new(ItemId::IRON_INGOT, 2);
    let (repaired, cost) = apply_anvil_action(&damaged, &mat).expect("reparación yunque");
    assert!(repaired.durability.unwrap() > 150 && cost >= 1);
    let (merged, _) = apply_anvil_action(&pick, &pick).expect("fusión yunque");
    assert!(merged.enchants.total_levels() >= pick.enchants.total_levels());

    // Pociones y efectos
    assert!(potion_effect(ItemId::POTION_HEALING).is_some());
    let mut effects = Vec::new();
    add_effect(&mut effects, EffectKind::Regeneration, 10.0, 0);
    let healed = tick_effects(&mut effects, 1.0);
    assert!(healed > 0.2 && effects.len() == 1);

    // XP y logros
    let (lvl, pts) = add_xp(0, 0, 20);
    assert!(lvl >= 2 || pts > 0);
    let mut advs = Vec::new();
    assert!(unlock_advancement(&mut advs, AdvancementId::Enchanter));
    assert!(!unlock_advancement(&mut advs, AdvancementId::Enchanter));
}

#[test]
fn v2_redstone_network_tnt_explosion_and_farming() {
    use voxel_core::containers::detonate_explosion;
    use voxel_core::redstone::update_redstone_network;
    use voxel_core::simulation::{apply_bone_meal, random_tick_chunk_blocks};

    let mut world = VoxelWorldData::new();
    world.insert_chunk(ChunkColumn::new(0, 0));
    for z in 0..16 {
        for x in 0..16 {
            world.set_block(x, 60, z, BlockId::DIRT);
        }
    }
    world.set_block(2, 60, 2, BlockId::BEDROCK);
    world.set_block(3, 60, 2, BlockId::OBSIDIAN);

    // Circuito: palanca encendida -> cables -> lámpara + puerta + TNT
    world.set_block(5, 61, 5, BlockId::LEVER_ON);
    world.set_block(6, 61, 5, BlockId::REDSTONE_WIRE_OFF);
    world.set_block(7, 61, 5, BlockId::REDSTONE_WIRE_OFF);
    world.set_block(8, 61, 5, BlockId::REDSTONE_LAMP_OFF);
    world.set_block(7, 61, 6, BlockId::OAK_DOOR_CLOSED);
    world.set_block(7, 61, 4, BlockId::TNT);

    let rs = update_redstone_network(&mut world, [6, 61, 5], 8);
    assert_eq!(world.get_block(6, 61, 5), BlockId::REDSTONE_WIRE_ON);
    assert_eq!(world.get_block(8, 61, 5), BlockId::REDSTONE_LAMP_ON);
    assert_eq!(world.get_block(7, 61, 6), BlockId::OAK_DOOR_OPEN);
    assert!(rs.ignited_tnt.contains(&[7, 61, 4]));
    assert!(rs.activated_mechanism);

    // Explosión destruye tierra pero respeta bedrock y obsidiana
    let exp = detonate_explosion(&mut world, [2.5, 60.5, 2.5], 2.2);
    assert!(!exp.broken_blocks.is_empty());
    assert_eq!(world.get_block(2, 60, 2), BlockId::BEDROCK);
    assert_eq!(world.get_block(3, 60, 2), BlockId::OBSIDIAN);

    // Cultivo + polvo de hueso + ticks aleatorios
    world.set_block(10, 60, 10, BlockId::WATER);
    world.set_block(11, 60, 10, BlockId::FARMLAND);
    world.set_block(11, 61, 10, BlockId::WHEAT_0);
    assert!(apply_bone_meal(&mut world, [11, 61, 10], 7));
    assert_eq!(world.get_block(11, 61, 10), BlockId::WHEAT_1);
    assert!(apply_bone_meal(&mut world, [11, 61, 10], 8));
    assert_eq!(world.get_block(11, 61, 10), BlockId::WHEAT_2);
    let _ = random_tick_chunk_blocks(&mut world, 0, 0, 999);
}

#[test]
fn v2_mobs_trades_loot_and_xp_orbs() {
    use voxel_core::containers::{
        ChestState, execute_trade, populate_dungeon_loot,
    };
    use voxel_core::entities::{MobAction, MobKind, MobSim, XpOrbSim, step_mob_ex, step_xp_orb};

    let mut world = VoxelWorldData::new();
    world.insert_chunk(ChunkColumn::new(0, 0));
    for z in 0..16 {
        for x in 0..16 {
            world.set_block(x, 60, z, BlockId::GRASS_BLOCK);
        }
    }

    // Creeper explota tras agotar mecha cerca del jugador
    let mut creeper = MobSim::new(MobKind::Creeper, [5.5, 61.0, 5.5]);
    let mut exploded = false;
    for i in 0..50 {
        let out = step_mob_ex(&mut creeper, [6.5, 61.0, 5.5], false, &world, 0.04, i);
        if matches!(out.action, MobAction::Explode { .. }) {
            exploded = true;
            break;
        }
    }
    assert!(exploded && creeper.dead);

    // Esqueleto dispara flecha enemiga
    let mut skel = MobSim::new(MobKind::Skeleton, [2.5, 61.0, 5.5]);
    let out = step_mob_ex(&mut skel, [10.5, 61.0, 5.5], false, &world, 0.04, 1);
    assert!(matches!(out.action, MobAction::ShootArrow { .. }));

    // Oveja esquilada regenera lana sobre césped
    let mut sheep = MobSim::new(MobKind::Sheep, [5.5, 61.0, 5.5]);
    sheep.sheared = true;
    sheep.regrow_timer = 0.01;
    let _ = step_mob_ex(&mut sheep, [20.0, 61.0, 20.0], true, &world, 0.04, 2);
    assert!(!sheep.sheared);

    // Comercio con aldeano y botín de mazmorra
    let mut inv = Inventory::empty();
    inv.add_item(ItemId::WHEAT, 8);
    assert!(execute_trade(&mut inv, 0));
    assert_eq!(inv.count_item(ItemId::EMERALD), 1);

    let mut chest = ChestState::empty();
    populate_dungeon_loot(&mut chest, 1234, [10, 28, 12]);
    let filled = chest.slots.iter().filter(|s| s.is_some()).count();
    assert!(filled >= 5, "cofre de mazmorra demasiado vacío: {filled}");

    // Orbe XP atraído y recogido
    let mut orb = XpOrbSim::new([6.0, 61.2, 5.5], 5);
    let mut picked = false;
    for _ in 0..40 {
        if step_xp_orb(&mut orb, [5.5, 61.0, 5.5], &world, 0.04) {
            picked = true;
            break;
        }
    }
    assert!(picked);
}

#[test]
fn v2_commands_addons_wav_audio_and_lan_udp_loopback() {
    use voxel_core::addons::{load_addons_from_dir, write_example_addon};
    use voxel_core::audio_synth::{MusicTrackId, SfxId, synthesize_music_wav, synthesize_sfx_wav};
    use voxel_core::commands::{ParsedCommand, WeatherKind, parse_command};
    use voxel_core::net_lan::{LanEndpoint, LanPacket, decode_lan_packet, encode_lan_packet};
    use voxel_core::DimensionId;

    // Comandos
    assert!(matches!(parse_command("/help"), Ok(ParsedCommand::Help)));
    assert!(matches!(
        parse_command("/weather lluvia"),
        Ok(ParsedCommand::Weather(WeatherKind::Rain))
    ));
    assert!(matches!(
        parse_command("/give diamond_sword 1"),
        Ok(ParsedCommand::Give { item: ItemId::DIAMOND_SWORD, count: 1 })
    ));
    assert!(matches!(
        parse_command("/tp 10 80 -5"),
        Ok(ParsedCommand::Teleport { x: 10.0, y: 80.0, z: -5.0 })
    ));

    // Add-On JSON de ejemplo
    let dir = std::env::temp_dir().join("voxelcraft_test_addons_v2");
    let _ = std::fs::remove_dir_all(&dir);
    write_example_addon(&dir).unwrap();
    let reg = load_addons_from_dir(&dir, false);
    assert_eq!(reg.packs_loaded, 1);
    assert_eq!(reg.recipes_added, 3);
    let _ = std::fs::remove_dir_all(&dir);

    // WAV SFX y música
    for sfx in [SfxId::BlockBreak, SfxId::Explosion, SfxId::Enchant, SfxId::Thunder] {
        let wav = synthesize_sfx_wav(sfx);
        assert!(wav.len() > 200 && &wav[0..4] == b"RIFF" && &wav[8..12] == b"WAVE");
    }
    let music = synthesize_music_wav(MusicTrackId::Overworld);
    assert!(music.len() > 100_000 && &music[0..4] == b"RIFF");

    // Paquetes LAN + loopback UDP real
    let pkt = LanPacket::BlockEdit {
        pos: [1, 64, 2],
        block_id: BlockId::CHEST.0,
        dimension: DimensionId::Overworld,
    };
    let raw = encode_lan_packet(&pkt);
    assert!(matches!(decode_lan_packet(&raw), Some(LanPacket::BlockEdit { .. })));

    let mut host = LanEndpoint::host(0, "Mundo Test".into(), "Host".into()).unwrap();
    let port = host.local_port;
    let host_addr = format!("127.0.0.1:{port}").parse().unwrap();
    let mut client = LanEndpoint::join(host_addr, "Invitado".into()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(30));
    let (h_rx, _) = host.poll();
    assert!(h_rx.iter().any(|(_, p)| matches!(p, LanPacket::Hello { .. })));
    let client_addr = h_rx.iter().find_map(|(a, p)| matches!(p, LanPacket::Hello { .. }).then_some(*a)).unwrap();
    let cid = host.register_client(client_addr, "Invitado".into());
    host.send_to(
        client_addr,
        &LanPacket::Welcome {
            player_id: cid,
            seed: 99,
            ticks: 1000,
            dimension: DimensionId::Overworld,
            weather: WeatherKind::Clear,
            edits: Vec::new(),
        },
    );
    client.broadcast(&pkt);
    std::thread::sleep(std::time::Duration::from_millis(30));
    let (c_rx, _) = client.poll();
    assert!(c_rx.iter().any(|(_, p)| matches!(p, LanPacket::Welcome { .. })));
    let (h_rx2, _) = host.poll();
    assert!(h_rx2.iter().any(|(_, p)| matches!(p, LanPacket::BlockEdit { .. })));
}
