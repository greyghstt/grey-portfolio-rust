# Arsitektur
Port independen dari baseline Next.js rc-4c9c3372451e314e. Rilis Rust pertama rust-a393859405503eb5 mencapai paritas tampilan dan perilaku; hardening berikutnya menghilangkan duplikasi dan meningkatkan type safety tanpa mengubah desain.

## Keputusan
- Generator native Rust + Askama untuk HTML statis. Template dikompilasi dan diperiksa bersama struct context, dengan escaping standar. Tidak ada penggabungan HTML lewat replace pada runtime. Rute, locale, proyek dan kategori berupa enum. Satu model kasus menyediakan konten proyek, kartu Home/Projects, detail riset dan metadata artikel. Header, layout, head, kartu dan case merupakan komponen template; blok halaman unik tetap HTML semantik, bukan program JavaScript.
- WASM melalui wasm-bindgen/web-sys untuk progressive enhancement. Tidak memakai React, Next, Node runtime atau server Rust yang selalu hidup. Leptos, Dioxus, Yew dan Axum dipertimbangkan; hydration/framework/SSR atau backend dinamis belum memberi manfaat yang sebanding dengan kompleksitas untuk situs statis ini.
- Browser dipisah menjadi DOM, preferences, animation, projects, cursor, canvas, lifecycle dan runtime coordinator. Event listener dan observer dimiliki Resources dan dilepas dengan Drop. mount/unmount idempotent; pagehide menahan RAF, pageshow memulihkan. Filter bertipe dan tidak bergantung urutan tombol. Hindari borrow state melintasi perubahan DOM yang dapat memicu callback sinkron. Proyeksi vertex memindahkan transformasi konstan ke satu per frame, cursor tidak menulis posisi setiap frame setelah diam.
- Web Animations memakai jembatan Reflect terbatas karena binding overload web-sys yang dibutuhkan masih unstable. Storage yang ditolak browser merupakan kondisi fallback normal; kegagalan mutasi DOM tak terduga dilaporkan. HTML dan CSS tetap standar web, glue JS dihasilkan compiler, bootstrap minimal. Native Rust untuk generator berbeda dengan Rust/WASM untuk browser.
- Static origin Nginx pada loopback, Cloudflare Tunnel khusus, artifact immutable, manifest SHA-256. Eksperimen tidak diindeks; robots memperbolehkan crawler melihat instruksi noindex, bukan menghalangi pembacaan instruksi tersebut.

## Referensi
- https://askama.rs/en/stable/template_syntax.html
- https://rust-lang.github.io/api-guidelines/type-safety.html
- https://wasm-bindgen.github.io/wasm-bindgen/examples/closures.html
- https://docs.rs/web-sys/
- https://github.com/erkamyaman/rust-anything (record/replay; bukan penerjemah otomatis). Untuk frontend ini differential browser tests lebih relevan.
