# Persiapan repository publik

Status: kandidat publikasi disiapkan, visibility tetap private.

## Gate teknis

- Build dari checkout bersih dan lockfile; lint, test, QA browser, audit dependency.
- Scan secret pada source, artifact dan seluruh riwayat/ref yang akan dipublikasikan.
- Tinjau file tracked, file besar, source map, data privat, metadata gambar, workflow permissions, dan konfigurasi.
- README, security, contribution, dokumentasi arsitektur/build/QA/operasi dan attribution tersedia.
- Verifikasi GitHub private, branch main bersih, remote sesuai commit production.
- Simpan bundle dan bukti audit privat. Jangan gunakan GitHub visibility sebagai alat untuk menguji kesiapan.

## Gate hak dan privasi (wajib sebelum visibility berubah)

Hak redistribusi desain/kode sumber referensi dan aset warisan belum terkonfirmasi dalam dokumentasi yang tersedia. Izin memakai dan mengubah tidak sama dengan izin mempublikasikan repository serta fork. Konfirmasi hak tersebut atau ganti bagian yang tidak dapat didistribusikan. Periksa juga persetujuan redistribusi foto dan isi profil yang tampil di situs. Pilih lisensi hanya setelah kepemilikan dan izin jelas; jangan melisensikan karya pihak ketiga secara sepihak.

Setelah gate ini selesai, pemilik harus secara eksplisit menyetujui perubahan visibility. Repository ini tidak akan dibuat public oleh prosedur deployment.
