# Grey Portfolio | Rust

Versi independen portofolio Rangga Aji Satria. Generator HTML native Rust dan logika browser Rust/WebAssembly; desain dan konten tetap konsisten dengan portofolio utama. Tidak menggunakan runtime React, Next.js, atau Node.js.

Live: https://rust-portfolio.greyghst.my.id/

## Build
Rust 1.100.1, target wasm32-unknown-unknown, wasm-bindgen-cli 0.2.130. Instal compiler binding dari release resmi yang diverifikasi checksum atau `cargo install --locked wasm-bindgen-cli --version 0.2.130`.

```sh
bash scripts/build.sh
python3 -m http.server 24659 --bind 127.0.0.1 --directory dist
```
Build menjalankan format check, Clippy native/WASM, unit test, kompilasi release dan manifest hash. Hanya dist yang disajikan oleh origin. CSP memerlukan script-src 'self' 'wasm-unsafe-eval' dan connect-src 'self'. Node.js hanya diperlukan oleh pengujian browser, bukan website.

## Struktur
- src/model.rs: tipe domain bersama.
- src/site/: rute, konten, metadata dan rendering Askama (native).
- src/browser/: state browser, lifecycle, tema, navigasi, filter, cursor, motion, Canvas (WASM).
- src/geometry.rs: perhitungan bentuk dan proyeksi.
- templates/: komponen HTML terkompilasi dan markup halaman unik.
- assets/: CSS, font, gambar dan SVG.
- tests/: QA browser, lifecycle, parity dan HTTP.
- scripts/, deploy/: build serta rilis.
- docs/: arsitektur, QA dan deployment.
- qa-local/: bukti privat, tidak masuk Git.

Lihat [arsitektur](docs/ARCHITECTURE.md), [QA](docs/QA.md) dan [deployment](docs/DEPLOYMENT.md).

## Lisensi
Hak atas aset dan kode referensi tetap mengikuti pemegang hak masing-masing. Font mengikuti OFL; notice tersedia di assets/licenses/. Foto dan konten profil tidak diberikan lisensi redistribusi. Repository tetap private.

Runtime browser dan CSS aktif dihasilkan pada URL content-addressed agar browser tidak mencampur glue, WASM dan CSS lintas rilis. Paket versi lama dipertahankan di penyimpanan runtime saat deployment. Jalankan pengujian perilaku diferensial sesuai docs/QA.md sebelum deployment.
