# Build generated Perl files before making and replaying the CPAN archive.
set -eu
python3 -I tools/gen_perl.py --check
CPAN_ROOT=$PWD
CPAN_TMP=$(mktemp -d)
export MATH_RICEMATH_EDL_LIB="$CPAN_ROOT/target/debug/libricemath_edl_capi.so"
test -f "$MATH_RICEMATH_EDL_LIB"
cp -R perl "$CPAN_TMP/source"
(
    cd "$CPAN_TMP/source"
    perl Makefile.PL
    make distcheck
    make dist
)
mkdir -p "$CPAN_TMP/unpacked"
tar -xzf "$CPAN_TMP"/source/Math-RiceMath-Edl-*.tar.gz -C "$CPAN_TMP/unpacked"
(
    cd "$CPAN_TMP"/unpacked/Math-RiceMath-Edl-*
    perl Makefile.PL
    make test
)
printf 'CPAN ARCHIVE GREEN\n'
