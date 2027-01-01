use super::*;
use crate::friends::friend_qr::{friend_qr_code, QUIET_ZONE};
use proptest::prelude::*;

const SPEC_QR: &str = "COUNTED-FC1:CIQALB5AUIVCPTSR33MJWGF2Y7J4DBVISAWZ27WCGL4V6RU5LWQJ42PEDNOBUSWLDBOSIBSA4FQ7TEYXTBMFEQGYVVS5QLVQ43QVIFA";

struct Shot {
    width: u32,
    height: u32,
    module_px: f64,
    degrees: f64,
    noise: i32,
}

const PHONE_SHOT: Shot = Shot { width: 1600, height: 1200, module_px: 9.0, degrees: 7.0, noise: 24 };

/// A phone's photo of another phone's screen: uneven light, the symbol turned a little, each pixel
/// the mean of four samples (the lens's blur) plus sensor noise.
fn photo(qr_text: Option<&str>, shot: &Shot) -> Luma {
    let code = qr_text.map(|t| friend_qr_code(t).unwrap_or_else(|| alphanumeric_qr(t)));
    let side = code.as_ref().map_or(0, |c| c.size() + 2 * QUIET_ZONE) as f64;
    let (cx, cy) = (f64::from(shot.width) / 2.0, f64::from(shot.height) / 2.0);
    let (sin, cos) = shot.degrees.to_radians().sin_cos();
    let mut seed = 0x2545_f491_u32;
    let mut pixels = Vec::with_capacity((shot.width * shot.height) as usize);
    for y in 0..shot.height {
        for x in 0..shot.width {
            let mut sum = 0.0;
            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let (px, py) = (f64::from(x) + dx - cx, f64::from(y) + dy - cy);
                let (u, v) = ((px * cos + py * sin) / shot.module_px + side / 2.0, (-px * sin + py * cos) / shot.module_px + side / 2.0);
                let ambient = 90.0 + 80.0 * f64::from(x) / f64::from(shot.width);
                sum += match &code {
                    Some(code) if u >= 0.0 && v >= 0.0 && u < side && v < side => {
                        let (mx, my) = (u as i32 - QUIET_ZONE, v as i32 - QUIET_ZONE);
                        if code.get_module(mx, my) { 35.0 } else { 215.0 }
                    }
                    _ => ambient,
                };
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let grain = (seed % (2 * shot.noise as u32 + 1)) as i32 - shot.noise;
            pixels.push((sum / 4.0 + f64::from(grain)).clamp(0.0, 255.0) as u8);
        }
    }
    Luma { width: shot.width, height: shot.height, pixels }
}

fn alphanumeric_qr(text: &str) -> qrcodegen::QrCode {
    qrcodegen::QrCode::encode_text(text, qrcodegen::QrCodeEcc::Medium).expect("a short text encodes")
}

fn another_friends_qr() -> String {
    crate::v2_identity::friend_qr(&[7u8; 32], &[9u8; 32])
}

#[test]
fn a_photo_of_the_friend_qr_reads_as_its_text() {
    let shot = photo(Some(SPEC_QR), &PHONE_SHOT);
    assert_eq!(texts(&shot), vec![SPEC_QR.to_string()]);
    assert_eq!(check_photo(shot, SPEC_QR), QrCheck::Match);
}

#[test]
fn another_friends_qr_is_a_mismatch_and_marks_nothing() {
    let other = another_friends_qr();
    assert_ne!(other, SPEC_QR);
    assert_eq!(check_photo(photo(Some(&other), &PHONE_SHOT), SPEC_QR), QrCheck::Mismatch);
}

#[test]
fn a_photo_without_a_counted_qr_finds_no_code() {
    assert_eq!(check_photo(photo(None, &PHONE_SHOT), SPEC_QR), QrCheck::NoCode);
    let elsewhere = photo(Some("HTTPS://EXAMPLE.ORG"), &PHONE_SHOT);
    assert_eq!(texts(&elsewhere), vec!["HTTPS://EXAMPLE.ORG".to_string()], "the decoder read it");
    assert_eq!(check_photo(elsewhere, SPEC_QR), QrCheck::NoCode);
    let lower = SPEC_QR.to_lowercase();
    assert_eq!(check(&[lower], SPEC_QR), QrCheck::NoCode, "read strictly, as SPEC 9.2 asks");
}

