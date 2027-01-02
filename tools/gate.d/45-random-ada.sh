# Random inputs for the Ada library: a new table on each run; a missing tool or case fails.
step "random inputs: Ada library"
need() {
    command -v "$1" >/dev/null 2>&1 || {
        printf 'random check (ada): required tool missing: %s\n' "$1" >&2
        exit 1
    }
}
need python3
need gnat
need gprbuild
WORK=$(mktemp -d)
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$WORK"' EXIT HUP INT TERM
python3 -I tools/gen_ada_random.py --check
python3 -I tools/random_check.py --table "$WORK/random-ada.tsv"
(cd ada && gprbuild -q -p -P ricemath_edl.gpr && cd tests && gprbuild -q -p -P ricemath_edl_tests.gpr)
(cd ada && RICEMATH_RANDOM_TABLE="$WORK/random-ada.tsv" RICEMATH_RANDOM_REQUIRED=1 \
    ./tests/bin/test_main | tee "$WORK/ada-random.out")
grep -q 'Failed Assertions: 0' "$WORK/ada-random.out" && grep -q 'Unexpected Errors: 0' "$WORK/ada-random.out" || {
    echo 'random check (ada): failed' >&2
    exit 1
}
