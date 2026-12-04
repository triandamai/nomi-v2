# 03 Lokasi dan Pemroses Data

Draf untuk informasi; konsultasikan dengan advokat Indonesia. PSE Lingkup Privat boleh mengelola, memproses, atau menyimpan sistem dan data elektronik di dalam atau luar wilayah Indonesia (PP 71/2019 Pasal 21) dengan syarat akses untuk pengawasan dan penegakan hukum terjamin. [VERIFIKASI pasal dengan naskah resmi.]

## Lokasi

| Komponen | Peran | Lokasi |
|---|---|---|
| Server aplikasi Nomi | Menjalankan situs dan API | [LOKASI SERVER HOSTING — konfirmasi] |
| Basis data utama | Akun, obrolan, memori, dll. | [LOKASI DATABASE — konfirmasi] |
| Penyimpanan berkas | Berkas unggahan, gambar | Biznet NEO Object Storage, Indonesia (Jawa Barat) |
| Infrastruktur hosting aplikasi kami | Aplikasi terbitan pengguna, basis data, nilai rahasia | [LOKASI SERVER HOSTING — konfirmasi] |
| Lingkungan eksekusi kode kami | Menjalankan kode proyek | [LOKASI SERVER HOSTING — konfirmasi] |
| Server pesan sendiri | Pembaruan langsung | [LOKASI — konfirmasi] |
| Email (SMTP) | Pengiriman email | [NAMA PENYEDIA EMAIL] / [NEGARA] |
| Pembayaran | Xendit atau DOKU | Indonesia |

## Pemroses dan penerima

| Penerima | Tujuan | Negara |
|---|---|---|
| Anthropic, OpenAI, Google (Gemini), OpenRouter, DeepSeek, penyedia kompatibel OpenAI lain | Jawaban, membaca berkas/gambar/audio | Terutama AS; DeepSeek: Tiongkok; lainnya bervariasi |
| OpenAI, Google, Cohere | Embedding memori | AS/Kanada |
| ElevenLabs | Suara | AS |
| Google (Gemini gambar) | Gambar (SynthID) | AS |
| Tavily, Serper, Brave | Pencarian web | AS |
| Google Firebase (FCM), Apple (APNs), layanan web-push peramban | Notifikasi | AS/global |
| Google, GitHub, Hevy, server MCP pilihan pengguna | Layanan yang disambungkan pengguna | Bervariasi |
| Xendit, DOKU | Pembayaran | Indonesia |

Rujukan publik: /legal/sub-pemroses.

## Transfer ke luar negeri dan pelindungan

Terjadi untuk AI, embedding, suara, gambar, pencarian, Google, Firebase, Apple. Dasar UU PDP Pasal 56: (1) negara penerima memiliki tingkat pelindungan setara atau lebih tinggi; (2) bila tidak, pelindungan memadai dan mengikat (mis. perjanjian pemrosesan, klausul kontraktual); (3) bila tidak, persetujuan subjek. [KEPUTUSAN: dasar per penerima; terutama DeepSeek (Tiongkok) dan penyedia pilihan pengguna.] Langkah teknis: hanya data perlu yang dikirim; kunci dan token terenkripsi AES-256-GCM; akses terkontrol; obrolan dan memori tidak dipakai melatih model [KONFIRMASI per penyedia].

## Akses pengawasan

Kami berkomitmen memberi akses sistem dan data kepada Kementerian/lembaga dan penegak hukum sesuai peraturan. Sarana: [KEPUTUSAN: prosedur/akun akses; kontak legal@nomi.build].

## Keamanan informasi

Argon2 untuk kata sandi, AES-256-GCM untuk rahasia, token akses 30 menit, kontrol akses. [ISI: sertifikasi atau uji kelayakan sistem bila ada, cadangan, prosedur insiden; jangan mengarang.]
