#!/bin/sh
# Compiles one COBOL program with the C library and runs it. Run from the repository root.
# usage: sh cobol/build.sh <program.cob> <out-dir> [no-run]
# The library is the static archive of the crate ricemath-edl-capi (the gate builds it first).
set -eu
src="$1"
dir="$2"
if ! command -v cobc >/dev/null 2>&1; then
    echo "cobol: cobc (GnuCOBOL) is missing" >&2
    exit 1
fi
mkdir -p "$dir"
exe="$dir/$(basename "$src" .cob)"
cobc -x -free -fstatic-call -Wall -I cobol/copy -I cobol/generated -o "$exe" "$src" \
    target/debug/libricemath_edl_capi.a -lm -ldl -lpthread
if [ "${3:-run}" = run ]; then
    "$exe"
fi
