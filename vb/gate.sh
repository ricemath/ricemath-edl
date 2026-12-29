#!/usr/bin/env bash
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
trap 'exit 1' ERR
cd "$(dirname "$0")/.."

# All replay inputs are committed oracle data, as in the C# Replay test.
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-edl-capi
mkdir -p target/vb/nosrc target/vb/page
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
export RMEDL_CSHARP_LIB="$PWD/target/release/libricemath_edl_capi.so"

# Read the complete example and expected output from the user page.
python3 -I - <<'PY'
from pathlib import Path
import re

page = Path("vb/README.md").read_text(encoding="utf-8")
example = re.search(r"```vb\n(.*?)```", page, re.S)
expected = re.search(r"```text\n(.*?)```", page, re.S)
if example is None or expected is None:
    raise SystemExit("Visual Basic page needs an example and its output")
Path("target/vb/page/Program.vb").write_text(example[1], encoding="utf-8")
Path("target/vb/page/example.expected").write_text(expected[1], encoding="utf-8")
PY
cmp vb/example/Program.vb target/vb/page/Program.vb

build_options=(-p:UseArtifactsOutput=true "-p:ArtifactsPath=$PWD/target/vb/artifacts")
for project in vb/tests/Ricemath.Edl.Vb.Tests.vbproj vb/example/Example.vbproj; do
    dotnet restore "$project" "${build_options[@]}" \
        "-p:RestoreSources=$PWD/target/vb/nosrc" -warnaserror
    dotnet build "$project" -c Release --no-restore -warnaserror "${build_options[@]}"
done
dotnet target/vb/artifacts/bin/Ricemath.Edl.Vb.Tests/release/Ricemath.Edl.Vb.Tests.dll "$PWD"
dotnet target/vb/artifacts/bin/Example/release/Example.dll > target/vb/page/example.actual
diff -u target/vb/page/example.expected target/vb/page/example.actual
cat target/vb/page/example.actual
echo "Visual Basic: tests and page example passed"
