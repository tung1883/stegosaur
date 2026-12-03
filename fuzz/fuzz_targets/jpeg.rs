//! Any bytes given as a JPEG must be refused or parsed and written back, never panic.
#![no_main]

use libfuzzer_sys::fuzz_target;
use stegosaur::JpegCarrier;

fuzz_target!(|data: &[u8]| {
    if let Ok(carrier) = JpegCarrier::from_bytes(data) {
        let _ = carrier.to_bytes();
    }
});
