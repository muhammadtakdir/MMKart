use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::Duration;

use bevy::audio::{
    AddAudioSource, AudioPlayer, AudioPlugin, AudioSink, AudioSinkPlayback, Decodable,
    PlaybackSettings, Source, Volume,
};
use bevy::prelude::*;

use crate::kart::{Kart, LocalPlayerKart};
use crate::state::{AppState, RaceSettings};

const SAMPLE_RATE: u32 = 22_050;

#[derive(Asset, TypePath, Clone)]
pub struct SynthAudio {
    pub samples: Arc<[f32]>,
    pub sample_rate: u32,
}

pub struct SynthDecoder {
    samples: Arc<[f32]>,
    sample_rate: u32,
    pos: usize,
}

impl Iterator for SynthDecoder {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        if self.pos < self.samples.len() {
            let v = self.samples[self.pos];
            self.pos += 1;
            Some(v)
        } else {
            None
        }
    }
}

impl Source for SynthDecoder {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        1
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(
            self.samples.len() as f32 / self.sample_rate as f32,
        ))
    }
}

impl Decodable for SynthAudio {
    type DecoderItem = f32;
    type Decoder = SynthDecoder;

    fn decoder(&self) -> Self::Decoder {
        SynthDecoder {
            samples: self.samples.clone(),
            sample_rate: self.sample_rate,
            pos: 0,
        }
    }
}

#[derive(Resource, Default)]
pub struct AudioHandles {
    pub menu_bgm: Handle<SynthAudio>,
    pub race_bgm: Handle<SynthAudio>,
    pub engine_loop: Handle<SynthAudio>,
    pub boost_sfx: Handle<SynthAudio>,
    pub pickup_sfx: Handle<SynthAudio>,
    pub ready: bool,
}

#[derive(Component)]
pub struct BgmAudio {
    pub is_race: bool,
}

#[derive(Component)]
pub struct EngineAudio;

#[derive(Resource, Default)]
pub struct AudioSfxTracker {
    pub last_boost_timer: f32,
    pub had_item: bool,
}

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        if app.is_plugin_added::<AudioPlugin>() {
            app.add_audio_source::<SynthAudio>();
        } else {
            app.init_asset::<SynthAudio>();
        }

        app.init_resource::<AudioHandles>()
            .init_resource::<AudioSfxTracker>()
            .add_systems(Startup, init_audio_assets)
            .add_systems(Update, (sync_bgm_playback, sync_engine_and_sfx_audio));
    }
}

fn init_audio_assets(mut assets: ResMut<Assets<SynthAudio>>, mut handles: ResMut<AudioHandles>) {
    handles.menu_bgm = assets.add(SynthAudio {
        samples: generate_menu_music().into(),
        sample_rate: SAMPLE_RATE,
    });
    handles.race_bgm = assets.add(SynthAudio {
        samples: generate_race_music().into(),
        sample_rate: SAMPLE_RATE,
    });
    handles.engine_loop = assets.add(SynthAudio {
        samples: generate_engine_loop().into(),
        sample_rate: SAMPLE_RATE,
    });
    handles.boost_sfx = assets.add(SynthAudio {
        samples: generate_boost_sfx().into(),
        sample_rate: SAMPLE_RATE,
    });
    handles.pickup_sfx = assets.add(SynthAudio {
        samples: generate_pickup_sfx().into(),
        sample_rate: SAMPLE_RATE,
    });
    handles.ready = true;
}

fn sync_bgm_playback(
    mut commands: Commands,
    settings: Res<RaceSettings>,
    state: Res<State<AppState>>,
    handles: Res<AudioHandles>,
    bgm_q: Query<(Entity, &BgmAudio)>,
) {
    if !handles.ready {
        return;
    }

    if !settings.audio_enabled {
        for (entity, _) in &bgm_q {
            commands.entity(entity).despawn();
        }
        return;
    }

    let want_race = matches!(state.get(), AppState::Racing | AppState::LoadingTrack);
    let mut already_playing = false;

    for (entity, bgm) in &bgm_q {
        if bgm.is_race == want_race && !already_playing {
            already_playing = true;
        } else {
            commands.entity(entity).despawn();
        }
    }

    if !already_playing {
        let clip = if want_race {
            handles.race_bgm.clone()
        } else {
            handles.menu_bgm.clone()
        };
        let vol = if want_race { 0.16 } else { 0.18 };
        commands.spawn((
            BgmAudio { is_race: want_race },
            AudioPlayer(clip),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(vol)),
        ));
    }
}

