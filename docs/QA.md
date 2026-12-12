# Quality gates
Baseline Rust awal rust-a393859405503eb5; baseline Next.js rc-4c9c3372451e314e. Pengujian mencakup source, artifact, perilaku browser dan production.

## Reproduksi
Rust 1.100.1 (rust-toolchain.toml), wasm-bindgen-cli 0.2.130, Cargo.lock. Node 24.16.0 hanya untuk pengujian.
```sh
WASM_BINDGEN=/path/to/wasm-bindgen bash scripts/build.sh
cp qa-local/manifest.build.sha256 qa-local/check.sha256
WASM_BINDGEN=/path/to/wasm-bindgen bash scripts/build.sh
cmp qa-local/check.sha256 qa-local/manifest.build.sha256
cargo audit --deny warnings
npm ci --prefix tests --ignore-scripts
npm audit --prefix tests
(cd tests && npx --no-install playwright install --with-deps chromium firefox)
python3 -m http.server 24659 --bind 127.0.0.1 --directory dist
# Terminal lain
node tests/browser.mjs
node tests/interactions.mjs
node tests/lifecycle.mjs
node tests/feature-parity.mjs
```
QA_URL, QA_DIR, QA_BASELINE mengatur target, direktori hasil dan pembanding. QA_SKIP_PARITY=1 dipakai CI mandiri; untuk gate rilis gunakan baseline independen di loopback. Jangan menggunakan domain production sebagai baseline setelah migrasi. QA_HOST_RULE/QA_DOH/QA_EDGE_IP opsional untuk mengatasi resolver DNS pada proses QA saja. TLS tetap diverifikasi. QA_NODE_MODULES hanya override lokasi tooling bila diperlukan; default tests/node_modules.
```sh
python3 tests/static-parity.py /path/to/previous-approved-site dist
bash deploy/rehearse.sh /path/to/previous-approved-site dist
```
QA statis membandingkan event stream DOM (kecuali atribut filter yang sengaja ditambah) dan metadata terdecode, bukan menyamakan serialization HTML. Browser matrix 18 rute × 5 viewport × 2 tema = 180; 36 diferensial teks dan geometri, 72 axe checks per lingkungan. Interaksi 16 kelompok termasuk Chromium, Firefox, no-JS dan motion. Lifecycle 30 siklus pada tiga halaman, memantau jumlah listener, observer, RAF, memori linear setelah warmup dan pemulihan filter. Ini bukan pembuktian seluruh heap browser atau sertifikasi WCAG. Uji perangkat fisik tetap di luar cakupan.
CI GitHub Actions menjalankan build, lint, test, reproducibility, dependency audit dan browser QA tanpa akses VPS. Rilis tetap melalui gate manual terverifikasi di VPS.

## Inventaris pengujian perilaku
Oracle historis: static export Next.js rc-4c9c3372451e314e, dijalankan hanya di loopback (QA_BASELINE=http://127.0.0.1:24658). Skenario publik, bukan draft/placeholder privat.
| Fitur | Implementasi Rust | Gate |
|---|---|---|
| 18 rute, dua locale, dua tema, aset dan metadata | model, site, templates, CSS | static-parity, browser |
| Preferensi tema/motion, dialog dan keyboard | preferences, mod, dom | interactions, feature-parity |
| Custom cursor, magnet, spotlight, tilt, scroll, chapter rail | cursor, mod, CSS | feature-parity |
| Reveal dan stagger, filter WAAPI, pengurangan gerak | animation, projects, mod | feature-parity |
| Preview, filter, live count, focus dan Escape | projects, mod | interactions, feature-parity |
| Orbit/Wave/Mesh, pulse, resize dan offscreen | canvas, geometry | feature-parity, interactions, unit tests |
| Lifecycle, pagehide/pageshow, fallback | lifecycle, mod | lifecycle, interactions |
| Cache silang versi, TLS, CSP, hash runtime | build, verify-public | feature-parity, verify-public, rehearsal |
Simpan laporan aktual pada qa-local/production-promotion/FINAL-REPORT.json; hasil kandidat lokal dan production dipisah. Uji adaptive motion memakai injeksi RAF lambat terkontrol, bukan benchmark perangkat nyata. QA tidak membuktikan identitas piksel atau semua kombinasi browser.

Gate cache lanjutan: stale CSS/glue tidak boleh diminta HTML baru; WASM gagal diunduh harus mempertahankan konten statis, preview fallback dan tautan native. Rehearsal menguji retensi versi, verifikasi HTTPS menguji hash CSS/runtime, pembatasan path dan paket lama. tests/stable-assets.py membandingkan URL aset stabil terhadap release aktif.

Benchmark diagnostik: jalankan `node tests/compare-performance.mjs` di luar pengujian browser lain. Lima percobaan bergantian per situs dengan konteks baru dan reload; viewport mobile Chromium 390×844, tanpa throttling buatan. Catat median transfer, FCP, LCP, waktu tombol tema siap, request dan payload. Ini bukan data pengguna nyata, skor Lighthouse, atau pengukuran INP.

Produksi Rust memakai SEO indexable, canonical domain utama, sitemap 18 rute, hreflang dua arah dan 404 noindex. Gate site-integrity.py dijalankan setiap build. Dua halaman studi kasus portofolio sengaja memperbarui stack Next.js ke Rust; pengujian diferensial membandingkan perubahan copy yang disetujui, bukan mengabaikan perbedaan konten lain.
