# Random cases for the R package: a new table on each run, replayed against the R functions.
step "random inputs: R package against the replay table"
need() {
    command -v "$1" >/dev/null 2>&1 || {
        printf 'random check: required tool missing: %s\n' "$1" >&2
        exit 1
    }
}
need python3
need Rscript
WORK=$(mktemp -d)
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$WORK"' EXIT HUP INT TERM
python3 -I tools/random_check.py --table "$WORK/random-r.tsv"
RICEMATH_RANDOM_TABLE="$WORK/random-r.tsv" RICEMATH_RANDOM_REQUIRED=1 \
    sh tools/check_r.sh 'library(testthat); library(ricemathedl); test_file("r/tests/testthat/test-random.R", reporter = "summary", stop_on_failure = TRUE)'
