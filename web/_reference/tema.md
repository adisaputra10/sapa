---
title: Membuat tema
description: Tulis berkas JSON kecil untuk mewarnai Sapa sesuai selera.
nav_order: 2
redirect_from:
  - /themes/
---

## Folder tema

Tema adalah berkas JSON kecil di `%APPDATA%\paolino\sapa\config\themes\` di Windows,
atau `~/.config/sapa/themes/` di Linux. Cara
tercepat ke sana: **Pengaturan > Tampilan > Buka folder tema**. Berkas `gruvbox.json`
muncul di pilihan tema sebagai **Gruvbox**.

## Tema pertama

Simpan ini sebagai `gruvbox.json`:

```json
{
  "base": "dark",
  "colors": {
    "window": "#282828",
    "panel": "#1d2021",
    "surface": "#32302f",
    "text": "#ebdbb2",
    "accent": "#b8bb26"
  }
}
```

`base` berisi `dark` atau `light`. Warna yang tidak Anda tulis diambil dari sana.
Formatnya `#RRGGBB`, atau `#RRGGBBAA` untuk warna transparan.

## Daftar warna

| Nama | Yang diwarnai |
| --- | --- |
| `window` | Latar jendela |
| `panel` | Daftar chat dan Pengaturan |
| `surface` | Kolom isian, kartu, dan menu |
| `surface_hover` | Permukaan di bawah penunjuk |
| `surface_active` | Chat yang dipilih |
| `outline` | Garis tepi dan pemisah |
| `text` | Teks utama |
| `secondary` | Teks sekunder, seperti pratinjau dan jam |
| `dim` | Petunjuk dan teks pengganti |
| `accent` | Tombol, pilihan, dan sorotan |
| `accent_hover` | Tombol aksen di bawah penunjuk |
| `on_accent` | Teks dan ikon di atas warna aksen |
| `danger` | Tindakan berbahaya dan kesalahan |
| `warning` | Peringatan |
| `overlay` | Dialog dan kartu melayang |
| `shadow` | Bayangan |
| `chat` | Latar percakapan |
| `bubble_in` | Pesan dari orang lain |
| `bubble_out` | Pesan Anda |
| `link` | Tautan di dalam pesan |
| `read` | Centang pesan yang sudah dibaca |
| `focus` | Garis tepi bagian yang sedang aktif |

## Mencobanya

Setelah menyimpan berkas, jalankan `sapa reload-themes` untuk memuat ulang daftar tema
tanpa membuka ulang aplikasi. Berkas yang salah akan dilewati, dan alasannya dicatat di
log.
