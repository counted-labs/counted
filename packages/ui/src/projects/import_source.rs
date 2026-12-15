//! Where an import's bytes come from: a file or the clipboard, read on this device and handed whole
//! to `plan` (docs/plans/json-import-security.md §3).

use crate::common::ClipboardRead;
use crate::projects::import_json::plan::MAX_BYTES;
use crate::projects::import_json::{plan, ImportPlan, Refusal};
use crate::tid;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Source {
    File,
    Clipboard,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Read {
    Bytes(Vec<u8>),
    Cancelled,
    /// Nothing of the input in it: the clipboard may hold a password.
    Refused(String),
}

const ACCEPT: &str = ".json,application/json,text/plain";

/// One byte past the limit is read, so a larger file is still refused for its size.
const READ_AT_MOST: usize = MAX_BYTES + 1;

pub async fn pick_json() -> Read {
    pick_file(ACCEPT, READ_AT_MOST).await
}

/// At most `max` bytes of a file picked on this device; the apps refuse one past an import's limit.
#[cfg(target_arch = "wasm32")]
pub async fn pick_file(accept: &str, max: usize) -> Read {
    use crate::common::web_dom::PickedFile;
    match crate::common::web_dom::pick_file(accept, max).await {
        PickedFile::Bytes(bytes) => Read::Bytes(bytes),
        PickedFile::Cancelled => Read::Cancelled,
        PickedFile::Unreadable => Read::Refused(tid!("import-refused-unreadable")),
    }
}

/// Base64 characters per message, a multiple of 4 so each one decodes on its own.
#[cfg(not(target_arch = "wasm32"))]
const CHUNK_CHARS: usize = 262_144;

/// The input is created in JS outside the Dioxus root, as the scan's (`common/scan.rs`): a file
/// input in RSX does nothing on a phone. The bytes come back in base64 chunks, each with its index
/// and the total, so a lost or reordered message refuses the file instead of corrupting it.
#[cfg(not(target_arch = "wasm32"))]
fn pick_js(accept: &str, max: usize) -> String {
    let raw = CHUNK_CHARS / 4 * 3;
    format!(
        r#"
        const RAW = {raw}, MAX = {max};
        return await new Promise((resolve) => {{
            const input = document.createElement('input');
            input.type = 'file';
            input.accept = '{accept}';
            input.style.cssText = 'position:fixed;left:-10000px;opacity:0';
            document.body.appendChild(input);
            let settled = false, picking = false;
            const done = (status) => {{
                if (settled) return;
                settled = true;
                input.remove();
                dioxus.send({{ kind: 'end', value: status, index: 0, total: 0 }});
                resolve(status);
            }};
            input.addEventListener('change', () => {{
                const file = input.files && input.files[0];
                if (!file) return done('cancel');
                picking = true;
                file.slice(0, MAX).arrayBuffer().then((buffer) => {{
                    const bytes = new Uint8Array(buffer);
                    const total = Math.ceil(bytes.length / RAW);
                    for (let i = 0; i < total; i++) {{
                        const part = bytes.subarray(i * RAW, (i + 1) * RAW);
                        let s = '';
                        for (let j = 0; j < part.length; j += 8192) s += String.fromCharCode.apply(null, part.subarray(j, j + 8192));
                        dioxus.send({{ kind: 'chunk', value: btoa(s), index: i, total }});
                    }}
                    done('ok');
                }}, () => done('unreadable'));
            }});
            input.addEventListener('cancel', () => done('cancel'));
            window.addEventListener('focus', () => setTimeout(() => {{
                if (!picking) done('cancel');
            }}, 1500), {{ once: true }});
            input.click();
        }});
    "#
    )
}

#[cfg(any(test, not(target_arch = "wasm32")))]
#[derive(Debug, Clone, serde::Deserialize)]
pub(crate) struct ChunkMsg {
    pub kind: String,
    pub value: String,
    pub index: usize,
    pub total: usize,
}

#[cfg(any(test, not(target_arch = "wasm32")))]
#[derive(Debug, PartialEq)]
pub(crate) enum Assembled {
    Bytes(Vec<u8>),
    Cancelled,
    Unreadable,
}

#[cfg(any(test, not(target_arch = "wasm32")))]
/// Reassembles the chunk stream. Pure, so the protocol is tested without a WebView.
#[derive(Default)]
pub(crate) struct Assembler {
    bytes: Vec<u8>,
    next: usize,
    total: Option<usize>,
}

#[cfg(any(test, not(target_arch = "wasm32")))]
impl Assembler {
    pub(crate) fn push(&mut self, msg: &ChunkMsg) -> Option<Assembled> {
        use base64::Engine;
        let unreadable = || Some(Assembled::Unreadable);
        match msg.kind.as_str() {
            "chunk" => {
                if msg.index != self.next || self.total.is_some_and(|t| t != msg.total) || msg.index >= msg.total {
                    return unreadable();
                }
                self.total = Some(msg.total);
                let Ok(part) = base64::engine::general_purpose::STANDARD.decode(&msg.value) else { return unreadable() };
                if self.bytes.len() + part.len() > READ_AT_MOST {
                    return unreadable();
                }
                self.bytes.extend_from_slice(&part);
                self.next += 1;
                None
            }
            "end" => match msg.value.as_str() {
                "cancel" => Some(Assembled::Cancelled),
                "ok" if self.total == Some(self.next) || (self.total.is_none() && self.bytes.is_empty()) => {
                    Some(Assembled::Bytes(std::mem::take(&mut self.bytes)))
                }
                _ => unreadable(),
            },
            _ => unreadable(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn pick_file(accept: &str, max: usize) -> Read {
    crate::common::arm_pick_purge();
    let read = read_picked(accept, max).await;
    crate::common::purge_picked();
    read
}

#[cfg(not(target_arch = "wasm32"))]
async fn read_picked(accept: &str, max: usize) -> Read {
    let mut eval = dioxus::prelude::document::eval(&pick_js(accept, max));
    let mut assembler = Assembler::default();
    while let Ok(msg) = eval.recv::<ChunkMsg>().await {
        match assembler.push(&msg) {
            Some(Assembled::Bytes(bytes)) => return Read::Bytes(bytes),
            Some(Assembled::Cancelled) => return Read::Cancelled,
            Some(Assembled::Unreadable) => break,
            None => {}
        }
    }
    Read::Refused(tid!("import-refused-unreadable"))
}

/// Whether the clipboard row shows: everywhere but a browser without `readText`.
pub fn can_paste() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        crate::common::web_dom::can_read_clipboard()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

fn denied() -> String {
    if cfg!(target_arch = "wasm32") {
        tid!("import-clipboard-blocked-web")
    } else if cfg!(target_os = "ios") {
        tid!("import-clipboard-denied-ios")
    } else {
        tid!("import-clipboard-denied")
    }
}

pub fn from_clipboard(read: ClipboardRead) -> Read {
    match read {
        ClipboardRead::Text(text) => Read::Bytes(text.into_bytes()),
        ClipboardRead::Empty => Read::Refused(tid!("import-clipboard-empty")),
        ClipboardRead::Denied => Read::Refused(denied()),
    }
}

/// Read once, in Rust on the apps and through `navigator.clipboard` on the web: no text field ever
/// holds it (option B).
pub async fn read_clipboard(native: Option<crate::common::NativeClipboardReader>) -> Read {
    match native {
        Some(reader) => from_clipboard(reader()),
        None => {
            #[cfg(target_arch = "wasm32")]
            {
                from_clipboard(crate::common::web_dom::read_clipboard_text().await)
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                from_clipboard(ClipboardRead::Denied)
            }
        }
    }
}

/// `plan` away from the UI thread on the apps, where the Dioxus loop is the platform's UI thread,
/// and under `catch_unwind` so a panic still answers. The web build has one thread.
#[cfg(not(target_arch = "wasm32"))]
pub async fn plan_off_thread(bytes: Vec<u8>) -> Result<ImportPlan, Refusal> {
    use std::sync::{Arc, Mutex};
    type Slot = Arc<Mutex<Option<Result<ImportPlan, Refusal>>>>;
    let slot: Slot = Arc::new(Mutex::new(None));
    let out = slot.clone();
    std::thread::spawn(move || {
        let result = std::panic::catch_unwind(|| plan(&bytes)).unwrap_or(Err(Refusal::NotText));
        if let Ok(mut guard) = out.lock() {
            *guard = Some(result);
        }
    });
    loop {
        if let Some(done) = slot.lock().ok().and_then(|mut g| g.take()) {
            return done;
        }
        crate::common::sleep(60).await;
    }
}

#[cfg(target_arch = "wasm32")]
pub async fn plan_off_thread(bytes: Vec<u8>) -> Result<ImportPlan, Refusal> {
    plan(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;

    fn chunk(index: usize, total: usize, bytes: &[u8]) -> ChunkMsg {
        ChunkMsg { kind: "chunk".into(), value: base64::engine::general_purpose::STANDARD.encode(bytes), index, total }
    }

    fn end(value: &str) -> ChunkMsg {
        ChunkMsg { kind: "end".into(), value: value.into(), index: 0, total: 0 }
    }

    #[test]
    fn chunks_in_order_give_the_file_back() {
        let mut a = Assembler::default();
        assert_eq!(a.push(&chunk(0, 2, b"{\"a\":")), None);
        assert_eq!(a.push(&chunk(1, 2, b"1}")), None);
        assert_eq!(a.push(&end("ok")), Some(Assembled::Bytes(b"{\"a\":1}".to_vec())));
    }

    #[test]
    fn a_lost_or_reordered_chunk_refuses_the_file() {
        let mut a = Assembler::default();
        assert!(matches!(a.push(&chunk(1, 2, b"x")), Some(Assembled::Unreadable)));
        let mut b = Assembler::default();
        b.push(&chunk(0, 2, b"x"));
        assert!(matches!(b.push(&end("ok")), Some(Assembled::Unreadable)));
        let mut c = Assembler::default();
        c.push(&chunk(0, 2, b"x"));
        assert!(matches!(c.push(&chunk(1, 3, b"y")), Some(Assembled::Unreadable)));
    }

    #[test]
    fn an_empty_file_is_bytes_and_a_cancel_is_a_cancel() {
        assert_eq!(Assembler::default().push(&end("ok")), Some(Assembled::Bytes(vec![])));
        assert_eq!(Assembler::default().push(&end("cancel")), Some(Assembled::Cancelled));
        assert!(matches!(Assembler::default().push(&end("unreadable")), Some(Assembled::Unreadable)));
    }

    #[test]
    fn more_than_the_limit_is_never_held() {
        let mut a = Assembler::default();
        let big = vec![b' '; READ_AT_MOST];
        assert_eq!(a.push(&chunk(0, 2, &big)), None);
        assert!(matches!(a.push(&chunk(1, 2, b"x")), Some(Assembled::Unreadable)));
    }

    #[test]
    fn a_clip_of_text_becomes_its_bytes() {
        assert_eq!(from_clipboard(ClipboardRead::Text("{}".into())), Read::Bytes(b"{}".to_vec()));
    }
}
