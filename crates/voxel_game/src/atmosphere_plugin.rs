use std::f32::consts::TAU;

use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

use crate::state::{GameConfig, GameSession, Player, PlayerCamera};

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
        // 0 ticks = 06:00, 6000 = 12:00, 12000 = 18:00, 18000 = 00:00
        let total_minutes = ((tod as f64 / 24_000.0) * 1440.0 + 360.0) as u64 % 1440;
        format!("{:02}:{:02}", total_minutes / 60, total_minutes % 60)
    }
}

#[derive(Component)]
struct SunLight;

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
            .add_systems(Startup, setup_sun)
            .add_systems(Update, (toggle_time_scale, update_atmosphere));
    }
}

fn setup_sun(mut commands: Commands) {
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
}

fn toggle_time_scale(
    keys: Res<ButtonInput<KeyCode>>,
    mut clock: ResMut<WorldClock>,
    mut session: ResMut<GameSession>,
) {
    if keys.just_pressed(KeyCode::KeyT) {
        clock.time_scale = if clock.time_scale < 2.0 { 25.0 } else { 1.0 };
        session.notify(format!("Velocidad del día: {:.0}×", clock.time_scale));
    }
}

fn update_atmosphere(
    clock: Res<WorldClock>,
    config: Res<GameConfig>,
    player_q: Query<&Player>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut fog_q: Query<&mut DistanceFog, With<PlayerCamera>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
) {
    let tod = clock.time_of_day() as f32 / 24_000.0;
    // Ángulo solar: 0.0 = amanecer, 0.25 = mediodía, 0.5 = atardecer, 0.75 = medianoche.
    let angle = tod * TAU;
    let sun_y = angle.sin();
    let daylight = ((sun_y + 0.15) / 0.55).clamp(0.0, 1.0);
    let sunset = (1.0 - (sun_y * 4.0).abs()).clamp(0.0, 1.0);

    let day_sky = Vec3::new(0.49, 0.72, 0.98);
    let night_sky = Vec3::new(0.04, 0.05, 0.12);
    let sunset_sky = Vec3::new(0.95, 0.52, 0.28);

    let mut sky = night_sky.lerp(day_sky, daylight).lerp(sunset_sky, sunset * 0.58);

    let underwater = player_q
        .single()
        .map(|p| p.body.eye_in_water)
        .unwrap_or(false);
    if underwater {
        sky = Vec3::new(0.08, 0.28, 0.56);
    }

    clear.0 = Color::srgb(sky.x, sky.y, sky.z);
    ambient.brightness = if underwater {
        220.0
    } else {
        110.0 + daylight * 320.0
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

    let far = (config.render_distance * 16) as f32;
    if let Ok(mut fog) = fog_q.single_mut() {
        fog.color = Color::srgb(sky.x, sky.y, sky.z);
        fog.falloff = if underwater {
            FogFalloff::Linear {
                start: 1.5,
                end: 24.0,
            }
        } else {
            FogFalloff::Linear {
                start: far * 0.52,
                end: far * 0.98,
            }
        };
    }
}
