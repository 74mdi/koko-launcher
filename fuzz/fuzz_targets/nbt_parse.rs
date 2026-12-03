#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok((name, tree)) = koko_core::nbt::parse(data) {
        // Anything that parses must write back and parse to the same tree.
        let again = koko_core::nbt::write(&name, &tree);
        let (_, t2) = koko_core::nbt::parse(&again).expect("re-parse");
        assert_eq!(format!("{tree:?}"), format!("{t2:?}"));
    }
});
