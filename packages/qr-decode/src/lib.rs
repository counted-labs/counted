//! The friend QR's decoder (SPEC 9.2): the phones link it, the web runs it as its own wasm in a
//! Web Worker (`qr_worker.js`, backlog 0.970), where a panic or a slow photo ends only the worker.

pub fn texts(width: usize, height: usize, pixels: &[u8]) -> Vec<String> {
    if width == 0 || height == 0 || pixels.len() != width * height {
        return Vec::new();
    }
    let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(width, height, |x, y| pixels[y * width + x]);
    prepared.detect_grids().iter().filter_map(|grid| grid.decode().ok().map(|(_, text)| text)).collect()
}

pub fn framed(texts: &[String]) -> Vec<u8> {
    texts.iter().flat_map(|text| (text.len() as u32).to_le_bytes().into_iter().chain(text.bytes())).collect()
}

#[cfg(target_arch = "wasm32")]
mod exports {
    use std::cell::RefCell;

    thread_local! {
        static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn input(len: usize) -> *const u8 {
        INPUT.with_borrow_mut(|input| {
            *input = vec![0; len];
            input.as_ptr()
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn decode(width: usize, height: usize) -> usize {
        let framed = INPUT.with_borrow(|pixels| super::framed(&super::texts(width, height, pixels)));
        OUTPUT.with_borrow_mut(|output| {
            *output = framed;
            output.len()
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn output() -> *const u8 {
        OUTPUT.with_borrow(|output| output.as_ptr())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn each_text_is_framed_by_its_length() {
        assert_eq!(super::framed(&["ab".to_string(), String::new(), "é".to_string()]), [2, 0, 0, 0, b'a', b'b', 0, 0, 0, 0, 2, 0, 0, 0, 0xc3, 0xa9]);
        assert!(super::framed(&[]).is_empty());
    }

    #[test]
    fn a_buffer_that_does_not_match_its_size_reads_nothing() {
        assert!(super::texts(3, 3, &[0; 8]).is_empty());
        assert!(super::texts(0, 0, &[]).is_empty());
    }
}
