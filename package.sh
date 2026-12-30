#!/bin/bash
set -eu
cd "$(dirname "$0")"
bash scripts/check-abi.sh target/release/meshbench-rs
out="$PWD/dist"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
dir="$stage/deb"
app="$stage/MeshBench.AppDir"
mkdir -p "$dir"/{DEBIAN,usr/{bin,share/{applications,icons/hicolor/scalable/apps,doc/meshbench-rs}}} "$out" "$app"
cp packaging/control "$dir/DEBIAN/"
install -m755 target/release/meshbench-rs "$dir/usr/bin/"
cp packaging/meshbench-rs.desktop "$dir/usr/share/applications/"
cp packaging/meshbench-rs.svg "$dir/usr/share/icons/hicolor/scalable/apps/"
cp README.md MANUAL.md RELEASE.md LICENSE NOTICES.txt "$dir/usr/share/doc/meshbench-rs/"
dpkg-deb --root-owner-group -Zxz -z4 --build "$dir" "$out/meshbench-rs_1.7.0_amd64.deb"
cp -r "$dir/usr" "$app"
cp packaging/meshbench-rs.{desktop,svg} "$app/"
install -m755 packaging/AppRun "$app/AppRun"
if [ -n "${APPIMAGETOOL:-}" ]; then
  ARCH=x86_64 "$APPIMAGETOOL" --appimage-extract-and-run --runtime-file "$RUNTIME" "$app" "$out/MeshBench-1.7.0-x86_64.AppImage"
fi
