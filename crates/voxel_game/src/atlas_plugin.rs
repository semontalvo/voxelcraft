use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::image::{Image, ImageSampler};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use voxel_core::atlas::load_atlas_with_pack;

use crate::state::{GameConfig, GameSession};

/// Extensión de material PBR que repite tiles `16×16` de forma pixel-perfect para Greedy Meshing.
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

/// Materiales compartidos por todos los subchunks para minimizar draw calls y cambios de pipeline.
#[derive(Resource)]
pub struct VoxelMaterials {
    pub atlas_image: Handle<Image>,
    pub opaque: Handle<VoxelMaterial>,
    pub cutout: Handle<VoxelMaterial>,
    pub water: Handle<VoxelMaterial>,
    pub emissive: Handle<VoxelMaterial>,
    pub overrides_loaded: usize,
}

pub struct AtlasPlugin;

impl Plugin for AtlasPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "voxel_atlas.wesl");
        app.add_plugins(MaterialPlugin::<VoxelMaterial>::default())
            .add_systems(Startup, setup_atlas)
            .add_systems(Update, hot_reload_texture_pack);
    }
}

fn build_bevy_atlas_image(rgba: Vec<u8>, width: u32, height: u32) -> Image {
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
    mut materials: ResMut<Assets<VoxelMaterial>>,
) {
    let atlas = load_atlas_with_pack(config.pack_dir.as_deref());
    let overrides_loaded = atlas.overrides_loaded;
    let image = build_bevy_atlas_image(atlas.rgba, atlas.width, atlas.height);
    let atlas_image = images.add(image);

    let opaque = materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color_texture: Some(atlas_image.clone()),
            alpha_mode: AlphaMode::Opaque,
            perceptual_roughness: 0.96,
            reflectance: 0.04,
            ..default()
        },
        extension: VoxelAtlasExtension::default(),
    });

    let cutout = materials.add(ExtendedMaterial {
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

    let water = materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.72),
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

    let emissive = materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color_texture: Some(atlas_image.clone()),
            emissive: LinearRgba::rgb(1.9, 1.5, 0.95),
            emissive_texture: Some(atlas_image.clone()),
            alpha_mode: AlphaMode::Opaque,
            perceptual_roughness: 0.85,
            ..default()
        },
        extension: VoxelAtlasExtension::default(),
    });

    commands.insert_resource(VoxelMaterials {
        atlas_image,
        opaque,
        cutout,
        water,
        emissive,
        overrides_loaded,
    });
}

/// Permite recargar en caliente el paquete de texturas externo con `F5`.
fn hot_reload_texture_pack(
    keys: Res<ButtonInput<KeyCode>>,
    config: Res<GameConfig>,
    mut voxel_mats: ResMut<VoxelMaterials>,
    mut images: ResMut<Assets<Image>>,
    mut session: ResMut<GameSession>,
) {
    if !keys.just_pressed(KeyCode::F5) {
        return;
    }
    let atlas = load_atlas_with_pack(config.pack_dir.as_deref());
    voxel_mats.overrides_loaded = atlas.overrides_loaded;
    let new_img = build_bevy_atlas_image(atlas.rgba, atlas.width, atlas.height);
    if let Some(mut existing) = images.get_mut(&voxel_mats.atlas_image) {
        *existing = new_img;
    }
    session.notify(format!(
        "Atlas recargado ({} texturas externas)",
        atlas.overrides_loaded
    ));
}
