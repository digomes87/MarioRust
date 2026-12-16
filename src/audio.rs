use std::collections::HashMap;

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, stop_sound};

use crate::game::types::{BgmTrack, SoundEvent};

const SAMPLE_RATE: u32 = 22_050;

pub struct SoundBank {
    sounds: HashMap<SoundEvent, Sound>,
    bgms: HashMap<BgmTrack, Sound>,
    active_bgm: Option<BgmTrack>,
    bgm_muted: bool,
}

impl SoundBank {
    pub async fn load() -> Self {
        let mut sounds = HashMap::new();
        let definitions: [(SoundEvent, Vec<u8>); 15] = [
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
            (SoundEvent::BrickBreak, build_noise_wav(0.14, 0.28)),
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
                SoundEvent::BowserFire,
                build_noise_wav(0.24, 0.24),
            ),
            (
                SoundEvent::BridgeCollapse,
                build_sweep_wav(220.0, 70.0, 0.32, 0.26),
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

        let mut bgms = HashMap::new();
        let tracks = [
            (BgmTrack::Overworld, build_overworld_bgm_wav()),
            (BgmTrack::Underground, build_underground_bgm_wav()),
            (BgmTrack::Underwater, build_underwater_bgm_wav()),
            (BgmTrack::Castle, build_castle_bgm_wav()),
        ];
        for (track, bytes) in tracks {
            if let Ok(sound) = load_sound_from_bytes(&bytes).await {
                bgms.insert(track, sound);
            }
        }

        Self {
            sounds,
            bgms,
            active_bgm: None,
            bgm_muted: false,
        }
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

    pub fn toggle_mute(&mut self) {
        self.bgm_muted = !self.bgm_muted;
        if self.bgm_muted {
            self.stop_active_bgm();
        }
    }

    pub fn sync_bgm(&mut self, target: Option<BgmTrack>) {
        let desired = if self.bgm_muted { None } else { target };
        if desired == self.active_bgm {
            return;
        }
        self.stop_active_bgm();
        if let Some(track) = desired
            && let Some(sound) = self.bgms.get(&track)
        {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: 0.24,
                },
            );
            self.active_bgm = Some(track);
        }
    }

    fn stop_active_bgm(&mut self) {
        if let Some(track) = self.active_bgm.take()
            && let Some(sound) = self.bgms.get(&track)
        {
            stop_sound(sound);
        }
    }
}

#[derive(Clone, Copy)]
enum WaveShape {
    Pulse25,
    Pulse50,
    Triangle,
}

fn midi_to_hz(midi: u8) -> f32 {
    440.0 * 2.0_f32.powf((midi as f32 - 69.0) / 12.0)
}

