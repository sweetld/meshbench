#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../dist"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
dpkg-deb -x ./*.deb "$work/deb"
cmp "$work/deb/usr/bin/meshbench-rs" ../target/release/meshbench-rs
"$work/deb/usr/bin/meshbench-rs" --render "$work/deb.png" Edit
./*.AppImage --appimage-extract-and-run --render preview.png Edit
cmp preview.png "$work/deb.png"
sha256sum *.deb *.AppImage >SHA256SUMS.txt
