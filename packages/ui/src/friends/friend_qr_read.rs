/// Long edge a photo is brought down to before the decoder sees it: a 12 MP photo would take
/// seconds to read, and the friend QR's 45 modules still get several pixels each.
pub const MAX_EDGE: u32 = 1024;

/// What a photo of a friend's QR says against the QR this device builds from both pins (SPEC 9.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrCheck {
    Match,
    Mismatch,
    NoCode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Luma {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub fn fit(width: u32, height: u32, max_edge: u32) -> (u32, u32) {
    let long = width.max(height);
    if long <= max_edge {
        return (width, height);
    }
    let scaled = |side: u32| ((u64::from(side) * u64::from(max_edge) + u64::from(long) / 2) / u64::from(long)).max(1) as u32;
    (scaled(width), scaled(height))
}

pub fn luma_of_rgba(rgba: &[u8]) -> Vec<u8> {
    rgba.as_chunks::<4>().0.iter().map(|[r, g, b, _]| ((77 * u32::from(*r) + 150 * u32::from(*g) + 29 * u32::from(*b)) >> 8) as u8).collect()
}

pub fn downscale(image: Luma, max_edge: u32) -> Luma {
    let (width, height) = fit(image.width, image.height, max_edge);
    if (width, height) == (image.width, image.height) || image.pixels.is_empty() || image.pixels.len() != image.width as usize * image.height as usize {
        return image;
    }
    let (sw, sh) = (image.width as usize, image.height as usize);
    let (w, h) = (width as usize, height as usize);
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        let (y0, y1) = (y * sh / h, ((y + 1) * sh / h).max(y * sh / h + 1));
        for x in 0..w {
            let (x0, x1) = (x * sw / w, ((x + 1) * sw / w).max(x * sw / w + 1));
            let mut sum = 0u64;
            for row in y0..y1 {
                sum += image.pixels[row * sw + x0..row * sw + x1].iter().map(|&p| u64::from(p)).sum::<u64>();
            }
            pixels.push((sum / ((y1 - y0) * (x1 - x0)) as u64) as u8);
        }
    }
    Luma { width, height, pixels }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn texts(image: &Luma) -> Vec<String> {
    qr_decode::texts(image.width as usize, image.height as usize, &image.pixels)
}

pub fn check(texts: &[String], expected: &str) -> QrCheck {
    if texts.iter().any(|t| t == expected) {
        QrCheck::Match
    } else if texts.iter().any(|t| crate::v2_identity::read_friend_qr(t).is_ok()) {
        QrCheck::Mismatch
    } else {
        QrCheck::NoCode
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn check_photo(image: Luma, expected: &str) -> QrCheck {
    check(&texts(&downscale(image, MAX_EDGE)), expected)
}

#[cfg(any(target_os = "android", target_os = "ios", test))]
pub fn luma_of_jpeg(jpeg: &[u8]) -> Option<Luma> {
    let image = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg).ok()?.into_luma8();
    Some(Luma { width: image.width(), height: image.height(), pixels: image.into_raw() })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "friend_qr_read_tests.rs"]
mod tests;
