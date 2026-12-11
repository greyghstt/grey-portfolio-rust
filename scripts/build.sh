#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
bindgen=${WASM_BINDGEN:-wasm-bindgen}
test "$("$bindgen" --version)" = "wasm-bindgen 0.2.130"
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --lib -- -D warnings
cargo test --locked
cargo build --locked --release --target wasm32-unknown-unknown --lib
# dist is generated output only; prevent stale files from previous builds.
rm -rf -- dist
cargo run --locked --release --bin generate
mkdir -p dist/wasm
"$bindgen" --target web --no-typescript --out-dir dist/wasm target/wasm32-unknown-unknown/release/grey_portfolio_rust.wasm
mkdir -p qa-local
(cd dist && find . -type f -print0 | sort -z | xargs -0 sha256sum) > qa-local/manifest.build.sha256
printf 'Built %s files.\n' "$(wc -l < qa-local/manifest.build.sha256)"
