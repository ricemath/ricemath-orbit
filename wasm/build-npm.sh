#!/usr/bin/env bash
# Build the WebAssembly module and put it, with the licence files, into the npm package folder wasm/js/.
# The copied files are git-ignored. Extra arguments go to cargo build (for example --offline).
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
cargo build --locked --release --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown "$@"
target_dir=${CARGO_TARGET_DIR:-$root/target}
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm" wasm/js/orbit.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/build-npm.sh: wrote wasm/js/orbit.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
