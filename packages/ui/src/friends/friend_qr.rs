use std::fmt::Write;

use dioxus::prelude::*;
use qrcodegen::{QrCode, QrCodeEcc, QrSegment, Version};

use crate::tid;

/// The four light modules around the symbol that ISO/IEC 18004 asks for, drawn inside the SVG so a
/// dark theme never takes them.
pub const QUIET_ZONE: i32 = 4;

/// The friend QR's symbol (SPEC 9.2, backlog 37.57 (a)): one alphanumeric segment, version 5 at
/// level M, nothing else. `None` for a text that is not all alphanumeric, which the friend QR always
/// is: `make_alphanumeric` would panic on the render path.
pub fn friend_qr_code(text: &str) -> Option<QrCode> {
    if !QrSegment::is_alphanumeric(text) {
        return None;
    }
    let version = Version::new(5);
    QrCode::encode_segments_advanced(&[QrSegment::make_alphanumeric(text)], QrCodeEcc::Medium, version, version, None, false).ok()
}

pub fn dark_path(code: &QrCode) -> String {
    let mut path = String::new();
    for y in 0..code.size() {
        let mut x = 0;
        while x < code.size() {
            let start = x;
            while x < code.size() && code.get_module(x, y) {
                x += 1;
            }
            if x > start {
                let _ = write!(path, "M{},{}h{}v1h-{}z", start + QUIET_ZONE, y + QUIET_ZONE, x - start, x - start);
            }
            x += 1;
        }
    }
    path
}

/// Dark modules on white whatever the theme, so a phone's scanner reads it in dark mode too.
#[component]
pub fn FriendQr(text: String) -> Element {
    let Some(code) = friend_qr_code(&text) else { return rsx! {} };
    let side = code.size() + 2 * QUIET_ZONE;
    rsx! {
        svg {
            id: "friend-qr",
            xmlns: "http://www.w3.org/2000/svg",
            role: "img",
            "aria-label": tid!("friends-qr"),
            view_box: "0 0 {side} {side}",
            shape_rendering: "crispEdges",
            class: "size-56 self-center",
            rect { width: "{side}", height: "{side}", fill: "#fff" }
            path { d: dark_path(&code), fill: "#000" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC_QR: &str = "COUNTED-FC1:CIQALB5AUIVCPTSR33MJWGF2Y7J4DBVISAWZ27WCGL4V6RU5LWQJ42PEDNOBUSWLDBOSIBSA4FQ7TEYXTBMFEQGYVVS5QLVQ43QVIFA";
    const PIXELS_PER_MODULE: usize = 4;

    fn drawn(code: &QrCode) -> Vec<Vec<bool>> {
        let side = (code.size() + 2 * QUIET_ZONE) as usize;
        let mut dark = vec![vec![false; side]; side];
        for rect in dark_path(code).split('M').filter(|r| !r.is_empty()) {
            let (at, rest) = rect.split_once('h').expect("M x,y h run");
            let (x, y) = at.split_once(',').expect("x,y");
            let run: usize = rest.split_once('v').expect("h run v1").0.parse().unwrap();
            let (x, y): (usize, usize) = (x.parse().unwrap(), y.parse().unwrap());
            dark[y][x..x + run].fill(true);
        }
        dark
    }

    fn scanned(code: &QrCode) -> (rqrr::MetaData, String) {
        let dark = drawn(code);
        let side = dark.len() * PIXELS_PER_MODULE;
        let mut image = rqrr::PreparedImage::prepare_from_greyscale(side, side, |x, y| {
            if dark[y / PIXELS_PER_MODULE][x / PIXELS_PER_MODULE] { 0 } else { 255 }
        });
        let grids = image.detect_grids();
        assert_eq!(grids.len(), 1, "one symbol in the drawing");
        grids[0].decode().expect("a second implementation reads the drawing")
    }

    /// SPEC 9.2 and §16 (backlog 37.57 (a)): the pinned friend QR, drawn as the sheet draws it and
    /// read back by rqrr, is version 5 at level M. One alphanumeric segment holds by construction;
    /// in byte mode the 115 characters (932 bits) would not fit version 5 at M (688 data bits).
    #[test]
    fn the_friend_qr_is_one_alphanumeric_segment_version_5_at_level_m() {
        let code = friend_qr_code(SPEC_QR).expect("the SPEC's friend QR encodes");
        assert_eq!((code.version(), code.error_correction_level(), code.size()), (Version::new(5), QrCodeEcc::Medium, 37));
        let (meta, text) = scanned(&code);
        assert_eq!(text, SPEC_QR);
        assert_eq!(meta.version.0, 5);
        const FORMAT_BITS_M: u16 = 0b00;
        assert_eq!(meta.ecc_level, FORMAT_BITS_M);

        let low = QrCode::encode_segments_advanced(&[QrSegment::make_alphanumeric(SPEC_QR)], QrCodeEcc::Low, Version::new(5), Version::new(5), None, false).unwrap();
        assert_eq!(scanned(&low).0.ecc_level, 0b01, "the decoder tells the levels apart");
    }

    #[test]
    fn the_quiet_zone_is_light() {
        let code = friend_qr_code(SPEC_QR).unwrap();
        let dark = drawn(&code);
        let edge = QUIET_ZONE as usize;
        let side = dark.len();
        assert_eq!(side, 37 + 2 * edge);
        for (y, row) in dark.iter().enumerate() {
            for (x, module) in row.iter().enumerate() {
                if x < edge || y < edge || x >= side - edge || y >= side - edge {
                    assert!(!module, "({x}, {y}) is in the quiet zone");
                }
            }
        }
        assert!(dark[edge][edge], "the finder's corner is dark");
    }

    /// Anything but the friend QR's alphabet draws nothing rather than panic on the render path.
    #[test]
    fn a_text_outside_the_alphanumeric_set_draws_nothing() {
        assert!(friend_qr_code("counted-fc1:abc").is_none());
        assert!(friend_qr_code(&format!("{SPEC_QR}A{}", "B".repeat(60))).is_none(), "more than version 5 at M holds");
    }
}
