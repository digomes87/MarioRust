use std::collections::HashMap;

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, stop_sound};

use crate::game::types::{BgmTrack, SoundEvent};

const SAMPLE_RATE: u32 = 44_100;

pub struct SoundBank {
    sounds: HashMap<SoundEvent, Sound>,
    bgms: HashMap<BgmTrack, Sound>,
    active_bgm: Option<BgmTrack>,
    bgm_muted: bool,
}

impl SoundBank {
    pub async fn load() -> Self {
        let mut sounds = HashMap::new();
        let definitions: [(SoundEvent, Vec<u8>); 16] = [
            (
                SoundEvent::Jump,
                build_sweep_wav(260.0, 620.0, 0.14, 0.22),
            ),
            (
                SoundEvent::Spring,
                build_sweep_wav(180.0, 960.0, 0.22, 0.25),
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
            (SoundEvent::BowserFire, build_noise_wav(0.24, 0.24)),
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
            (BgmTrack::Starlight, build_starlight_bgm_wav()),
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

#[derive(Clone, Copy)]
struct NoteEvent {
    midi: u8,
    beats: f32,
    gate: f32,
}

const fn note(midi: u8, beats: f32) -> NoteEvent {
    NoteEvent {
        midi,
        beats,
        gate: 0.80,
    }
}

const fn staccato(midi: u8, beats: f32) -> NoteEvent {
    NoteEvent {
        midi,
        beats,
        gate: 0.55,
    }
}

const fn rest(beats: f32) -> NoteEvent {
    NoteEvent {
        midi: 0,
        beats,
        gate: 0.0,
    }
}

fn midi_to_hz(midi: u8) -> f32 {
    440.0 * 2.0_f32.powf((midi as f32 - 69.0) / 12.0)
}

pub fn build_overworld_bgm_wav() -> Vec<u8> {
    // Original NES NTSC Overworld tempo: 7 frames @ 60.1Hz per 16th-note (~128.7 BPM).
    const BEAT_SEC: f32 = 0.1165;
    const T: f32 = 4.0 / 3.0; // Triplet duration (3 notes over 4 sixteenths).

    let intro_lead = [
        staccato(76, 1.0),
        staccato(76, 2.0),
        staccato(76, 2.0),
        staccato(72, 1.0),
        note(76, 2.0),
        note(79, 4.0),
        note(67, 4.0),
    ];
    let intro_harm = [
        staccato(64, 1.0),
        staccato(64, 2.0),
        staccato(64, 2.0),
        staccato(60, 1.0),
        note(64, 2.0),
        note(67, 4.0),
        note(55, 4.0),
    ];
    let intro_bass = [
        staccato(50, 1.0),
        staccato(50, 2.0),
        staccato(50, 2.0),
        staccato(50, 1.0),
        note(50, 2.0),
        note(55, 4.0),
        note(43, 4.0),
    ];

    let part_a_lead = [
        note(72, 3.0),
        note(67, 3.0),
        note(64, 3.0),
        note(69, 2.0),
        note(71, 2.0),
        staccato(70, 1.0),
        note(69, 2.0),
        note(67, T),
        note(76, T),
        note(79, T),
        note(81, 2.0),
        staccato(77, 1.0),
        note(79, 2.0),
        note(76, 2.0),
        staccato(72, 1.0),
        staccato(74, 1.0),
        note(71, 3.0),
    ];
    let part_a_harm = [
        note(64, 3.0),
        note(60, 3.0),
        note(55, 3.0),
        note(60, 2.0),
        note(62, 2.0),
        staccato(61, 1.0),
        note(60, 2.0),
        note(60, T),
        note(67, T),
        note(72, T),
        note(72, 2.0),
        staccato(69, 1.0),
        note(71, 2.0),
        note(67, 2.0),
        staccato(64, 1.0),
        staccato(65, 1.0),
        note(62, 3.0),
    ];
    let part_a_bass = [
        note(55, 3.0),
        note(52, 3.0),
        note(48, 3.0),
        note(53, 2.0),
        note(55, 2.0),
        staccato(54, 1.0),
        note(53, 2.0),
        note(52, T),
        note(60, T),
        note(64, T),
        note(65, 2.0),
        staccato(62, 1.0),
        note(64, 2.0),
        note(60, 2.0),
        staccato(57, 1.0),
        staccato(59, 1.0),
        note(55, 3.0),
    ];

    let part_b1_lead = [
        rest(2.0),
        staccato(79, 1.0),
        staccato(78, 1.0),
        staccato(77, 1.0),
        note(75, 2.0),
        note(76, 2.0),
        staccato(68, 1.0),
        staccato(69, 1.0),
        note(72, 2.0),
        staccato(69, 1.0),
        staccato(72, 1.0),
        staccato(74, 1.0),
        rest(2.0),
        staccato(79, 1.0),
        staccato(78, 1.0),
        staccato(77, 1.0),
        note(75, 2.0),
        note(76, 2.0),
        note(84, 2.0),
        staccato(84, 1.0),
        note(84, 4.0),
    ];
    let part_b1_harm = [
        rest(2.0),
        staccato(72, 1.0),
        staccato(71, 1.0),
        staccato(69, 1.0),
        note(67, 2.0),
        note(67, 2.0),
        staccato(60, 1.0),
        staccato(64, 1.0),
        note(67, 2.0),
        staccato(64, 1.0),
        staccato(67, 1.0),
        staccato(69, 1.0),
        rest(2.0),
        staccato(72, 1.0),
        staccato(71, 1.0),
        staccato(69, 1.0),
        note(67, 2.0),
        note(67, 2.0),
        note(76, 2.0),
        staccato(76, 1.0),
        note(76, 4.0),
    ];
    let part_b1_bass = [
        note(48, 3.0),
        note(55, 3.0),
        note(60, 2.0),
        note(53, 3.0),
        note(60, 2.0),
        note(53, 3.0),
        note(48, 3.0),
        note(55, 3.0),
        note(60, 2.0),
        note(55, 3.0),
        note(67, 3.0),
        note(55, 2.0),
    ];

    let part_b2_lead = [
        rest(2.0),
        staccato(79, 1.0),
        staccato(78, 1.0),
        staccato(77, 1.0),
        note(75, 2.0),
        note(76, 2.0),
        staccato(68, 1.0),
        staccato(69, 1.0),
        note(72, 2.0),
        staccato(69, 1.0),
        staccato(72, 1.0),
        staccato(74, 1.0),
        rest(2.0),
        note(75, 3.0),
        note(74, 3.0),
        note(72, 4.0),
        rest(4.0),
    ];
    let part_b2_harm = [
        rest(2.0),
        staccato(72, 1.0),
        staccato(71, 1.0),
        staccato(69, 1.0),
        note(67, 2.0),
        note(67, 2.0),
        staccato(60, 1.0),
        staccato(64, 1.0),
        note(67, 2.0),
        staccato(64, 1.0),
        staccato(67, 1.0),
        staccato(69, 1.0),
        rest(2.0),
        note(67, 3.0),
        note(65, 3.0),
        note(64, 4.0),
        rest(4.0),
    ];
    let part_b2_bass = [
        note(48, 3.0),
        note(55, 3.0),
        note(60, 2.0),
        note(53, 3.0),
        note(60, 2.0),
        note(53, 3.0),
        note(56, 3.0),
        note(58, 3.0),
        note(60, 2.0),
        note(48, 2.0),
        note(55, 2.0),
        note(48, 4.0),
    ];

    let mut lead = Vec::new();
    let mut harm = Vec::new();
    let mut bass = Vec::new();

    for (l, h, b) in [
        (&intro_lead[..], &intro_harm[..], &intro_bass[..]),
        (&part_a_lead[..], &part_a_harm[..], &part_a_bass[..]),
        (&part_a_lead[..], &part_a_harm[..], &part_a_bass[..]),
        (&part_b1_lead[..], &part_b1_harm[..], &part_b1_bass[..]),
        (&part_b2_lead[..], &part_b2_harm[..], &part_b2_bass[..]),
    ] {
        lead.extend_from_slice(l);
        harm.extend_from_slice(h);
        bass.extend_from_slice(b);
    }

    synthesize_events(&lead, &harm, &bass, BEAT_SEC)
}

pub fn build_underground_bgm_wav() -> Vec<u8> {
    const BEAT_SEC: f32 = 0.1165;
    let riff_c = [
        staccato(48, 1.0),
        staccato(60, 1.0),
        staccato(45, 1.0),
        staccato(57, 1.0),
        staccato(46, 1.0),
        note(58, 2.0),
        rest(9.0),
    ];
    let riff_f = [
        staccato(53, 1.0),
        staccato(65, 1.0),
        staccato(50, 1.0),
        staccato(62, 1.0),
        staccato(51, 1.0),
        note(63, 2.0),
        rest(9.0),
    ];
    let turnaround = [
        staccato(51, 1.0),
        staccato(50, 1.0),
        staccato(49, 1.0),
        note(48, 2.0),
        note(51, 2.0),
        note(50, 2.0),
        note(44, 2.0),
        note(43, 2.0),
        note(49, 3.0),
        staccato(48, 1.0),
        staccato(54, 1.0),
        staccato(53, 1.0),
        staccato(52, 1.0),
        staccato(58, 1.0),
        staccato(57, 1.0),
        staccato(56, 1.0),
        staccato(51, 1.0),
        staccato(47, 1.0),
        staccato(46, 1.0),
        staccato(45, 1.0),
        note(44, 2.0),
        rest(3.0),
    ];

    let mut lead = Vec::new();
    let mut bass = Vec::new();
    for phrase in [&riff_c[..], &riff_c[..], &riff_f[..], &riff_f[..], &turnaround[..]] {
        bass.extend_from_slice(phrase);
        lead.extend(phrase.iter().map(|ev| NoteEvent {
            midi: if ev.midi == 0 { 0 } else { ev.midi + 12 },
            beats: ev.beats,
            gate: ev.gate,
        }));
    }

    synthesize_events(&lead, &[], &bass, BEAT_SEC)
}

pub fn build_underwater_bgm_wav() -> Vec<u8> {
    // Classic 3/4 waltz underwater tempo.
    const BEAT_SEC: f32 = 0.145;
    let lead = [
        note(62, 1.0),
        note(64, 1.0),
        note(66, 1.0),
        note(67, 1.0),
        note(69, 1.0),
        note(70, 1.0),
        note(71, 2.0),
        note(71, 2.0),
        note(71, 1.0),
        note(67, 1.0),
        note(76, 2.0),
        note(75, 1.0),
        note(76, 2.0),
        note(72, 1.0),
        note(74, 2.0),
        note(71, 1.0),
        note(72, 3.0),
        note(74, 2.0),
        note(73, 1.0),
        note(74, 2.0),
        note(71, 1.0),
        note(72, 2.0),
        note(69, 1.0),
        note(71, 2.0),
        note(67, 1.0),
        note(69, 1.0),
        note(71, 1.0),
        note(72, 1.0),
        note(74, 1.0),
        note(76, 1.0),
        note(74, 1.0),
        note(72, 5.0),
        rest(1.0),
    ];
    let harm = [
        note(55, 2.0),
        note(59, 1.0),
        note(62, 2.0),
        note(59, 1.0),
        note(67, 2.0),
        note(62, 1.0),
        note(67, 2.0),
        note(62, 1.0),
        note(67, 2.0),
        note(64, 1.0),
        note(67, 2.0),
        note(64, 1.0),
        note(65, 2.0),
        note(62, 1.0),
        note(64, 2.0),
        note(60, 1.0),
        note(65, 2.0),
        note(62, 1.0),
        note(65, 2.0),
        note(62, 1.0),
        note(64, 2.0),
        note(60, 1.0),
        note(62, 2.0),
        note(59, 1.0),
        note(60, 2.0),
        note(64, 1.0),
        note(65, 2.0),
        note(62, 1.0),
        note(64, 4.0),
        rest(2.0),
    ];
    let bass = [
        note(43, 3.0),
        note(50, 3.0),
        note(43, 3.0),
        note(50, 3.0),
        note(48, 3.0),
        note(55, 3.0),
        note(47, 3.0),
        note(48, 3.0),
        note(50, 3.0),
        note(43, 3.0),
        note(48, 3.0),
        note(43, 3.0),
        note(45, 3.0),
        note(47, 3.0),
        note(48, 6.0),
    ];

    synthesize_events(&lead, &harm, &bass, BEAT_SEC)
}

pub fn build_castle_bgm_wav() -> Vec<u8> {
    // Fast tense castle ostinato.
    const BEAT_SEC: f32 = 0.095;
    let pattern_a = [
        staccato(62, 1.0),
        staccato(61, 1.0),
        staccato(62, 1.0),
        staccato(57, 1.0),
        staccato(62, 1.0),
        staccato(61, 1.0),
        staccato(62, 1.0),
        staccato(57, 1.0),
        staccato(62, 1.0),
        staccato(61, 1.0),
        staccato(62, 1.0),
        staccato(58, 1.0),
        staccato(62, 1.0),
        staccato(61, 1.0),
        staccato(62, 1.0),
        staccato(58, 1.0),
    ];
    let pattern_b = [
        staccato(64, 1.0),
        staccato(63, 1.0),
        staccato(64, 1.0),
        staccato(59, 1.0),
        staccato(64, 1.0),
        staccato(63, 1.0),
        staccato(64, 1.0),
        staccato(59, 1.0),
        staccato(65, 1.0),
        staccato(64, 1.0),
        staccato(65, 1.0),
        staccato(60, 1.0),
        staccato(65, 1.0),
        staccato(64, 1.0),
        staccato(65, 1.0),
        staccato(60, 1.0),
    ];
    let bass_a = [
        note(45, 2.0),
        note(45, 2.0),
        note(45, 2.0),
        note(45, 2.0),
        note(46, 2.0),
        note(46, 2.0),
        note(46, 2.0),
        note(46, 2.0),
    ];
    let bass_b = [
        note(47, 2.0),
        note(47, 2.0),
        note(47, 2.0),
        note(47, 2.0),
        note(48, 2.0),
        note(48, 2.0),
        note(48, 2.0),
        note(48, 2.0),
    ];

    let mut lead = Vec::new();
    let mut harm = Vec::new();
    let mut bass = Vec::new();
    for (l, b) in [
        (&pattern_a[..], &bass_a[..]),
        (&pattern_a[..], &bass_a[..]),
        (&pattern_b[..], &bass_b[..]),
    ] {
        lead.extend_from_slice(l);
        harm.extend(l.iter().map(|ev| NoteEvent {
            midi: ev.midi.saturating_sub(5),
            beats: ev.beats,
            gate: ev.gate,
        }));
        bass.extend_from_slice(b);
    }

    synthesize_events(&lead, &harm, &bass, BEAT_SEC)
}

pub fn build_starlight_bgm_wav() -> Vec<u8> {
    // Original cosmic Lydian 8-bit chiptune theme for World 9: Starlight Realm.
    const BEAT_SEC: f32 = 0.125;
    let lead = [
        note(72, 2.0),
        staccato(76, 1.0),
        staccato(79, 1.0),
        note(83, 2.0),
        note(78, 2.0),
        note(79, 3.0),
        staccato(76, 1.0),
        note(74, 4.0),
        note(72, 2.0),
        staccato(76, 1.0),
        staccato(79, 1.0),
        note(84, 2.0),
        note(83, 2.0),
        note(79, 3.0),
        staccato(78, 1.0),
        note(79, 4.0),
        note(81, 2.0),
        staccato(79, 1.0),
        staccato(78, 1.0),
        note(79, 2.0),
        note(76, 2.0),
        note(74, 2.0),
        staccato(76, 1.0),
        staccato(78, 1.0),
        note(79, 4.0),
        note(83, 2.0),
        staccato(81, 1.0),
        staccato(79, 1.0),
        note(78, 2.0),
        note(74, 2.0),
        note(72, 6.0),
        rest(2.0),
    ];
    let harm = [
        staccato(60, 1.0),
        staccato(64, 1.0),
        staccato(67, 1.0),
        staccato(71, 1.0),
        staccato(66, 1.0),
        staccato(69, 1.0),
        staccato(71, 1.0),
        staccato(66, 1.0),
        staccato(67, 1.0),
        staccato(71, 1.0),
        staccato(74, 1.0),
        staccato(71, 1.0),
        staccato(62, 1.0),
        staccato(66, 1.0),
        staccato(69, 1.0),
        staccato(66, 1.0),
        staccato(60, 1.0),
        staccato(64, 1.0),
        staccato(67, 1.0),
        staccato(72, 1.0),
        staccato(67, 1.0),
        staccato(71, 1.0),
        staccato(74, 1.0),
        staccato(71, 1.0),
        staccato(67, 1.0),
        staccato(71, 1.0),
        staccato(74, 1.0),
        staccato(71, 1.0),
        staccato(67, 1.0),
        staccato(71, 1.0),
        staccato(74, 1.0),
        staccato(71, 1.0),
        staccato(69, 1.0),
        staccato(72, 1.0),
        staccato(76, 1.0),
        staccato(72, 1.0),
        staccato(67, 1.0),
        staccato(71, 1.0),
        staccato(74, 1.0),
        staccato(71, 1.0),
        staccato(62, 1.0),
        staccato(66, 1.0),
        staccato(69, 1.0),
        staccato(74, 1.0),
        staccato(67, 1.0),
        staccato(71, 1.0),
        staccato(74, 1.0),
        staccato(71, 1.0),
        staccato(64, 1.0),
        staccato(67, 1.0),
        staccato(71, 1.0),
        staccato(76, 1.0),
        staccato(62, 1.0),
        staccato(66, 1.0),
        staccato(69, 1.0),
        staccato(66, 1.0),
        note(60, 6.0),
        rest(2.0),
    ];
    let bass = [
        note(48, 4.0),
        note(50, 4.0),
        note(55, 4.0),
        note(50, 4.0),
        note(48, 4.0),
        note(55, 4.0),
        note(55, 4.0),
        note(50, 4.0),
        note(45, 4.0),
        note(48, 4.0),
        note(50, 4.0),
        note(55, 4.0),
        note(52, 4.0),
        note(50, 4.0),
        note(48, 6.0),
        rest(2.0),
    ];

    synthesize_events(&lead, &harm, &bass, BEAT_SEC)
}

fn synthesize_events(
    lead: &[NoteEvent],
    harm: &[NoteEvent],
    bass: &[NoteEvent],
    beat_sec: f32,
) -> Vec<u8> {
    let total_beats = [lead, harm, bass]
        .iter()
        .map(|ch| ch.iter().map(|n| n.beats).sum::<f32>())
        .fold(0.0_f32, f32::max);
    let total_samples = (total_beats * beat_sec * SAMPLE_RATE as f32).ceil() as usize;
    let mut mix = vec![0.0_f32; total_samples];

    render_event_channel(&mut mix, lead, beat_sec, WaveShape::Pulse25, 0.23);
    render_event_channel(&mut mix, harm, beat_sec, WaveShape::Pulse50, 0.11);
    render_event_channel(&mut mix, bass, beat_sec, WaveShape::Triangle, 0.22);

    let samples: Vec<i16> = mix
        .into_iter()
        .map(|s| (s.clamp(-0.95, 0.95) * i16::MAX as f32) as i16)
        .collect();

    encode_pcm_wav(&samples)
}

fn render_event_channel(
    mix: &mut [f32],
    events: &[NoteEvent],
    beat_sec: f32,
    shape: WaveShape,
    volume: f32,
) {
    let mut phase = 0.0_f32;
    let mut beat_cursor = 0.0_f32;

    for ev in events {
        let start_sample = (beat_cursor * beat_sec * SAMPLE_RATE as f32).round() as usize;
        beat_cursor += ev.beats;
        if ev.midi == 0 {
            continue;
        }
        let end_sample = (beat_cursor * beat_sec * SAMPLE_RATE as f32).round() as usize;
        let duration_samples = end_sample.saturating_sub(start_sample);
        let active_samples = ((duration_samples as f32 * ev.gate) as usize).max(1);
        let freq = midi_to_hz(ev.midi);

        for i in 0..active_samples {
            let idx = start_sample + i;
            if idx >= mix.len() {
                break;
            }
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
            let t = i as f32 / active_samples as f32;
            let attack = (i as f32 / 90.0).min(1.0);
            let decay = match shape {
                WaveShape::Triangle => 1.0,
                WaveShape::Pulse25 | WaveShape::Pulse50 => (-t * 2.2).exp(),
            };
            let release = if t > 0.85 { (1.0 - t) / 0.15 } else { 1.0 };
            mix[idx] += raw * volume * attack * decay * release;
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
