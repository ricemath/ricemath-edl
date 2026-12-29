#!/usr/bin/env bash
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
trap 'exit 1' ERR
php -r 'if (PHP_VERSION_ID < 80200) { fwrite(STDERR, "PHP 8.2 or later is required\n"); exit(1); } if (!extension_loaded("ffi")) { fwrite(STDERR, "PHP FFI extension is required\n"); exit(1); }'
python3 -I tools/gen_php.py --check
ruff check --no-cache --config tools/lint/ruff.toml tools/gen_php.py
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-edl-capi
mkdir -p target/php
# Java ReplayTest reads tests/data/*.tsv in place; no earlier gate output is used.
export RICEMATH_EDL_LIB="$PWD/target/release/libricemath_edl_capi.so"
for file in php/src/*.php php/tests/*.php; do
    php -l "$file"
done
for test in coverage replay errors structured loader page; do
    php -d ffi.enable=1 "php/tests/$test.php"
done
echo "PHP GATE GREEN"
