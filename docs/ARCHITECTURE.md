# Arsitektur
Implementasi production portofolio Rust, ditulis ulang dari baseline Next.js rc-4c9c3372451e314e yang kini hanya arsip. Rilis Rust pertama rust-a393859405503eb5 mencapai paritas tampilan dan perilaku; hardening berikutnya menghilangkan duplikasi dan meningkatkan type safety tanpa mengubah desain.

## Keputusan
- Generator native Rust + Askama untuk HTML statis. Template dikompilasi dan diperiksa bersama struct context, dengan escaping standar. Tidak ada penggabungan HTML lewat replace pada runtime. Rute, locale, proyek dan kategori berupa enum. Satu model kasus menyediakan konten proyek, kartu Home/Projects, detail riset dan metadata artikel. Header, layout, head, kartu dan case merupakan komponen template; blok halaman unik tetap HTML semantik, bukan program JavaScript.
- WASM melalui wasm-bindgen/web-sys untuk progressive enhancement. Tidak memakai React, Next, Node runtime atau server Rust yang selalu hidup. Leptos, Dioxus, Yew dan Axum dipertimbangkan; hydration/framework/SSR atau backend dinamis belum memberi manfaat yang sebanding dengan kompleksitas untuk situs statis ini.
- Browser dipisah menjadi DOM, preferences, animation, projects, cursor, canvas, lifecycle dan runtime coordinator. Event listener dan observer dimiliki Resources dan dilepas dengan Drop. mount/unmount idempotent; pagehide menahan RAF, pageshow memulihkan. Filter bertipe dan tidak bergantung urutan tombol. Hindari borrow state melintasi perubahan DOM yang dapat memicu callback sinkron. Proyeksi vertex memindahkan transformasi konstan ke satu per frame, cursor tidak menulis posisi setiap frame setelah diam.
- Web Animations memakai jembatan Reflect terbatas karena binding overload web-sys yang dibutuhkan masih unstable. Storage yang ditolak browser merupakan kondisi fallback normal; kegagalan mutasi DOM tak terduga dilaporkan. HTML dan CSS tetap standar web, glue JS dihasilkan compiler, bootstrap minimal. Native Rust untuk generator berbeda dengan Rust/WASM untuk browser.
- Static origin Nginx pada loopback, Cloudflare Tunnel khusus, artifact immutable, manifest SHA-256. Domain utama memakai metadata indexable dan sitemap; 404 noindex.

## Referensi
- https://askama.rs/en/stable/template_syntax.html
- https://rust-lang.github.io/api-guidelines/type-safety.html
- https://wasm-bindgen.github.io/wasm-bindgen/examples/closures.html
- https://docs.rs/web-sys/
- https://github.com/erkamyaman/rust-anything (record/replay; bukan penerjemah otomatis). Untuk frontend ini differential browser tests lebih relevan.

## Regresi runtime dan pemulihan fitur (12 Desember 2026)
Cache edge pernah memberikan JavaScript lama dengan WASM baru. Reproduksi menggunakan glue lama dan WASM production membuktikan LinkError serta kontrol tidak muncul. Ini skenario penyebab yang teruji, bukan bukti cache browser pengguna tertentu. Perbaikan awal menghitung SHA-256 dari manifest tiga file runtime, memasukkan digest ke HTML, lalu menyimpan bootstrap, glue dan WASM bersama dalam direktori versi. Perbaikan lanjutan di bawah ini memperluas paket dengan CSS dan retensi versi. Tidak ada alias runtime stabil. HTML tetap no-cache di origin. Retensi versi berikutnya mengatasi URL runtime ber-hash pada navigasi yang sedang berlangsung; paket pra-versioning tidak dijanjikan tetap tersedia. Tidak mengubah aturan cache Cloudflare global.
- Reveal memakai IntersectionObserver threshold 0.12, melewati elemen awal yang sudah terlihat, stagger dan WAAPI dengan durasi/easing referensi.
- Cursor memiliki pengukuran frame aktif, degradasi otomatis, reset saat scroll/blur/resize/leave, magnetic, spotlight, tilt dan parallax.
- Canvas merespons pause, reduced motion, motion tier, theme, visibility, resize dan signal-change; geometri Orbit/Wave/Mesh dihitung dalam Rust.
- Filter menggunakan enum, keyed preview, hover mouse dan fokus keyboard; Escape terbatas pada work layout.
- Preferensi tema dipulihkan sesudah WASM siap; berbeda dari inline JS sinkron Next.js, sehingga flash tema sementara mungkin terjadi. Native Rust generator bukan server Rust; browser menggunakan Rust/WASM dengan glue compiler dan loader minimal.

## Pencegahan regresi cache lanjutan
CSS aktif ikut digest paket runtime (empat file); URL tetap style.css hanya kompatibilitas halaman lama. Paket runtime yang sudah memiliki digest dipublikasikan ke penyimpanan root-owned terpisah, diverifikasi sebelum aktivasi, dan tidak ditimpa. Nginx hanya melayani empat nama file yang diizinkan dalam path hash. Paket lama tetap tersedia setelah perubahan document root atau rollback antar konfigurasi baru. Rilis sebelum migration tanpa hash tidak bisa dijamin kompatibel lintas versi. Asset gambar/font/SVG dengan URL stabil tidak boleh diganti atau dihapus; gate stable-assets mewajibkan nama baru dan retensi file lama. Tidak ada perubahan aturan Cloudflare global.
