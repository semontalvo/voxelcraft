//! Sintetizador procedural 100 % original de efectos de sonido (SFX) y música ambiental en WAV PCM 16-bit.

pub const SAMPLE_RATE: u32 = 22_050;

/// Efectos de sonido de juego.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum SfxId {
    StepGrass,
    StepStone,
    StepWood,
    StepSand,
    BlockBreak,
    BlockPlace,
    ToolBreak,
    Hit,
    PlayerHurt,
    Eat,
    Drink,
    Splash,
    Explosion,
    FuseHiss,
    BowShoot,
    OrbPickup,
    LevelUp,
    Portal,
    DoorToggle,
    ChestOpen,
    AnvilUse,
    Enchant,
    Thunder,
    UiClick,
    MobZombie,
    MobAnimal,
    DragonRoar,
}

impl SfxId {
    pub const ALL: &[Self] = &[
        Self::StepGrass,
        Self::StepStone,
        Self::StepWood,
        Self::StepSand,
        Self::BlockBreak,
        Self::BlockPlace,
        Self::ToolBreak,
        Self::Hit,
        Self::PlayerHurt,
        Self::Eat,
        Self::Drink,
        Self::Splash,
        Self::Explosion,
        Self::FuseHiss,
        Self::BowShoot,
        Self::OrbPickup,
        Self::LevelUp,
        Self::Portal,
        Self::DoorToggle,
        Self::ChestOpen,
        Self::AnvilUse,
        Self::Enchant,
        Self::Thunder,
        Self::UiClick,
        Self::MobZombie,
        Self::MobAnimal,
        Self::DragonRoar,
    ];
}

/// Pistas musicales ambientales en bucle.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum MusicTrackId {
    Menu,
    Overworld,
    Nether,
    EndBoss,
}

impl MusicTrackId {
    pub const ALL: &[Self] = &[Self::Menu, Self::Overworld, Self::Nether, Self::EndBoss];
}

/// Codifica muestras mono `i16` en un archivo WAV PCM estándar en memoria.
pub fn encode_wav_i16(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes());  // PCM format
    out.extend_from_slice(&1u16.to_le_bytes());  // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes());  // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

struct Rng(u32);
impl Rng {
    fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.0 >> 8) as f32 / 16_777_216.0) * 2.0 - 1.0
    }
}

#[inline]
fn to_i16(x: f32) -> i16 {
    (x.clamp(-0.98, 0.98) * 32_767.0) as i16
}

fn synth_samples(duration: f32, mut f: impl FnMut(f32, f32, &mut Rng) -> f32) -> Vec<i16> {
    let n = (duration * SAMPLE_RATE as f32) as usize;
    let mut rng = Rng(0xA5A5_1234);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let u = i as f32 / n.max(1) as f32;
        out.push(to_i16(f(t, u, &mut rng)));
    }
    out
}