#[test]
fn the_match_wins_over_any_other_code_in_the_photo() {
    let both = [another_friends_qr(), SPEC_QR.to_string()];
    assert_eq!(check(&both, SPEC_QR), QrCheck::Match);
    assert_eq!(check(&[], SPEC_QR), QrCheck::NoCode);
}

#[test]
fn a_twelve_megapixel_photo_is_brought_to_the_long_edge_and_still_reads() {
    let shot = photo(Some(SPEC_QR), &Shot { width: 4000, height: 3000, module_px: 22.0, degrees: -5.0, noise: 20 });
    let small = downscale(shot, MAX_EDGE);
    assert_eq!((small.width, small.height), (1024, 768));
    assert_eq!(small.pixels.len(), 1024 * 768);
    assert_eq!(check_photo(small, SPEC_QR), QrCheck::Match);
}

#[test]
fn the_fit_keeps_the_shape_and_never_enlarges() {
    assert_eq!(fit(4032, 3024, 1280), (1280, 960));
    assert_eq!(fit(3024, 4032, 1280), (960, 1280));
    assert_eq!(fit(1280, 720, 1280), (1280, 720));
    assert_eq!(fit(640, 480, 1280), (640, 480));
    assert_eq!(fit(100_000, 1, 1280), (1280, 1));
    let flat = Luma { width: 3000, height: 2000, pixels: vec![123; 6_000_000] };
    assert_eq!(downscale(flat, MAX_EDGE).pixels, vec![123; 1024 * 683]);
    let small = Luma { width: 2, height: 2, pixels: vec![1, 2, 3, 4] };
    assert_eq!(downscale(small.clone(), MAX_EDGE), small);
}

#[test]
fn rgba_becomes_brightness() {
    assert_eq!(luma_of_rgba(&[255, 255, 255, 255, 0, 0, 0, 255, 255, 0, 0, 255, 0, 255, 0, 0]), vec![255, 0, 76, 149]);
}

/// The phone's path: the receipt capture's JPEG (scan.rs, quality 0.92 at 1600 px) decoded here.
#[test]
fn the_capture_jpeg_reads_as_the_photo_does() {
    let shot = photo(Some(SPEC_QR), &PHONE_SHOT);
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 80)
        .encode(&shot.pixels, shot.width, shot.height, image::ExtendedColorType::L8)
        .unwrap();
    let decoded = luma_of_jpeg(&jpeg).expect("a JPEG");
    assert_eq!((decoded.width, decoded.height), (1600, 1200));
    assert_eq!(check_photo(decoded, SPEC_QR), QrCheck::Match);
    assert_eq!(luma_of_jpeg(b"not a photo"), None);
}

#[test]
fn a_buffer_that_does_not_match_its_size_reads_nothing() {
    assert!(texts(&Luma { width: 10, height: 10, pixels: vec![0; 99] }).is_empty());
    assert!(texts(&Luma { width: 0, height: 0, pixels: Vec::new() }).is_empty());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn any_photo_reads_without_a_panic(width in 1u32..96, height in 1u32..96, seed in any::<u64>()) {
        let mut state = seed | 1;
        let pixels = (0..width * height).map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            if state % 3 == 0 { 0 } else { 255 }
        }).collect();
        let _ = check_photo(Luma { width, height, pixels }, SPEC_QR);
    }
}

