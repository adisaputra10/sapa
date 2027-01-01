---
title: Pengaturan dan berkas
description: Pengaturan utama Sapa, lokasi berkasnya, enkripsi arsip, dan kunci aplikasi.
nav_order: 0
redirect_from:
  - /settings-and-files/
---

## Pengaturan

Buka dengan `Ctrl+,`. Perubahan langsung tersimpan, dan `Ctrl+F` mencari pengaturan
berdasarkan namanya.

| Bagian | Isinya |
| --- | --- |
| Tampilan | Tema, wallpaper, ukuran tampilan, dan bahasa |
| Chat | Cara mengirim dengan Enter, unduhan otomatis, riwayat lama, dan kode chat terkunci |
| Notifikasi | Notifikasi desktop, isi pesan, suara, dan batas notifikasi berulang |
| Audio dan video | Mikrofon, speaker, dan kamera |
| Privasi | Tanda telah dibaca, status mengetik, privasi akun, kontak diblokir, dan kunci aplikasi |
| Sistem | Berjalan di latar belakang, mulai saat login, ikon tray, dan proxy |
| Akun | Nama, info, foto profil, dan memutus tautan |
| File | Arsip, folder unduhan, ruang penyimpanan, dan log |

**Ambil riwayat lama** mati secara bawaan. Jika dinyalakan, Sapa meminta pesan lama ke
HP di latar belakang, dan iPhone bisa menampilkan notifikasi setiap kali itu terjadi.

**Proxy** menerima `socks5h://host:port`, `socks5://host:port`, dan
`http://host:port`. Suara dan video panggilan tidak melewati proxy.

## Kunci aplikasi

**Pengaturan > Privasi > Kunci aplikasi** menutup seluruh jendela dengan kata sandi
minimal enam karakter. Sapa terkunci saat dibuka, dan terkunci lagi setelah 1 menit,
15 menit (bawaan), atau 1 jam tanpa aktivitas. `Ctrl+Shift+L` mengunci seketika.

Kalau lupa kata sandinya, satu-satunya jalan adalah memutus tautan komputer ini, yang
juga menghapus chat yang tersimpan di sini. Chat di HP tidak terpengaruh.

Kunci ini mencegah orang lain yang memakai komputer Anda membuka chat. Kunci ini tidak
menambah enkripsi.

## Lokasi berkas

| Isi | Windows | Linux |
| --- | --- | --- |
| Pengaturan dan daftar akun | `%APPDATA%\paolino\sapa\config` | `~/.config/sapa` |
| Arsip pesan, kunci sesi, stiker, dan log | `%LOCALAPPDATA%\paolino\sapa\data` | `~/.local/state/sapa` |
| Lampiran dan foto profil | `%LOCALAPPDATA%\paolino\sapa\cache` | `~/.cache/sapa` |

Setiap nomor punya foldernya sendiri di `accounts/<id>`. Folder cache aman dihapus;
lampiran yang masih tersedia akan diunduh lagi. Jangan menghapus folder data kalau
riwayat chat di dalamnya masih Anda perlukan.

## Enkripsi arsip

Arsip pesan dienkripsi dengan kunci acak yang disimpan di Windows Credential
Manager, atau di Secret Service (misalnya GNOME Keyring) pada Linux.
Arsip yang disalin ke komputer lain tidak bisa dibuka tanpa kunci itu.

Lampiran, foto profil, stiker, dan pengaturan adalah berkas biasa yang tidak
dienkripsi Sapa. Gunakan enkripsi disk seperti BitLocker atau LUKS untuk melindunginya.

## Log

Log mencatat peringatan dan kesalahan, tanpa isi pesan, nomor telepon, atau kunci.
Buka lewat **Pengaturan > File** dan sertakan bagian akhirnya saat melaporkan masalah.
