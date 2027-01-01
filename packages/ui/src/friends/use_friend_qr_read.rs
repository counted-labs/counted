use dioxus::prelude::*;

use super::friend_qr_read::QrCheck;
use crate::common::{haptic, Haptic};

#[derive(Clone, Copy)]
pub struct FriendQrRead {
    pub outcome: Signal<Option<QrCheck>>,
    busy: Signal<bool>,
    pub start: Callback<String>,
}

impl FriendQrRead {
    pub fn busy(&self) -> bool {
        (self.busy)()
    }

    /// The web's file input everywhere; on a phone the receipt Scan's camera, so only where it is installed.
    pub fn available(&self) -> bool {
        cfg!(target_arch = "wasm32") || crate::common::scanner_available()
    }
}

/// A photo of the friend's QR, read on the device against `expected`, the QR this device draws.
/// Nothing leaves the device and nothing is marked: a match only offers Verified.
pub fn use_friend_qr_read() -> FriendQrRead {
    let mut outcome = use_signal(|| None);
    let mut busy = use_signal(|| false);
    let start = use_callback(move |expected: String| {
        if busy() {
            return;
        }
        busy.set(true);
        outcome.set(None);
        haptic(Haptic::Light);
        spawn(async move {
            let read = read_photo(expected).await;
            busy.set(false);
            if let Some(check) = read {
                haptic(if check == QrCheck::Match { Haptic::Success } else { Haptic::Error });
                outcome.set(Some(check));
            }
        });
    });
    FriendQrRead { outcome, busy, start }
}

#[cfg(target_arch = "wasm32")]
async fn read_photo(expected: String) -> Option<QrCheck> {
    use crate::common::web_dom::{pick_photo, PickedPhoto};
    match pick_photo(super::friend_qr_read::MAX_EDGE).await {
        PickedPhoto::Cancelled => None,
        PickedPhoto::Unreadable => Some(QrCheck::NoCode),
        PickedPhoto::Luma(photo) => Some(read_in_worker(photo).await.map_or(QrCheck::NoCode, |texts| super::friend_qr_read::check(&texts, &expected))),
    }
}

/// Backlog 0.970 and 0.971: `rqrr` panics on some photos and takes seconds on others, so the web
/// reads in a Web Worker, the decoder's wasm and script inside the app's (docs/dioxus-overrides.md
/// section 20). 3 s is 30 times a phone photo's read measured in V8 (docs/fuzzing.md, "Release
/// timings").
#[cfg(target_arch = "wasm32")]
async fn read_in_worker(photo: super::friend_qr_read::Luma) -> Option<Vec<String>> {
    use wasm_bindgen::{JsCast, JsValue};
    const WORKER: &str = include_str!("../../assets/qr_worker.js");
    const DECODER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/qr_decode.wasm"));
    #[cfg(not(debug_assertions))]
    const _: () = assert!(!DECODER.is_empty(), "a release web build embeds the decoder: COUNTED_QR_WASM=$(sh scripts/qr-wasm.sh)");
    const LIMIT_MS: i32 = 3_000;
    let pixels = js_sys::Uint8Array::from(photo.pixels.as_slice());
    let decoder = js_sys::Uint8Array::from(DECODER);
    let message = js_sys::Object::new();
    for (key, value) in [("decoder", decoder.clone().into()), ("width", photo.width.into()), ("height", photo.height.into()), ("pixels", pixels.clone().into())] {
        js_sys::Reflect::set(&message, &JsValue::from_str(key), &value).ok()?;
    }
    let reply = crate::common::web_dom::ask_worker(WORKER, &message, &js_sys::Array::of2(&pixels.buffer(), &decoder.buffer()), LIMIT_MS).await?;
    let texts: js_sys::Array = reply.dyn_into().ok()?;
    texts.iter().map(|text| text.as_string()).collect()
}

#[cfg(any(target_os = "android", target_os = "ios"))]
async fn read_photo(expected: String) -> Option<QrCheck> {
    use super::friend_qr_read::{check_photo, luma_of_jpeg};
    use crate::common::{capture_photo, ScanError, ScanSource};
    let jpeg = match capture_photo(ScanSource::Camera).await {
        Ok(jpeg) => jpeg,
        Err(ScanError::Cancelled | ScanError::Unsupported) => return None,
        Err(_) => return Some(QrCheck::NoCode),
    };
    let read = move || luma_of_jpeg(&jpeg).map_or(QrCheck::NoCode, |photo| check_photo(photo, &expected));
    Some(crate::common::off_thread(read, QrCheck::NoCode).await)
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
async fn read_photo(_expected: String) -> Option<QrCheck> {
    None
}
