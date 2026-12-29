#!/bin/sh
# Builds excel-xll/ for 64-bit Windows with the mingw cross compiler. Run from any directory.
# Usage: excel-xll/build.sh <output.xll>   (the Windows static library must be built first:
#   cargo build -p ricemath-edl-capi --target x86_64-pc-windows-gnu)
set -eu
cd "$(dirname "$0")/.."
out="${1:-target/excel-xll/ricemath_edl.xll}"
mkdir -p "$(dirname "$out")"
x86_64-w64-mingw32-gcc -std=c99 -O2 -Wall -Wextra -Werror -shared -static-libgcc -Iexcel-xll/src \
    excel-xll/src/udf.c excel-xll/generated/udf_generated.c \
    target/x86_64-pc-windows-gnu/debug/libricemath_edl_capi.a \
    -lws2_32 -luserenv -lbcrypt -lntdll -ladvapi32 -lkernel32 -lsynchronization -o "$out"
