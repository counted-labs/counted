fn main() {
    println!("cargo:rerun-if-env-changed=COUNTED_QR_WASM");
    let decoder = match std::env::var_os("COUNTED_QR_WASM") {
        Some(path) => {
            println!("cargo:rerun-if-changed={}", path.to_string_lossy());
            std::fs::read(&path).expect("COUNTED_QR_WASM names the decoder scripts/qr-wasm.sh built")
        }
        None => Vec::new(),
    };
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    std::fs::write(out.join("qr_decode.wasm"), decoder).expect("OUT_DIR is writable");
}
