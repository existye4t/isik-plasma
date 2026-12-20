#!/usr/bin/env bash
set -euo pipefail
version=${1:-0.3.0}
root=$(cd "$(dirname "$0")/../.." && pwd)
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
install -Dm755 "$root/build-artifacts/isik-plasma" "$stage/usr/bin/isik-plasma"
install -Dm644 "$root/isik-plasma.desktop" "$stage/usr/share/applications/isik-plasma.desktop"
install -Dm644 "$root/isik-plasma.svg" "$stage/usr/share/icons/hicolor/scalable/apps/isik-plasma.svg"
install -Dm644 "$root/LICENSE" "$stage/usr/share/doc/isik-plasma/copyright"
mkdir -p "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<CONTROL
Package: isik-plasma
Version: $version
Architecture: amd64
Maintainer: existye4t <240194776+existye4t@users.noreply.github.com>
Depends: libc6 (>= 2.39), libgcc-s1, libgl1, libx11-6, libxkbcommon0, libwayland-client0, powerdevil
Section: utils
Priority: optional
Description: Brightness controller for KDE Plasma
 A Rust desktop application for display brightness and presets.
CONTROL
dpkg-deb --build --root-owner-group "$stage" "$root/isik-plasma_${version}_amd64.deb"
