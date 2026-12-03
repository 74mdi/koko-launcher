#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    if let Some(p) = koko_core::mrpack::safe_relative(&text) {
        // A path that passed must never climb out of its folder.
        assert!(p.is_relative());
        assert!(!p.components().any(|c| matches!(c, std::path::Component::ParentDir)));
    }
});
