---
title: "Pernyataan Penggunaan AI"
summary: "Penjelasan tentang cara Nomi memakai kecerdasan artifisial, model dan penyedia yang terlibat, batasannya, pengawasan manusia, dan cara melapor."
version: "1.0"
effective: "[TANGGAL BERLAKU]"
updated: "[TANGGAL PEMBARUAN]"
---

## 1. Apa yang dilakukan AI di Nomi

Nomi adalah asisten AI yang bekerja sebagai satu "kru" agen AI: Nomi (asisten utama), Rena (perencana), Sora (desainer), Koda (pengembang), dan agen lainnya. Kru ini mengobrol dengan Anda, mengingat hal yang relevan, membuat pengingat, mencatat keuangan, terhubung ke layanan yang Anda pilih (Google, GitHub, Hevy), membaca berkas, gambar, dan suara, membuat gambar, membacakan jawaban dengan suara, mencari di web, serta membangun dan menerbitkan aplikasi web untuk Anda. Anda sedang berinteraksi dengan sistem AI, bukan manusia.

## 2. Model dan penyedia

Jawaban dibuat oleh **model bahasa besar** milik pihak ketiga. Untuk fungsi lain kami memakai model penyematan (embedding) untuk pencarian memori, model suara, dan model gambar.

| Fungsi | Penyedia |
|---|---|
| Jawaban, membaca berkas/gambar/audio | Anthropic, OpenAI, Google (Gemini), OpenRouter, DeepSeek, dan penyedia kompatibel OpenAI lain yang ditambahkan admin atau Anda |
| Pencarian memori (embedding) | OpenAI, Google (Gemini), atau Cohere |
| Suara | ElevenLabs |
| Pembuatan gambar | Google (model gambar Gemini) |
| Pencarian web | Tavily, Serper, Brave (atau pencarian yang kami hosting sendiri) |

**Pilihan penyedia.** Admin Nomi dapat mengatur penyedia yang tersedia, dan Anda dapat memakai **kunci API Anda sendiri**. Jika Anda memakai kunci atau penyedia sendiri, data Anda tunduk pula pada ketentuan penyedia itu. Lokasi dan perlindungan transfer data dijelaskan di [Daftar Sub-pemroses](/legal/sub-pemroses) dan [Kebijakan Privasi](/legal/privasi).

## 3. Batasan: keluaran AI dapat salah

Keluaran AI dapat **keliru, bias, tidak lengkap, atau usang**, dan dapat terdengar meyakinkan padahal salah. **Anda wajib memeriksanya** sebelum mengandalkannya, terutama untuk hal hukum, kesehatan, keuangan, atau keselamatan, dan sebelum menerbitkan aplikasi atau kode yang dibuat AI. Keluaran AI bukan nasihat profesional. Tanggung jawab atas konten dan aplikasi yang Anda terbitkan ada pada Anda, sebagaimana diatur dalam [Ketentuan Layanan](/legal/ketentuan) dan [Penggunaan yang Dapat Diterima](/legal/penggunaan).

## 4. Pengawasan manusia dan persetujuan

- Aplikasi **meminta persetujuan Anda** sebelum tindakan yang berbiaya atau berdampak keluar, misalnya membuat gambar (memakai jatah penggunaan) atau mengirim email.
- Anda dapat melihat, mengoreksi, melupakan, dan mengekspor memori yang disimpan AI tentang Anda.
- Anda dapat menghapus obrolan, memutus sambungan layanan, dan menghapus akun kapan saja.
- Laporan konten berbahaya ditinjau oleh manusia (lihat bagian 8).

## 5. Gambar buatan AI

Gambar yang dibuat melalui Nomi membawa tanda air **SynthID** dari Google agar dapat dikenali sebagai buatan AI. Jangan menghapus tanda ini atau menyajikan gambar AI sebagai foto asli dengan maksud menyesatkan.

## 6. Data Anda dan pelatihan model

Obrolan dan memori Anda **tidak dipakai untuk melatih model AI**. Isi pesan dikirim ke penyedia model hanya untuk menghasilkan jawaban Anda. Catatan penggunaan (model, penyedia, jumlah token, biaya) disimpan tanpa isi. Syarat penyedia pihak ketiga dapat mengatur penanganan data di sisi mereka; lihat [Daftar Sub-pemroses](/legal/sub-pemroses). [KONFIRMASI: status retensi/pelatihan pada akun API masing-masing penyedia.]

## 7. Keselarasan dengan SE Menkominfo No. 9 Tahun 2023

Kami berupaya menerapkan nilai-nilai Etika Kecerdasan Artifisial dalam Surat Edaran tersebut:

| Nilai | Cara kami menerapkannya |
|---|---|
| Inklusivitas | Antarmuka dalam Bahasa Indonesia dan Inggris; kami berusaha mengurangi bias dan menerima laporan |
| Kemanusiaan | AI membantu manusia; keputusan penting tetap di tangan Anda |
| Keamanan | Token, kunci, dan rahasia dienkripsi (AES-256-GCM); akses terkontrol; persetujuan sebelum tindakan berisiko |
| Aksesibilitas | Dapat dipakai di web, Android, dan iOS; kami terus memperbaiki aksesibilitas [KONFIRMASI klaim] |
| Transparansi | Pernyataan ini, pemberitahuan bahwa Anda berbicara dengan AI, SynthID, dan daftar penyedia |
| Kredibilitas dan akuntabilitas | Peringatan akurasi, jalur pelaporan, dan penanggung jawab yang dapat dihubungi |
| Pelindungan data pribadi | UU PDP; tanpa pelatihan model dari obrolan dan memori; hak akses, koreksi, hapus, dan ekspor |
| Pembangunan dan lingkungan berkelanjutan | Kami membatasi pemakaian yang tidak perlu lewat jatah penggunaan dan persetujuan sebelum tindakan berbiaya |
| Kekayaan intelektual | Anda memiliki konten Anda; kami menghormati hak cipta dan menerima laporan pelanggaran |

## 8. Melaporkan keluaran berbahaya

Jika AI menghasilkan konten yang berbahaya, melanggar hukum, diskriminatif, atau menyesatkan, laporkan melalui tombol suka/tidak suka di aplikasi (pilih alasan; sertakan obrolan hanya jika Anda mencentangnya) atau email **legal@nomi.build**. Untuk konten yang dibagikan atau diterbitkan, ikuti [Pelaporan Konten dan Hak Cipta](/legal/laporan).

## 9. Perubahan

Kami memperbarui pernyataan ini jika penyedia, fungsi, atau praktik berubah, dan memberi tahu Anda di aplikasi untuk perubahan yang material. Lihat juga [Identitas Penyelenggara dan Kontak](/legal/penyelenggara).

---

**Penyelenggara:** PT Gak Kemahalan Gak Kemurahan, NIB 2906260084705, Jl. Satria II No. 148, Desa/Kelurahan Grogol, Kec. Grogol Petamburan, Kota Adm. Jakarta Barat, Provinsi DKI Jakarta, Kode Pos 11460, legal@nomi.build.
