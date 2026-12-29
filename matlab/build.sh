#!/bin/sh
# Build the MEX gateway: sh matlab/build.sh [output folder] [folder of libricemath_edl_capi.so]
# Build the C library first: cargo build -p ricemath-edl-capi
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-$here/build}"
lib="${2:-$here/../target/debug}"
if ! command -v mkoctfile >/dev/null 2>&1; then
    echo "build.sh: mkoctfile is missing" >&2
    exit 1
fi
mkdir -p "$out"
out="$(cd "$out" && pwd)"
lib="$(cd "$lib" && pwd)"
cd "$out"
mkoctfile --mex -Wl,-rpath,"$lib" -L"$lib" -o "$out/ricemath_edl_mex" \
    "$here/src/ricemath_edl_mex.c" "$here/generated/table.c" -lricemath_edl_capi
