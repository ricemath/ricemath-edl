#!/bin/sh
# Install the R package ricemathedl into a temporary library and run its testthat tests.
# A missing Rscript is an error. The C library must be built first (target/debug).
# With an argument, run that R expression instead of the tests (for example library(ricemathedl)).
set -eu
cd "$(dirname "$0")/.."
if ! command -v Rscript >/dev/null 2>&1; then
    echo "check_r: Rscript not found" >&2
    exit 1
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/lib" "$work/src"
cp -R r "$work/src/ricemathedl"
export EDL_CAPI_INCLUDE="$PWD/capi/include"
export EDL_CAPI_LIB="$PWD/target/debug/libricemath_edl_capi.a"
R CMD INSTALL --no-docs --library="$work/lib" "$work/src/ricemathedl" >"$work/install.log" 2>&1 || {
    cat "$work/install.log" >&2
    exit 1
}
export R_LIBS="$work/lib"
export EDL_REPO_ROOT="$PWD"
if [ "$#" -gt 0 ]; then
    Rscript -e "$1"
else
    Rscript -e 'library(testthat); library(ricemathedl); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
fi
