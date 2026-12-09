use std::f32::consts::TAU;

use macroquad::audio::{
    PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume,
};

const SR: f32 = 44_100.0;

#[derive(Clone, Copy, Debug)]
pub enum Sfx {
    Phaser = 0,
    DalekShot,
    Explosion,
    Hit,
    Hurt,
    Pickup,
    UiMove,
    UiSelect,
    UiBack,
    Klaxon,
    DalekVoice,
    Spawn,
    Heartbeat,
    Victory,
    Ricochet,
    Tribble,
}

pub const SFX_COUNT: usize = 16;

pub struct Audio {
    music: Option<Sound>,
    ambient: Option<Sound>,
    sfx: Vec<Option<Sound>>,
    music_volume: f32,
    sfx_volume: f32,
}

impl Audio {
    pub async fn new() -> Self {
        let music_samples = make_music();
        let ambient_samples = make_ambient();
        let mut sfx = Vec::with_capacity(SFX_COUNT);
        sfx.push(load_wav(&make_phaser()).await);
        sfx.push(load_wav(&make_dalek_shot()).await);
        sfx.push(load_wav(&make_explosion()).await);
        sfx.push(load_wav(&make_hit()).await);
        sfx.push(load_wav(&make_hurt()).await);
        sfx.push(load_wav(&make_pickup()).await);
        sfx.push(load_wav(&make_ui_move()).await);
        sfx.push(load_wav(&make_ui_select()).await);
        sfx.push(load_wav(&make_ui_back()).await);
        sfx.push(load_wav(&make_klaxon()).await);
        sfx.push(load_wav(&make_dalek_voice()).await);
        sfx.push(load_wav(&make_spawn()).await);
        sfx.push(load_wav(&make_heartbeat()).await);
        sfx.push(load_wav(&make_victory()).await);
        sfx.push(load_wav(&make_ricochet()).await);
        sfx.push(load_wav(&make_tribble_coo()).await);
        Self {
            music: load_wav(&music_samples).await,
            ambient: load_wav(&ambient_samples).await,
            sfx,
            music_volume: 0.6,
            sfx_volume: 0.8,
        }
    }

    pub fn start(&mut self, music_volume: f32) {
        self.set_music_volume(music_volume);
        if let Some(m) = &self.music {
            play_sound(
                m,
                PlaySoundParams {
                    looped: true,
                    volume: self.music_volume * 0.48,
                },
            );
        }
        if let Some(a) = &self.ambient {
            play_sound(
                a,
                PlaySoundParams {
                    looped: true,
                    volume: self.music_volume * 0.20,
                },
            );
        }
    }

    pub fn set_music_volume(&mut self, v: f32) {
        self.music_volume = v.clamp(0.0, 1.0);
        if let Some(m) = &self.music {
            set_sound_volume(m, self.music_volume * 0.48);
        }
        if let Some(a) = &self.ambient {
            set_sound_volume(a, self.music_volume * 0.20);
        }
    }

    pub fn set_sfx_volume(&mut self, v: f32) {
        self.sfx_volume = v.clamp(0.0, 1.0);
    }

    pub fn play(&self, sfx: Sfx) {
        self.play_scaled(sfx, 1.0);
    }

    pub fn play_scaled(&self, sfx: Sfx, scale: f32) {
        if self.sfx_volume <= 0.001 {
            return;
        }
        if let Some(Some(s)) = self.sfx.get(sfx as usize) {
            let volume = (self.sfx_volume * scale).clamp(0.0, 1.0);
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }
}

async fn load_wav(samples: &[f32]) -> Option<Sound> {
    let data = wav_bytes(samples);
    load_sound_from_bytes(&data).await.ok()
}

fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + samples.len() * 2) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(SR as u32).to_le_bytes());
    out.extend_from_slice(&(SR as u32 * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&((samples.len() * 2) as u32).to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

fn saw(phase: f32) -> f32 {
    2.0 * (phase - phase.floor()) - 1.0
}

fn square(phase: f32, duty: f32) -> f32 {
    if phase - phase.floor() < duty {
        1.0
    } else {
        -1.0
    }
}

fn midi_freq(m: f32) -> f32 {
    440.0 * 2.0f32.powf((m - 69.0) / 12.0)
}

fn lp_coef(cutoff: f32) -> f32 {
    1.0 - (-TAU * cutoff / SR).exp()
}

fn add_at(buf: &mut [f32], idx: usize, v: f32) {
    let len = buf.len();
    if len > 0 {
        buf[idx % len] += v;
    }
}

fn wrap_idx(start: f32, offset: usize, len: usize) -> usize {
    ((start * SR) as usize + offset) % len
}

struct Noise(u32);

impl Noise {
    fn new(seed: u32) -> Self {
        Self(seed)
    }
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.0 >> 8) as f32 / 16_777_216.0) * 2.0 - 1.0
    }
}

