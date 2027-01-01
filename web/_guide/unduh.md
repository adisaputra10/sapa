---
title: Unduh dan pasang
description: Unduh Sapa untuk Windows, lengkap dengan cara memasang, memperbarui, dan menghapusnya.
nav_order: 1
redirect_from:
  - /download/
seo:
  title: Unduh Sapa untuk Windows
---

{% assign u = site.data.unduhan %}

Versi saat ini: **{{ u.versi }}**, untuk Windows 64-bit (prosesor Intel atau AMD).

## Unduhan

| Berkas | Ukuran | Cocok untuk |
| --- | --- | --- |
| [**Installer .exe**]({{ u.setup.file | prepend: '/files/' | relative_url }}) | {{ u.setup.ukuran }} | Kebanyakan orang |
| [Installer .msi]({{ u.msi.file | prepend: '/files/' | relative_url }}) | {{ u.msi.ukuran }} | Pemasangan lewat kebijakan kantor |
| [Portable .zip]({{ u.portable.file | prepend: '/files/' | relative_url }}) | {{ u.portable.ukuran }} | Dipakai tanpa dipasang |

Pilih satu saja. Jangan memasang `.exe` dan `.msi` sekaligus.

Versi Linux dan macOS belum tersedia untuk diunduh. Pengguna Linux dan macOS
bisa [membangun dari kode sumber](#membangun-dari-kode-sumber).

## Cara memasang dengan installer

1. Unduh **Installer .exe** di atas, lalu klik dua kali berkasnya.
2. Jika muncul **Windows protected your PC**, klik **More info**, lalu **Run
   anyway**. Peringatan ini muncul karena installer Sapa belum ditandatangani
   secara digital. [Periksa berkasnya](#memeriksa-berkas) dulu kalau ragu.
3. Ikuti petunjuknya sampai selesai. Tidak perlu hak administrator, karena Sapa
   dipasang hanya untuk pengguna Windows Anda.
4. Buka **Sapa** dari menu Start.
5. [Tautkan dengan HP Anda]({{ '/mulai/' | relative_url }}).

Installer `.msi` dipasang dengan cara yang sama. Pemasangannya bisa selesai tanpa
menampilkan pesan apa pun; cari **Sapa** di menu Start.

## Cara memakai versi portable

1. Unduh **Portable .zip**, klik kanan berkasnya, lalu pilih **Extract All**.
2. Buka folder hasilnya dan jalankan `sapa.exe`.

Biarkan `sapa-portable.txt` tetap di sebelah `sapa.exe`. Chat dan pengaturan
tetap disimpan di profil Windows Anda, bukan di folder ini. Lihat
[lokasi berkas]({{ '/pengaturan/#lokasi-berkas' | relative_url }}).

## Memeriksa berkas

Untuk memastikan unduhan tidak rusak atau diubah, buka PowerShell di folder
unduhan dan jalankan:

```powershell
Get-FileHash .\{{ u.setup.file }}
```

Cocokkan hasilnya dengan SHA-256 berikut:

| Berkas | SHA-256 |
| --- | --- |
| Installer .exe | `{{ u.setup.sha256 }}` |
| Installer .msi | `{{ u.msi.sha256 }}` |
| Portable .zip | `{{ u.portable.sha256 }}` |

## Memperbarui

Sapa belum memeriksa versi baru secara otomatis. Saat ada versi baru di halaman
ini, unduh dan pasang dengan jenis installer yang sama. Chat dan tautan ke HP
Anda tetap ada.

## Menghapus Sapa

1. Kalau chat di komputer ini juga ingin dihapus, buka **Pengaturan > Akun** di
   Sapa dan pilih **Putuskan tautan komputer ini** lebih dulu.
2. Buka **Settings > Apps > Installed apps** di Windows, cari **Sapa**, lalu
   pilih **Uninstall**.

Langkah lengkapnya ada di
[menghapus semua data]({{ '/privasi/#menghapus-semua-data' | relative_url }}).

## Kalau Sapa tidak terbuka

Sapa membutuhkan driver grafis dengan OpenGL 2.1 atau lebih baru. Microsoft Basic
Display Adapter, sebagian mesin virtual, dan sebagian sesi remote desktop tidak
menyediakannya. Pasang driver dari pembuat kartu grafis Anda.

## Membangun dari kode sumber

Anda butuh [Rust](https://rustup.rs), compiler C/C++, CMake, dan Perl:

```sh
git clone https://github.com/adisaputra10/sapa
cd sapa
cargo install --path .
sapa
```

Di Debian 13 atau Ubuntu 24.04 ke atas, pasang pustakanya dulu:

```sh
sudo apt install build-essential cmake perl clang libclang-dev libasound2-dev libpipewire-0.3-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev
```
