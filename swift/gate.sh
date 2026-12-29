#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
python3 tools/gen_swift.py --check
nice -n 10 cargo build -j 2 --release --offline --locked -p ricemath-edl-capi
mkdir -p target/swift/cache target/swift/config target/swift/security
# Keep SwiftPM's writable caches with the build products.
export SWIFTPM_MODULECACHE_OVERRIDE="$PWD/target/swift/cache"
python3 - <<'PY'
import os
from pathlib import Path
import re
import subprocess
import sys

root = Path.cwd()
common = ["--package-path", "swift", "--scratch-path", str(root / "target/swift"),
          "--cache-path", str(root / "target/swift/cache"),
          "--config-path", str(root / "target/swift/config"),
          "--security-path", str(root / "target/swift/security"),
          "-Xswiftc", "-warnings-as-errors", "-Xlinker", "-L", "-Xlinker",
          str(root / "target/release"), "-Xlinker", "-rpath", "-Xlinker",
          str(root / "target/release")]
result = subprocess.run(["swift", "test", *common], stdout=subprocess.PIPE,
                        stderr=subprocess.STDOUT, text=True)
print(result.stdout, end="")
counts = re.findall(r"Executed (\d+) tests?", result.stdout)
if (result.returncode or not counts or max(map(int, counts)) == 0
        or re.search(r"\b(?:skipped|warning:)\b", result.stdout, re.I)
        or re.search(r"\b[1-9]\d* (?:test[s]? )?skipped\b", result.stdout, re.I)):
    sys.exit("Swift gate: tests failed, warned, skipped, or no XCTest tests executed")
page = (root / "swift/README.md").read_text()
blocks = re.findall(r"```swift\n(.*?)```", page, re.S)
example = (root / "swift/Sources/RiceMathEdlExample/main.swift").read_text()
if example not in blocks:
    sys.exit("Swift gate: the example source differs from the page")
expected = re.search(r"The output is:\n\n```text\n(.*?)```", page, re.S)
if expected is None:
    sys.exit("Swift gate: the page has no example output")
result = subprocess.run(["swift", "run", *common, "RiceMathEdlExample"],
                        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
print(result.stderr, end="", file=sys.stderr)
print(result.stdout, end="")
if result.returncode or "warning:" in result.stderr.lower() or result.stdout != expected[1]:
    sys.exit("Swift gate: the example failed, warned, or differs from the page output")
print("Swift gate: tests and page example passed")
PY
