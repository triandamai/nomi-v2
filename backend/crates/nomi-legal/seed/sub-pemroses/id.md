---
title: "Daftar Sub-pemroses"
summary: "Daftar pihak yang menerima data pribadi atas nama Nomi, tujuannya, jenis data, lokasi, dan perlindungannya."
version: "1.0"
effective: "[TANGGAL BERLAKU]"
updated: "[TANGGAL PEMBARUAN]"
---

## 1. Tentang daftar ini

Untuk menjalankan layanan, kami memakai pihak ketiga (sub-pemroses) yang memproses data pribadi atas nama kami. Daftar ini melengkapi [Kebijakan Privasi](/legal/privasi). Penerima yang tidak disebut nama menggunakan kategori karena merupakan infrastruktur kami sendiri.

## 2. Daftar penerima

| Penerima | Tujuan | Kategori data | Lokasi | Perlindungan |
|---|---|---|---|---|
| Anthropic, OpenAI, Google (Gemini), OpenRouter, DeepSeek; serta penyedia kompatibel OpenAI yang ditambahkan admin atau pengguna | Membuat jawaban; membaca berkas, gambar, audio | Isi pesan, berkas, gambar, suara yang Anda kirim ke model | Umumnya Amerika Serikat; DeepSeek: Tiongkok; lainnya bervariasi | Transfer lintas negara berdasarkan UU PDP Pasal 56; perjanjian/ketentuan pemrosesan penyedia; hanya data yang diperlukan dikirim; isi tidak dipakai melatih model [KONFIRMASI per penyedia] |
| OpenAI, Google (Gemini), atau Cohere | Pencarian memori (embedding) | Teks memori | Amerika Serikat/Kanada | Sama seperti di atas |
| ElevenLabs | Membacakan jawaban dengan suara | Teks jawaban | Amerika Serikat | Sama seperti di atas |
| Google (model gambar Gemini) | Membuat gambar | Perintah gambar dan konteks terkait | Amerika Serikat | Sama seperti di atas; gambar bertanda SynthID |
| Tavily, Serper, Brave (atau pencarian yang kami hosting sendiri) | Pencarian web saat AI mencari | Kata kunci pencarian | Amerika Serikat | Sama seperti di atas; hanya kata kunci dikirim |
| Penyedia email (SMTP) [NAMA PENYEDIA EMAIL — konfirmasi] | Kode masuk, pemberitahuan, undangan | Alamat email, isi email | [NEGARA — konfirmasi] | [KONFIRMASI] |
| Google Fonts (dimuat di email) | Menampilkan huruf pada email | Alamat IP perangkat pembuka email | Amerika Serikat/global | Ketentuan Google |
| Xendit atau DOKU | Pembayaran | Email pembayar, jumlah, metode, status | Indonesia | Halaman pembayaran milik penyedia; Nomi tidak menyimpan nomor kartu |
| Biznet NEO Object Storage | Penyimpanan berkas | Berkas yang Anda unggah, gambar buatan | Indonesia (Jawa Barat) | Akses terkontrol [KONFIRMASI enkripsi penyimpanan] |
| Infrastruktur hosting aplikasi kami | Menjalankan Nomi dan aplikasi yang Anda terbitkan, basis datanya, dan nilai rahasia | Konten proyek, basis data aplikasi, rahasia (terenkripsi AES-256-GCM) | [LOKASI SERVER HOSTING — konfirmasi] | Infrastruktur milik/dikelola kami; akses terkontrol |
| Lingkungan eksekusi kode kami | Menjalankan kode proyek | File proyek | [LOKASI SERVER HOSTING — konfirmasi] | Terisolasi per proyek [KONFIRMASI] |
| Basis data utama Nomi | Menyimpan akun, obrolan, memori, dan data lain | Seluruh kategori di Kebijakan Privasi | [LOKASI DATABASE — konfirmasi] | Akses terkontrol; token, kunci, dan rahasia terenkripsi |
| Server pesan kami sendiri | Pembaruan langsung (live) | Peristiwa dan pesan sementara | Sama dengan infrastruktur kami | Dikelola sendiri |
| Google Firebase Cloud Messaging; Apple (APNs); layanan web-push peramban | Notifikasi push | Token perangkat, isi notifikasi singkat | Amerika Serikat/global | Transfer berdasarkan UU PDP Pasal 56 |
| Google; GitHub; Hevy; server MCP yang Anda tambahkan | Layanan yang Anda pilih untuk disambungkan (termasuk masuk dengan Google) | Data yang Anda izinkan | Bervariasi | Pilihan dan otorisasi Anda; dapat diputus kapan saja |

## 3. Transfer ke luar Indonesia

Data dikirim ke luar Indonesia untuk AI, embedding, suara, gambar, pencarian, Google, Firebase, dan Apple. Kami melakukannya dengan memperhatikan UU PDP Pasal 56 (negara tujuan memiliki pelindungan setara atau lebih tinggi, atau ada pelindungan yang memadai dan mengikat, atau dengan persetujuan Anda). [KEPUTUSAN: dasar transfer per penerima, ditinjau penasihat hukum.]

## 4. Cara kami memberi tahu perubahan

Kami memperbarui halaman ini (tanggal pembaruan di atas) saat ada penerima baru atau perubahan. Untuk perubahan yang material, kami juga memberi pemberitahuan di aplikasi atau email, dan meminta persetujuan ulang bila diwajibkan. Anda dapat bertanya atau berkeberatan lewat legal@nomi.build; lihat juga [Pernyataan Penggunaan AI](/legal/ai), [Pemberitahuan Cookie](/legal/cookie), dan [Identitas Penyelenggara dan Kontak](/legal/penyelenggara).

---

**Penyelenggara:** PT Gak Kemahalan Gak Kemurahan, NIB 2906260084705, Jl. Satria II No. 148, Desa/Kelurahan Grogol, Kec. Grogol Petamburan, Kota Adm. Jakarta Barat, Provinsi DKI Jakarta, Kode Pos 11460, legal@nomi.build.
