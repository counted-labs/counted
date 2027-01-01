#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    ui::fuzz::friend_qr_photo(data);
});
