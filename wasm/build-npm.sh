#!/usr/bin/env bash
# Build the npm package contents of wasm/js/: the WebAssembly module and the licence files.
# The copied files are git-ignored. This script publishes nothing.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
cp target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm wasm/js/units-glue.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "npm package files ready in wasm/js/"
