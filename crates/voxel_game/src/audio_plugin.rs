//! Audio 3D espacial y música ambiental procedural (100 % original, sin archivos externos).

use ahash::AHashMap;
use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings, SpatialListener, Volume};
use bevy::prelude::*;
use voxel_core::DimensionId;
use voxel_core::audio_synth::{MusicTrackId, SfxId, synthesize_music_wav, synthesize_sfx_wav};
use voxel_core::block::BlockId;

use crate::state::{
    AppScreen, GameSession, PlaySfxMessage, Player, PlayerCamera, UiMode, WorldProgress,
};
use crate::window_plugin::AppSettings;
use crate::world_plugin::WorldResource;

#[derive(Resource)]
struct SoundBank {
    sfx: AHashMap<SfxId, Handle<AudioSource>>,
    music: AHashMap<MusicTrackId, Handle<AudioSource>>,
}

#[derive(Component)]
struct MusicEntity(MusicTrackId);

#[derive(Resource, Default)]
struct FootstepTimer(f32);

pub struct AudioGamePlugin;

impl Plugin for AudioGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FootstepTimer>()
            .add_systems(Startup, setup_sound_bank)
            .add_systems(
                Update,
                (
                    ensure_spatial_listener,
                    play_sfx_messages,
                    manage_background_music,
                    step_footstep_audio,
                ),
            );
    }
}

fn setup_sound_bank(mut commands: Commands, mut audio_assets: ResMut<Assets<AudioSource>>) {
    let mut sfx = AHashMap::new();
    for &id in SfxId::ALL {
        let wav = synthesize_sfx_wav(id);
        let handle = audio_assets.add(AudioSource { bytes: wav.into() });
        sfx.insert(id, handle);
    }
    let mut music = AHashMap::new();
    for &track in MusicTrackId::ALL {
        let wav = synthesize_music_wav(track);
        let handle = audio_assets.add(AudioSource { bytes: wav.into() });
        music.insert(track, handle);
    }
    commands.insert_resource(SoundBank { sfx, music });
}

fn ensure_spatial_listener(
    mut commands: Commands,
    cam_q: Query<Entity, (With<PlayerCamera>, Without<SpatialListener>)>,
) {
    for entity in &cam_q {
        commands.entity(entity).insert(SpatialListener::new(0.4));
    }
}

fn play_sfx_messages(
    mut commands: Commands,
    bank: Option<Res<SoundBank>>,
    settings: Res<AppSettings>,
    mut reader: MessageReader<PlaySfxMessage>,
) {
    let Some(bank) = bank else {
        reader.clear();
        return;
    };
    let master = settings.0.master_volume.clamp(0.0, 1.0);
    for msg in reader.read() {
        if master <= 0.001 {
            continue;
        }
        let Some(handle) = bank.sfx.get(&msg.id) else {
            continue;
        };
        let vol = (msg.volume * master).clamp(0.0, 1.0);
        let mut pb = PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(vol))
            .with_speed(msg.pitch.clamp(0.5, 2.0));
        if let Some(pos) = msg.pos {
            pb = pb.with_spatial(true);
            commands.spawn((
                AudioPlayer::new(handle.clone()),
                pb,
                Transform::from_translation(pos),
            ));
        } else {
            commands.spawn((AudioPlayer::new(handle.clone()), pb));
        }
    }
}

fn manage_background_music(
    mut commands: Commands,
    bank: Option<Res<SoundBank>>,
    session: Res<GameSession>,
    progress: Res<WorldProgress>,
    settings: Res<AppSettings>,
    mut music_q: Query<(Entity, &MusicEntity, Option<&mut bevy::audio::AudioSink>)>,
) {
    let Some(bank) = bank else {
        return;
    };
    let desired = match session.screen {
        AppScreen::MainMenu | AppScreen::WorldSelect | AppScreen::LanMenu | AppScreen::Settings { .. } => {
            MusicTrackId::Menu
        }
        AppScreen::Ending => MusicTrackId::Menu,
        AppScreen::Playing => match progress.dimension {
            DimensionId::Overworld => MusicTrackId::Overworld,
            DimensionId::Nether => MusicTrackId::Nether,
            DimensionId::End => {
                if progress.dragon_defeated {
                    MusicTrackId::Menu
                } else {
                    MusicTrackId::EndBoss
                }
            }
        },
    };
    let target_vol = (settings.0.master_volume * settings.0.music_volume * 0.45).clamp(0.0, 1.0);
    let mut found = false;
    for (entity, me, sink) in &mut music_q {
        if me.0 == desired && !found {
            found = true;
            if let Some(mut s) = sink {
                s.set_volume(Volume::Linear(target_vol));
            }
        } else {
            commands.entity(entity).despawn();
        }
    }
    if !found && let Some(handle) = bank.music.get(&desired) {
        commands.spawn((
            AudioPlayer::new(handle.clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(target_vol)),
            MusicEntity(desired),
        ));
    }
}

fn step_footstep_audio(
    time: Res<Time>,
    session: Res<GameSession>,
    world: Res<WorldResource>,
    player_q: Query<&Player>,
    mut timer: ResMut<FootstepTimer>,
    mut sfx: MessageWriter<PlaySfxMessage>,
) {
    if session.screen != AppScreen::Playing || session.ui_mode != UiMode::Playing {
        return;
    }
    let Ok(player) = player_q.single() else {
        return;
    };
    let horiz = player.body.vel[0].hypot(player.body.vel[2]);
    if !player.body.on_ground || player.body.flying || horiz < 0.7 || player.body.sneaking {
        timer.0 = 0.08;
        return;
    }
    timer.0 -= time.delta_secs();
    if timer.0 <= 0.0 {
        let below = world.data.get_block(
            player.body.pos[0].floor() as i32,
            (player.body.pos[1] - 0.15).floor() as i32,
            player.body.pos[2].floor() as i32,
        );
        let id = match below {
            BlockId::GRASS_BLOCK | BlockId::OAK_LEAVES | BlockId::BIRCH_LEAVES | BlockId::SPRUCE_LEAVES | BlockId::WOOL_WHITE => {
                SfxId::StepGrass
            }
            BlockId::SAND | BlockId::GRAVEL | BlockId::SOUL_SAND | BlockId::SNOW_BLOCK => SfxId::StepSand,
            BlockId::OAK_PLANKS | BlockId::OAK_LOG | BlockId::BIRCH_PLANKS | BlockId::CHEST | BlockId::OAK_SLAB => {
                SfxId::StepWood
            }
            _ => SfxId::StepStone,
        };
        sfx.write(PlaySfxMessage {
            id,
            pos: None,
            volume: 0.36,
            pitch: 0.92 + (time.elapsed_secs() * 17.3).fract() * 0.18,
        });
        timer.0 = if player.body.sprinting { 0.27 } else { 0.38 };
    }
}
