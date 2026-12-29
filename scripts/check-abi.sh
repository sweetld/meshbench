#!/usr/bin/env bash
# Linux x86-64 baseline for the Pop!_OS 22.04 builds.
set -euo pipefail
export LC_ALL=C
symbols=$(readelf -W --version-info "$1")
for limit in GLIBC_2.35 GLIBCXX_3.4.29 CXXABI_1.3.13; do
    family=${limit%_*}
    latest=$(grep -oE "\\b${family}_[0-9.]+" <<<"$symbols" | sort -Vu | tail -1)
    if ! dpkg --compare-versions "${latest#*_}" le "${limit#*_}"; then
        echo "$1 requires $latest, above the release limit $limit" >&2
        exit 1
    fi
    echo "Checked $latest (limit $limit)"
done
