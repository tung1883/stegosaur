//! Damaged and made-up files must be refused with an error, never with a panic. The damage is seeded,
//! so a failure names a case that can be run again.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use stegosaur::AnyCarrier;

const CASES: usize = 400;

fn covers() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("data")
}

fn damage(original: &[u8], rng: &mut ChaCha8Rng) -> Vec<u8> {
    let mut bytes = original.to_vec();
    match rng.gen_range(0..4) {
        // cut short
        0 => bytes.truncate(rng.gen_range(0..=bytes.len())),
        // flip a few bytes in the headers, where sizes and tables live
        1 => {
            let head = bytes.len().min(700);
            for _ in 0..rng.gen_range(1..8) {
                let at = rng.gen_range(0..head);
                bytes[at] = rng.r#gen();
            }
        }
        // flip bytes anywhere
        2 => {
            for _ in 0..rng.gen_range(1..40) {
                let at = rng.gen_range(0..bytes.len());
                bytes[at] ^= rng.gen_range(1..=255u8);
            }
        }
        // overwrite a run with one extreme value
        _ => {
            let start = rng.gen_range(0..bytes.len().min(700));
            let end = (start + rng.gen_range(1..16)).min(bytes.len());
            bytes[start..end].fill(if rng.r#gen() { 0xFF } else { 0 });
        }
    }
    bytes
}

fn stress(name: &str, original: &[u8]) {
    let extension = name.rsplit('.').next().unwrap();
    let path = std::env::temp_dir().join(format!("stegosaur-hostile-{}-{name}", std::process::id()));
    let mut failures = Vec::new();
    for case in 0..CASES {
        let mut rng = ChaCha8Rng::seed_from_u64(case as u64);
        std::fs::write(&path, damage(original, &mut rng)).unwrap();
        let loaded = catch_unwind(AssertUnwindSafe(|| {
            let _ = AnyCarrier::load(&path);
        }));
        if loaded.is_err() {
            failures.push(case);
        }
    }
    let _ = std::fs::remove_file(path);
    assert!(failures.is_empty(), "{extension}: {} of {CASES} damaged files panicked, first cases {:?}", failures.len(), &failures[..failures.len().min(10)]);
}

#[test]
fn damaged_baseline_jpeg() {
    stress("a.jpg", &std::fs::read(covers().join("tower.jpg")).unwrap());
}

#[test]
fn damaged_progressive_jpeg() {
    stress("b.jpg", &std::fs::read(covers().join("tower_progressive.jpg")).unwrap());
}

#[test]
fn damaged_grayscale_jpeg() {
    stress("c.jpg", &std::fs::read(covers().join("tower_grayscale.jpg")).unwrap());
}

#[test]
fn damaged_png() {
    let mut picture = stegosaur::ImageCarrier::from_rgb(32, 32, (0..32 * 32 * 3).map(|i| i as u8).collect()).unwrap();
    let path = std::env::temp_dir().join(format!("stegosaur-hostile-source-{}.png", std::process::id()));
    picture.save(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let _ = &mut picture;
    stress("d.png", &bytes);
}

#[test]
fn damaged_wav() {
    let path = std::env::temp_dir().join(format!("stegosaur-hostile-source-{}.wav", std::process::id()));
    let spec = hound::WavSpec { channels: 1, sample_rate: 8000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    for i in 0..2000i32 {
        writer.write_sample((i % 3000) as i16).unwrap();
    }
    writer.finalize().unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    stress("e.wav", &bytes);
}
