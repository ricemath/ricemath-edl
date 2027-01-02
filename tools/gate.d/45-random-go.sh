# Random inputs for the Go package: a new table on each run, and the test of go/ on it.
step "random inputs: Go package"
need() {
    command -v "$1" >/dev/null 2>&1 || {
        printf 'random check: required tool missing: %s\n' "$1" >&2
        exit 1
    }
}
need python3
need go
WORK=$(mktemp -d)
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$WORK"' EXIT HUP INT TERM
python3 -I tools/random_check.py --table "$WORK/random.tsv"
(cd go && RICEMATH_RANDOM_TABLE="$WORK/random.tsv" RICEMATH_RANDOM_REQUIRED=1 go test -count=1 -run TestRandomInputs .)