pub fn build_overworld_bgm_wav() -> Vec<u8> {
    const STEP_SECONDS: f32 = 0.145;
    const INTRO_LEAD: &[u8] = &[76, 76, 0, 76, 0, 72, 76, 0, 79, 0, 0, 0, 67, 0, 0, 0];
    const INTRO_HARM: &[u8] = &[64, 64, 0, 64, 0, 60, 64, 0, 67, 0, 0, 0, 55, 0, 0, 0];
    const INTRO_BASS: &[u8] = &[50, 50, 0, 50, 0, 50, 50, 0, 55, 0, 0, 0, 43, 0, 0, 0];

    const PART_A_LEAD: &[u8] = &[
        72, 0, 0, 67, 0, 0, 64, 0, 0, 69, 0, 71, 0, 70, 69, 0,
        67, 76, 79, 81, 0, 77, 79, 0, 76, 0, 72, 74, 71, 0, 0, 0,
    ];
    const PART_A_HARM: &[u8] = &[
        64, 0, 0, 60, 0, 0, 55, 0, 0, 60, 0, 62, 0, 61, 60, 0,
        60, 67, 72, 72, 0, 69, 71, 0, 67, 0, 64, 65, 62, 0, 0, 0,
    ];
    const PART_A_BASS: &[u8] = &[
        55, 0, 0, 52, 0, 0, 48, 0, 0, 53, 0, 55, 0, 54, 53, 0,
        52, 60, 64, 65, 0, 62, 64, 0, 60, 0, 57, 59, 55, 0, 0, 0,
    ];

    const PART_B1_LEAD: &[u8] = &[
        0, 0, 79, 78, 77, 75, 0, 76, 0, 68, 69, 72, 0, 69, 72, 74,
        0, 0, 79, 78, 77, 75, 0, 76, 0, 84, 0, 84, 84, 0, 0, 0,
    ];
    const PART_B1_HARM: &[u8] = &[
        0, 0, 72, 71, 69, 67, 0, 67, 0, 60, 64, 67, 0, 64, 67, 69,
        0, 0, 72, 71, 69, 67, 0, 67, 0, 76, 0, 76, 76, 0, 0, 0,
    ];
    const PART_B1_BASS: &[u8] = &[
        48, 0, 0, 55, 0, 0, 60, 0, 53, 0, 0, 60, 60, 0, 53, 0,
        48, 0, 0, 55, 0, 0, 60, 0, 55, 0, 0, 67, 0, 0, 55, 0,
    ];

    const PART_B2_LEAD: &[u8] = &[
        0, 0, 79, 78, 77, 75, 0, 76, 0, 68, 69, 72, 0, 69, 72, 74,
        0, 0, 75, 0, 0, 74, 0, 0, 72, 0, 0, 0, 0, 0, 0, 0,
    ];
    const PART_B2_HARM: &[u8] = &[
        0, 0, 72, 71, 69, 67, 0, 67, 0, 60, 64, 67, 0, 64, 67, 69,
        0, 0, 67, 0, 0, 65, 0, 0, 64, 0, 0, 0, 0, 0, 0, 0,
    ];
    const PART_B2_BASS: &[u8] = &[
        48, 0, 0, 55, 0, 0, 60, 0, 53, 0, 0, 60, 60, 0, 53, 0,
        56, 0, 0, 58, 0, 0, 60, 0, 48, 0, 55, 0, 48, 0, 0, 0,
    ];

    let mut lead = Vec::new();
    let mut harm = Vec::new();
    let mut bass = Vec::new();

    for &(l, h, b) in &[
        (INTRO_LEAD, INTRO_HARM, INTRO_BASS),
        (PART_A_LEAD, PART_A_HARM, PART_A_BASS),
        (PART_A_LEAD, PART_A_HARM, PART_A_BASS),
        (PART_B1_LEAD, PART_B1_HARM, PART_B1_BASS),
        (PART_B2_LEAD, PART_B2_HARM, PART_B2_BASS),
    ] {
        lead.extend_from_slice(l);
        harm.extend_from_slice(h);
        bass.extend_from_slice(b);
    }

    synthesize_three_channel(&lead, &harm, &bass, STEP_SECONDS)
}

