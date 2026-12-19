#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
name=snappergui-2.0.0-beta.1
dest="$(realpath -m "${1:-../obs-output}")"
mkdir -p "$dest"
if [[ ! -f Cargo.lock ]]; then cargo generate-lockfile; fi
work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT
cargo vendor --locked "$work/vendor" > "$work/vendor-config.toml"
tar -C "$work" -czf "$work/vendor.tar.gz" vendor
mkdir "$work/$name"
# Explicit manifest ensures only upstream project sources are archived.
files=(Cargo.toml Cargo.lock build.rs LICENSE README.md
       build-local.sh install-local.sh prepare-obs.sh
       snappergui.spec snappergui.desktop snappergui.metainfo.xml snappergui.svg
       assets packaging src ui)
cp -a -- "${files[@]}" "$work/$name/"
tar -C "$work" -czf "$work/$name.tar.gz" "$name"
# Publish the finished archives only after both have been generated.
cp -- "$work/$name.tar.gz" "$work/vendor.tar.gz" snappergui.spec "$dest/"
printf 'OBS sources prepared in %s\n' "$dest"
printf '  %s.tar.gz\n  vendor.tar.gz\n  snappergui.spec\n' "$name"
