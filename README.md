# Rangga Aji Satria | Portfolio

Portofolio personal yang dibangun dengan Rust dan WebAssembly, untuk memperkenalkan pengalaman, penelitian, dan proyek teknik.

**Website:** [portfolio.greyghst.my.id](https://portfolio.greyghst.my.id/)

Generator HTML menggunakan Rust native dan Askama. Logika interaktif berjalan sebagai Rust/WASM, dengan CSS, Canvas dan API browser standar. Production hanya menyajikan artifact statis; tidak memerlukan React, Next.js, Node.js server, atau database.

## Mulai

Prasyarat: Rust sesuai `rust-toolchain.toml`, target `wasm32-unknown-unknown`, Python 3, Bash dan wasm-bindgen-cli 0.2.130.

```sh
cargo install --locked wasm-bindgen-cli --version 0.2.130
bash scripts/build.sh
python3 -m http.server 24659 --bind 127.0.0.1 --directory dist
```

Buka http://127.0.0.1:24659/. Build menjalankan format check, Clippy native/WASM, unit test, kompilasi release, pemeriksaan SEO dan tautan internal, serta manifest SHA-256.

## Struktur

| Lokasi | Fungsi |
| --- | --- |
| `src/site/` | Rute, data proyek, metadata dan generator HTML |
| `src/browser/` | Tema, navigasi, filter, cursor, motion, Canvas dan lifecycle |
| `src/model.rs`, `src/geometry.rs` | Tipe domain dan geometri |
| `templates/` | Template Askama dan markup semantik |
| `assets/` | CSS, SVG, gambar, font dan notice |
| `tests/` | Pengujian browser, cache, lifecycle, artifact dan HTTP |
| `scripts/`, `deploy/` | Build dan prosedur rilis |
| `docs/` | Arsitektur, QA, deployment, asal kode dan persiapan publikasi |

Node.js hanya diperlukan untuk QA browser. Lihat [QA](docs/QA.md), [arsitektur](docs/ARCHITECTURE.md), [deployment](docs/DEPLOYMENT.md), [kontribusi](CONTRIBUTING.md), dan [keamanan](SECURITY.md).

## Lisensi

[MIT](LICENSE) untuk kontribusi software yang haknya dimiliki pengelola proyek. Kode dan aset pihak ketiga mengikuti hak dan lisensinya masing-masing. Foto dan konten profil tidak termasuk. Lihat [ketentuan lisensi](docs/PROVENANCE.md).