pub fn build_underground_bgm_wav() -> Vec<u8> {
    const STEP_SECONDS: f32 = 0.145;
    // Classic underground bass riff in C minor / F minor.
    const RIFF_C: &[u8] = &[48, 60, 45, 57, 46, 58, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    const RIFF_F: &[u8] = &[53, 65, 50, 62, 51, 63, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    const TURNAROUND: &[u8] = &[
        51, 50, 49, 48, 0, 51, 0, 50, 0, 44, 0, 43, 0, 49, 0, 0,
        48, 54, 53, 52, 58, 57, 56, 51, 47, 46, 45, 44, 0, 0, 0, 0,
    ];

    let mut lead = Vec::new();
    let mut bass = Vec::new();
    for phrase in [RIFF_C, RIFF_C, RIFF_F, RIFF_F, TURNAROUND] {
        lead.extend(phrase.iter().map(|&n| if n == 0 { 0 } else { n + 12 }));
        bass.extend_from_slice(phrase);
    }
    let harm = vec![0; lead.len()];
    synthesize_three_channel(&lead, &harm, &bass, STEP_SECONDS)
}

pub fn build_underwater_bgm_wav() -> Vec<u8> {
    const STEP_SECONDS: f32 = 0.21;
    // Classic 3/4 waltz underwater melody.
    const LEAD: &[u8] = &[
        62, 64, 66, 67, 69, 70,
        71, 71, 71, 71, 0, 67,
        76, 0, 75, 76, 0, 72,
        74, 0, 71, 72, 0, 0,
        74, 0, 73, 74, 0, 71,
        72, 0, 69, 71, 0, 67,
        69, 71, 72, 74, 76, 74,
        72, 0, 0, 0, 0, 0,
    ];
    const HARM: &[u8] = &[
        55, 0, 59, 62, 0, 59,
        67, 0, 62, 67, 0, 62,
        67, 0, 64, 67, 0, 64,
        65, 0, 62, 64, 0, 60,
        65, 0, 62, 65, 0, 62,
        64, 0, 60, 62, 0, 59,
        60, 0, 64, 65, 0, 62,
        64, 0, 60, 64, 0, 0,
    ];
    const BASS: &[u8] = &[
        43, 0, 0, 50, 0, 0,
        43, 0, 0, 50, 0, 0,
        48, 0, 0, 55, 0, 0,
        47, 0, 0, 48, 0, 0,
        50, 0, 0, 43, 0, 0,
        48, 0, 0, 43, 0, 0,
        45, 0, 0, 47, 0, 0,
        48, 0, 0, 48, 0, 0,
    ];

    synthesize_three_channel(LEAD, HARM, BASS, STEP_SECONDS)
}

pub fn build_castle_bgm_wav() -> Vec<u8> {
    const STEP_SECONDS: f32 = 0.115;
    // Classic tense castle arpeggio loop.
    const PATTERN_A: &[u8] = &[
        62, 61, 62, 57, 62, 61, 62, 57,
        62, 61, 62, 58, 62, 61, 62, 58,
    ];
    const PATTERN_B: &[u8] = &[
        64, 63, 64, 59, 64, 63, 64, 59,
        65, 64, 65, 60, 65, 64, 65, 60,
    ];
    const BASS_A: &[u8] = &[
        45, 0, 45, 0, 45, 0, 45, 0,
        46, 0, 46, 0, 46, 0, 46, 0,
    ];
    const BASS_B: &[u8] = &[
        47, 0, 47, 0, 47, 0, 47, 0,
        48, 0, 48, 0, 48, 0, 48, 0,
    ];

    let mut lead = Vec::new();
    let mut harm = Vec::new();
    let mut bass = Vec::new();
    for &(l, b) in &[(PATTERN_A, BASS_A), (PATTERN_A, BASS_A), (PATTERN_B, BASS_B)] {
        lead.extend_from_slice(l);
        harm.extend(l.iter().map(|&n| if n == 0 { 0 } else { n - 5 }));
        bass.extend_from_slice(b);
    }

    synthesize_three_channel(&lead, &harm, &bass, STEP_SECONDS)
}

fn synthesize_three_channel(
    lead: &[u8],
    harm: &[u8],
    bass: &[u8],
    step_seconds: f32,
) -> Vec<u8> {
    let step_samples = (SAMPLE_RATE as f32 * step_seconds) as usize;
    let mut mix = vec![0.0_f32; lead.len() * step_samples];

    render_channel(&mut mix, lead, step_samples, WaveShape::Pulse25, 0.24, 0.78);
    render_channel(&mut mix, harm, step_samples, WaveShape::Pulse50, 0.11, 0.72);
    render_channel(&mut mix, bass, step_samples, WaveShape::Triangle, 0.22, 0.88);

    let samples: Vec<i16> = mix
        .into_iter()
        .map(|s| (s.clamp(-0.95, 0.95) * i16::MAX as f32) as i16)
        .collect();

    encode_pcm_wav(&samples)
}

fn render_channel(
    mix: &mut [f32],
    notes: &[u8],
    step_samples: usize,
    shape: WaveShape,
    volume: f32,
    gate: f32,
) {
    let mut phase = 0.0_f32;
    let active_samples = (step_samples as f32 * gate) as usize;

    for (step_idx, &midi) in notes.iter().enumerate() {
        if midi == 0 {
            continue;
        }
        let freq = midi_to_hz(midi);
        let base = step_idx * step_samples;
        for i in 0..active_samples {
            phase = (phase + freq / SAMPLE_RATE as f32).fract();
            let raw = match shape {
                WaveShape::Pulse25 => {
                    if phase < 0.25 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                WaveShape::Pulse50 => {
                    if phase < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                WaveShape::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
            };
            let t = i as f32 / active_samples.max(1) as f32;
            let attack = (i as f32 / 80.0).min(1.0);
            let release = if t > 0.85 {
                (1.0 - t) / 0.15
            } else {
                1.0
            };
            mix[base + i] += raw * volume * attack * release;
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