// ---------------------------------------------------------------------------
// Music: an original 1970s hard-rock pastiche in E minor, 100 BPM, 8 bars.
// ---------------------------------------------------------------------------

fn make_music() -> Vec<f32> {
    let bpm = 100.0f32;
    let beat = 60.0 / bpm;
    let bars = 8;
    let len = ((bars as f32 * 4.0 * beat) * SR) as usize;
    let mut buf = vec![0.0f32; len];

    // E5 / E5 / C5 / D5 / E5 / E5 / C5 / D5
    let roots = [40.0, 40.0, 36.0, 38.0, 40.0, 40.0, 36.0, 38.0];

    for bar in 0..bars {
        let root = roots[bar];
        let bar_start = bar as f32 * 4.0 * beat;

        // driving palm-muted power chords
        let slots: &[f32] = if bar % 4 == 3 {
            &[0.0, 0.5, 1.0, 2.0, 2.5, 3.0, 3.5]
        } else {
            &[0.0, 0.5, 1.0, 2.0, 2.5, 3.0, 3.5]
        };
        for (i, &slot) in slots.iter().enumerate() {
            let start = bar_start + slot * beat;
            let dur = if slot == 3.5 { 0.36 } else { 0.22 };
            let muted = i != 0;
            add_power_chord(&mut buf, start, dur, root, 0.075, muted);
        }
        if bar % 4 == 3 {
            add_power_chord(&mut buf, bar_start + 2.0 * beat, 1.4, root, 0.065, false);
        }

        // bass
        for (slot, dur, transpose) in [
            (0.0f32, 0.42f32, 0.0f32),
            (1.0, 0.42, 0.0),
            (2.0, 0.42, 0.0),
            (3.0, 0.38, 0.0),
            (3.5, 0.32, 0.0),
        ] {
            add_bass(
                &mut buf,
                bar_start + slot * beat,
                dur * beat,
                root - 12.0 + transpose,
                0.20,
            );
        }

        // drums
        let kicks = if bar % 4 == 3 {
            &[0.0f32, 1.5, 2.0, 3.5][..]
        } else {
            &[0.0f32, 2.0, 2.5][..]
        };
        for &k in kicks {
            add_kick(&mut buf, bar_start + k * beat, 0.30);
        }
        for &s in &[1.0f32, 3.0] {
            add_snare(&mut buf, bar_start + s * beat, 0.22);
        }
        for h in 0..8 {
            let open = h == 7;
            add_hat(
                &mut buf,
                bar_start + h as f32 * 0.5 * beat,
                if open { 0.14 } else { 0.06 },
                if open { 0.10 } else { 0.055 },
            );
        }
        if bar == 0 || bar == 4 {
            add_crash(&mut buf, bar_start, 0.12);
        }

        // Hammond-ish organ stabs
        if bar % 2 == 1 {
            for slot in [1.5f32, 3.5] {
                add_organ_stab(&mut buf, bar_start + slot * beat, 0.16, root, 0.045);
            }
        }
    }

    // lead break over the last two bars
    let lead = [
        (24.0f32, 0.4f32, 64.0f32),
        (24.5, 0.4, 67.0),
        (25.0, 0.4, 69.0),
        (25.5, 0.9, 71.0),
        (27.0, 0.4, 74.0),
        (27.5, 0.4, 71.0),
        (28.0, 1.1, 69.0),
        (30.0, 0.4, 67.0),
        (30.5, 0.4, 69.0),
        (31.0, 0.8, 64.0),
    ];
    for (start_beat, dur_beats, note) in lead {
        add_lead(&mut buf, start_beat * beat, dur_beats * beat, note, 0.10);
    }

    // master
    let mut peak = 0.0f32;
    for s in buf.iter_mut() {
        *s = (*s * 1.3).tanh() * 0.95;
        peak = peak.max(s.abs());
    }
    if peak > 1e-6 {
        let g = 0.82 / peak;
        for s in buf.iter_mut() {
            *s *= g;
        }
    }
    // Remove the seam at the loop point with a tiny fade in/out.
    let fade = (0.010 * SR) as usize;
    let len = buf.len();
    for i in 0..fade.min(len / 2) {
        let t = i as f32 / fade as f32;
        buf[i] *= t;
        buf[len - 1 - i] *= t;
    }
    buf
}

