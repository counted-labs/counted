#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| ui::fuzz::composite_sig(data));