/// A seed of the `friend_qr_photo` fuzz target (docs/fuzzing.md): the QR at `module_px` pixels a
/// module with its quiet zone, behind the width and a 0 edge byte.
fn fuzz_seed(text: &str, module_px: i32) -> Vec<u8> {
    let code = friend_qr_code(text).unwrap();
    let side = (code.size() + 2 * QUIET_ZONE) * module_px;
    let mut seed = vec![u8::try_from(side).unwrap(), 0];
    for y in 0..side {
        for x in 0..side {
            seed.push(if code.get_module(x / module_px - QUIET_ZONE, y / module_px - QUIET_ZONE) { 30 } else { 225 });
        }
    }
    seed
}

/// Backlog 0.872: the seeds are the QRs a photo is compared with, so the search starts inside
/// `rqrr`'s decoding rather than at its finder search; each reads as its text and runs the target.
#[test]
fn the_fuzz_seeds_read_as_their_qr_and_run_the_target() {
    for (seed, text, px, outcome) in [
        (&include_bytes!("../../fuzz/seeds/friend_qr_photo/spec_1px")[..], SPEC_QR.to_string(), 1, QrCheck::Match),
        (&include_bytes!("../../fuzz/seeds/friend_qr_photo/spec_2px")[..], SPEC_QR.to_string(), 2, QrCheck::Match),
        (&include_bytes!("../../fuzz/seeds/friend_qr_photo/other_2px")[..], another_friends_qr(), 2, QrCheck::Mismatch),
    ] {
        assert_eq!(seed, fuzz_seed(&text, px));
        assert!(seed.len() <= 16_386, "within the target's -max_len");
        let width = u32::from(seed[0]);
        let photo = Luma { width, height: (seed.len() as u32 - 2) / width, pixels: seed[2..].to_vec() };
        assert_eq!(texts(&photo), vec![text]);
        assert_eq!(check_photo(photo, SPEC_QR), outcome);
        crate::fuzz::friend_qr_photo(seed);
    }
    assert_eq!(SPEC_QR, crate::fuzz::FRIEND_QR);
}

/// Backlog 0.872: the `friend_qr_photo` target's first crash (2026-12-26), a 45-pixel-wide photo
/// grown from the 1 px seed. `rqrr` 0.11.0 asserts that a point its perspective maps fits an i32
/// (geometry.rs:56), and a perspective whose denominator nears zero sends it to infinity. Upstream
/// knows it (rqrr issue 54); until a release takes the fix (0.980) the read still panics, which the
/// phones catch off thread and the web contains in its worker (0.970). This test then fails, and
/// loses its `should_panic`.
#[test]
#[should_panic(expected = "x >= i32::MIN as f64")]
fn the_fuzzed_perspective_photo_still_panics_in_rqrr() {
    let crash = include_bytes!("../../fuzz/crashes/friend_qr_photo/perspective_map");
    crate::fuzz::friend_qr_photo(crash);
}

/// What the phones do with it: `scan::off_thread` runs the read on its own thread under
/// `catch_unwind` (panic = "unwind" in the release profile), so the same panic ends as No code.
#[test]
fn the_phones_read_the_fuzzed_photo_as_no_code() {
    let crash = include_bytes!("../../fuzz/crashes/friend_qr_photo/perspective_map");
    assert_eq!(crash[1], 0, "the target took check_photo itself");
    let photo = Luma { width: u32::from(crash[0]), height: (crash.len() as u32 - 2) / u32::from(crash[0]), pixels: crash[2..].to_vec() };
    let photo = Luma { pixels: photo.pixels[..(photo.width * photo.height) as usize].to_vec(), ..photo };
    let read = std::thread::spawn(move || std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check_photo(photo, SPEC_QR))).unwrap_or(QrCheck::NoCode));
    assert_eq!(read.join().unwrap(), QrCheck::NoCode);
}

/// Review of fix.qrfollowups872, 2: a buffer shorter than its size, brought down, is left as it is
/// for `texts` to refuse, never sliced past its end.
#[test]
fn a_buffer_that_does_not_match_its_size_is_not_downscaled() {
    let short = Luma { width: 200, height: 3, pixels: vec![0; 10] };
    assert_eq!(downscale(short.clone(), 10), short);
    crate::fuzz::friend_qr_photo(&[200, 10]);
}