fn add_power_chord(buf: &mut [f32], start: f32, dur: f32, root: f32, gain: f32, muted: bool) {
    for (ni, interval) in [0.0f32, 7.0, 12.0].iter().enumerate() {
        let _n_start = start + ni as f32 * 0.006;
        let f = midi_freq(root + *interval);
        let n = (dur * SR) as usize;
        let mut phase1 = 0.0f32;
        let mut phase2 = 0.0f32;
        let mut lp = 0.0f32;
        let coef = lp_coef(if muted { 1050.0 } else { 2400.0 });
        let mut noise = Noise::new((start * 1000.0) as u32 + ni as u32 * 17);
        for i in 0..n {
            let t = i as f32 / SR;
            let dt = 1.0 / SR;
            phase1 = (phase1 + f * dt) % 1.0;
            phase2 = (phase2 + f * 1.0035 * dt) % 1.0;
            let attack = (t / 0.004).min(1.0);
            let decay = 0.52 + 0.48 * (-t * 5.0).exp();
            let release = ((dur - t) / 0.035).clamp(0.0, 1.0);
            let click = noise.next() * (-t * 180.0).exp() * 0.35;
            let raw = saw(phase1) * 0.55 + saw(phase2) * 0.35 + square(phase1, 0.5) * 0.12 + click;
            let driven = (raw * 4.0).tanh();
            lp += (driven - lp) * coef;
            let v = lp * attack * decay * release * gain;
            add_at(buf, wrap_idx(start + ni as f32 * 0.006, i, buf.len()), v);
        }
    }
}

fn add_bass(buf: &mut [f32], start: f32, dur: f32, midi: f32, gain: f32) {
    let f = midi_freq(midi);
    let n = (dur * SR) as usize;
    let mut phase = 0.0f32;
    let mut lp = 0.0f32;
    let coef = lp_coef(280.0);
    for i in 0..n {
        let t = i as f32 / SR;
        phase = (phase + f / SR) % 1.0;
        let env = (t / 0.006).min(1.0) * (-t * 3.2).exp() * ((dur - t) / 0.03).clamp(0.0, 1.0);
        let raw = saw(phase) * 0.55 + (phase * TAU).sin() * 0.55;
        lp += (raw - lp) * coef;
        let v = (lp * 1.6).tanh() * env * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
    }
}

fn add_organ_stab(buf: &mut [f32], start: f32, dur: f32, root: f32, gain: f32) {
    for interval in [12.0f32, 15.0, 19.0] {
        let f = midi_freq(root + interval);
        let n = (dur * SR) as usize;
        let mut ph = 0.0f32;
        let mut ph2 = 0.0f32;
        for i in 0..n {
            let t = i as f32 / SR;
            ph = (ph + f / SR) % 1.0;
            ph2 = (ph2 + f * 1.01 / SR) % 1.0;
            let env = (t / 0.008).min(1.0) * (-t * 10.0).exp() * ((dur - t) / 0.05).clamp(0.0, 1.0);
            let v = ((ph * TAU).sin() * 0.6 + square(ph2, 0.35) * 0.18) * env * gain;
            add_at(buf, wrap_idx(start, i, buf.len()), v);
        }
    }
}

