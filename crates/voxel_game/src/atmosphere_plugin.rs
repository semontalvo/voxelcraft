use std::f32::consts::TAU;

use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use voxel_core::DimensionId;

use crate::state::{GameConfig, GameSession, Player, PlayerCamera, WorldProgress};

/// Reloj del mundo estilo Minecraft (24,000 ticks = 20 minutos en tiempo real a 1x).
#[derive(Resource)]
pub struct WorldClock {
    pub ticks: u64,
    pub time_scale: f32,
    tick_frac: f32,
}

impl Default for WorldClock {
    fn default() -> Self {
        Self {
            ticks: 1000, // mañana despejada
            time_scale: 1.0,
            tick_frac: 0.0,
        }
    }
}

impl WorldClock {
    pub fn day(&self) -> u64 {
        self.ticks / 24_000 + 1
    }

    pub fn time_of_day(&self) -> u64 {
        self.ticks % 24_000
    }

    pub fn advance_fixed(&mut self) {
        self.tick_frac += self.time_scale;
        let whole = self.tick_frac.floor() as u64;
        if whole > 0 {
            self.ticks += whole;
            self.tick_frac -= whole as f32;
        }
    }

    pub fn clock_label(&self) -> String {
        let tod = self.time_of_day();
        let total_minutes = ((tod as f64 / 24_000.0) * 1440.0 + 360.0) as u64 % 1440;
        format!("{:02}:{:02}", total_minutes / 60, total_minutes % 60)
    }
}

#[derive(Component)]
struct SunLight;

#[derive(Component)]
struct CloudBlock;

#[derive(Component)]
struct MoonQuad;

pub struct AtmospherePlugin;

impl Plugin for AtmospherePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldClock>()
            .insert_resource(ClearColor(Color::srgb(0.49, 0.72, 0.98)))
            .insert_resource(GlobalAmbientLight {
                color: Color::WHITE,
                brightness: 320.0,
                affects_lightmapped_meshes: true,
            })
            .add_systems(Startup, (setup_sun, setup_clouds))
            .add_systems(Update, (toggle_time_scale, update_atmosphere, drift_clouds));
    }
}

fn setup_sun(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.spawn((
        DirectionalLight {
            illuminance: 10_000.0,
            color: Color::srgb(1.0, 0.97, 0.90),
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.5, 0.0)),
        SunLight,
    ));
    let moon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.95, 1.0),
        emissive: LinearRgba::rgb(0.75, 0.82, 1.0),
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(10.0, 10.0, 10.0))),
        MeshMaterial3d(moon_mat),
        Transform::from_xyz(0.0, 160.0, 0.0),
        MoonQuad,
    ));
}

fn setup_clouds(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cloud_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.96, 0.98, 1.0, 0.72),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let cloud_mesh = meshes.add(Cuboid::new(18.0, 2.4, 12.0));
    for i in 0..18 {
        let fx = ((i * 53) % 220) as f32 - 110.0;
        let fz = ((i * 89) % 220) as f32 - 110.0;
        commands.spawn((
            Mesh3d(cloud_mesh.clone()),
            MeshMaterial3d(cloud_mat.clone()),
            Transform::from_xyz(fx, 148.0 + (i % 3) as f32 * 2.0, fz),
            CloudBlock,
        ));
    }
}