fn sync_engine_and_sfx_audio(
    mut commands: Commands,
    settings: Res<RaceSettings>,
    state: Res<State<AppState>>,
    handles: Res<AudioHandles>,
    mut tracker: ResMut<AudioSfxTracker>,
    mut engine_q: Query<(Entity, Option<&mut AudioSink>), With<EngineAudio>>,
    local_kart_q: Query<&Kart, With<LocalPlayerKart>>,
) {
    if !handles.ready {
        return;
    }

    let in_race = *state.get() == AppState::Racing;
    if !in_race || !settings.audio_enabled {
        for (e, _) in &engine_q {
            commands.entity(e).despawn();
        }
        tracker.last_boost_timer = 0.0;
        tracker.had_item = false;
        return;
    }

    let Ok(kart) = local_kart_q.single() else {
        return;
    };

    if engine_q.is_empty() {
        commands.spawn((
            EngineAudio,
            AudioPlayer(handles.engine_loop.clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.08)),
        ));
    }

    // Dynamic engine pitch & throttle presence from kart speed and boost state
    let speed_norm = (kart.speed.abs() / 36.0).clamp(0.0, 1.15);
    let boost_bonus = if kart.boost_timer > 0.0 { 0.35 } else { 0.0 };
    let target_pitch = 0.72 + speed_norm * 1.25 + boost_bonus;
    let target_vol = 0.07 + speed_norm * 0.11 + if kart.boost_timer > 0.0 { 0.04 } else { 0.0 };

    for (_entity, sink_opt) in &mut engine_q {
        if let Some(mut sink) = sink_opt {
            sink.set_speed(target_pitch);
            sink.set_volume(Volume::Linear(target_vol));
        }
    }

    // One-shot boost whoosh when entering boost or hitting boost pad
    if kart.boost_timer > tracker.last_boost_timer + 0.35 {
        commands.spawn((
            AudioPlayer(handles.boost_sfx.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.28)),
        ));
    }
    tracker.last_boost_timer = kart.boost_timer;

    // One-shot item box chime
    let has_item = kart.held_item.is_some();
    if has_item && !tracker.had_item {
        commands.spawn((
            AudioPlayer(handles.pickup_sfx.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.26)),
        ));
    }
    tracker.had_item = has_item;
}

#[inline]
fn midi_to_hz(midi: f32) -> f32 {
    440.0 * 2.0_f32.powf((midi - 69.0) / 12.0)
}

#[inline]
fn soft_square(phase: f32) -> f32 {
    let s = (phase * TAU).sin();
    let s3 = (phase * 3.0 * TAU).sin() * 0.25;
    (s + s3) * 0.8
}

#[inline]
fn triangle_wave(phase: f32) -> f32 {
    let f = phase.fract();
    1.0 - 4.0 * (f - 0.5).abs()
}

