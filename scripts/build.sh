#!/usr/bin/env bash
# Build into a disposable candidate; preserve the previous local artifact on failure.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
bindgen=${WASM_BINDGEN:-wasm-bindgen}
test "$("$bindgen" --version)" = "wasm-bindgen 0.2.130"
mkdir -p qa-local
exec 9>qa-local/build.lock
flock -n 9 || { echo 'Another build is active' >&2; exit 1; }
stage=$(mktemp -d "$PWD/qa-local/build.XXXXXX")
cleanup() {
  if [[ -d "$stage/previous" && ! -e dist ]]; then mv "$stage/previous" dist; fi
  rm -rf -- "$stage"
}
trap cleanup EXIT
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --lib -- -D warnings
cargo test --locked
cargo build --locked --release --target wasm32-unknown-unknown --lib
mkdir -p "$stage/runtime"
"$bindgen" --target web --no-typescript --out-dir "$stage/runtime" target/wasm32-unknown-unknown/release/grey_portfolio_rust.wasm
printf '%s\n' "import init from './grey_portfolio_rust.js';" 'init().catch(console.error);' > "$stage/runtime/boot.js"
cp assets/style.css "$stage/runtime/style.css"
runtime=$(cd "$stage/runtime" && sha256sum boot.js grey_portfolio_rust.js grey_portfolio_rust_bg.wasm style.css | sha256sum | cut -d' ' -f1)
PORTFOLIO_RUNTIME="$runtime" cargo run --locked --release --bin generate -- "$stage/site"
mkdir -p "$stage/site/wasm"
mv "$stage/runtime" "$stage/site/wasm/$runtime"
python3 tests/site-integrity.py "$stage/site"
(cd "$stage/site" && find . -type f -print0 | sort -z | xargs -0 sha256sum) > "$stage/manifest"
if [[ -e dist ]]; then mv dist "$stage/previous"; fi
mv "$stage/site" dist
mv "$stage/manifest" qa-local/manifest.build.sha256
printf 'Built %s files.\n' "$(wc -l < qa-local/manifest.build.sha256)"
