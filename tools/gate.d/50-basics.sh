# Basics: files, versions, links, workflows (tools/check_basics.py), parts list, pkg-config, crate package.
step "basics: small rules of the repository"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "parts list and pkg-config file of the C library"
TMP_BASICS=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-edl-capi "$TMP_BASICS/capi.cdx.json"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$TMP_BASICS/capi.cdx.json"
mkdir -p "$TMP_BASICS/pkg/include" "$TMP_BASICS/pkg/lib"
cp capi/include/ricemath_edl.h "$TMP_BASICS/pkg/include/"
cp target/debug/libricemath_edl_capi.so "$TMP_BASICS/pkg/lib/"
python3 -I tools/c_pkg_config.py "$TMP_BASICS/pkg" ricemath_edl_capi
PKG_CONFIG_PATH="$TMP_BASICS/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_edl_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror $(PKG_CONFIG_PATH="$TMP_BASICS/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_edl_capi) \
    capi/examples/batch.c -o "$TMP_BASICS/batch"
LD_LIBRARY_PATH="$TMP_BASICS/pkg/lib" "$TMP_BASICS/batch" > "$TMP_BASICS/batch.out"
diff capi/examples/batch.expected "$TMP_BASICS/batch.out"
rm -r "$TMP_BASICS"

step "crate package: build the file and test the unpacked crate"
nice -n 10 cargo package --locked --offline --no-verify --allow-dirty
TMP_CRATE=$(mktemp -d)
tar -xzf target/package/ricemath-edl-0.1.0.crate -C "$TMP_CRATE"
(cd "$TMP_CRATE"/ricemath-edl-0.1.0 && CARGO_TARGET_DIR="$TMP_CRATE/target" nice -n 10 cargo test --offline --locked -j 2)
rm -r "$TMP_CRATE"