fn add_lead(buf: &mut [f32], start: f32, dur: f32, midi: f32, gain: f32) {
    let f = midi_freq(midi);
    let n = (dur * SR) as usize;
    let mut phase = 0.0f32;
    let mut lp = 0.0f32;
    let coef = lp_coef(3200.0);
    for i in 0..n {
        let t = i as f32 / SR;
        let vibrato = 1.0 + (TAU * 5.2 * t).sin() * 0.006;
        phase = (phase + f * vibrato / SR) % 1.0;
        let env = (t / 0.012).min(1.0) * (-t * 1.8).exp() * ((dur - t) / 0.09).clamp(0.0, 1.0);
        let raw = saw(phase) * 0.5 + square(phase, 0.42) * 0.2;
        lp += (raw - lp) * coef;
        let v = (lp * 2.6).tanh() * env * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
        // slapback
        add_at(buf, wrap_idx(start + 0.19, i, buf.len()), v * 0.30);
        add_at(buf, wrap_idx(start + 0.38, i, buf.len()), v * 0.11);
    }
}

fn add_kick(buf: &mut [f32], start: f32, gain: f32) {
    let n = (0.42 * SR) as usize;
    let mut phase = 0.0f32;
    let mut noise = Noise::new(0x1234);
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 42.0 + 90.0 * (-t * 40.0).exp();
        phase = (phase + f / SR) % 1.0;
        let click = noise.next() * (-t * 220.0).exp() * 0.25;
        let v = ((phase * TAU).sin() * (-t * 8.5).exp() + click) * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
    }
}

fn add_snare(buf: &mut [f32], start: f32, gain: f32) {
    let n = (0.30 * SR) as usize;
    let mut noise = Noise::new(0x77aa_3211);
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = noise.next();
        let hp = w - prev;
        prev = w;
        let body = (TAU * 185.0 * t).sin() * (-t * 24.0).exp() * 0.5;
        let v = (hp * 0.65 * (-t * 18.0).exp() + body) * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
    }
}

fn add_hat(buf: &mut [f32], start: f32, dur: f32, gain: f32) {
    let n = (dur * SR) as usize;
    let mut noise = Noise::new(0xabe1_2345);
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = noise.next();
        let hp = w - prev;
        prev = w;
        let v = hp * (-t * 55.0).exp() * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
    }
}

fn add_crash(buf: &mut [f32], start: f32, gain: f32) {
    let n = (1.8 * SR) as usize;
    let mut noise = Noise::new(0x0bad_f00d);
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = noise.next();
        let hp = w - prev * 0.7;
        prev = w;
        let metal = ((TAU * 4100.0 * t).sin() + (TAU * 6170.0 * t).sin()) * 0.08;
        let v = (hp * 0.35 + metal) * (-t * 2.1).exp() * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
    }
}

// ---------------------------------------------------------------------------
// Ambience: engine room drone.
// ---------------------------------------------------------------------------

fn make_ambient() -> Vec<f32> {
    let dur = 12.0f32;
    let len = (dur * SR) as usize;
    let mut buf = vec![0.0f32; len];
    let mut lp = 0.0f32;
    let mut noise = Noise::new(0xdead_beef);
    for i in 0..len {
        let t = i as f32 / SR;
        let lfo = 0.6 + 0.4 * (TAU * 0.07 * t).sin();
        let hum = (TAU * 38.0 * t).sin() * 0.055
            + (TAU * 57.0 * t).sin() * 0.035
            + (TAU * 114.0 * t).sin() * 0.012;
        lp += (noise.next() - lp) * lp_coef(180.0);
        let v = (hum + lp * 0.08) * lfo;
        buf[i] = v;
    }
    // occasional distant metallic creaks
    for (start, f) in [(2.4f32, 720.0f32), (6.8, 540.0), (10.1, 860.0)] {
        let n = (1.4 * SR) as usize;
        let mut ph = 0.0f32;
        for i in 0..n {
            let t = i as f32 / SR;
            ph = (ph + f * (1.0 - t * 0.08) / SR) % 1.0;
            let env = (t / 0.02).min(1.0) * (-t * 2.5).exp();
            add_at(
                &mut buf,
                wrap_idx(start, i, len),
                (ph * TAU).sin() * env * 0.018,
            );
        }
    }
    let peak = buf.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak > 1e-6 {
        let g = 0.30 / peak;
        for s in &mut buf {
            *s *= g;
        }
    }
    buf
}

