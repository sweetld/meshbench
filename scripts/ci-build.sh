#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# Verify each input before executing it. Continuous upstream builds may need
# a reviewed digest update when the upstream binary changes.
fetch() {
    curl --fail --location --retry 3 --output "$work/$1" "$2"
    echo "$3  $work/$1" | sha256sum --check
}
fetch manifold.tgz https://codeload.github.com/elalish/manifold/tar.gz/refs/tags/v4.0.0 9de660d74004d2fd0ee13f5c05638069130e3ca9afc4ef75d2089283788ab13e
tar -xzf "$work/manifold.tgz" -C "$work"
source_dir="$work/manifold-4.0.0"
cmake -S "$source_dir" -B "$work/build" -G Ninja -DMANIFOLD_CBIND=ON -DMANIFOLD_TEST=OFF -DMANIFOLD_PAR=OFF -DBUILD_SHARED_LIBS=OFF -DCMAKE_BUILD_TYPE=Release
cmake --build "$work/build" -j 2
export MANIFOLD3D_LIB_DIR="$work/lib" MANIFOLD3D_LIB_KIND=static
mkdir "$MANIFOLD3D_LIB_DIR"
find "$work/build" -name 'libmanifold*.a' -exec cp {} "$MANIFOLD3D_LIB_DIR/" \;
export MESHBENCH_STL_FIXTURES="$source_dir/extras/ember_tests/testfiles/raw_meshes"
cargo fmt -- --check
cargo test --release --locked -- --include-ignored --nocapture
cargo build --release --locked
fetch appimagetool https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage e8c1169c4af66c3184d7ee110713d4be04befe671fa358e2c1591ee840553b03
fetch runtime https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64 617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46
chmod +x "$work/appimagetool"
export APPIMAGETOOL="$work/appimagetool" RUNTIME="$work/runtime"
./package.sh
./scripts/check-packages.sh
