#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release --locked
install -Dm755 target/release/isik-plasma "$HOME/.local/bin/isik-plasma"
install -Dm644 isik-plasma.desktop "$HOME/.local/share/applications/isik-plasma.desktop"
install -Dm644 isik-plasma.svg "$HOME/.local/share/icons/hicolor/scalable/apps/isik-plasma.svg"
printf 'Installed Isik Plasma. Ensure ~/.local/bin is on your PATH.\n'