pub fn generate_menu_music() -> Vec<f32> {
    // 120 BPM, 16 beats = 8.0 seconds exact seamless loop
    let total_secs = 8.0_f32;
    let total_samples = (SAMPLE_RATE as f32 * total_secs) as usize;
    let step_secs = 0.25_f32; // 16th-note / half-beat groove
    let chords: [[f32; 4]; 4] = [
        [60.0, 64.0, 67.0, 72.0], // C major
        [65.0, 69.0, 72.0, 77.0], // F major
        [67.0, 71.0, 74.0, 79.0], // G major
        [64.0, 67.0, 72.0, 76.0], // C/E cadence
    ];
    let melody: [f32; 32] = [
        72.0, 76.0, 79.0, 76.0, 84.0, 79.0, 76.0, 79.0,
        77.0, 81.0, 84.0, 81.0, 86.0, 84.0, 81.0, 77.0,
        79.0, 83.0, 86.0, 83.0, 88.0, 86.0, 83.0, 79.0,
        84.0, 79.0, 76.0, 72.0, 76.0, 79.0, 84.0, 79.0,
    ];

    let mut out = Vec::with_capacity(total_samples);
    let mut mel_phase = 0.0_f32;
    let mut bass_phase = 0.0_f32;

    for i in 0..total_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let step_idx = ((t / step_secs).floor() as usize).min(melody.len() - 1);
        let step_t = (t % step_secs) / step_secs;
        let chord_idx = (step_idx / 8) % chords.len();

        let mel_hz = midi_to_hz(melody[step_idx]);
        let bass_midi = chords[chord_idx][0] - 24.0 + if step_idx % 2 == 1 { 12.0 } else { 0.0 };
        let bass_hz = midi_to_hz(bass_midi);

        mel_phase = (mel_phase + mel_hz / SAMPLE_RATE as f32).fract();
        bass_phase = (bass_phase + bass_hz / SAMPLE_RATE as f32).fract();

        let env = (1.0 - step_t).powf(0.85) * (step_t * 14.0).min(1.0);
        let mel_sig = triangle_wave(mel_phase) * env * 0.34;
        let bass_sig = (bass_phase * TAU).sin() * 0.28;

        // Warm backing pad chord
        let mut pad = 0.0_f32;
        for &n in &chords[chord_idx][1..4] {
            pad += (t * midi_to_hz(n) * TAU).sin() * 0.07;
        }

        // Light shaker click on every quarter beat
        let beat_t = t % 0.5;
        let kick = if beat_t < 0.09 {
            let f = 110.0 * (1.0 - beat_t * 8.0).max(0.3);
            (beat_t * f * TAU).sin() * (1.0 - beat_t / 0.09) * 0.22
        } else {
            0.0
        };

        let mut sample = mel_sig + bass_sig + pad + kick;
        // 4ms boundary fade for seamless loop
        let fade_len = 90;
        if i < fade_len {
            sample *= i as f32 / fade_len as f32;
        } else if i + fade_len >= total_samples {
            sample *= (total_samples - 1 - i) as f32 / fade_len as f32;
        }
        out.push(sample.clamp(-0.92, 0.92));
    }
    out
}

pub fn generate_race_music() -> Vec<f32> {
    // 135 BPM, 16 beats = 64/9s (~7.111s), 32 eighth-note steps
    let beat_secs = 60.0_f32 / 135.0_f32;
    let total_secs = beat_secs * 16.0;
    let total_samples = (SAMPLE_RATE as f32 * total_secs) as usize;
    let step_secs = beat_secs * 0.5;

    let lead: [f32; 32] = [
        76.0, 76.0, 79.0, 81.0, 83.0, 81.0, 79.0, 76.0,
        74.0, 74.0, 77.0, 79.0, 81.0, 79.0, 77.0, 74.0,
        76.0, 79.0, 83.0, 84.0, 86.0, 84.0, 83.0, 81.0,
        79.0, 83.0, 86.0, 88.0, 86.0, 83.0, 79.0, 81.0,
    ];
    let bass_roots: [f32; 8] = [40.0, 40.0, 38.0, 38.0, 43.0, 45.0, 43.0, 38.0];

    let mut out = Vec::with_capacity(total_samples);
    let mut lead_phase = 0.0_f32;
    let mut bass_phase = 0.0_f32;

    for i in 0..total_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let step_idx = ((t / step_secs).floor() as usize).min(lead.len() - 1);
        let step_t = (t % step_secs) / step_secs;

        let lead_hz = midi_to_hz(lead[step_idx]);
        let bass_midi = bass_roots[step_idx / 4] + if step_idx % 2 == 1 { 12.0 } else { 0.0 };
        let bass_hz = midi_to_hz(bass_midi);

        lead_phase = (lead_phase + lead_hz / SAMPLE_RATE as f32).fract();
        bass_phase = (bass_phase + bass_hz / SAMPLE_RATE as f32).fract();

        let lead_env = (1.0 - step_t * 0.65) * (step_t * 16.0).min(1.0);
        let lead_sig = soft_square(lead_phase) * lead_env * 0.28;
        let bass_sig = (triangle_wave(bass_phase) * 0.6 + (bass_phase * TAU).sin() * 0.4) * 0.30;

        // Kick on downbeats, hi-hat on off-beats
        let beat_t = t % beat_secs;
        let kick = if beat_t < 0.08 {
            let f = 130.0 * (1.0 - beat_t * 9.0).max(0.28);
            (beat_t * f * TAU).sin() * (1.0 - beat_t / 0.08) * 0.28
        } else {
            0.0
        };
        let offbeat_t = (t + step_secs) % beat_secs;
        let hat = if offbeat_t < 0.035 {
            // Deterministic pseudo-noise burst
            let hash = ((i.wrapping_mul(1_664_525).wrapping_add(1_013_904_223)) >> 16) as f32
                / 32_768.0
                - 1.0;
            hash * (1.0 - offbeat_t / 0.035) * 0.10
        } else {
            0.0
        };

        let mut sample = lead_sig + bass_sig + kick + hat;
        let fade_len = 90;
        if i < fade_len {
            sample *= i as f32 / fade_len as f32;
        } else if i + fade_len >= total_samples {
            sample *= (total_samples - 1 - i) as f32 / fade_len as f32;
        }
        out.push(sample.clamp(-0.92, 0.92));
    }
    out
}

