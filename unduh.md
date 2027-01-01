# Unduh dan pasang



Versi saat ini: **0.23.0**, untuk Windows 64-bit (prosesor Intel atau AMD).

## Unduhan

| Berkas | Ukuran | Cocok untuk |
| --- | --- | --- |
| [**Installer .exe**](/sapa/files/sapa-v0.23.0-x86_64-pc-windows-msvc-setup.exe) | 30 MB | Kebanyakan orang |
| [Installer .msi](/sapa/files/sapa-v0.23.0-x86_64-pc-windows-msvc.msi) | 33 MB | Pemasangan lewat kebijakan kantor |
| [Portable .zip](/sapa/files/sapa-v0.23.0-x86_64-pc-windows-msvc-portable.zip) | 38 MB | Dipakai tanpa dipasang |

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
5. [Tautkan dengan HP Anda](/sapa/mulai/).

Installer `.msi` dipasang dengan cara yang sama. Pemasangannya bisa selesai tanpa
menampilkan pesan apa pun; cari **Sapa** di menu Start.

## Cara memakai versi portable

1. Unduh **Portable .zip**, klik kanan berkasnya, lalu pilih **Extract All**.
2. Buka folder hasilnya dan jalankan `sapa.exe`.

Biarkan `sapa-portable.txt` tetap di sebelah `sapa.exe`. Chat dan pengaturan
tetap disimpan di profil Windows Anda, bukan di folder ini. Lihat
[lokasi berkas](/sapa/pengaturan/#lokasi-berkas).

## Memeriksa berkas

Untuk memastikan unduhan tidak rusak atau diubah, buka PowerShell di folder
unduhan dan jalankan:

```powershell
Get-FileHash .\sapa-v0.23.0-x86_64-pc-windows-msvc-setup.exe
```

Cocokkan hasilnya dengan SHA-256 berikut:

| Berkas | SHA-256 |
| --- | --- |
| Installer .exe | `4307115dcdf476047658cda05cc2f130a62cab39069e988c6295419b4013c480` |
| Installer .msi | `fafe70bc0815532af0b2b283ce1d3096e58012c62b47aaf74dbef47c745f725c` |
| Portable .zip | `fe69abe160cf9db55e5594480a5beacf2703102d0d31bc7329faf5af2bca9005` |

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
[menghapus semua data](/sapa/privasi/#menghapus-semua-data).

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