fn drift_clouds(
    time: Res<Time>,
    progress: Res<WorldProgress>,
    player_q: Query<&Player>,
    mut clouds_q: Query<(&mut Transform, &mut Visibility), With<CloudBlock>>,
) {
    let in_overworld = progress.dimension == DimensionId::Overworld;
    let center = player_q
        .single()
        .map(|p| Vec2::new(p.body.pos[0], p.body.pos[2]))
        .unwrap_or(Vec2::ZERO);
    let dt = time.delta_secs();
    for (mut tf, mut vis) in &mut clouds_q {
        *vis = if in_overworld {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if !in_overworld {
            continue;
        }
        tf.translation.x += dt * 1.4;
        if tf.translation.x - center.x > 110.0 {
            tf.translation.x -= 220.0;
        } else if tf.translation.x - center.x < -110.0 {
            tf.translation.x += 220.0;
        }
        if tf.translation.z - center.y > 110.0 {
            tf.translation.z -= 220.0;
        } else if tf.translation.z - center.y < -110.0 {
            tf.translation.z += 220.0;
        }
    }
}

fn toggle_time_scale(
    keys: Res<ButtonInput<KeyCode>>,
    mut clock: ResMut<WorldClock>,
    mut session: ResMut<GameSession>,
) {
    if session.ui_mode == crate::state::UiMode::Playing && keys.just_pressed(KeyCode::F8) {
        clock.time_scale = if clock.time_scale < 2.0 { 25.0 } else { 1.0 };
        session.notify(format!("Velocidad del día: {:.0}×", clock.time_scale));
    }
}

fn update_atmosphere(
    clock: Res<WorldClock>,
    config: Res<GameConfig>,
    progress: Res<WorldProgress>,
    session: Res<GameSession>,
    player_q: Query<&Player>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), (With<SunLight>, Without<MoonQuad>)>,
    mut moon_q: Query<(&mut Transform, &mut Visibility), With<MoonQuad>>,
    mut fog_q: Query<&mut DistanceFog, With<PlayerCamera>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
) {
    let far = (config.render_distance * 16) as f32;

    if let Ok((_, mut mvis)) = moon_q.single_mut() {
        *mvis = if progress.dimension == DimensionId::Overworld {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    match progress.dimension {
        DimensionId::Nether => {
            let sky = Color::srgb(0.24, 0.05, 0.04);
            clear.0 = sky;
            ambient.brightness = 280.0;
            ambient.color = Color::srgb(1.0, 0.56, 0.42);
            if let Ok((mut light, mut tf)) = sun_q.single_mut() {
                tf.rotation = Quat::from_euler(EulerRot::YXZ, 0.4, -0.7, 0.0);
                light.illuminance = 1_800.0;
                light.color = Color::srgb(1.0, 0.52, 0.34);
            }
            if let Ok(mut fog) = fog_q.single_mut() {
                fog.color = sky;
                fog.falloff = FogFalloff::Linear {
                    start: 14.0,
                    end: (far * 0.65).max(52.0),
                };
            }
            return;
        }
        DimensionId::End => {
            let sky = Color::srgb(0.05, 0.03, 0.09);
            clear.0 = sky;
            ambient.brightness = 260.0;
            ambient.color = Color::srgb(0.84, 0.72, 1.0);
            if let Ok((mut light, mut tf)) = sun_q.single_mut() {
                tf.rotation = Quat::from_euler(EulerRot::YXZ, -0.6, -0.85, 0.0);
                light.illuminance = 3_600.0;
                light.color = Color::srgb(0.88, 0.78, 1.0);
            }
            if let Ok(mut fog) = fog_q.single_mut() {
                fog.color = sky;
                fog.falloff = FogFalloff::Linear {
                    start: far * 0.42,
                    end: far * 0.98,
                };
            }
            return;
        }
        DimensionId::Overworld => {}
    }

    let tod = clock.time_of_day() as f32 / 24_000.0;
    let angle = tod * TAU;
    let sun_y = angle.sin();
    let daylight = ((sun_y + 0.15) / 0.55).clamp(0.0, 1.0);
    let sunset = (1.0 - (sun_y * 4.0).abs()).clamp(0.0, 1.0);

    // Fase lunar (8 noches) modulando escala aparente de la luna.
    let moon_phase = (clock.day() % 8) as f32;
    let moon_scale = 0.45 + (1.0 - ((moon_phase - 4.0).abs() / 4.0)) * 0.7;
    if let Ok((mut mtf, _)) = moon_q.single_mut() {
        let ppos = player_q
            .single()
            .map(|p| Vec3::new(p.body.pos[0], p.body.pos[1], p.body.pos[2]))
            .unwrap_or(Vec3::ZERO);
        let moon_angle = angle + std::f32::consts::PI;
        mtf.translation = ppos + Vec3::new(moon_angle.cos() * 140.0, moon_angle.sin() * 140.0, -40.0);
        mtf.scale = Vec3::new(moon_scale, 1.0, 1.0);
    }

    let day_sky = Vec3::new(0.49, 0.72, 0.98);
    let night_sky = Vec3::new(0.04, 0.05, 0.12);
    let sunset_sky = Vec3::new(0.95, 0.52, 0.28);
    let mut sky = night_sky.lerp(day_sky, daylight).lerp(sunset_sky, sunset * 0.58);

    // Oscurecimiento por lluvia/tormenta + destello de relámpago.
    match session.weather {
        voxel_core::commands::WeatherKind::Rain => sky *= 0.62,
        voxel_core::commands::WeatherKind::Thunder => sky *= 0.42,
        voxel_core::commands::WeatherKind::Clear => {}
    }
    if session.lightning_flash > 0.01 {
        sky = sky.lerp(Vec3::new(0.92, 0.95, 1.0), session.lightning_flash * 0.7);
    }

    let underwater = player_q
        .single()
        .map(|p| p.body.eye_in_water)
        .unwrap_or(false);
    if underwater {
        sky = Vec3::new(0.08, 0.28, 0.56);
    }
    let night_vision = voxel_core::rpg::has_effect(
        &session.active_effects,
        voxel_core::rpg::EffectKind::NightVision,
    );

    clear.0 = Color::srgb(sky.x, sky.y, sky.z);
    ambient.brightness = if underwater {
        220.0
    } else if night_vision {
        560.0
    } else {
        115.0 + daylight * 320.0 + session.lightning_flash * 500.0
    };
    ambient.color = if daylight > 0.2 {
        Color::srgb(1.0, 0.98, 0.94)
    } else {
        Color::srgb(0.48, 0.58, 0.90)
    };

    if let Ok((mut light, mut tf)) = sun_q.single_mut() {
        let pitch = -(angle.max(0.0).min(std::f32::consts::PI));
        tf.rotation = Quat::from_euler(EulerRot::YXZ, 0.55, pitch - 0.18, 0.0);
        light.illuminance = 600.0 + daylight * 12_000.0;
        let lc = Vec3::new(0.45, 0.55, 0.85)
            .lerp(Vec3::new(1.0, 0.97, 0.90), daylight)
            .lerp(Vec3::new(1.0, 0.65, 0.36), sunset * 0.65);
        light.color = Color::srgb(lc.x, lc.y, lc.z);
    }

    if let Ok(mut fog) = fog_q.single_mut() {
        fog.color = Color::srgb(sky.x, sky.y, sky.z);
        fog.falloff = if underwater {
            FogFalloff::Linear {
                start: 1.5,
                end: 24.0,
            }
        } else {
            let rain_mult = if session.weather == voxel_core::commands::WeatherKind::Clear { 1.0 } else { 0.72 };
            FogFalloff::Linear {
                start: far * 0.52 * rain_mult,
                end: far * 0.98 * rain_mult,
            }
        };
    }
}
