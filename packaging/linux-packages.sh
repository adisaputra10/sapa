#!/usr/bin/env bash
# Packs a built Linux binary as a .deb and a .tar.gz, on Debian or Ubuntu.
#
# Usage: packaging/linux-packages.sh BINARY OUTPUT_FOLDER
set -euo pipefail
repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
binary=$(realpath "$1")
out=$(realpath "$2")
cd "$repo"
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
name=sapa-v$version-x86_64-unknown-linux-gnu
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
glibc=$(objdump -T "$binary" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -n 1 | cut -d_ -f2)

tree=$work/$name
install -Dm755 "$binary" "$tree/sapa"
install -m644 README.md LICENSE THIRD-PARTY-NOTICES.md packaging/sapa-portable.txt "$tree/"
install -Dm755 packaging/install-user.sh "$tree/packaging/install-user.sh"
install -Dm644 packaging/applications/sapa.desktop "$tree/packaging/applications/sapa.desktop"
install -Dm644 packaging/icons/sapa.svg "$tree/packaging/icons/sapa.svg"
tar -C "$work" --owner=0 --group=0 -czf "$out/$name.tar.gz" "$name"

deb=$work/deb
install -Dm755 "$binary" "$deb/usr/bin/sapa"
install -Dm644 packaging/applications/sapa.desktop "$deb/usr/share/applications/sapa.desktop"
install -Dm644 packaging/icons/sapa.svg "$deb/usr/share/icons/hicolor/scalable/apps/sapa.svg"
install -Dm644 LICENSE "$deb/usr/share/doc/sapa/copyright"
install -Dm644 THIRD-PARTY-NOTICES.md "$deb/usr/share/doc/sapa/THIRD-PARTY-NOTICES.md"
mkdir "$deb/DEBIAN"
# Sapa needs PipeWire 0.3.53, newer than Ubuntu 22.04's.
cat > "$deb/DEBIAN/control" <<CONTROL
Package: sapa
Version: $version
Architecture: amd64
Maintainer: adisaputra10 <adisaputra10@users.noreply.github.com>
Installed-Size: $(du -sk "$deb/usr" | cut -f1)
Section: net
Priority: optional
Homepage: https://adisaputra10.github.io/sapa/
Depends: libc6 (>= $glibc), libgcc-s1, libstdc++6, libgl1, libegl1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libwayland-cursor0, libwayland-egl1, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libasound2t64 | libasound2, libpipewire-0.3-0t64 (>= 0.3.53) | libpipewire-0.3-0 (>= 0.3.53)
Description: Fast native WhatsApp client
 Sapa is an unofficial desktop WhatsApp client with no browser engine.
CONTROL
dpkg-deb --root-owner-group --build "$deb" "$out/sapa_${version}_amd64.deb"
