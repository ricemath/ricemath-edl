# Random cases are temporary; failures carry the seed needed to repeat them.
step "random inputs: C scalar number forms and replay table"
need() {
    command -v "$1" >/dev/null 2>&1 || {
        printf 'random check: required tool missing: %s\n' "$1" >&2
        exit 1
    }
}
need python3
WORK=$(mktemp -d)
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$WORK"' EXIT HUP INT TERM
python3 -I tools/random_check.py --self-test
python3 -I tools/random_check.py --table "$WORK/random.tsv"
# A header alone is not a table of cases. Fail if the checker writes none.
python3 -I - "$WORK/random.tsv" <<'PY'
from pathlib import Path
import sys
lines = Path(sys.argv[1]).read_text().splitlines()
if not lines or not lines[0].startswith('# seed ') or not any(
        line and not line.startswith('#') for line in lines):
    sys.exit('random check: table has no case')
PY
