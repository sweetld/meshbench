#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../dist"
version=$(sed -n 's/^version="\([^"]*\)"/\1/p' ../Cargo.toml)
deb="meshbench-rs_${version}_amd64.deb"
app="MeshBench-$version-x86_64.AppImage"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
dpkg-deb -x "$deb" "$work/deb"
cmp "$work/deb/usr/bin/meshbench-rs" ../target/release/meshbench-rs
"$work/deb/usr/bin/meshbench-rs" --render "$work/deb.png" Edit
"./$app" --appimage-extract-and-run --self-test
"./$app" --appimage-extract-and-run --render preview.png Edit
cmp preview.png "$work/deb.png"
sha256sum "$deb" "$app" >SHA256SUMS.txt
if [[ -n ${MESHBENCH_SIGNING_KEY:-} ]]; then
    gpg --local-user "$MESHBENCH_SIGNING_KEY" --armor --detach-sign --output "$work/SHA256SUMS.txt.asc" SHA256SUMS.txt
    gpg --verify "$work/SHA256SUMS.txt.asc" SHA256SUMS.txt
    mv "$work/SHA256SUMS.txt.asc" .
else
    rm -f SHA256SUMS.txt.asc
fi
