---
title: Unduh dan pasang
description: Unduh Sapa untuk Windows dan Linux, lengkap dengan cara memasang, memperbarui, dan menghapusnya.
nav_order: 1
redirect_from:
  - /download/
seo:
  title: Unduh Sapa untuk Windows dan Linux
---

{% assign u = site.data.unduhan %}

Versi saat ini: **{{ u.versi }}**, untuk Windows dan Linux 64-bit (prosesor Intel atau AMD).

## Windows

| Berkas | Ukuran | Cocok untuk |
| --- | --- | --- |
| [**Installer .exe**]({{ u.setup.file | prepend: '/files/' | relative_url }}) | {{ u.setup.ukuran }} | Kebanyakan orang |
| [Installer .msi]({{ u.msi.file | prepend: '/files/' | relative_url }}) | {{ u.msi.ukuran }} | Pemasangan lewat kebijakan kantor |
| [Portable .zip]({{ u.portable.file | prepend: '/files/' | relative_url }}) | {{ u.portable.ukuran }} | Dipakai tanpa dipasang |

Pilih satu saja. Jangan memasang `.exe` dan `.msi` sekaligus.

### Cara memasang dengan installer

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

### Cara memakai versi portable

1. Unduh **Portable .zip**, klik kanan berkasnya, lalu pilih **Extract All**.
2. Buka folder hasilnya dan jalankan `sapa.exe`.

Biarkan `sapa-portable.txt` tetap di sebelah `sapa.exe`. Chat dan pengaturan
tetap disimpan di profil Windows Anda, bukan di folder ini. Lihat
[lokasi berkas]({{ '/pengaturan/#lokasi-berkas' | relative_url }}).

## Linux

| Berkas | Ukuran | Cocok untuk |
| --- | --- | --- |
| [**Paket .deb**]({{ u.deb.file | prepend: '/files/' | relative_url }}) | {{ u.deb.ukuran }} | Debian 12 ke atas, Ubuntu 24.04 ke atas, dan turunannya |
| [Arsip .tar.gz]({{ u.tar.file | prepend: '/files/' | relative_url }}) | {{ u.tar.ukuran }} | Distro lain, seperti Fedora dan Arch |

Ubuntu 22.04 tidak didukung, karena PipeWire-nya terlalu lama.

### Cara memasang paket .deb

Buka terminal di folder unduhan dan jalankan:

```sh
sudo apt install ./{{ u.deb.file }}
```

Setelah itu buka **Sapa** dari menu aplikasi, lalu
[tautkan dengan HP Anda]({{ '/mulai/' | relative_url }}).

### Cara memasang arsip .tar.gz

Cara ini tidak membutuhkan `sudo`. Sapa dipasang di `~/.local` untuk pengguna Anda
saja:

```sh
tar xzf {{ u.tar.file }}
cd {{ u.tar.file | remove: '.tar.gz' }}
./packaging/install-user.sh ./sapa
```

Sapa membutuhkan glibc 2.35 atau lebih baru, PipeWire 0.3.53 atau lebih baru, dan ALSA.

### Kalau Sapa meminta keyring dibuka

Sapa menyimpan kunci arsip di Secret Service, yang disediakan GNOME Keyring atau
KeePassXC. Kalau desktop Anda belum memilikinya, pasang GNOME Keyring, keluar dan
masuk lagi ke desktop, lalu buka Sapa kembali:

```sh
sudo apt install gnome-keyring
```

## macOS

Berkas untuk macOS belum tersedia. Pengguna Mac bisa
[membangun dari kode sumber](#membangun-dari-kode-sumber).

## Memeriksa berkas

Untuk memastikan unduhan tidak rusak atau diubah, buka PowerShell di folder
unduhan dan jalankan:

```powershell
Get-FileHash .\{{ u.setup.file }}
```

Di Linux:

```sh
sha256sum sapa*
```

Cocokkan hasilnya dengan SHA-256 berikut:

| Berkas | SHA-256 |
| --- | --- |
| Installer .exe | `{{ u.setup.sha256 }}` |
| Installer .msi | `{{ u.msi.sha256 }}` |
| Portable .zip | `{{ u.portable.sha256 }}` |
| Paket .deb | `{{ u.deb.sha256 }}` |
| Arsip .tar.gz | `{{ u.tar.sha256 }}` |

## Memperbarui

Sapa belum memeriksa versi baru secara otomatis. Saat ada versi baru di halaman
ini, unduh dan pasang dengan jenis berkas yang sama. Chat dan tautan ke HP
Anda tetap ada.

## Menghapus Sapa

1. Kalau chat di komputer ini juga ingin dihapus, buka **Pengaturan > Akun** di
   Sapa dan pilih **Putuskan tautan komputer ini** lebih dulu.
2. Di Windows, buka **Settings > Apps > Installed apps**, cari **Sapa**, lalu
   pilih **Uninstall**. Di Debian atau Ubuntu, jalankan `sudo apt remove sapa`. Kalau
   dipasang dari arsip `.tar.gz`, hapus `~/.local/bin/sapa`,
   `~/.local/share/applications/sapa.desktop`, dan
   `~/.local/share/icons/hicolor/scalable/apps/sapa.svg`.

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
