use std::collections::HashMap;

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound};

use crate::game::types::SoundEvent;

const SAMPLE_RATE: u32 = 22_050;

pub struct SoundBank {
    sounds: HashMap<SoundEvent, Sound>,
}

impl SoundBank {
    pub async fn load() -> Self {
        let mut sounds = HashMap::new();
        let definitions: [(SoundEvent, Vec<u8>); 13] = [
            (
                SoundEvent::Jump,
                build_sweep_wav(260.0, 620.0, 0.14, 0.22),
            ),
            (
                SoundEvent::Coin,
                build_sequence_wav(&[(987.77, 0.07), (1318.51, 0.22)], 0.24),
            ),
            (
                SoundEvent::Bump,
                build_sweep_wav(170.0, 95.0, 0.09, 0.25),
            ),
            (
                SoundEvent::BrickBreak,
                build_noise_wav(0.14, 0.28),
            ),
            (
                SoundEvent::PowerUpAppear,
                build_sequence_wav(
                    &[
                        (330.0, 0.05),
                        (392.0, 0.05),
                        (494.0, 0.05),
                        (587.0, 0.05),
                        (659.0, 0.09),
                    ],
                    0.22,
                ),
            ),
            (
                SoundEvent::PowerUpCollect,
                build_sequence_wav(
                    &[
                        (523.25, 0.06),
                        (659.25, 0.06),
                        (783.99, 0.06),
                        (1046.5, 0.14),
                    ],
                    0.25,
                ),
            ),
            (
                SoundEvent::Fireball,
                build_sweep_wav(880.0, 260.0, 0.08, 0.22),
            ),
            (
                SoundEvent::Stomp,
                build_sweep_wav(420.0, 140.0, 0.10, 0.25),
            ),
            (
                SoundEvent::Kick,
                build_sweep_wav(200.0, 480.0, 0.09, 0.24),
            ),
            (
                SoundEvent::Shrink,
                build_sequence_wav(&[(520.0, 0.07), (380.0, 0.07), (260.0, 0.12)], 0.24),
            ),
            (
                SoundEvent::Die,
                build_sequence_wav(
                    &[
                        (493.88, 0.11),
                        (466.16, 0.11),
                        (440.00, 0.11),
                        (349.23, 0.18),
                        (261.63, 0.28),
                    ],
                    0.26,
                ),
            ),
            (
                SoundEvent::Flagpole,
                build_sweep_wav(740.0, 220.0, 0.45, 0.22),
            ),
            (
                SoundEvent::StageClear,
                build_sequence_wav(
                    &[
                        (523.25, 0.10),
                        (659.25, 0.10),
                        (783.99, 0.10),
                        (1046.5, 0.16),
                        (783.99, 0.10),
                        (1046.5, 0.28),
                    ],
                    0.25,
                ),
            ),
        ];

        for (event, bytes) in definitions {
            if let Ok(sound) = load_sound_from_bytes(&bytes).await {
                sounds.insert(event, sound);
            }
        }

        Self { sounds }
    }

    pub fn play(&self, event: SoundEvent) {
        if let Some(sound) = self.sounds.get(&event) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: 0.45,
                },
            );
        }
    }
}

fn build_sweep_wav(start_hz: f32, end_hz: f32, duration_s: f32, amp: f32) -> Vec<u8> {
    let total_samples = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut samples = Vec::with_capacity(total_samples);
    let mut phase = 0.0_f32;

    for i in 0..total_samples {
        let t = i as f32 / total_samples.max(1) as f32;
        let freq = start_hz + (end_hz - start_hz) * t;
        phase += freq / SAMPLE_RATE as f32;
        let square = if phase.fract() < 0.5 { 1.0 } else { -1.0 };
        let envelope = 1.0 - t * 0.75;
        samples.push((square * amp * envelope * i16::MAX as f32) as i16);
    }

    encode_pcm_wav(&samples)
}

fn build_sequence_wav(notes: &[(f32, f32)], amp: f32) -> Vec<u8> {
    let mut samples = Vec::new();
    for &(freq, dur) in notes {
        let count = (SAMPLE_RATE as f32 * dur) as usize;
        let mut phase = 0.0_f32;
        for i in 0..count {
            let t = i as f32 / count.max(1) as f32;
            phase += freq / SAMPLE_RATE as f32;
            let square = if phase.fract() < 0.5 { 1.0 } else { -1.0 };
            let envelope = 1.0 - t * 0.4;
            samples.push((square * amp * envelope * i16::MAX as f32) as i16);
        }
    }
    encode_pcm_wav(&samples)
}

fn build_noise_wav(duration_s: f32, amp: f32) -> Vec<u8> {
    let total_samples = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut samples = Vec::with_capacity(total_samples);
    let mut state: u32 = 0x1234_5678;

    for i in 0..total_samples {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let raw = ((state & 0xFFFF) as f32 / 32768.0) - 1.0;
        let envelope = 1.0 - (i as f32 / total_samples.max(1) as f32);
        samples.push((raw * amp * envelope * i16::MAX as f32) as i16);
    }

    encode_pcm_wav(&samples)
}

fn encode_pcm_wav(samples: &[i16]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36 + data_bytes;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);

    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&riff_size.to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16_u32.to_le_bytes());
    buf.extend_from_slice(&1_u16.to_le_bytes());
    buf.extend_from_slice(&1_u16.to_le_bytes());
    buf.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    buf.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    buf.extend_from_slice(&2_u16.to_le_bytes());
    buf.extend_from_slice(&16_u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());

    for &sample in samples {
        buf.extend_from_slice(&sample.to_le_bytes());
    }
    buf
}
