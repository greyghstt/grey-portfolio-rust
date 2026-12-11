# Grey Portfolio | Rust

Versi Rust independen dari portofolio Rangga Aji Satria. Desain dan konten dipertahankan; generator halaman native dan logika interaksi browser ditulis dalam Rust, dikompilasi ke WebAssembly. HTML/CSS serta aset visual merupakan format web standar. Tidak menggunakan runtime Next.js, React atau Node.js.

Live: https://rust-portfolio.greyghst.my.id/

## Build
Gunakan Rust stable (diuji dengan 1.100.1), target wasm32-unknown-unknown, dan wasm-bindgen-cli 0.2.130. Pasang CLI dari release resmi atau cargo install --locked wasm-bindgen-cli --version 0.2.130.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --lib -- -D warnings
cargo test --locked
cargo build --locked --release --target wasm32-unknown-unknown --lib
cargo run --locked --release --bin generate
wasm-bindgen --target web --no-typescript --out-dir dist/wasm target/wasm32-unknown-unknown/release/grey_portfolio_rust.wasm
```

Serve **hanya** direktori dist/ dengan HTTP server statis yang mendukung MIME application/wasm. CSP membutuhkan script-src 'self' 'wasm-unsafe-eval' dan connect-src 'self'. Gunakan HTTPS untuk publik. Tidak ada backend atau database. Versi eksperimen noindex agar tidak bersaing dengan website utama.

Build terpadu: `WASM_BINDGEN=/path/to/wasm-bindgen bash scripts/build.sh`. Lihat [QA](docs/QA.md) dan [deployment](docs/DEPLOYMENT.md) untuk reproduksi dan verifikasi.

## Struktur
- src/bin/generate.rs: komposisi halaman, rute, metadata, aset, dan build statis.
- src/browser.rs: tema, bahasa lewat navigasi native, dialog menu, filter, preview, cursor, motion, progress dan Canvas.
- src/geometry.rs: model Orbit/Wave/Mesh dan proyeksi, diuji secara native.
- templates/: markup semantik per halaman dan header/footer bersama, dapat diedit tanpa toolchain JS.
- assets/: CSS, font, gambar dan SVG yang disetujui.
- docs/: keputusan arsitektur, cakupan QA, prosedur rilis.
- deploy/: konfigurasi contoh origin statis.
- qa-local/: bukti privat (diabaikan Git).

## Lisensi
Hak atas aset dan kode referensi tetap mengikuti pemilik hak masing-masing. Font mengikuti OFL, notice tersedia di assets/licenses/. Foto dan konten profil tidak diberikan lisensi redistribusi. Repository tetap private. Lisensi untuk seluruh source tidak dinyatakan sebelum hak redistribusi dikonfirmasi.
