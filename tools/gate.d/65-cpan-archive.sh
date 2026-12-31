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
python3 - "$CPAN_TMP"/unpacked/Math-RiceMath-Edl-*/META.json <<'PY'
import json
import sys
import tomllib
from pathlib import Path

meta = json.loads(Path(sys.argv[1]).read_text())
version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
# MakeMaker normalizes dotted Perl versions with a leading v in META.json.
assert meta["version"].removeprefix("v") == version
assert set(meta["license"]) == {"mit", "apache_2_0"}
assert meta["author"] == ["Kevin J. Rice <info@ricemath.com>"]
assert meta["meta-spec"]["version"] == 2
requires = meta["prereqs"]["runtime"]["requires"]
assert "FFI::Platypus" in requires and "FFI::CheckLib" in requires
assert "Alien::RiceMath" not in requires
PY
(
    cd "$CPAN_TMP"/unpacked/Math-RiceMath-Edl-*
    perl Makefile.PL
    make test
)
printf 'CPAN ARCHIVE GREEN\n'
