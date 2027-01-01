# Step of tools/gate.sh, read by dash on the gate machines: plain POSIX sh only.
# Each language gate script must stop with status 1 and name its missing tool,
# and no gate script may print a skipped check.

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
    ln -sf "$(command -v "$name")" "$bin/$name"
done

for entry in "kotlin:kotlinc" "php:php" "swift:swift" "vb:dotnet"; do
    script="${entry%%:*}/gate.sh"
    tool="${entry#*:}"
    status=0
    output=$(PATH="$bin" bash "$script" 2>&1) || status=$?
    if [ "$status" != 1 ] || ! printf '%s\n' "$output" | grep -Fxq "MISSING TOOL: $tool"; then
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
