# Deployment
Situs eksperimen: https://rust-portfolio.greyghst.my.id/. Situs utama tetap independen. Nginx menyajikan artifact statis, origin bind loopback, tunnel Cloudflare khusus dengan akun layanan unprivileged dan credential di luar repository. Tidak membutuhkan proses Rust server, database, Node runtime atau port inbound baru.

## Rilis
1. Jalankan scripts/build.sh dan semua gate QA. Periksa manifest SHA-256 dan source Git. Jangan rilis jika ada kegagalan.
2. Salin hanya dist ke direktori release baru di /srv/grey-portfolio-rust/releases/ dengan nama digest manifest, file root-owned dan read-only bagi service. Verifikasi seluruh hash.
3. Render deploy/nginx.conf.template menggunakan path artifact dan release ID baru. Simpan konfigurasi origin sebelumnya secara privat sebelum penggantian. Jangan ubah konfigurasi situs utama.
4. Uji nginx -t; jika gagal pulihkan konfigurasi lama. Reload Nginx, cek origin, HTTPS, WASM MIME, CSP dan hash publik. Jangan restart layanan lain.
5. Jika verifikasi gagal, pulihkan config release sebelumnya dan reload setelah nginx -t. Untuk rilis pertama belum ada versi Rust terdahulu yang bisa menjadi rollback target. Simpan artifact lama untuk rilis berikutnya.

Hostname eksperimen diberi noindex untuk menghindari duplikasi hasil pencarian situs utama. Jangan publikasikan source, dokumentasi privat atau credential tunnel. Bukti QA tersimpan lokal di qa-local yang diabaikan Git.

## Gate dan aktivasi
Setelah source ter-commit, build reproducible, seluruh QA lokal lulus dan rehearsal rollback berhasil, jalankan `bash deploy/release.sh --apply`. Script mengunci aktivasi, menolak source kotor dan hash tidak cocok, menyimpan konfigurasi sebelumnya, menyiapkan root rilis immutable, menjalankan nginx -t, reload, memverifikasi origin dan semua hash HTTPS. Kegagalan aktivasi memulihkan konfigurasi terdahulu. QA_EDGE_IP dapat dipasang hanya sebagai override DNS pengujian TLS. Bukti per rilis disimpan di qa-local/deployments/. Sesudah aktivasi, jalankan ulang browser matrix, interactions dan lifecycle di production. Rollback rehearsal kini telah diuji dengan Nginx terisolasi; tidak mengganggu website Next.js.

Setiap build menggunakan direktori /wasm/<sha256>/ untuk bootstrap, glue, WASM dan CSS. Verifikator HTTPS menghitung ulang digest dari isi paket. Jangan mengembalikan alias lama atau menonaktifkan verifikasi hash untuk mengatasi cache. Jalankan feature-parity terhadap host publik setelah aktivasi; browser matrix dan lifecycle tetap wajib. Situs utama tidak boleh berubah.

Untuk update cache hardening, deploy/runtime-store.sh memvalidasi digest paket versi lama dan baru sebelum aktivasi. Rehearsal memeriksa byte paket lama sesudah switch dan paket kandidat sesudah rollback. tests/stable-assets.py memeriksa URL aset stabil terhadap release aktif. Penyimpanan runtime bersifat append-only; jangan hapus versi lama tanpa kebijakan retensi dan analisis umur cache. Alias CSS lama tetap untuk kompatibilitas, tidak digunakan HTML baru. Pada rollback pertama ke konfigurasi sebelum migration, penyimpanan bersama belum dirujuk oleh konfigurasi lama.
