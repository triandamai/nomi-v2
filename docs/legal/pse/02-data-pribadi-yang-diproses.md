# 02 Data Pribadi yang Diproses

Draf untuk informasi; konsultasikan dengan advokat Indonesia. Dasar hukum mengacu UU 27/2022 Pasal 20 ayat (2): persetujuan, perjanjian, kewajiban hukum, kepentingan yang sah, dll. Data pribadi spesifik (mis. kesehatan, keuangan pribadi) per Pasal 4 ayat (2): [KEPUTUSAN: apakah catatan olahraga dan keuangan pengguna dikategorikan spesifik; perlakukan hati-hati].

## Kategori, tujuan, dasar

| Kategori | Isi | Tujuan | Dasar hukum (usulan) |
|---|---|---|---|
| Akun | Email, kata sandi (hash Argon2), ID dan email akun Google, identitas kanal obrolan | Masuk, keamanan akun | Perjanjian (Ketentuan) |
| Profil dan pengaturan | Nama tampilan, username, avatar, lokasi opsional, saklar profil publik, zona waktu, bahasa, preferensi notifikasi/email, jam tenang | Personalisasi layanan | Perjanjian; persetujuan untuk yang opsional |
| Perangkat | Platform, token push, merek, model, OS; langganan web-push | Notifikasi, keamanan | Perjanjian |
| Obrolan | Pesan (teks, berkas, gambar, suara), versi, peristiwa kerja agen, catatan berkas, ringkasan | Menyediakan layanan AI | Perjanjian |
| Memori | Fakta yang diingat AI (teks + vektor embedding), profil bebas | Personalisasi | Perjanjian; persetujuan (dapat dimatikan) |
| Berkas dan suara | Unggahan (nama, tipe, berkas, teks hasil ekstraksi), suara dari ElevenLabs, gambar Gemini | Menyediakan layanan | Perjanjian |
| Proyek | File, versi, basis data, nilai rahasia, anggota, kehadiran, kunjungan situs (host perujuk, 30 hari) | Membangun dan menerbitkan aplikasi | Perjanjian |
| Pengingat, keuangan, kesehatan | Pengingat; transaksi, anggaran; kunci Hevy (terenkripsi), latihan diambil langsung | Fitur yang dipilih pengguna | Persetujuan/perjanjian |
| Sambungan | Token Google/GitHub (terenkripsi), kunci API milik pengguna (terenkripsi), alamat server MCP | Menghubungkan layanan atas pilihan pengguna | Persetujuan |
| Penagihan | Pembayaran (jumlah, metode, tautan faktur, penyedia), langganan, kupon, referral, daftar tunggu; email pembayar ke gateway | Pembayaran dan kewajiban pajak | Perjanjian; kewajiban hukum |
| Penggunaan | Model, penyedia, jumlah token, biaya (tanpa isi) | Jatah, penagihan, keamanan | Perjanjian; kepentingan yang sah |
| Ruang kerja dan berbagi | Organisasi, keanggotaan, undangan (email), tautan bagikan dan jumlah lihat, laporan halaman (ID pelapor atau hash alamat) | Kolaborasi, moderasi | Perjanjian; kewajiban hukum |
| Umpan balik | Suka/tidak suka, alasan, catatan; obrolan hanya bila pengguna mencentang | Perbaikan, keselamatan | Persetujuan |
| Personalisasi | Kepribadian, catatan agen, soul dan skill anggota kru | Layanan | Perjanjian |
| Persetujuan | Catatan persetujuan per dokumen dan versi | Bukti kepatuhan | Kewajiban hukum |

## Subjek data

Pengguna dewasa (min. 18 tahun; pernyataan saat daftar tanpa pemeriksaan usia lain; akun anak ditutup bila diketahui), anggota ruang kerja yang diundang, pelapor, dan orang lain yang datanya dimasukkan pengguna ke obrolan.

## Keamanan

Token, kunci, rahasia dienkripsi AES-256-GCM; kata sandi di-hash Argon2; konten lain disimpan tanpa enkripsi tingkat aplikasi pada sistem dengan akses terkontrol [KONFIRMASI enkripsi disk dan basis data]. Pemberitahuan insiden: UU PDP Pasal 46 (paling lambat 3 x 24 jam kepada subjek dan lembaga) [prosedur internal: KEPUTUSAN].

## Retensi

Hapus akun: konten dihapus permanen setelah 30 hari. Disimpan: catatan pembayaran [JANGKA WAKTU — konfirmasi, umumnya 10 tahun], catatan persetujuan, catatan penggunaan tanpa isi. Log operasional [JANGKA WAKTU — keputusan, mis. 180 hari]. Token masuk: 30 menit (akses), 30 hari (refresh). Catatan: pengelolaan hak subjek (akses, koreksi, hapus, ekspor) sudah disediakan di aplikasi.

## Pelatihan model

Obrolan dan memori tidak dipakai melatih model AI.
