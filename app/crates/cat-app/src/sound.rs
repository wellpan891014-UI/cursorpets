//! Original synthesized sound effects (no third-party audio assets).
//! Windows: PlaySoundW with in-memory WAV. Other platforms: no-op for now.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sfx {
    TapLeft,
    TapRight,
    Meow,
    Purr,
    Roll,
    Fall,
}

const RATE: u32 = 22050;

fn wav(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

fn synth(kind: Sfx, volume: f32) -> Vec<u8> {
    let dur = match kind {
        Sfx::TapLeft | Sfx::TapRight => 0.06,
        Sfx::Meow => 0.7,
        Sfx::Purr | Sfx::Fall => 1.9,
        Sfx::Roll => 0.55,
    };
    let n = (RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut noise_state: u32 = 0x12345678;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let env = match kind {
            Sfx::TapLeft | Sfx::TapRight => (-t * 55.0).exp(),
            Sfx::Meow => (t * 9.0).min(1.0) * (-(t - 0.18).max(0.0) * 5.0).exp(),
            Sfx::Purr => (t * 6.0).min(1.0) * (-(t - 0.8).max(0.0) * 4.0).exp(),
            Sfx::Roll => (t * 8.0).min(1.0) * (-(t - 0.2).max(0.0) * 6.0).exp(),
            Sfx::Fall => (t * 5.0).min(1.0) * (-(t - 1.2).max(0.0) * 3.5).exp(),
        };
        let v = match kind {
            // very short soft tap (original: ~50ms), right paw slightly higher
            Sfx::TapLeft => (2.0 * std::f32::consts::PI * 740.0 * t).sin() * 0.55,
            Sfx::TapRight => (2.0 * std::f32::consts::PI * 880.0 * t).sin() * 0.55,
            // dizzy fall: descending wobble
            Sfx::Fall => {
                let f = 900.0 - 480.0 * (t / dur) + 60.0 * (2.0 * std::f32::consts::PI * 6.0 * t).sin();
                (2.0 * std::f32::consts::PI * f * t).sin() * 0.4
            }
            // meow: pitch rises then falls, with a little harmonic
            Sfx::Meow => {
                let f = 620.0 + 380.0 * (std::f32::consts::PI * (t / dur)).sin();
                let ph = 2.0 * std::f32::consts::PI * f * t;
                ph.sin() * 0.65 + (2.0 * ph).sin() * 0.18
            }
            // purr: low 52Hz pulsed by 24Hz amplitude modulation
            Sfx::Purr => {
                let am = 0.55 + 0.45 * (2.0 * std::f32::consts::PI * 24.0 * t).sin();
                (2.0 * std::f32::consts::PI * 52.0 * t).sin() * am * 0.9
                    + (2.0 * std::f32::consts::PI * 104.0 * t).sin() * am * 0.3
            }
            // roll: filtered noise whoosh
            Sfx::Roll => {
                noise_state = noise_state.wrapping_mul(1664525).wrapping_add(1013904223);
                let white = ((noise_state >> 16) as f32 / 32768.0) - 1.0;
                white * 0.35
            }
        };
        let s = (v * env * volume.clamp(0.0, 1.0) * 28000.0).clamp(-32000.0, 32000.0);
        samples.push(s as i16);
    }
    wav(&samples)
}

pub struct SoundPlayer {
    pub enabled: bool,
    pub volume: f32,
    last: Option<(Sfx, std::time::Instant)>,
}

impl SoundPlayer {
    pub fn new(enabled: bool, volume: f32) -> Self {
        Self {
            enabled,
            volume: volume.clamp(0.0, 1.0),
            last: None,
        }
    }

    pub fn play(&mut self, kind: Sfx) {
        if !self.enabled || self.volume <= 0.01 {
            return;
        }
        let now = std::time::Instant::now();
        if let Some((last_kind, at)) = self.last {
            let min_gap = match kind {
                Sfx::TapLeft | Sfx::TapRight => 0,
                Sfx::Roll => 500,
                _ => 700,
            };
            if last_kind == kind && now.duration_since(at).as_millis() < min_gap {
                return;
            }
        }
        self.last = Some((kind, now));
        {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("sound-diag.log") {
                let _ = writeln!(f, "play {:?} enabled={} volume={}", kind, self.enabled, self.volume);
            }
        }
        let bytes = match kind {
            // Real recordings: meow CC BY-SA 3.0 (Dan Crosby, via Wikimedia Commons), purr public domain
            // (Insanejeff), via Wikimedia Commons. See assets/SOURCES.md.
            Sfx::Meow => scale_wav(include_bytes!("../assets/meow.wav"), self.volume),
            Sfx::Purr => scale_wav(include_bytes!("../assets/purr.wav"), self.volume),
            Sfx::Fall => scale_wav(include_bytes!("../assets/fall.wav"), self.volume),
            Sfx::TapLeft => scale_wav(include_bytes!("../assets/tap_left.wav"), self.volume),
            Sfx::TapRight => scale_wav(include_bytes!("../assets/tap_right.wav"), self.volume),
            Sfx::Roll => return, // 翻滚不发声（用户确认）
        };
        play_wav(bytes);
    }
}

#[cfg(target_os = "windows")]
fn play_wav(bytes: Vec<u8>) {
    // Persistent rodio mixer: one output stream, each sound is a voice.
    // Rapid clicks overlap instantly with no device reopening.
    use std::sync::mpsc::{channel, Sender};
    use std::sync::OnceLock;
    static TX: OnceLock<Sender<Vec<u8>>> = OnceLock::new();
    let tx = TX.get_or_init(|| {
        let (tx, rx) = channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
                return;
            };
            let mut sinks: Vec<rodio::Sink> = Vec::new();
            while let Ok(bytes) = rx.recv() {
                sinks.retain(|s| !s.empty());
                if let Ok(sink) = rodio::Sink::try_new(&handle) {
                    if let Ok(source) = rodio::Decoder::new(std::io::Cursor::new(bytes)) {
                        sink.append(source);
                        sinks.push(sink);
                    }
                }
            }
        });
        tx
    });
    let _ = tx.send(bytes);
}

#[cfg(not(target_os = "windows"))]
fn play_wav(_bytes: Vec<u8>) {}

/// Scale 16-bit PCM samples inside a WAV buffer by volume.
fn scale_wav(src: &[u8], volume: f32) -> Vec<u8> {
    let mut out = src.to_vec();
    // Find the data chunk.
    let mut i = 12;
    while i + 8 <= out.len() {
        let size = u32::from_le_bytes(out[i + 4..i + 8].try_into().unwrap()) as usize;
        if &out[i..i + 4] == b"data" {
            let start = i + 8;
            let end = (start + size).min(out.len());
            let mut j = start;
            while j + 1 < end {
                let s = i16::from_le_bytes([out[j], out[j + 1]]) as f32;
                let v = (s * volume.clamp(0.0, 1.0)) as i16;
                out[j..j + 2].copy_from_slice(&v.to_le_bytes());
                j += 2;
            }
            break;
        }
        i += 8 + size + (size % 2);
    }
    out
}
