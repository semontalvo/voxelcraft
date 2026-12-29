use ahash::AHashMap;
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::image::{Image, ImageSampler, TextureAtlasLayout};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use voxel_core::atlas::load_atlas_with_pack;
use voxel_core::item_atlas::{ITEM_ATLAS_COLS, ITEM_TILE_PX, build_item_ui_atlas};
use voxel_core::mob_skins::{SKIN_PX, SkinKind, build_skin};

use crate::state::{GameConfig, GameSession};

/// Extensión de material PBR que repite tiles `32×32` de forma pixel-perfect para Greedy Meshing.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct VoxelAtlasExtension {}

impl MaterialExtension for VoxelAtlasExtension {
    fn fragment_shader() -> ShaderRef {
        "embedded://voxel_game/voxel_atlas.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_oit() -> bool {
        false
    }
}

pub type VoxelMaterial = ExtendedMaterial<StandardMaterial, VoxelAtlasExtension>;

/// Materiales y atlas compartidos por el terreno, inventario gráfico, HUD, avatar y mobs.
#[derive(Resource)]
pub struct VoxelMaterials {
    pub atlas_image: Handle<Image>,
    pub item_atlas_image: Handle<Image>,
    pub item_atlas_layout: Handle<TextureAtlasLayout>,
    pub opaque: Handle<VoxelMaterial>,
    pub cutout: Handle<VoxelMaterial>,
    pub water: Handle<VoxelMaterial>,
    pub emissive: Handle<VoxelMaterial>,
    pub skin_mats: AHashMap<SkinKind, Handle<StandardMaterial>>,
    pub hurt_mat: Handle<StandardMaterial>,
    pub drop_block_mat: Handle<StandardMaterial>,
    pub overrides_loaded: usize,
}

pub struct AtlasPlugin;

impl Plugin for AtlasPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "voxel_atlas.wesl");
        app.add_plugins(MaterialPlugin::<VoxelMaterial>::default())
            .add_systems(PreStartup, setup_atlas)
            .add_systems(Update, hot_reload_texture_pack);
    }
}

fn build_nearest_image(rgba: Vec<u8>, width: u32, height: u32) -> Image {
    let mut img = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    img
}

