//! Any file given as an image or audio cover must be refused or loaded, never panic.
//! The first byte picks the extension, the rest is the file.
#![no_main]

use libfuzzer_sys::fuzz_target;
use stegosaur::AnyCarrier;

const KINDS: [&str; 7] = ["png", "bmp", "tiff", "ppm", "webp", "wav", "flac"];

fuzz_target!(|data: &[u8]| {
    let Some((&pick, file)) = data.split_first() else { return };
    let extension = KINDS[pick as usize % KINDS.len()];
    let path = std::env::temp_dir().join(format!("stegosaur-fuzz-{}.{extension}", std::process::id()));
    if std::fs::write(&path, file).is_ok() {
        let _ = AnyCarrier::load(&path);
    }
});
