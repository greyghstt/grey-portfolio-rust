# Persiapan repository publik

Perubahan visibility memerlukan persetujuan eksplisit pemilik. Ketentuan lisensi mengikuti [LICENSE](../LICENSE) dan [PROVENANCE.md](PROVENANCE.md), sebagaimana pada implementasi Next.js sebelumnya.

## Checklist teknis

- Build dari checkout bersih dan lockfile; lint, test, QA browser, audit dependency.
- Scan secret pada source, artifact dan seluruh riwayat/ref yang akan dipublikasikan.
- Tinjau file tracked, file besar, source map, data privat, metadata gambar, workflow permissions dan konfigurasi.
- Pastikan README, security, contribution, dokumentasi arsitektur/build/QA/operasi dan lisensi tersedia.
- Verifikasi visibility yang disetujui pemilik, branch main bersih, remote sesuai commit yang ditinjau dan artifact production terverifikasi.
- Simpan bundle dan bukti audit privat di luar Git.

Ikuti batas cakupan MIT dan ketentuan redistribusi dalam PROVENANCE.md; jangan mengubah visibility melalui prosedur deployment.
