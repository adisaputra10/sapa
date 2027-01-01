#!/usr/bin/env bash
# Builds the Indonesian site into the folder given, with Docker.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd)
if command -v cygpath >/dev/null; then
  root=$(cygpath -w "$root")
  out=$(cygpath -w "$out")
fi
# sapa-gems keeps the downloaded gems between builds.
MSYS_NO_PATHCONV=1 docker run --rm -i -v sapa-gems:/usr/local/bundle \
  -v "$root:/src:ro" -v "$out:/out" ruby:4.0 bash -s <<'BUILD'
set -euo pipefail
cp -r /src/docs /tmp/site
cd /tmp/site
rm -rf _guide _reference interactive-message-actions.md install
cp -r /src/web/. .
rm -f README.md build.sh
ruby -ryaml -e '
  merge = ->(a, b) { a.merge(b) { |_, x, y| x.is_a?(Hash) && y.is_a?(Hash) ? merge.(x, y) : y } }
  base = YAML.load_file("_config.yml"); extra = YAML.load_file("_config.id.yml")
  File.write("_config.yml", merge.(base, extra).to_yaml)'
rm _config.id.yml
bundle install --quiet
JEKYLL_ENV=production bundle exec jekyll-vitepress build --baseurl /sapa --destination /out
touch /out/.nojekyll
# The theme has no setting for these texts.
find /out -name '*.html' -print0 | xargs -0 sed -i \
  -e 's/Copy page as Markdown for LLMs/Salin halaman sebagai Markdown/g' \
  -e 's/Copy page as Markdown/Salin halaman sebagai Markdown/g' \
  -e 's/>Copy page</>Salin halaman</g' \
  -e 's/>View as Markdown</>Lihat sebagai Markdown</g' \
  -e 's/>View this page as plain text</>Buka halaman ini sebagai teks biasa</g' \
  -e 's/"More options"/"Pilihan lain"/g' \
  -e 's/>Search documentation</>Cari di panduan</g' \
  -e 's/"Search docs"/"Cari di panduan"/g' \
  -e 's/"Search results"/"Hasil pencarian"/g' \
  -e 's/aria-label="Search"/aria-label="Cari"/g' \
  -e 's/>Search</>Cari</g' \
  -e 's/>Main Navigation</>Navigasi utama</g' \
  -e 's/>Sidebar Navigation</>Navigasi samping</g' \
  -e 's/"mobile navigation"/"navigasi seluler"/g' \
  -e 's/"extra navigation"/"navigasi tambahan"/g' \
  -e 's/"toggle section"/"buka atau tutup bagian"/g' \
  -e 's/>Pager</>Halaman lain</g'
find /out/assets -name 'vitepress-theme*.js' -print0 | xargs -0 sed -i \
  -e "s/'Copied' : 'Copy page'/'Tersalin' : 'Salin halaman'/" \
  -e "s/textContent = 'Copied'/textContent = 'Tersalin'/" \
  -e "s/textContent = 'Copy'/textContent = 'Salin'/" \
  -e 's/Appearance: Dark (forced). Click to force light./Tampilan: gelap. Klik untuk terang./' \
  -e 's/Appearance: Light (forced). Click to follow system./Tampilan: terang. Klik untuk mengikuti sistem./' \
  -e 's/Appearance: Auto (system [a-z]*). Click to force dark./Tampilan: mengikuti sistem. Klik untuk gelap./'
BUILD
