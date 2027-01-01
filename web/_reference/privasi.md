---
title: Privasi
description: Apa yang disimpan Sapa, server mana yang dihubungi, dan cara menghapus semuanya.
nav_order: 1
redirect_from:
  - /privacy/
  - /how-it-links/
---

Sapa tidak punya telemetri, analitik, laporan kerusakan otomatis, iklan, maupun server
sendiri. Pembuatnya tidak menerima data tentang Anda atau chat Anda.

## Yang disimpan

Semuanya ada di komputer Anda:

- **Pesan, chat, dan kontak WhatsApp** ada di dalam basis data terenkripsi.
- **Kunci sesi, lampiran, foto profil, stiker, dan pengaturan** adalah berkas biasa.
- **Log** tidak pernah berisi isi pesan, nomor telepon, atau kunci.

[Lokasi berkas]({{ '/pengaturan/#lokasi-berkas' | relative_url }}) mencantumkan foldernya.

## Yang dihubungi

- **WhatsApp**, selama Sapa berjalan. Chat dan panggilan terenkripsi ujung ke ujung;
  saluran tidak.
- **Telegram**, hanya kalau Anda membuka halaman Telegram di Sapa.
- **Situs yang tautannya Anda tulis**, untuk membuat pratinjau. Tautan yang Anda
  terima tidak dihubungi sampai Anda membukanya.
- **GIPHY**, hanya saat Anda membuka tab GIF.
- **Server stiker Signal**, hanya saat Anda mengimpor paket stiker Signal.

Masing-masing bisa melihat alamat IP Anda, atau alamat proxy jika Anda memakainya.

Situs web ini dihosting di GitHub Pages dan tidak memasang analitik.

## Menghapus semua data

1. Di **Pengaturan > Akun**, pilih **Putuskan tautan komputer ini**. Pesan, kontak,
   kunci, dan lampiran di komputer ini dihapus. HP Anda tidak terpengaruh.
2. Kalau Anda memakai Telegram di Sapa, keluar juga dari halaman Telegram.
3. Keluar dari Sapa dan hapus pemasangannya.
4. Hapus folder `%APPDATA%\paolino\sapa` dan `%LOCALAPPDATA%\paolino\sapa`. Di Linux,
   hapus `~/.config/sapa`, `~/.local/state/sapa`, dan `~/.cache/sapa`.
5. Di Windows Credential Manager atau keyring Linux Anda, hapus entri bernama `rocks.sapa.Sapa`.

Berkas yang Anda simpan sendiri dan chat yang Anda ekspor tetap ada sampai Anda
menghapusnya.