// ---------------------------------------------------------------------------
// Sound effects
// ---------------------------------------------------------------------------

fn make_phaser() -> Vec<f32> {
    let dur = 0.34f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut noise = Noise::new(0x1234_aaaa);
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 170.0 + 2100.0 * (-t * 10.0).exp();
        phase = (phase + f / SR) % 1.0;
        let modu = (TAU * 33.0 * t).sin();
        let raw = (phase * TAU).sin() * (0.65 + 0.35 * modu) + square(phase, 0.35) * 0.14;
        let crack = noise.next() * (-t * 140.0).exp() * 0.4;
        let env = (t / 0.003).min(1.0) * (-t * 8.5).exp();
        out[i] = (raw * 1.7).tanh() * env * 0.55 + crack;
    }
    out
}

fn make_dalek_shot() -> Vec<f32> {
    let dur = 0.32f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 380.0 + 900.0 * (-t * 7.0).exp();
        phase = (phase + f / SR) % 1.0;
        let modu = (TAU * 58.0 * t).sin();
        let raw = saw(phase) * 0.55 + square(phase * 1.5, 0.3) * 0.2;
        let env = (t / 0.004).min(1.0) * (-t * 11.0).exp();
        out[i] = (raw * 2.6).tanh() * (0.6 + modu * 0.4) * env * 0.5;
    }
    out
}

fn make_explosion() -> Vec<f32> {
    let dur = 1.15f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5150_1234);
    let mut lp = 0.0f32;
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        lp += (noise.next() - lp) * lp_coef(240.0 + 900.0 * (-t * 4.0).exp());
        phase = (phase + (35.0 + 50.0 * (-t * 22.0).exp()) / SR) % 1.0;
        let env = (t / 0.006).min(1.0) * (-t * 4.2).exp();
        let crackle = noise.next() * (-t * 7.0).exp() * 0.18;
        out[i] = (lp * 1.4 + (phase * TAU).sin() * 0.5 + crackle) * env * 0.75;
    }
    out
}

fn make_hit() -> Vec<f32> {
    let dur = 0.12f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x9abc_1111);
    for i in 0..n {
        let t = i as f32 / SR;
        let env = (-t * 35.0).exp();
        out[i] = (noise.next() * 0.5 + (TAU * 260.0 * t).sin() * 0.4) * env * 0.45;
    }
    out
}

fn make_hurt() -> Vec<f32> {
    let dur = 0.4f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x42af_4444);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        phase = (phase + (70.0 + 40.0 * (-t * 10.0).exp()) / SR) % 1.0;
        let env = (-t * 9.0).exp();
        out[i] = ((phase * TAU).sin() * 0.6 + noise.next() * 0.25) * env * 0.55;
    }
    out
}

fn make_pickup() -> Vec<f32> {
    let dur = 0.65f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    for (k, f) in [523.25f32, 659.25, 783.99, 1046.5].iter().enumerate() {
        let start = k as f32 * 0.09;
        let nn = (0.4 * SR) as usize;
        let mut phase = 0.0f32;
        for i in 0..nn {
            let t = i as f32 / SR;
            phase = (phase + f / SR) % 1.0;
            let env = (t / 0.006).min(1.0) * (-t * 8.0).exp();
            let v = ((phase * TAU).sin() * 0.6 + (phase * TAU * 2.0).sin() * 0.2) * env * 0.13;
            add_at(&mut out, wrap_idx(start, i, n), v);
        }
    }
    out
}

