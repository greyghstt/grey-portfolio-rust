# Panduan kerja

- Rust adalah satu-satunya implementasi production. Domain canonical: https://portfolio.greyghst.my.id/. Next.js lama hanya referensi historis privat; jangan aktifkan kembali kecuali rollback yang disetujui.
- Pertahankan 18 rute, dua bahasa, dua tema, konten yang telah disetujui, navigasi native, fallback tanpa WASM dan aksesibilitas. Jangan menambah klaim penelitian tanpa bukti.
- Gunakan Rust safe code, Cargo.lock, enum domain, template Askama ter-escape, RAII untuk callback dan observer. Hindari borrow RefCell melintasi mutasi DOM yang memicu callback sinkron. Tidak boleh ada runtime React/Next/Node atau logika aplikasi JS tulisan tangan.
- Jalankan build, lint native/WASM, unit test, site-integrity, static asset gate, browser matrix, interactions, feature-parity, lifecycle, audit dependensi dan rehearsal rollback. Gunakan baseline Next.js privat di loopback atau fixture yang sah; jangan membandingkan kandidat dengan dirinya sendiri. CI mandiri menggunakan QA_SKIP_PARITY=1.
- Bootstrap, glue, WASM dan CSS aktif harus satu paket content-addressed SHA-256. Pertahankan paket lama dan URL aset stabil yang telah diterbitkan. Jangan kembali ke URL runtime stabil.
- Commit berbahasa Indonesia, perubahan terfokus, jangan force-push. Jangan commit kredensial, konfigurasi privat, data mentah, log QA atau output build. Visibility repository tetap private sampai pemilik mengizinkan secara eksplisit; ikuti cakupan MIT terbatas dan ketentuan docs/PROVENANCE.md.
- Simpan laporan aktual di qa-local/; bedakan hasil lokal, production dan CI. Jangan mengklaim keamanan absolut atau kesetaraan piksel pada kondisi yang tidak diuji.
