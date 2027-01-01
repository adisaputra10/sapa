# Apa itu Sapa?

Sapa adalah aplikasi WhatsApp native untuk komputer. Sapa ditulis dengan Rust,
berupa satu program tanpa mesin browser, dan tampilannya mirip WhatsApp Web. Sapa
terhubung sebagai perangkat tertaut, sama seperti WhatsApp Web.

Sapa menampilkan percakapan dengan lampiran, pesan suara, reaksi, balasan, dan pratinjau tautan

## Yang bisa dilakukan

- **Menyimpan chat.** Pesan disimpan dalam arsip terenkripsi untuk tiap nomor.
  Pesan lama diambil dari HP saat Anda menggulir ke atas.
- **Mengirim berbagai pesan.** Teks berformat, balasan, edit, reaksi, teruskan,
  foto, berkas, stiker, GIF, polling, dan pesan suara.
- **Menelepon.** Panggilan suara dan video, dengan pilihan mikrofon, speaker, dan
  kamera.
- **Memutar media di dalam chat.** Pesan suara, video, GIF, dan stiker animasi.
- **Berjalan di latar belakang.** Jendela bisa ditutup dan notifikasi tetap masuk.
- **Memakai beberapa nomor** dalam satu jendela.
- **Menjaga privasi.** Chat terkunci dan kunci aplikasi dengan kata sandi.

## Yang belum bisa

- Berbagi layar, membuat tautan panggilan, membuat komunitas, dan memposting ke
  saluran.
- Memutar video selain H.264 MP4 di dalam aplikasi. Video lain dibuka di pemutar
  video Anda.
- Formulir interaktif, pembayaran, dan belanja. Gunakan HP atau WhatsApp Web.

Menemukan masalah? Laporkan di
[GitHub](https://github.com/adisaputra10/sapa/issues): apa yang terjadi, apa yang
Anda harapkan, dan kapan terjadinya.

## Keamanan akun

Sapa adalah aplikasi **tidak resmi**. Memakainya bisa melanggar ketentuan layanan
WhatsApp. Sapa memakai protokol perangkat tertaut WhatsApp, mengirim tanda terima
biasa, dan tidak mengotomatiskan atau mengirim pesan massal. Meski begitu,
WhatsApp tetap bisa membatasi akun yang memakai aplikasi tidak resmi. Kalau Anda
tidak bisa menerima risiko itu, gunakan aplikasi resmi.

## Asal-usul

Sapa berbasis [ZapFast](https://github.com/crmne/zapfast) karya Carmine Paolino
dan terhubung lewat [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust).
Antarmukanya dibuat dengan [egui](https://www.egui.rs) dan
[fastframe](https://fastframe.dev). Sapa berlisensi MIT.

Sapa adalah proyek independen, tidak berafiliasi dengan atau didukung oleh
WhatsApp LLC atau Meta.
