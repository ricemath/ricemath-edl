#!/bin/sh
# All checks are offline. Run from any directory.
set -eu
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE sh -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
step() { printf '\n== %s\n' "$1"; }
export CARGO_NET_OFFLINE=true
export RUSTUP_AUTO_INSTALL=0
export PATH="$HOME/.cargo/bin:$PATH"
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export RICEMATH_JS_TOOLS="$JS_TOOLS"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
step "Made files: spec, exact numbers, generators, notices"
python3 -I tools/check_spec_functions.py
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_python.py --check
python3 -I tools/third_party_notices.py --check
python3 -I - <<'PY'
"""NOTICE copies: each tracked copy and each wheel copy (when present) equals the root file."""
import pathlib
root = pathlib.Path("NOTICE").read_bytes()
copies = ["go/NOTICE", "wasm/js/NOTICE", "wasm/js/LICENSE-MIT", "wasm/js/LICENSE-APACHE", "python/NOTICE", "python/LICENSE-MIT", "python/LICENSE-APACHE"]
for name in copies:
    path = pathlib.Path(name)
    if not path.exists() and not name.startswith("python/"):
        raise SystemExit(f"gate: {name} is missing")
    if path.exists():
        source = pathlib.Path("LICENSE-MIT" if name.endswith("MIT") else "LICENSE-APACHE" if name.endswith("APACHE") else "NOTICE")
        if path.read_bytes() != source.read_bytes():
            raise SystemExit(f"gate: {name} differs from {source}")
# The C archive and the npm package each ship the root NOTICE (their jobs and file lists say so).
for wf, needle in ((".github/workflows/c-release.yml", 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"'),
                   ("wasm/js/package.json", '"NOTICE"')):
    if needle not in pathlib.Path(wf).read_text(encoding="utf-8"):
        raise SystemExit(f"gate: {wf} does not carry NOTICE")
PY
step "Python: types, pyright --verifytypes (100 percent of the public names of pyrmathedl)"
if ! command -v pyright >/dev/null 2>&1; then
    echo "gate: pyright is missing" >&2
    exit 1
fi
PYTHONPATH=python pyright --verifytypes pyrmathedl --ignoreexternal
step "Made files: COBOL and R"
python3 -I tools/gen_cobol.py --check
python3 -I tools/gen_r.py --check
step "crate package: file list and size"
python3 -I - <<'EOF'
"""crates.io package: only the crate files, the required files, and a small archive."""
import os
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
           "CITATION.cff"}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000
try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True)
except OSError as error:
    sys.exit(f"crates.io package: cargo package --list failed: {error}")
if run.returncode != 0:
    sys.exit("crates.io package: cargo package --list failed:\n" + run.stderr)
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
bad = [p for p in paths if p not in ALLOWED and not p.startswith(("src/", "tests/", "examples/"))]
if bad:
    sys.exit("crates.io package: path not allowed in the package: " + ", ".join(bad))
missing = [p for p in REQUIRED if p not in paths]
if missing:
    sys.exit("crates.io package: required file not in the package: " + ", ".join(missing))
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for p in paths:
            source = "Cargo.toml" if p == "Cargo.toml.orig" else p
            if os.path.isfile(source):
                tar.add(source, arcname=p)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    sys.exit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, {size} bytes")
EOF
step "cargo fmt: format check"
nice -n 10 cargo fmt --all --check
step "lint: standard v1, tables, exceptions, ruff"
python3 -I tools/lint/check_lints.py
if ! command -v ruff >/dev/null 2>&1; then
    echo "gate: ruff is missing" >&2
    exit 1
fi
ruff check --no-cache --config tools/lint/ruff-baseline.toml tools tests
step "cargo clippy: all targets"
nice -n 10 cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings
step "cargo test: workspace"
RICEMATH_REPO_TESTS=1 nice -n 10 cargo test --offline --locked -j 2 --workspace
step "cargo build: no default features"
nice -n 10 cargo build --offline --locked -j 2 --no-default-features
step "no_std: microcontroller build without the standard library"
if ! rustup target list --installed | grep -qx thumbv7em-none-eabihf; then
    echo "gate: missing Rust target: thumbv7em-none-eabihf" >&2
    exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-edl --no-default-features --target thumbv7em-none-eabihf
step "SIMD: microcontroller build with simd"
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-edl --no-default-features --features simd --target thumbv7em-none-eabihf
step "C library: C99 smoke test"
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-edl-capi
mkdir -p target/capi-smoke
cc -std=c99 -Wall -Wextra -Werror -Icapi/include capi/tests/smoke.c target/debug/libricemath_edl_capi.a \
    -lm -ldl -lpthread -o target/capi-smoke/smoke
