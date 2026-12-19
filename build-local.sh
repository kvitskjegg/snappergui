#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
cargo build --release
cargo test --lib
printf '\nBuild complete. Preview without system access:\n  ./target/release/snappergui --demo\n'
