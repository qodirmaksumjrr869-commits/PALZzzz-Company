//! Audio prosedural: semua suara dibuat dari kode (legal, orisinal, tanpa aset eksternal).
use crate::common::Rng;
use crate::ui::settings::Settings;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};

const RATE: u32 = 22050;
const TAU: f32 = 6.283_185_3;

fn wav(samples: &[f32]) -> Vec<u8> {
    let n = samples.len() as u32;
    let data_len = n * 2;
    let mut b: Vec<u8> = Vec::with_capacity(44 + data_len as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 30000.0) as i16;
        b.extend_from_slice(&v.to_le_bytes());
    }
    b
}

fn count(secs: f32) -> usize {
    (RATE as f32 * secs) as usize
}

/// Dengung ambience yang bisa di-loop (jumlah siklus bulat).
fn drone(hz: f32, secs: f32, rng: &mut Rng) -> Vec<f32> {
    let n = count(secs);
    let cycles = (hz * secs).round().max(1.0);
    let f = cycles / secs;
    let mut noise = 0.0f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        noise = noise * 0.995 + (rng.f() - 0.5) * 0.05;
        let v = 0.30 * (TAU * f * t).sin() + 0.14 * (TAU * f * 2.0 * t).sin() + 0.09 * (TAU * f * 3.0 * t + 1.0).sin() + noise;
        out.push(v * 0.8);
    }
    out
}

fn music(rng: &mut Rng) -> Vec<f32> {
    let chords: [[f32; 3]; 4] = [[110.0, 164.8, 220.0], [87.3, 130.8, 174.6], [130.8, 196.0, 261.6], [98.0, 146.8, 196.0]];
    let seg = 4.0f32;
    let mut out = Vec::new();
    for ch in chords.iter() {
        let n = count(seg);
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let w = 0.5 - 0.5 * (TAU * i as f32 / n as f32).cos();
            let mut v = 0.0;
            for (k, f) in ch.iter().enumerate() {
                v += (TAU * f * t).sin() * (0.10 - 0.02 * k as f32);
            }
            v += (rng.f() - 0.5) * 0.004;
            out.push(v * w * 1.4);
        }
    }
    out
}

fn step(rng: &mut Rng) -> Vec<f32> {
    let n = count(0.12);
    let mut lp = 0.0f32;
    (0..n)
        .map(|i| {
            lp = lp * 0.8 + (rng.f() - 0.5) * 0.2;
            lp * (1.0 - i as f32 / n as f32).powi(2) * 3.0
        })
        .collect()
}

fn growl(rng: &mut Rng) -> Vec<f32> {
    let n = count(0.8);
    let mut ph = 0.0f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let p = i as f32 / n as f32;
        let f = 95.0 - 45.0 * p;
        ph += f / RATE as f32;
        let saw = (ph.fract() * 2.0 - 1.0) * 0.4;
        let trem = 0.6 + 0.4 * (TAU * 22.0 * p * 0.8).sin();
        out.push((saw * trem + (rng.f() - 0.5) * 0.15) * (1.0 - p).powf(0.6));
    }
    out
}

fn blip() -> Vec<f32> {
    let n = count(0.12);
    (0..n).map(|i| (TAU * 880.0 * i as f32 / RATE as f32).sin() * 0.4 * (1.0 - i as f32 / n as f32)).collect()
}

fn warn() -> Vec<f32> {
    let n = count(0.5);
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let on = ((t * 8.0) as i32) % 2 == 0;
            let sq = if (TAU * 620.0 * t).sin() > 0.0 { 1.0 } else { -1.0 };
            if on {
                sq * 0.22
            } else {
                0.0
            }
        })
        .collect()
}

fn hit(rng: &mut Rng) -> Vec<f32> {
    let n = count(0.22);
    (0..n)
        .map(|i| {
            let p = i as f32 / n as f32;
            ((rng.f() - 0.5) * 0.6 + (TAU * 110.0 * i as f32 / RATE as f32).sin() * 0.5) * (1.0 - p).powi(2)
        })
        .collect()
}