fn make_ui_move() -> Vec<f32> {
    let n = (0.055 * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        phase = (phase + 880.0 / SR) % 1.0;
        out[i] = square(phase, 0.5) * (-t * 90.0).exp() * 0.12;
    }
    out
}

fn make_ui_select() -> Vec<f32> {
    let dur = 0.18f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    for (start, f) in [(0.0f32, 660.0f32), (0.075, 990.0)] {
        let nn = (0.12 * SR) as usize;
        let mut phase = 0.0f32;
        for i in 0..nn {
            let t = i as f32 / SR;
            phase = (phase + f / SR) % 1.0;
            let env = (t / 0.004).min(1.0) * (-t * 24.0).exp();
            add_at(
                &mut out,
                wrap_idx(start, i, n),
                square(phase, 0.35) * env * 0.12,
            );
        }
    }
    out
}

fn make_ui_back() -> Vec<f32> {
    let dur = 0.16f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    for (start, f) in [(0.0f32, 440.0f32), (0.07, 220.0)] {
        let nn = (0.10 * SR) as usize;
        let mut phase = 0.0f32;
        for i in 0..nn {
            let t = i as f32 / SR;
            phase = (phase + f / SR) % 1.0;
            let env = (t / 0.004).min(1.0) * (-t * 25.0).exp();
            add_at(
                &mut out,
                wrap_idx(start, i, n),
                square(phase, 0.5) * env * 0.10,
            );
        }
    }
    out
}

fn make_klaxon() -> Vec<f32> {
    let dur = 1.8f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let cycle = (t * 1.7).fract();
        let f = if cycle < 0.5 { 330.0 } else { 440.0 };
        phase = (phase + f / SR) % 1.0;
        let gate = ((t * 4.0).fract() < 0.82) as u8 as f32;
        let env = (t / 0.02).min(1.0) * ((dur - t) / 0.08).clamp(0.0, 1.0);
        out[i] = (square(phase, 0.5) * 0.16 + saw(phase) * 0.08) * gate * env * 0.7;
    }
    out
}

