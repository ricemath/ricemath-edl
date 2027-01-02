# Kotlin random inputs: a new table on each run, compared with the Kotlin calls.
step "random inputs: Kotlin plain functions and uncertain forms"
need() {
    command -v "$1" >/dev/null 2>&1 || {
        printf 'random check: required tool missing: %s\n' "$1" >&2
        exit 1
    }
}
for tool in python3 kotlinc javac java readlink; do need "$tool"; done
compiler=$(readlink -f "$(command -v kotlinc)")
stdlib="$(dirname "$compiler")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "random check: kotlin-stdlib.jar is missing beside kotlinc" >&2; exit 1; }
WORK=$(mktemp -d)
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$WORK"' EXIT HUP INT TERM
nice -n 10 cargo build -j 2 --release --offline --locked -p ricemath-edl-capi
library="$PWD/target/release/libricemath_edl_capi.so"
python3 -I tools/random_check.py --library "$library" --table "$WORK/random.tsv"
mkdir -p "$WORK/java" "$WORK/package" "$WORK/tests"
javac --release 22 -d "$WORK/java" java/src/com/ricemath/edl/*.java java/generated/com/ricemath/edl/*.java
kotlinc -Werror -jvm-target 22 -classpath "$WORK/java" -d "$WORK/package.jar" kotlin/src/main/kotlin/com/ricemath/edl/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -classpath "$WORK/java:$WORK/package.jar" -d "$WORK/tests" kotlin/src/test/kotlin/*.kt
RICEMATH_RANDOM_TABLE="$WORK/random.tsv" RICEMATH_RANDOM_REQUIRED=1 \
    java --enable-native-access=ALL-UNNAMED -Dricemath.edl.lib="$library" \
    -cp "$WORK/java:$WORK/package.jar:$WORK/tests:$stdlib" TestMainKt random