/// Sintetiza el WAV de un efecto de sonido.
pub fn synthesize_sfx_wav(id: SfxId) -> Vec<u8> {
    let tau = std::f32::consts::TAU;
    let samples = match id {
        SfxId::StepGrass => {
            let mut lp = 0.0f32;
            synth_samples(0.11, |_, u, r| {
                lp += (r.next_f32() - lp) * 0.25;
                lp * (1.0 - u).powi(2) * 0.55
            })
        }
        SfxId::StepStone => {
            let mut lp = 0.0f32;
            synth_samples(0.09, |t, u, r| {
                lp += (r.next_f32() - lp) * 0.45;
                let thump = (t * tau * 145.0).sin() * 0.4;
                (lp * 0.45 + thump) * (1.0 - u).powi(2) * 0.65
            })
        }
        SfxId::StepWood => synth_samples(0.1, |t, u, r| {
            ((t * tau * 195.0).sin() * 0.55 + r.next_f32() * 0.15) * (1.0 - u).powi(2) * 0.6
        }),
        SfxId::StepSand => {
            let mut lp = 0.0f32;
            synth_samples(0.12, |_, u, r| {
                lp += (r.next_f32() - lp) * 0.16;
                lp * (1.0 - u) * 0.5
            })
        }
        SfxId::BlockBreak => {
            let mut lp = 0.0f32;
            synth_samples(0.22, |t, u, r| {
                lp += (r.next_f32() - lp) * 0.42;
                let crunch = (t * tau * (180.0 - 90.0 * u)).sin() * 0.35;
                (lp * 0.7 + crunch) * (1.0 - u).powf(1.4) * 0.72
            })
        }
        SfxId::BlockPlace => synth_samples(0.11, |t, u, _| {
            ((t * tau * (160.0 + 90.0 * u)).sin() * 0.5 + (t * tau * 310.0).sin() * 0.2)
                * (1.0 - u).powi(2)
                * 0.65
        }),
        SfxId::ToolBreak => synth_samples(0.28, |t, u, r| {
            let f = 620.0 - 460.0 * u;
            ((t * tau * f).sin() * 0.35 + r.next_f32() * 0.45) * (1.0 - u).powi(2) * 0.7
        }),
        SfxId::Hit => synth_samples(0.14, |t, u, r| {
            ((t * tau * (260.0 - 150.0 * u)).sin() * 0.5 + r.next_f32() * 0.35)
                * (1.0 - u).powi(2)
                * 0.72
        }),
        SfxId::PlayerHurt => synth_samples(0.22, |t, u, r| {
            let f = 220.0 - 110.0 * u;
            ((t * tau * f).sin() * 0.55 + r.next_f32() * 0.3) * (1.0 - u).powf(1.6) * 0.75
        }),
        SfxId::Eat => synth_samples(0.28, |t, u, r| {
            let env = ((t * 14.0 * tau).sin() * 0.5 + 0.5) * (1.0 - u * 0.5);
            r.next_f32() * env * 0.38
        }),
        SfxId::Drink => synth_samples(0.38, |t, u, _| {
            let f = 320.0 + (t * 12.0).sin() * 140.0;
            (t * tau * f).sin() * (1.0 - u * 0.4) * 0.32
        }),
        SfxId::Splash => {
            let mut lp = 0.0f32;
            synth_samples(0.45, |_, u, r| {
                lp += (r.next_f32() - lp) * (0.28 - 0.14 * u);
                lp * (u * 8.0).min(1.0) * (1.0 - u).powf(1.3) * 0.68
            })
        }
        SfxId::Explosion => {
            let mut lp = 0.0f32;
            synth_samples(0.85, |t, u, r| {
                lp += (r.next_f32() - lp) * (0.38 - 0.25 * u);
                let boom = (t * tau * (78.0 - 44.0 * u)).sin() * 0.65;
                (lp * 0.8 + boom) * (1.0 - u).powf(1.5) * 0.9
            })
        }
        SfxId::FuseHiss => synth_samples(0.65, |_, u, r| {
            r.next_f32() * (0.2 + 0.55 * u) * (1.0 - u * 0.2) * 0.45
        }),
        SfxId::BowShoot => synth_samples(0.18, |t, u, r| {
            let twang = (t * tau * (520.0 - 290.0 * u)).sin() * 0.5;
            (twang + r.next_f32() * 0.25) * (1.0 - u).powf(1.8) * 0.62
        }),
        SfxId::OrbPickup => synth_samples(0.16, |t, u, _| {
            let f = if u < 0.5 { 660.0 } else { 990.0 };
            (t * tau * f).sin() * (1.0 - u) * 0.42
        }),
        SfxId::LevelUp => synth_samples(0.62, |t, u, _| {
            let notes = [523.25f32, 659.25, 783.99, 1046.5];
            let idx = ((u * 4.0) as usize).min(3);
            let f = notes[idx];
            ((t * tau * f).sin() * 0.45 + (t * tau * f * 2.0).sin() * 0.12)
                * (1.0 - u).powf(0.7)
                * 0.55
        }),
        SfxId::Portal => synth_samples(0.9, |t, u, _| {
            let f = 140.0 + (t * 7.0).sin() * 55.0 + 180.0 * u;
            let env = (u * 4.0).min(1.0) * (1.0 - u);
            ((t * tau * f).sin() + (t * tau * f * 1.5).sin() * 0.4) * env * 0.45
        }),
        SfxId::DoorToggle => synth_samples(0.18, |t, u, _| {
            let f = 180.0 + 90.0 * u;
            ((t * tau * f).sin() * 0.55 + (t * tau * f * 2.1).sin() * 0.18)
                * (1.0 - u).powf(1.5)
                * 0.55
        }),
        SfxId::ChestOpen => synth_samples(0.24, |t, u, _| {
            let f = 220.0 + 180.0 * u;
            (t * tau * f).sin() * (1.0 - u) * 0.45
        }),
        SfxId::AnvilUse => synth_samples(0.42, |t, u, _| {
            let ring = (t * tau * 880.0).sin() * 0.4 + (t * tau * 1320.0).sin() * 0.25;
            let hit = (t * tau * 165.0).sin() * 0.4 * (1.0 - u * 4.0).max(0.0);
            (ring * (1.0 - u).powf(1.8) + hit) * 0.65
        }),
        SfxId::Enchant => synth_samples(0.55, |t, u, _| {
            let f = 440.0 + 520.0 * u;
            ((t * tau * f).sin() * 0.35 + (t * tau * f * 1.25).sin() * 0.22)
                * (1.0 - u).powf(0.8)
                * 0.48
        }),
        SfxId::Thunder => {
            let mut lp = 0.0f32;
            synth_samples(1.2, |t, u, r| {
                lp += (r.next_f32() - lp) * 0.12;
                let rumble = (t * tau * 48.0).sin() * 0.45;
                (lp * 0.9 + rumble) * (1.0 - u).powf(1.2) * 0.85
            })
        }
        SfxId::UiClick => synth_samples(0.045, |t, u, _| {
            (t * tau * 780.0).sin() * (1.0 - u).powi(2) * 0.35
        }),
        SfxId::MobZombie => synth_samples(0.42, |t, u, r| {
            let f = 115.0 + (t * 6.0).sin() * 14.0 - 20.0 * u;
            ((t * tau * f).sin() * 0.5 + (t * tau * f * 2.0).sin() * 0.2 + r.next_f32() * 0.12)
                * (1.0 - u).powf(1.1)
                * 0.52
        }),
        SfxId::MobAnimal => synth_samples(0.26, |t, u, _| {
            let f = 290.0 - 70.0 * u + (t * 10.0).sin() * 20.0;
            (t * tau * f).sin() * (1.0 - u) * 0.4
        }),
        SfxId::DragonRoar => synth_samples(1.0, |t, u, r| {
            let f = 92.0 - 28.0 * u + (t * 14.0).sin() * 12.0;
            ((t * tau * f).sin() * 0.55 + r.next_f32() * 0.32)
                * (u * 5.0).min(1.0)
                * (1.0 - u).powf(0.85)
                * 0.78
        }),
    };
    encode_wav_i16(&samples, SAMPLE_RATE)
}

