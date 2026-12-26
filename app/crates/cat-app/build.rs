// Build offline, even when the optional recorded sound assets are absent.
// A present file must be a bounded RIFF/WAVE container. Missing files use
// the existing procedural fallback and are explicitly reported by Cargo.
use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));
    for name in ["meow.wav", "purr.wav", "fall.wav", "tap_left.wav", "tap_right.wav"] {
        let path = PathBuf::from("assets").join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        let data = match fs::metadata(&path) {
            Ok(meta) => {
                assert!(meta.is_file() && meta.len() <= 4 * 1024 * 1024, "Invalid asset size: {name}");
                let data = fs::read(&path).expect("Read sound asset");
                assert!(data.len() >= 44 && &data[..4] == b"RIFF" && &data[8..12] == b"WAVE",
                    "Invalid WAV resource: {name}");
                data
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                println!("cargo:warning=Missing {name}; procedural test fallback will be used");
                Vec::new()
            }
            Err(e) => panic!("Read asset metadata {name}: {e}"),
        };
        fs::write(out.join(name), data).expect("Write embedded resource");
    }
}
