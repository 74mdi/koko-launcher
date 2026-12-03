#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let _ = koko_core::crashes::analyze(&text);
    let _ = koko_launch::crash::analyze(&text);
});
