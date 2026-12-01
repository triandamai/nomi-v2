# 05 Daftar Periksa Pendaftaran PSE

Status: SIAP = isian ada dalam paket; ISIAN = ada placeholder yang harus diisi; KEPUTUSAN = perlu keputusan pemilik. Bidang formulir sebenarnya harus dicocokkan dengan portal pse.komdigi.go.id saat mengisi (sumber di 00 adalah sekunder).

## A. Prasyarat

| Item | Status | Catatan |
|---|---|---|
| Akun OSS PT | ISIAN | [Konfirmasi akun dan pemegang akses] |
| NIB 2906260084705 aktif | SIAP | Pastikan status aktif |
| KBLI sesuai kegiatan | KEPUTUSAN | Mis. 63122; ubah di OSS bila perlu |
| Kebijakan Privasi dan Ketentuan terbit | ISIAN | Ditulis agen lain; harus tayang sebelum pengajuan |
| Halaman legal lain (cookie, AI, sub-pemroses, laporan, penyelenggara) | SIAP | Draf selesai; tinjau advokat |

## B. Bidang formulir

| Bidang | Status | Sumber |
|---|---|---|
| Nama sistem | SIAP | 01 |
| Sektor | KEPUTUSAN | 01 |
| URL/domain (nomi.build, app.nomi.build) | SIAP | 01 |
| Domain aplikasi pengguna | ISIAN | 01 |
| DNS dan/atau IP server | ISIAN | 01 |
| Platform web, Android, iOS (formulir terpisah?) | KEPUTUSAN | 01 |
| Model bisnis | ISIAN | 01 (nama dan harga paket) |
| Deskripsi fungsi dan proses bisnis | SIAP | 01 |
| Data pribadi yang diproses | SIAP | 02 |
| Lokasi pengelolaan/pemrosesan/penyimpanan | ISIAN | 03 (lokasi server, database, email) |
| Dasar transfer ke luar negeri per penerima | KEPUTUSAN | 03 |
| Keamanan informasi dan uji kelayakan sistem | ISIAN | 03 |
| Pelindungan data pribadi (kebijakan, insiden) | ISIAN | 02; prosedur insiden |
| Kebijakan retensi (log operasional, pembayaran) | KEPUTUSAN | 02 |
| Tata kelola konten dan kanal laporan | SIAP | 04 |
| Jam layanan dan target tanggapan pengaduan | KEPUTUSAN | 04 |
| Moderasi proaktif (ada/tidak) | KEPUTUSAN | 04 |
| Pernyataan akses pengawasan | ISIAN | 04 bag. 6 (tanda tangan) |
| Informasi konten yang dihasilkan sistem | SIAP | 01, 04 |
| Pernyataan kepatuhan peraturan Indonesia | ISIAN | Tanda tangan penanggung jawab |

## C. Lampiran (bila diminta)

| Lampiran | Status |
|---|---|
| Profil perusahaan | ISIAN |
| Akta pendirian dan SK pengesahan | ISIAN (dokumen PT) |
| Struktur organisasi | ISIAN |
| NPWP PT | ISIAN |
| Penanggung jawab: nama, NIK, telepon; kontak teknis | ISIAN |
| Kebijakan Privasi (PDF/URL) | ISIAN (tunggu terbit) |
| Dokumen teknis (arsitektur tingkat tinggi) | ISIAN (turunan 01 dan 03; tanpa nama internal yang dilarang) |
| Sertifikat kelayakan sistem (hanya kategori tertentu) | KEPUTUSAN (cek apakah berlaku) |

## D. Keputusan terbuka

1. KBLI dan sektor.
2. Lokasi server hosting, database, penyedia email dan negaranya.
3. Retensi log operasional dan catatan pembayaran.
4. Dasar transfer lintas negara per penerima (terutama DeepSeek/Tiongkok).
5. Penanggung jawab, Pejabat PDP, piket 4 jam/24 jam.
6. Jam layanan, target tanggapan, saluran pengaduan tambahan.
7. Moderasi proaktif.
8. Nomor Tanda Daftar PSE (isi di /legal/penyelenggara setelah terbit).
9. Tanggal berlaku dan pembaruan semua dokumen.
10. Refund dan hal komersial ada di dokumen Pembayaran (agen lain).

Seluruh paket perlu ditinjau advokat Indonesia sebelum diajukan.
