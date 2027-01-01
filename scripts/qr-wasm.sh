#!/bin/sh
# The friend QR decoder (packages/qr-decode) as the wasm the web's Web Worker runs (backlog 0.970);
# prints its absolute path, which a web build takes as COUNTED_QR_WASM and embeds in the app's wasm
# (packages/ui/build.rs). docs/dioxus-overrides.md section 20.
set -eu
CARGO_PROFILE_RELEASE_PANIC=abort cargo rustc --locked --quiet --package qr-decode --release --target wasm32-unknown-unknown --crate-type cdylib >&2
wasm="$(cd "${CARGO_TARGET_DIR:-target}" && pwd)/wasm32-unknown-unknown/release/qr_decode.wasm"
test -s "$wasm"
if command -v cygpath >/dev/null; then wasm=$(cygpath -m "$wasm"); fi
printf '%s' "$wasm"
