#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
if [[ $EUID -eq 0 ]]; then
    echo "Run this script as your regular user; sudo is requested only for installation." >&2
    exit 1
fi
cargo build --release
cargo test --lib
sudo install -o root -g root -Dm0755 target/release/snappergui /usr/local/bin/snappergui
sudo install -o root -g root -Dm0755 target/release/snappergui-helper /usr/libexec/snappergui-helper
sudo install -o root -g root -Dm0644 packaging/no.bjarte.snappergui.policy /usr/share/polkit-1/actions/no.bjarte.snappergui.policy
sudo install -o root -g root -Dm0644 snappergui.desktop /usr/local/share/applications/snappergui.desktop
sudo install -o root -g root -Dm0644 snappergui.metainfo.xml /usr/local/share/metainfo/snappergui.metainfo.xml
sudo install -o root -g root -Dm0644 snappergui.svg /usr/local/share/icons/hicolor/scalable/apps/snappergui.svg
