//! Bounded, persistent Windows effects mixer. Approved asset files are embedded
//! by build.rs when available; existing procedural effects are test fallbacks.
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


#[cfg(target_os = "windows")]
mod mixer {
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
        mpsc::{self, RecvTimeoutError, SyncSender, TrySendError},
    };
    use std::time::{Duration, Instant};

    const MAX_VOICES: usize = 12;
    const MAX_PENDING: usize = 24;
    const TICK: Duration = Duration::from_millis(15);

    struct Settings {
        enabled: AtomicBool,
        volume: AtomicU32,
        epoch: AtomicU64,
    }

    pub(super) struct Mixer {
        settings: Arc<Settings>,
        sender: Option<SyncSender<(Sfx, u64)>>,
        retry_at: Instant,
    }

    impl Mixer {
        pub(super) fn new(enabled: bool, volume: f32) -> Self {
            Self {
                settings: Arc::new(Settings {
                    enabled: AtomicBool::new(enabled),
                    volume: AtomicU32::new(volume.to_bits()),
                    epoch: AtomicU64::new(0),
                }),
                sender: None,
                retry_at: Instant::now(),
            }
        }

        pub(super) fn set_enabled(&self, enabled: bool) {
            let old = self.settings.enabled.swap(enabled, Ordering::AcqRel);
            if old != enabled {
                self.settings.epoch.fetch_add(1, Ordering::AcqRel);
            }
        }

        pub(super) fn set_volume(&self, volume: f32) {
            self.settings.volume.store(volume.to_bits(), Ordering::Release);
        }

        pub(super) fn play(&mut self, kind: Sfx) {
            if !self.settings.enabled.load(Ordering::Acquire) {
                return;
            }
            if self.sender.is_none() {
                if Instant::now() < self.retry_at {
                    return;
                }
                let (tx, rx) = mpsc::sync_channel(MAX_PENDING);
                let settings = Arc::clone(&self.settings);
                if std::thread::Builder::new().name("cursorpets-audio".into())
                    .spawn(move || run_mixer(rx, settings)).is_err()
                {
                    self.retry_at = Instant::now() + Duration::from_secs(2);
                    return;
                }
                self.sender = Some(tx);
            }
            let epoch = self.settings.epoch.load(Ordering::Acquire);
            match self.sender.as_ref().unwrap().try_send((kind, epoch)) {
                Ok(()) | Err(TrySendError::Full(_)) => {}
                Err(TrySendError::Disconnected(_)) => {
                    self.sender = None;
                    self.retry_at = Instant::now() + Duration::from_secs(2);
                }
            }
        }
    }

    fn asset(kind: Sfx) -> &'static [u8] {
        match kind {
            Sfx::Meow => include_bytes!(concat!(env!("OUT_DIR"), "/meow.wav")),
            Sfx::Purr => include_bytes!(concat!(env!("OUT_DIR"), "/purr.wav")),
            Sfx::Fall => include_bytes!(concat!(env!("OUT_DIR"), "/fall.wav")),
            Sfx::TapLeft => include_bytes!(concat!(env!("OUT_DIR"), "/tap_left.wav")),
            Sfx::TapRight => include_bytes!(concat!(env!("OUT_DIR"), "/tap_right.wav")),
            Sfx::Roll => &[],
        }
    }

    // Testers may place the supplied WAVs in an assets directory beside the
    // executable. The files stay local until their provenance is approved.
    fn local_asset(kind: Sfx) -> Option<Arc<[u8]>> {
        let name = match kind {
            Sfx::Meow => "meow.wav",
            Sfx::Purr => "purr.wav",
            Sfx::Fall => "fall.wav",
            Sfx::TapLeft => "tap_left.wav",
            Sfx::TapRight => "tap_right.wav",
            Sfx::Roll => return None,
        };
        let path = std::env::current_exe().ok()?.parent()?.join("assets").join(name);
        let metadata = std::fs::metadata(&path).ok()?;
        if !metadata.is_file() || metadata.len() > 4 * 1024 * 1024 { return None; }
        let bytes = std::fs::read(path).ok()?;
        if bytes.len() < 44 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" { return None; }
        Some(Arc::from(bytes))
    }

    fn run_mixer(rx: mpsc::Receiver<(Sfx, u64)>, settings: Arc<Settings>) {
        let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
            tracing::warn!("Audio output device unavailable; will retry on later input");
            return;
        };
        let kinds = [Sfx::TapLeft, Sfx::TapRight, Sfx::Meow, Sfx::Purr, Sfx::Fall];
        let sounds: [Arc<[u8]>; 5] = kinds.map(|kind| {
            if let Some(local) = local_asset(kind) { return local; }
            let bytes = asset(kind);
            if bytes.is_empty() {
                Arc::from(synth(kind, 1.0))
            } else {
                Arc::from(bytes)
            }
        });
        let mut sinks: Vec<rodio::Sink> = Vec::with_capacity(MAX_VOICES);
        let mut epoch = settings.epoch.load(Ordering::Acquire);
        loop {
            let message = rx.recv_timeout(TICK);
            let active_epoch = settings.epoch.load(Ordering::Acquire);
            let enabled = settings.enabled.load(Ordering::Acquire);
            let volume = f32::from_bits(settings.volume.load(Ordering::Acquire));
            if epoch != active_epoch || !enabled {
                for sink in sinks.drain(..) { sink.stop(); }
                epoch = active_epoch;
            }
            sinks.retain(|sink| !sink.empty());
            for sink in &sinks { sink.set_volume(volume); }
            match message {
                Ok((kind, sent_epoch)) if enabled && sent_epoch == epoch && volume > 0.01 => {
                    let Some(i) = kinds.iter().position(|&candidate| candidate == kind) else { continue; };
                    if sinks.len() >= MAX_VOICES {
                        sinks.remove(0).stop();
                    }
                    if let (Ok(source), Ok(sink)) = (
                        rodio::Decoder::new(std::io::Cursor::new(Arc::clone(&sounds[i]))),
                        rodio::Sink::try_new(&handle),
                    ) {
                        sink.set_volume(volume);
                        sink.append(source);
                        sinks.push(sink);
                    }
                }
                Ok(_) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    }
}

