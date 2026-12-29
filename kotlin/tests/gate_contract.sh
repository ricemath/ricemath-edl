#!/usr/bin/env bash
# Exercise prerequisite failures without using a compiler or a native library.
set -euo pipefail
cd "$(dirname "$0")/../.."
script="$PWD/kotlin/gate.sh"
scratch="$PWD/target/kotlin/gate-contract"
mkdir -p "$scratch/empty" "$scratch/compiler/bin" "$scratch/compiler/lib" "$scratch/missing-java" "$scratch/missing-javac" "$scratch/no-stdlib"
for tool in dirname readlink; do
    for folder in missing-java missing-javac no-stdlib; do
        ln -sf "$(command -v "$tool")" "$scratch/$folder/$tool"
    done
done
# A stub suffices: these checks must exit before any compilation starts.
printf '#!/bin/sh\nexit 99\n' > "$scratch/compiler/bin/kotlinc"
chmod +x "$scratch/compiler/bin/kotlinc"
for folder in missing-java missing-javac no-stdlib; do
    ln -sf "$scratch/compiler/bin/kotlinc" "$scratch/$folder/kotlinc"
done
ln -sf "$(command -v javac)" "$scratch/missing-java/javac"
ln -sf "$(command -v java)" "$scratch/missing-javac/java"
for tool in java javac python3; do
    ln -sf "$(command -v "$tool")" "$scratch/no-stdlib/$tool"
done
output=$(PATH="$scratch/empty" /bin/bash "$script")
[[ "$output" == 'SKIPPED: Kotlin: kotlinc is not installed, nothing was tested' ]]
for case in missing-java missing-javac no-stdlib; do
    status=0
    output=$(PATH="$scratch/$case" /bin/bash "$script" 2>&1) || status=$?
    [[ "$status" == 1 ]]
    [[ "$output" != *SKIPPED* ]]
    case "$case" in
        missing-java) [[ "$output" == 'Kotlin: java is missing' ]] ;;
        missing-javac) [[ "$output" == 'Kotlin: javac is missing' ]] ;;
        no-stdlib) [[ "$output" == 'Kotlin: kotlin-stdlib.jar is missing beside kotlinc' ]] ;;
    esac
done
echo 'Kotlin gate contract: missing compiler skips; missing Java tools or stdlib fail'