cc -std=c99 -Wall -Wextra -Werror -Icapi/include capi/examples/batch.c target/debug/libricemath_edl_capi.a \
    -lm -ldl -lpthread -o target/capi-smoke/batch
target/capi-smoke/batch > target/capi-smoke/batch.out
diff capi/examples/batch.expected target/capi-smoke/batch.out
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-edl-capi --features simd --test batch
target/capi-smoke/smoke
step "WebAssembly: build and replay"
sh wasm/build.sh
if command -v node >/dev/null 2>&1; then
    node wasm/tests/replay.mjs target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm
else
    echo "gate: node is missing" >&2
    exit 1
fi
step "WebAssembly: JavaScript package, generator, types, tests, user page"
python3 tools/gen_wasm_js.py --check
if ! command -v tsc >/dev/null 2>&1; then
    echo "gate: tsc is missing" >&2
    exit 1
fi
(cd wasm/js && tsc -p tsconfig.json)
node wasm/js/test.mjs target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm
cp target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm wasm/js/edl.wasm
status=0
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm > target/js-example.out || status=$?
rm -f wasm/js/edl.wasm
if [ "$status" -ne 0 ]; then
    echo "gate: wasm/js/example.mjs failed" >&2
    exit 1
fi
diff wasm/js/example.expected target/js-example.out
node wasm/tests/readme_example.mjs target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm
python3 - <<'PY'
import pathlib
t = pathlib.Path("wasm/js/README.md").read_text()
for f in ("example.mjs", "example.expected"):
    assert pathlib.Path("wasm/js", f).read_text() in t, f"README does not show {f}"
PY
step "Excel: Office.js package, generator, types, lint, tests, user page"
python3 -I tools/gen_excel.py --check
(cd excel && tsc -p tsconfig.json)
if ! command -v eslint >/dev/null 2>&1; then
    echo "gate: eslint is missing" >&2
    exit 1
fi
if [ "$(eslint --version | sed 's/^v//; s/\..*//')" -lt 9 ]; then
    echo "gate: eslint 9 or later with typescript-eslint is required (found $(eslint --version))" >&2
    exit 1
fi
(cd excel && eslint .)
node excel/tests/replay.test.ts target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm
node excel/example.ts target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm > target/excel-example.out
diff excel/example.expected target/excel-example.out
python3 -I - <<'PY'
import pathlib
t = pathlib.Path("excel/README.md").read_text()
for f in ("example.ts", "example.expected"):
    assert pathlib.Path("excel", f).read_text() in t, f"README does not show {f}"
PY
step "XLL: Excel add-in, generator, host replay, Windows build, exports, user page"
python3 -I tools/gen_excel_xll.py --check
if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
    echo "gate: x86_64-w64-mingw32-gcc is missing" >&2
    exit 1
fi
if ! command -v x86_64-w64-mingw32-objdump >/dev/null 2>&1; then
    echo "gate: x86_64-w64-mingw32-objdump is missing" >&2
    exit 1
fi
if ! rustup target list --installed | grep -qx x86_64-pc-windows-gnu; then
    echo "gate: missing Rust target: x86_64-pc-windows-gnu" >&2
    exit 1
fi
mkdir -p target/excel-xll
cc -std=c99 -D_POSIX_C_SOURCE=200809L -Wall -Wextra -Werror -Iexcel-xll/src excel-xll/tests/host_test.c excel-xll/src/udf.c \
    excel-xll/generated/udf_generated.c target/debug/libricemath_edl_capi.a -lm -ldl -lpthread -o target/excel-xll/host_test
target/excel-xll/host_test .
target/excel-xll/host_test . --example > target/excel-xll/example.out
diff excel-xll/example.expected target/excel-xll/example.out
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-edl-capi --target x86_64-pc-windows-gnu
sh excel-xll/build.sh target/excel-xll/ricemath_edl.xll
python3 -I tools/check_excel_xll.py --dll target/excel-xll/ricemath_edl.xll
python3 - <<'PY'
import pathlib
t = pathlib.Path("excel-xll/README.md").read_text()
assert pathlib.Path("excel-xll/example.expected").read_text() in t, "README does not show example.expected"
PY
step "Python: package pyrmathedl (standard library only)"
PYRMATHEDL_LIB="$PWD/target/debug/libricemath_edl_capi.so" python3 -I python/tests/test_settings.py
PYRMATHEDL_LIB="$PWD/target/debug/libricemath_edl_capi.so" python3 -I python/tests/test_functions.py
PYRMATHEDL_LIB="$PWD/target/debug/libricemath_edl_capi.so" python3 -I python/tests/test_batch_describe.py
PYRMATHEDL_LIB="$PWD/target/debug/libricemath_edl_capi.so" python3 -I python/tests/test_wheel_contract.py
PYRMATHEDL_LIB="$PWD/target/debug/libricemath_edl_capi.so" python3 -I python/tests/test_gil_probe.py
PYRMATHEDL_LIB="$PWD/target/debug/libricemath_edl_capi.so" python3 -I tools/check_python_readme.py
step "Java: package com.ricemath.edl (FFM, Java 22 or later), generator"
python3 -I tools/gen_java.py --check
step "C#: package Ricemath.Edl, generator, format, build, tests, user page"
python3 -I tools/gen_csharp.py --check
if ! command -v dotnet >/dev/null 2>&1; then
    echo "gate: dotnet is missing" >&2
    exit 1