pub struct SoundPlayer {
    enabled: bool,
    volume: f32,
    last: Option<(Sfx, std::time::Instant)>,
    #[cfg(target_os = "windows")]
    mixer: mixer::Mixer,
}

impl SoundPlayer {
    pub fn new(enabled: bool, volume: f32) -> Self {
        let volume = crate::config::normalized_volume(volume);
        Self {
            enabled,
            volume,
            last: None,
            #[cfg(target_os = "windows")]
            mixer: mixer::Mixer::new(enabled, volume),
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.last = None;
        #[cfg(target_os = "windows")]
        self.mixer.set_enabled(enabled);
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = crate::config::normalized_volume(volume);
        #[cfg(target_os = "windows")]
        self.mixer.set_volume(self.volume);
    }

    pub fn play(&mut self, kind: Sfx) {
        if !self.enabled || self.volume <= 0.01 || kind == Sfx::Roll {
            return;
        }
        let now = std::time::Instant::now();
        if let Some((last_kind, at)) = self.last {
            let min_gap = match kind {
                Sfx::TapLeft | Sfx::TapRight => 0,
                _ => 700,
            };
            if last_kind == kind && now.duration_since(at).as_millis() < min_gap {
                return;
            }
        }
        self.last = Some((kind, now));
        #[cfg(target_os = "windows")]
        self.mixer.play(kind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallback_effects_are_pcm_wav() {
        for kind in [Sfx::TapLeft, Sfx::TapRight, Sfx::Meow, Sfx::Purr, Sfx::Fall] {
            let bytes = synth(kind, 1.0);
            assert_eq!(&bytes[..4], b"RIFF");
            assert_eq!(&bytes[8..12], b"WAVE");
            assert!(bytes.len() > 44);
        }
    }
}