fn make_dalek_voice() -> Vec<f32> {
    let dur = 1.7f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut noise = Noise::new(0xd4_1e_c0);
    for i in 0..n {
        let t = i as f32 / SR;
        let syllable = match t {
            0.05..=0.32 => 1.0,
            0.38..=0.72 => 0.8,
            0.78..=1.10 => 0.9,
            1.16..=1.52 => 0.7,
            _ => 0.0,
        };
        let f = 94.0 + (TAU * 3.0 * t).sin() * 4.0;
        phase = (phase + f / SR) % 1.0;
        let ring = (TAU * 31.0 * t).sin();
        let raw = (saw(phase) * 0.6 + noise.next() * 0.18) * (0.55 + 0.45 * ring);
        let env = if syllable > 0.0 {
            (syllable * (1.0 - ((t * 9.0).fract()) * 0.7)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        out[i] = (raw * 3.5).tanh() * env * 0.28;
    }
    out
}

fn make_spawn() -> Vec<f32> {
    let dur = 0.85f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut noise = Noise::new(0x7777_1111);
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 80.0 + 1400.0 * (t / dur).powf(2.0);
        phase = (phase + f / SR) % 1.0;
        let shimmer = (TAU * 2900.0 * t).sin() * 0.1 + noise.next() * 0.08;
        let env = (t / 0.02).min(1.0) * ((dur - t) / 0.12).clamp(0.0, 1.0);
        out[i] = ((phase * TAU).sin() * 0.25 + shimmer) * env;
    }
    out
}

fn make_heartbeat() -> Vec<f32> {
    let dur = 0.85f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    for start in [0.0f32, 0.24] {
        let nn = (0.26 * SR) as usize;
        let mut phase = 0.0f32;
        for i in 0..nn {
            let t = i as f32 / SR;
            phase = (phase + (55.0 + 30.0 * (-t * 25.0).exp()) / SR) % 1.0;
            let env = (t / 0.006).min(1.0) * (-t * 15.0).exp();
            add_at(
                &mut out,
                wrap_idx(start, i, n),
                (phase * TAU).sin() * env * 0.45,
            );
        }
    }
    out
}

fn make_victory() -> Vec<f32> {
    let dur = 2.8f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    // big E major-ish rock chord and a snare hit
    for (k, interval) in [0.0f32, 7.0, 12.0, 16.0].iter().enumerate() {
        let f = midi_freq(40.0 + *interval);
        let nn = (2.5 * SR) as usize;
        let mut phase1 = 0.0f32;
        let mut phase2 = 0.0f32;
        let mut lp = 0.0f32;
        for i in 0..nn {
            let t = i as f32 / SR;
            phase1 = (phase1 + f / SR) % 1.0;
            phase2 = (phase2 + f * 1.004 / SR) % 1.0;
            let env = (t / 0.008).min(1.0) * (-t * 1.6).exp() * ((2.5 - t) / 0.2).clamp(0.0, 1.0);
            lp += (saw(phase1) + saw(phase2) * 0.7 - lp) * lp_coef(2000.0);
            add_at(
                &mut out,
                wrap_idx(k as f32 * 0.02, i, n),
                (lp * 2.0).tanh() * env * 0.16,
            );
        }
    }
    add_kick(&mut out, 0.0, 0.24);
    add_snare(&mut out, 0.0, 0.24);
    add_crash(&mut out, 0.0, 0.16);
    add_crash(&mut out, 1.4, 0.12);
    out
}

fn make_ricochet() -> Vec<f32> {
    let dur = 0.22f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5e1f_7701);
    let mut p1 = 0.0f32;
    let mut p2 = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        p1 = (p1 + (1850.0 - 900.0 * t) / SR) % 1.0;
        p2 = (p2 + (2900.0 - 1400.0 * t) / SR) % 1.0;
        let env = (t / 0.002).min(1.0) * (-t * 18.0).exp();
        let ring = (p1 * TAU).sin() * 0.35 + (p2 * TAU).sin() * 0.18;
        let click = noise.next() * (-t * 90.0).exp() * 0.35;
        out[i] = (ring + click) * env * 0.4;
    }
    out
}

fn make_tribble_coo() -> Vec<f32> {
    let dur = 0.6f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut overtone = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 380.0 + 70.0 * (TAU * 5.5 * t).sin() + 18.0 * (TAU * 17.0 * t).sin();
        phase = (phase + f / SR) % 1.0;
        overtone = (overtone + f * 2.01 / SR) % 1.0;
        let env = (t / 0.03).min(1.0) * ((dur - t) / 0.18).clamp(0.0, 1.0);
        let purr = (phase * TAU).sin() * 0.55 + (overtone * TAU).sin() * 0.18;
        let tremolo = 0.72 + 0.28 * (TAU * 24.0 * t + 0.7).sin();
        out[i] = purr * tremolo * env * 0.16;
    }
    out
}

/// Generate every soundtrack/SFX buffer and write them to WAV files.
/// This is a development helper for auditioning the procedural audio.
pub fn dump_audio(dir: &str) -> std::io::Result<()> {
    use std::fs;
    fs::create_dir_all(dir)?;
    let items: [(&str, Vec<f32>); 18] = [
        ("music_70s_rock", make_music()),
        ("ambient_engine", make_ambient()),
        ("phaser", make_phaser()),
        ("dalek_shot", make_dalek_shot()),
        ("explosion", make_explosion()),
        ("hit", make_hit()),
        ("hurt", make_hurt()),
        ("pickup", make_pickup()),
        ("ui_move", make_ui_move()),
        ("ui_select", make_ui_select()),
        ("ui_back", make_ui_back()),
        ("klaxon", make_klaxon()),
        ("dalek_voice", make_dalek_voice()),
        ("spawn", make_spawn()),
        ("heartbeat", make_heartbeat()),
        ("victory", make_victory()),
        ("ricochet", make_ricochet()),
        ("tribble", make_tribble_coo()),
    ];
    for (name, samples) in items {
        fs::write(format!("{dir}/{name}.wav"), wav_bytes(&samples))?;
    }
    Ok(())
}
