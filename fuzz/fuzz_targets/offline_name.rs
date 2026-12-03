#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    if let Ok(name) = koko_core::accounts::valid_offline_name(&text) {
        let id = koko_core::accounts::offline_uuid(&name);
        assert_eq!(id.len(), 32);
        assert!(id.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(id.as_bytes()[12], b'3');
    }
});