/// Sintetiza una pista ambiental en bucle (~12 segundos) con fundido suave en los bordes.
pub fn synthesize_music_wav(track: MusicTrackId) -> Vec<u8> {
    let tau = std::f32::consts::TAU;
    let duration = 12.0f32;
    let (scale, base_drone, tempo, dark): (&[f32], f32, f32, bool) = match track {
        MusicTrackId::Menu => (&[261.63, 329.63, 392.0, 493.88, 523.25], 130.81, 0.75, false),
        MusicTrackId::Overworld => (&[220.0, 261.63, 293.66, 329.63, 392.0, 440.0], 110.0, 0.55, false),
        MusicTrackId::Nether => (&[146.83, 155.56, 174.61, 220.0], 73.42, 0.38, true),
        MusicTrackId::EndBoss => (&[196.0, 233.08, 261.63, 311.13, 392.0], 98.0, 1.35, true),
    };
    let pattern = [0usize, 2, 1, 3, 2, 4, 1, 0, 3, 2, 4, 2];
    let samples = synth_samples(duration, |t, u, _| {
        let edge = (u * 20.0).min(1.0).min(((1.0 - u) * 20.0).min(1.0));
        let drone = (t * tau * base_drone).sin() * 0.14
            + (t * tau * base_drone * 1.5).sin() * 0.06;
        let beat = t * tempo;
        let idx = pattern[(beat as usize) % pattern.len()] % scale.len();
        let note_phase = beat.fract();
        let note_env = (note_phase * 8.0).min(1.0) * (1.0 - note_phase).powf(if dark { 1.1 } else { 1.8 });
        let f = scale[idx];
        let melody = ((t * tau * f).sin() * 0.24 + (t * tau * f * 2.0).sin() * 0.05) * note_env;
        (drone + melody) * edge * if dark { 0.45 } else { 0.42 }
    });
    encode_wav_i16(&samples, SAMPLE_RATE)
}
