//! Partículas 3D ligeras, lluvia dinámica y ciclo meteorológico (despejado / lluvia / tormenta).

use bevy::prelude::*;
use voxel_core::DimensionId;
use voxel_core::audio_synth::SfxId;
use voxel_core::commands::WeatherKind;

use crate::state::{
    AppScreen, GameSession, PlaySfxMessage, Player, SpawnParticlesMessage, WorldProgress,
};

#[derive(Component)]
struct Particle {
    vel: Vec3,
    life: f32,
    gravity: f32,
}

#[derive(Component)]
struct RainDrop;

#[derive(Resource)]
struct ParticleAssets {
    cube: Handle<Mesh>,
}

pub struct ParticlesPlugin;

impl Plugin for ParticlesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_particle_assets).add_systems(
            Update,
            (
                spawn_particles_system,
                step_particles,
                step_weather_cycle,
                step_rain_drops,
            ),
        );
    }
}

fn setup_particle_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cube = meshes.add(Cuboid::new(0.11, 0.11, 0.11));
    let drop_mesh = meshes.add(Cuboid::new(0.035, 0.65, 0.035));
    let rain_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.62, 0.78, 1.0, 0.55),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    for i in 0..72 {
        let fx = ((i * 37) % 28) as f32 - 14.0;
        let fy = ((i * 19) % 18) as f32;
        let fz = ((i * 53) % 28) as f32 - 14.0;
        commands.spawn((
            Mesh3d(drop_mesh.clone()),
            MeshMaterial3d(rain_mat.clone()),
            Transform::from_xyz(fx, 80.0 + fy, fz),
            Visibility::Hidden,
            RainDrop,
        ));
    }
    commands.insert_resource(ParticleAssets { cube });
}

fn spawn_particles_system(
    mut commands: Commands,
    assets: Option<Res<ParticleAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut reader: MessageReader<SpawnParticlesMessage>,
) {
    let Some(assets) = assets else {
        reader.clear();
        return;
    };
    let mut seed = 1337u32;
    let mut next_f = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((seed >> 8) as f32 / 16_777_216.0) * 2.0 - 1.0
    };
    for msg in reader.read() {
        let mat = materials.add(StandardMaterial {
            base_color: msg.color,
            emissive: LinearRgba::from(msg.color) * 0.25,
            unlit: true,
            ..default()
        });
        let n = msg.count.min(28);
        for _ in 0..n {
            let offset = Vec3::new(next_f(), next_f(), next_f()) * msg.spread;
            let vel = Vec3::new(next_f(), next_f().abs() + 0.35, next_f()) * msg.speed;
            commands.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(msg.pos + offset),
                Particle {
                    vel,
                    life: 0.45 + next_f().abs() * 0.35,
                    gravity: 14.0,
                },
            ));
        }
    }
}

fn step_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Particle)>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, mut p) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        p.vel.y -= p.gravity * dt;
        tf.translation += p.vel * dt;
        let s = (p.life * 2.0).clamp(0.1, 1.0);
        tf.scale = Vec3::splat(s);
    }
}

fn step_weather_cycle(
    time: Res<Time>,
    progress: Res<WorldProgress>,
    mut session: ResMut<GameSession>,
    mut sfx: MessageWriter<PlaySfxMessage>,
) {
    let dt = time.delta_secs();
    session.camera_shake = (session.camera_shake - dt * 2.8).max(0.0);
    session.lightning_flash = (session.lightning_flash - dt * 4.0).max(0.0);
    if session.screen != AppScreen::Playing || progress.dimension != DimensionId::Overworld {
        return;
    }
    session.weather_timer -= dt;
    if session.weather_timer <= 0.0 {
        session.weather = match session.weather {
            WeatherKind::Clear => {
                session.weather_timer = 75.0;
                WeatherKind::Rain
            }
            WeatherKind::Rain => {
                session.weather_timer = 45.0;
                WeatherKind::Thunder
            }
            WeatherKind::Thunder => {
                session.weather_timer = 190.0;
                WeatherKind::Clear
            }
        };
    }
    if session.weather == WeatherKind::Thunder {
        let roll = ((time.elapsed_secs() * 97.3).sin().abs() * 1000.0) as u32;
        if roll == 7 && session.lightning_flash <= 0.01 {
            session.lightning_flash = 1.0;
            session.camera_shake = session.camera_shake.max(0.28);
            sfx.write(PlaySfxMessage::global(SfxId::Thunder));
        }
    }
}

fn step_rain_drops(
    time: Res<Time>,
    session: Res<GameSession>,
    progress: Res<WorldProgress>,
    assets: Option<Res<ParticleAssets>>,
    player_q: Query<&Player>,
    mut drops_q: Query<(&mut Transform, &mut Visibility), With<RainDrop>>,
) {
    let _ = assets;
    let raining = session.screen == AppScreen::Playing
        && progress.dimension == DimensionId::Overworld
        && matches!(session.weather, WeatherKind::Rain | WeatherKind::Thunder);
    let center = player_q
        .single()
        .map(|p| Vec3::new(p.body.pos[0], p.body.pos[1], p.body.pos[2]))
        .unwrap_or(Vec3::ZERO);
    let dt = time.delta_secs();
    for (mut tf, mut vis) in &mut drops_q {
        if !raining {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        tf.translation.y -= 26.0 * dt;
        if tf.translation.y < center.y - 2.0
            || (tf.translation.x - center.x).abs() > 16.0
            || (tf.translation.z - center.z).abs() > 16.0
        {
            let h = ((tf.translation.x * 13.7 + time.elapsed_secs() * 31.1).sin().fract()).abs();
            let h2 = ((tf.translation.z * 19.3 + time.elapsed_secs() * 17.7).cos().fract()).abs();
            tf.translation.x = center.x + (h * 28.0 - 14.0);
            tf.translation.z = center.z + (h2 * 28.0 - 14.0);
            tf.translation.y = center.y + 14.0 + h * 10.0;
        }
    }
}