fi
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
dotnet format csharp/Ricemath.Edl.slnx --verify-no-changes
dotnet build csharp/Ricemath.Edl.slnx --nologo -v q
RMEDL_CSHARP_LIB="$PWD/target/debug/libricemath_edl_capi.so" dotnet run --no-build --project csharp/tests/Ricemath.Edl.Tests/Ricemath.Edl.Tests.csproj
RMEDL_CSHARP_LIB="$PWD/target/debug/libricemath_edl_capi.so" dotnet run --no-build --project csharp/example/Example.csproj > target/csharp-example.out
diff csharp/example/example.expected target/csharp-example.out
step "COBOL: package (GnuCOBOL, calls the C functions directly)"
if ! command -v cobc >/dev/null 2>&1; then
    echo "gate: cobc (GnuCOBOL) is missing" >&2
    exit 1
fi
node cobol/tests/coverage.mjs
for t in invalid replay settings structs; do
    case "$t" in invalid) src=cobol/generated/invalid.cob ;; *) src="cobol/tests/$t.cob" ;; esac
    sh cobol/build.sh "$src" target/cobol
done
sh cobol/build.sh cobol/examples/example.cob target/cobol no-run
target/cobol/example > target/cobol/example.out
diff cobol/examples/example.expected target/cobol/example.out
python3 - <<'PY'
import pathlib
t = pathlib.Path("cobol/README.md").read_text()
for f in ("example.cob", "example.expected"):
    assert pathlib.Path("cobol/examples", f).read_text() in t, f"README does not show {f}"
PY

step "Go: library, generator, format, vet, lint, tests"
python3 -I tools/gen_go.py --check
for tool in go gofmt golangci-lint; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: $tool is missing" >&2
        exit 1
    fi
done
test -z "$(cd go && gofmt -l .)" || { echo "gate: gofmt differs in go/" >&2; exit 1; }
(cd go && go vet ./... && golangci-lint run --config .golangci.yml ./... && go test -race -count=1 ./...)
python3 -I - <<'PY'
import pathlib
assert pathlib.Path("go/example_test.go").read_text().rstrip() in pathlib.Path("go/README.md").read_text(), "go README does not show example_test.go"
PY
step "MATLAB: package ricemath.edl (GNU Octave), generator"
python3 -I tools/gen_matlab.py --check
step "Perl: package Math::RiceMath::Edl (FFI::Platypus)"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export PATH="$HOME/perl5/bin:$PATH"
for tool in perl prove perlcritic perltidy; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: $tool is missing" >&2
        exit 1
    fi
done
if ! perl -MFFI::Platypus -e1 2>/dev/null; then
    echo "gate: the Perl module FFI::Platypus is missing" >&2
    exit 1
fi
python3 -I tools/gen_perl.py --check
PERL_HAND="perl/lib/Math/RiceMath/Edl.pm perl/t/functions.t perl/t/settings.t perl/t/coverage.t perl/t/lib/Local/Data.pm perl/Makefile.PL perl/example/example.pl"
for f in $PERL_HAND; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -q "$f" - >/dev/null || {
        echo "gate: perltidy changes $f" >&2
        exit 1
    }
done
perlcritic --profile perl/.perlcriticrc $PERL_HAND
(cd perl && prove -l t)
perl -Iperl/lib perl/example/example.pl > target/perl-example.out
diff perl/example/example.expected target/perl-example.out
python3 -I - <<'PY'
import pathlib
import re
t = pathlib.Path("perl/README.md").read_text()
for f in ("example.pl", "example.expected"):
    assert pathlib.Path("perl/example", f).read_text() in t, f"README does not show {f}"
