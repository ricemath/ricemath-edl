#!/usr/bin/env bash
set -euo pipefail
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."
trap 'exit 1' ERR
for tool in javac java python3 readlink; do
    command -v "$tool" >/dev/null 2>&1 || { echo "Kotlin: $tool is missing" >&2; exit 1; }
done
compiler=$(readlink -f "$(command -v kotlinc)")
stdlib="$(dirname "$compiler")/../lib/kotlin-stdlib.jar"
[[ -f "$stdlib" ]] || { echo "Kotlin: kotlin-stdlib.jar is missing beside kotlinc" >&2; exit 1; }
bash kotlin/tests/gate_contract.sh
python3 -I tools/gen_kotlin.py --check
nice -n 10 cargo build -j 2 --release --offline --locked -p ricemath-edl-capi
mkdir -p target/kotlin/java target/kotlin/tests target/kotlin/example
javac --release 22 -d target/kotlin/java java/src/com/ricemath/edl/*.java java/generated/com/ricemath/edl/*.java
kotlinc -Werror -jvm-target 22 -classpath target/kotlin/java -d target/kotlin/package.jar kotlin/src/main/kotlin/com/ricemath/edl/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -classpath target/kotlin/java:target/kotlin/package.jar -d target/kotlin/tests kotlin/src/test/kotlin/*.kt
classpath="target/kotlin/java:target/kotlin/package.jar:target/kotlin/tests:$stdlib"
for test in coverage replay errors page; do
    java --enable-native-access=ALL-UNNAMED -Dricemath.edl.lib="$PWD/target/release/libricemath_edl_capi.so" -cp "$classpath" TestMainKt "$test"
done
kotlinc -Werror -jvm-target 22 -classpath target/kotlin/java:target/kotlin/package.jar -d target/kotlin/example target/kotlin/Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.edl.lib="$PWD/target/release/libricemath_edl_capi.so" -cp "target/kotlin/example:$classpath" ExampleKt > target/kotlin/example.out
diff -u target/kotlin/example.expected target/kotlin/example.out
echo "Kotlin: tests and page example passed"
