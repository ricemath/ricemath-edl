#!/usr/bin/env bash
set -euo pipefail

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
    ln -sf "$(command -v "$name")" "$bin/$name"
done

scripts=(kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh)
tools=(kotlinc php swift dotnet)
for index in "${!scripts[@]}"; do
    script="${scripts[$index]}"
    tool="${tools[$index]}"
    status=0
    output=$(PATH="$bin" bash "$script" 2>&1) || status=$?
    if [[ "$status" != 1 ]] || ! grep -Fxq "MISSING TOOL: $tool" <<<"$output"; then
        echo "Language gate tool check failed: $script" >&2
        printf '%s\n' "$output" >&2
        exit 1
    fi
done

if grep -n 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
    echo "Language gate scripts contain a skipped check" >&2
    exit 1
fi

echo "Language gate tools: all four missing-tool checks passed"