pub fn generate_engine_loop() -> Vec<f32> {
    // 0.4s exact harmonic multiples of 2.5 Hz -> zero click at loop boundary
    let total_samples = (SAMPLE_RATE as f32 * 0.4) as usize;
    let mut out = Vec::with_capacity(total_samples);

    for i in 0..total_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        // Base 55 Hz + overtones + 10 Hz 4-stroke thrum
        let f1 = (t * 55.0 * TAU).sin() * 0.42;
        let f2 = (t * 110.0 * TAU).sin() * 0.30;
        let f3 = (t * 165.0 * TAU).sin() * 0.16;
        let f4 = (t * 220.0 * TAU).sin() * 0.09;
        let putter = 0.78 + 0.22 * (t * 10.0 * TAU).sin();
        let sample = (f1 + f2 + f3 + f4) * putter * 0.55;
        out.push(sample.clamp(-0.90, 0.90));
    }
    out
}

pub fn generate_boost_sfx() -> Vec<f32> {
    let total_samples = (SAMPLE_RATE as f32 * 0.45) as usize;
    let mut out = Vec::with_capacity(total_samples);
    let mut phase_a = 0.0_f32;
    let mut phase_b = 0.0_f32;

    for i in 0..total_samples {
        let u = i as f32 / total_samples as f32;
        let freq_a = 240.0 + u * 620.0;
        let freq_b = 360.0 + u * 930.0;
        phase_a = (phase_a + freq_a / SAMPLE_RATE as f32).fract();
        phase_b = (phase_b + freq_b / SAMPLE_RATE as f32).fract();
        let env = (u * 12.0).min(1.0) * (1.0 - u).powf(0.8);
        let sample = (soft_square(phase_a) * 0.45 + (phase_b * TAU).sin() * 0.35) * env;
        out.push(sample.clamp(-0.92, 0.92));
    }
    out
}

pub fn generate_pickup_sfx() -> Vec<f32> {
    let total_samples = (SAMPLE_RATE as f32 * 0.26) as usize;
    let mut out = Vec::with_capacity(total_samples);
    let mut phase = 0.0_f32;

    for i in 0..total_samples {
        let u = i as f32 / total_samples as f32;
        let freq = if u < 0.45 { 880.0 } else { 1318.5 };
        phase = (phase + freq / SAMPLE_RATE as f32).fract();
        let env = (u * 25.0).min(1.0) * (1.0 - u).powf(0.9);
        let sample = (triangle_wave(phase) * 0.55 + (phase * TAU).sin() * 0.45) * env * 0.7;
        out.push(sample.clamp(-0.92, 0.92));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesized_audio_clips_are_finite_and_non_empty() {
        for clip in [
            generate_menu_music(),
            generate_race_music(),
            generate_engine_loop(),
            generate_boost_sfx(),
            generate_pickup_sfx(),
        ] {
            assert!(!clip.is_empty());
            assert!(clip.iter().all(|s| s.is_finite() && *s >= -1.0 && *s <= 1.0));
        }
    }
}
