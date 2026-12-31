#!/bin/sh
# Builds target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm (not in git). Offline.
# Prepares the npm package in wasm/js/. A missing Rust target is an error.
set -eu
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
export RUSTUP_AUTO_INSTALL=0
export PATH="$HOME/.cargo/bin:$PATH"
if ! rustup target list --installed | grep -qx wasm32-unknown-unknown; then
    echo "wasm/build.sh: missing Rust target: wasm32-unknown-unknown" >&2
    exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-edl-wasm --target wasm32-unknown-unknown "$@"
ls -l target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm
cp target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm wasm/js/edl.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/build.sh: prepared wasm/js for npm pack"