fn setup_atlas(
    mut commands: Commands,
    config: Res<GameConfig>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut voxel_materials: ResMut<Assets<VoxelMaterial>>,
    mut std_materials: ResMut<Assets<StandardMaterial>>,
) {
    let atlas = load_atlas_with_pack(config.pack_dir.as_deref());
    let item_atlas = build_item_ui_atlas(&atlas);
    let overrides_loaded = atlas.overrides_loaded;

    let atlas_image = images.add(build_nearest_image(atlas.rgba, atlas.width, atlas.height));
    let item_atlas_image = images.add(build_nearest_image(
        item_atlas.rgba,
        item_atlas.width,
        item_atlas.height,
    ));
    let item_atlas_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(ITEM_TILE_PX),
        ITEM_ATLAS_COLS,
        ITEM_ATLAS_COLS,
        None,
        None,
    ));

    let opaque = voxel_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color_texture: Some(atlas_image.clone()),
            alpha_mode: AlphaMode::Opaque,
            perceptual_roughness: 0.96,
            reflectance: 0.04,
            ..default()
        },
        extension: VoxelAtlasExtension::default(),
    });

    let cutout = voxel_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color_texture: Some(atlas_image.clone()),
            alpha_mode: AlphaMode::Mask(0.5),
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.96,
            reflectance: 0.02,
            ..default()
        },
        extension: VoxelAtlasExtension::default(),
    });

    let water = voxel_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.74),
            base_color_texture: Some(atlas_image.clone()),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.14,
            reflectance: 0.45,
            ..default()
        },
        extension: VoxelAtlasExtension::default(),
    });

    let emissive = voxel_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color_texture: Some(atlas_image.clone()),
            emissive: LinearRgba::rgb(2.0, 1.55, 1.0),
            emissive_texture: Some(atlas_image.clone()),
            alpha_mode: AlphaMode::Opaque,
            perceptual_roughness: 0.85,
            ..default()
        },
        extension: VoxelAtlasExtension::default(),
    });

    let mut skin_mats = AHashMap::new();
    for &kind in SkinKind::ALL {
        let rgba = build_skin(kind);
        let tex = images.add(build_nearest_image(rgba, SKIN_PX, SKIN_PX));
        let mat = match kind {
            SkinKind::Slime => std_materials.add(StandardMaterial {
                base_color_texture: Some(tex),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.3,
                ..default()
            }),
            SkinKind::BlazeSpirit => std_materials.add(StandardMaterial {
                base_color_texture: Some(tex.clone()),
                emissive: LinearRgba::rgb(1.4, 0.85, 0.2),
                emissive_texture: Some(tex),
                perceptual_roughness: 0.5,
                ..default()
            }),
            SkinKind::EndCrystal => std_materials.add(StandardMaterial {
                base_color_texture: Some(tex.clone()),
                emissive: LinearRgba::rgb(1.8, 0.4, 2.0),
                emissive_texture: Some(tex),
                alpha_mode: AlphaMode::Mask(0.5),
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
            SkinKind::VoidStalker => std_materials.add(StandardMaterial {
                base_color_texture: Some(tex),
                perceptual_roughness: 0.85,
                ..default()
            }),
            _ => std_materials.add(StandardMaterial {
                base_color_texture: Some(tex),
                perceptual_roughness: 0.88,
                reflectance: 0.05,
                ..default()
            }),
        };
        skin_mats.insert(kind, mat);
    }

    let hurt_mat = std_materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.20, 0.20),
        emissive: LinearRgba::rgb(1.0, 0.12, 0.12),
        ..default()
    });

    let drop_block_mat = std_materials.add(StandardMaterial {
        base_color_texture: Some(atlas_image.clone()),
        alpha_mode: AlphaMode::Mask(0.5),
        perceptual_roughness: 0.88,
        ..default()
    });

    commands.insert_resource(VoxelMaterials {
        atlas_image,
        item_atlas_image,
        item_atlas_layout,
        opaque,
        cutout,
        water,
        emissive,
        skin_mats,
        hurt_mat,
        drop_block_mat,
        overrides_loaded,
    });
}

/// Recarga en caliente el texture pack externo con `F9` (libera `F5` para la cámara).
pub fn reload_texture_pack(
    config: &GameConfig,
    voxel_mats: &mut VoxelMaterials,
    images: &mut Assets<Image>,
) -> usize {
    let atlas = load_atlas_with_pack(config.pack_dir.as_deref());
    let item_atlas = build_item_ui_atlas(&atlas);
    voxel_mats.overrides_loaded = atlas.overrides_loaded;

    if let Some(mut existing) = images.get_mut(&voxel_mats.atlas_image) {
        *existing = build_nearest_image(atlas.rgba, atlas.width, atlas.height);
    }
    if let Some(mut existing_items) = images.get_mut(&voxel_mats.item_atlas_image) {
        *existing_items =
            build_nearest_image(item_atlas.rgba, item_atlas.width, item_atlas.height);
    }
    atlas.overrides_loaded
}

fn hot_reload_texture_pack(
    keys: Res<ButtonInput<KeyCode>>,
    config: Res<GameConfig>,
    mut voxel_mats: ResMut<VoxelMaterials>,
    mut images: ResMut<Assets<Image>>,
    mut session: ResMut<GameSession>,
) {
    if !keys.just_pressed(KeyCode::F9) {
        return;
    }
    let count = reload_texture_pack(&config, &mut voxel_mats, &mut images);
    session.notify(format!("Atlas 32×32 recargado ({count} texturas externas)"));
}
