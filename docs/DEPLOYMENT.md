# Deployment

Production: https://portfolio.greyghst.my.id/. Artifact statis disajikan Nginx melalui origin loopback dan Cloudflare Tunnel. Next.js merupakan arsip historis, bukan aplikasi production kedua. Repository dan konfigurasi operasional privat tidak boleh disajikan oleh web server.

## Build dan rilis

1. Jalankan `bash scripts/build.sh` dan gate [QA](QA.md). Pastikan tree bersih, manifest sesuai artifact dan pengujian lulus.
2. Jalankan `bash deploy/rehearse.sh PREVIOUS_SITE dist` untuk menguji aktivasi, rollback, MIME WASM dan akses paket versi lama.
3. Pada host produksi yang sudah disiapkan, jalankan `bash deploy/release.sh --apply`. Ini prosedur khusus instalasi portofolio, bukan installer generik untuk host baru.
4. Script mengunci aktivasi, menolak perubahan aset stabil, memvalidasi artifact, menyiapkan root release immutable dan menyimpan konfigurasi sebelumnya. Nginx diuji sebelum reload. Kegagalan verifikasi origin/HTTPS/hash memulihkan konfigurasi sebelumnya.
5. Setelah aktivasi, jalankan ulang browser matrix, feature-parity, interactions dan lifecycle pada domain publik. Periksa canonical, sitemap, hreflang, 404 dan CI.

Untuk self-hosting sendiri, render `deploy/nginx.conf.template` dengan hostname, port loopback, root artifact, runtime store dan release ID yang sesuai. Sesuaikan origin canonical dalam generator sebelum build. Jangan memakai konfigurasi host pemilik portofolio tanpa penyesuaian.

## Caching dan rollback

Bootstrap, glue, WASM dan CSS aktif memiliki URL versi SHA-256. Runtime store menyimpan paket lama secara append-only, root-owned, tanpa penimpaan. URL gambar, font dan SVG yang telah terbit tidak boleh berubah isinya atau dihapus. Gunakan nama baru untuk revisi dan pertahankan file lama. Alias CSS lama hanya kompatibilitas halaman lama. Paket Next.js sebelum migrasi tidak dijanjikan tetap tersedia; muat ulang halaman untuk mengambil versi Rust.

Bukti deployment dan konfigurasi rollback disimpan privat di `qa-local/deployments/`. Jangan hapus rilis atau paket lama tanpa memeriksa umur cache dan kebijakan retensi. Pemulihan Next.js hanya untuk keadaan darurat melalui backup privat; bukan bagian rilis normal Rust.

## Indexing

18 halaman konten memakai canonical dan hreflang domain utama serta sitemap. Halaman 404 tetap noindex. Jangan aktifkan indexing pada staging yang dapat diakses publik.
