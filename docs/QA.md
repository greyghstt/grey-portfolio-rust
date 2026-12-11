# Verifikasi
Tanggal: 12 Desember 2026. Baseline Next.js release rc-4c9c3372451e314e; Rust release rust-a393859405503eb5.

Gate build: Rustfmt, Clippy native dan wasm32 dengan -D warnings, cargo test (5 tes), release build, Cargo.lock. RustSec cargo-audit: 19 paket lockfile termasuk aplikasi, nol vulnerability, nol warning.
Browser: 180 kombinasi lokal dan 180 production (18 rute × 5 viewport × 2 tema), 36 perbandingan per lingkungan terhadap Next.js (teks utama identik setelah normalisasi spasi, selisih bounding box judul maksimal 3px, tinggi main maksimal 8px). 72 pemeriksaan axe per lingkungan, 16 kelompok interaksi per lingkungan termasuk Firefox, no-JS, Canvas, reduced motion, tema, filter, keyboard, dan idle.
HTTP: 42 hash file publik termasuk body 404, 14 gate keamanan dan HTTP, TLS diverifikasi.
Tidak menyatakan kesamaan pixel sempurna, kepatuhan WCAG penuh atau pengujian perangkat fisik. Animasi Rust dapat berbeda secara temporal. DNS lokal VPS masih menyimpan jawaban negatif untuk hostname baru; resolver publik sudah mengembalikan IP Cloudflare. Verifikasi HTTPS menggunakan mapping DNS terbatas pada proses QA (sertifikat tetap diverifikasi) dan Firefox DoH, tanpa perubahan DNS sistem.

## Reproduksi
```sh
WASM_BINDGEN=/path/to/wasm-bindgen bash scripts/build.sh
python3 -m http.server 24659 --bind 127.0.0.1 --directory dist
# Terminal lain: QA_NODE_MODULES menunjuk instalasi Playwright dan @axe-core/playwright.
QA_NODE_MODULES=/path/to/node_modules node tests/browser.mjs
QA_NODE_MODULES=/path/to/node_modules node tests/interactions.mjs
cargo audit
```
Set QA_URL ke URL HTTPS untuk production, QA_DIR untuk lokasi hasil, QA_BASELINE untuk situs pembanding. QA_HOST_RULE dan QA_DOH opsional hanya untuk masalah DNS saat QA. tests/verify-public.py menggunakan manifest release dan release-id di qa-local; QA_EDGE_IP opsional. Jangan menonaktifkan validasi sertifikat.
