#!/usr/bin/env bash
# Fill the npm package folder wasm/js/: build the wasm32 module, copy it and the licence files.
# Extra arguments go to cargo build (for example --offline --locked).
set -euo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
cp target/wasm32-unknown-unknown/release/ricemath_sequences_wasm.wasm wasm/js/sequences.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/js/: sequences.wasm ($(wc -c < wasm/js/sequences.wasm) bytes), LICENSE-MIT, LICENSE-APACHE, NOTICE"