fn pickup() -> Vec<f32> {
    let n = count(0.22);
    let mut ph = 0.0f32;
    (0..n)
        .map(|i| {
            let p = i as f32 / n as f32;
            ph += (600.0 + 500.0 * p) / RATE as f32;
            (TAU * ph).sin() * 0.35 * (1.0 - p)
        })
        .collect()
}

#[derive(Clone, Copy)]
pub enum Sfx {
    Step,
    Growl,
    Blip,
    Warn,
    Hit,
    Pickup,
}

pub struct Audio {
    amb: Vec<Option<Sound>>,
    music: Option<Sound>,
    step: Option<Sound>,
    growl: Option<Sound>,
    blip: Option<Sound>,
    warn: Option<Sound>,
    hit: Option<Sound>,
    pickup: Option<Sound>,
    cur_amb: Option<usize>,
    music_on: bool,
}

async fn load(samples: Vec<f32>) -> Option<Sound> {
    let bytes = wav(&samples);
    // beri satu frame tiap suara agar aplikasi tidak membeku saat start
    crate::boot::loading("Memuat suara...");
    macroquad::prelude::next_frame().await;
    load_sound_from_bytes(&bytes).await.ok()
}

impl Audio {
    pub async fn load() -> Audio {
        let mut rng = Rng::new(424242);
        // indeks 0 = pesawat, 1..=6 = Mars..Uranus
        let hz = [60.0f32, 55.0, 48.0, 70.0, 45.0, 40.0, 52.0];
        let mut amb = Vec::new();
        for h in hz.iter() {
            let s = drone(*h, 4.0, &mut rng);
            amb.push(load(s).await);
        }
        let m = music(&mut rng);
        let st = step(&mut rng);
        let gr = growl(&mut rng);
        let ht = hit(&mut rng);
        Audio {
            amb,
            music: load(m).await,
            step: load(st).await,
            growl: load(gr).await,
            blip: load(blip()).await,
            warn: load(warn()).await,
            hit: load(ht).await,
            pickup: load(pickup()).await,
            cur_amb: None,
            music_on: false,
        }
    }

    /// Dipanggil tiap frame. `amb_idx`: 0 = pesawat, 1..6 = planet.
    pub fn update(&mut self, amb_idx: usize, s: &Settings) {
        let amb_vol = (s.master * s.sfx * 0.8).clamp(0.0, 1.0);
        let mus_vol = (s.master * s.music * 0.7).clamp(0.0, 1.0);
        if self.cur_amb != Some(amb_idx) {
            if let Some(c) = self.cur_amb {
                if let Some(Some(sn)) = self.amb.get(c) {
                    stop_sound(sn);
                }
            }
            if let Some(Some(sn)) = self.amb.get(amb_idx) {
                play_sound(sn, PlaySoundParams { looped: true, volume: amb_vol });
            }
            self.cur_amb = Some(amb_idx);
        }
        if let Some(Some(sn)) = self.amb.get(amb_idx) {
            set_sound_volume(sn, amb_vol);
        }
        if let Some(m) = &self.music {
            if !self.music_on {
                play_sound(m, PlaySoundParams { looped: true, volume: mus_vol });
                self.music_on = true;
            }
            set_sound_volume(m, mus_vol);
        }
    }

    pub fn sfx(&self, which: Sfx, s: &Settings) {
        let vol = (s.master * s.sfx).clamp(0.0, 1.0);
        if vol <= 0.01 {
            return;
        }
        let snd = match which {
            Sfx::Step => &self.step,
            Sfx::Growl => &self.growl,
            Sfx::Blip => &self.blip,
            Sfx::Warn => &self.warn,
            Sfx::Hit => &self.hit,
            Sfx::Pickup => &self.pickup,
        };
        if let Some(sn) = snd {
            play_sound(sn, PlaySoundParams { looped: false, volume: vol });
        }
    }
}
