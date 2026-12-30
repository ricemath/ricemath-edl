# The examples of docs/guide/numbers-with-an-uncertainty.md: each output line of the example is on the page.
nice -n 10 cargo run -j 2 --offline --locked -q --example uncertainty_guide > target/uncertainty-guide.out
python3 -I - <<'PY'
import pathlib
page = pathlib.Path("docs/guide/numbers-with-an-uncertainty.md").read_text(encoding="utf-8").splitlines()
out = pathlib.Path("target/uncertainty-guide.out").read_text(encoding="utf-8").splitlines()
missing = [line for line in out if line not in page]
if not out or missing:
    raise SystemExit(f"gate: guide output not on the page: {missing}")
PY
