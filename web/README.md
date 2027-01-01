# Situs web Sapa (bahasa Indonesia)

Isi situs https://adisaputra10.github.io/sapa/. Folder ini ditumpuk di atas
`docs/` (gambar, gaya, dan tema), lalu halaman di sini menggantikan halaman
bahasa Inggris di `docs/`.

Situs dibangun di komputer sendiri dengan Docker, bukan GitHub Actions:

```sh
bash web/build.sh <folder-hasil>
```

Paket Linux dibuat dari binary hasil build dengan
`packaging/linux-packages.sh`, di Debian atau di container dari `Dockerfile`.

Isi folder hasil lalu di-commit ke branch `gh-pages`. File installer ada di
folder `files/` pada branch itu. Setiap ada versi baru, perbarui juga
`web/_data/unduhan.yml`.