names = re.findall(r"^sub (\w+) ", pathlib.Path("perl/lib/Math/RiceMath/Edl/Functions.pm").read_text(), re.M)
assert names, "no function in the generated file"
for n in names:
    assert f"`{n}(" in t, f"function {n} is not on perl/README.md"
for line in pathlib.Path("perl/MANIFEST").read_text().split():
    assert pathlib.Path("perl", line).exists(), f"MANIFEST names a missing file: {line}"
PY
step "Ada: library ricemath_edl"
sh ada/gate.sh
step "Fortran: generator and tools check"
python3 -I tools/gen_fortran.py --check
for tool in javac javadoc java octave-cli mkoctfile gfortran fpm; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: $tool is missing" >&2
        exit 1
    fi
done
step "Java: build and tests"
mkdir -p target/java target/java-test target/javadoc
javac --release 22 -Xlint:all -Werror -d target/java java/src/com/ricemath/edl/*.java java/generated/com/ricemath/edl/*.java
javadoc -Xdoclint:all -Werror -quiet -d target/javadoc -sourcepath java/src:java/generated com.ricemath.edl
javac --release 22 -Xlint:all -Werror -cp target/java -d target/java-test java/test/*.java java/examples/Example.java
for test in ReplayTest CoverageTest ErrorsTest SettingsTest StructuredTest ThreadsTest PageExampleTest; do
    JRICEMATHEDL_LIB="$PWD/target/debug/libricemath_edl_capi.so" java --enable-native-access=ALL-UNNAMED \
        -cp target/java-test:target/java "$test"
done
step "MATLAB: build, tests, example"
sh matlab/build.sh target/matlab target/debug
octave-cli --no-gui --norc matlab/tests/run_tests.m target/matlab
sh matlab/examples/run.sh target/matlab > target/matlab-example.out
diff matlab/examples/example.expected target/matlab-example.out
python3 -I - <<'PY'
import pathlib
t = pathlib.Path("matlab/README.md").read_text()
for f in ("example.m", "example.expected"):
    assert pathlib.Path("matlab/examples", f).read_text() in t, f"README does not show {f}"
for p in pathlib.Path("matlab/+ricemath/+edl").glob("*.m"):
    if p.read_text().startswith("% Generated") and f"`{p.stem}(" not in t:
        raise SystemExit(f"matlab/README.md: function {p.stem} is not on the page")
PY
step "Fortran: fpm tests and example"
FLIB="$PWD/target/debug"
(cd fortran && fpm test --flag "-std=f2018 -Wall -Wextra -Werror" \
    --link-flag "-Wl,--no-as-needed -L$FLIB -lricemath_edl_capi -Wl,-rpath,$FLIB -lm -ldl -lpthread")
(cd fortran && fpm run --example example --flag "-std=f2018 -Wall -Wextra -Werror" \
    --link-flag "-Wl,--no-as-needed -L$FLIB -lricemath_edl_capi -Wl,-rpath,$FLIB -lm -ldl -lpthread") \
    | grep -v '^Project is up to date' > target/fortran-example.out
diff fortran/example/example.expected target/fortran-example.out
python3 - <<'PY'
import pathlib
t = pathlib.Path("fortran/README.md").read_text()
for f in ("example.f90", "example.expected"):
    assert pathlib.Path("fortran/example", f).read_text() in t, f"README does not show {f}"
PY
step "R: package ricemathedl (installed into a temporary library; a missing Rscript is an error)"
sh tools/check_r.sh
python3 -I tools/check_r_readme.py
step "cargo doc: no deps"
RUSTDOCFLAGS="-D warnings" nice -n 10 cargo doc --offline --locked -j 2 --no-deps
step "user pages: check"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
step "user pages: plain words"
python3 -I tools/check_plain_words.py

# Kotlin package tests
step "Kotlin: package tests"
if [ -f kotlin/gate.sh ]; then
    bash kotlin/gate.sh
else
    echo "Kotlin: no kotlin/gate.sh, the package is in preparation"
fi

# PHP package tests
step "PHP: package tests"
if [ -f php/gate.sh ]; then
    bash php/gate.sh
else
    echo "PHP: no php/gate.sh, the package is in preparation"
fi

# Swift package tests
step "Swift: package tests"
if [ -f swift/gate.sh ]; then
    bash swift/gate.sh
else
    echo "Swift: no swift/gate.sh, the package is in preparation"
fi

# Visual Basic package tests
step "Visual Basic: package tests"
if [ -f vb/gate.sh ]; then
    bash vb/gate.sh
else
    echo "Visual Basic: no vb/gate.sh, the package is in preparation"
fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
