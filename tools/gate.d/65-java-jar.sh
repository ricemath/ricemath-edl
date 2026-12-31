# Java jar: one jar with the native library of this platform; the replay runs from that jar alone.
step "Java jar: version check, build with jar, replay from the jar"
python3 -I - <<'PY'
import re
import tomllib
from pathlib import Path
cargo = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
pom = Path("java/pom.xml").read_text(encoding="utf-8")
match = re.search(r"<artifactId>ricemath-edl</artifactId>\s*<version>([^<]+)</version>", pom)
if not match or match.group(1) != cargo:
    raise SystemExit(f"gate: java/pom.xml version {match and match.group(1)} differs from Cargo.toml {cargo}")
PY
JAR_DIR=target/java-jar
rm -rf "$JAR_DIR"
mkdir -p "$JAR_DIR/classes" "$JAR_DIR/test"
case "$(uname -s)" in
    Linux) JAR_OS=linux; JAR_FILE=libricemath_edl_capi.so ;;
    Darwin) JAR_OS=macos; JAR_FILE=libricemath_edl_capi.dylib ;;
    *) JAR_OS=windows; JAR_FILE=ricemath_edl_capi.dll ;;
esac
case "$(uname -m)" in
    aarch64 | arm64) JAR_ARCH=aarch64 ;;
    *) JAR_ARCH=x86_64 ;;
esac
javac --release 22 -Xlint:all -Werror -d "$JAR_DIR/classes" java/src/com/ricemath/edl/*.java java/generated/com/ricemath/edl/*.java
mkdir -p "$JAR_DIR/classes/native/$JAR_OS-$JAR_ARCH"
cp "target/debug/$JAR_FILE" "$JAR_DIR/classes/native/$JAR_OS-$JAR_ARCH/"
jar --create --file "$JAR_DIR/ricemath-edl.jar" -C "$JAR_DIR/classes" .
javac --release 22 -Xlint:all -Werror -cp "$JAR_DIR/ricemath-edl.jar" -d "$JAR_DIR/test" java/test/T.java java/test/ReplayTest.java
env -u JRICEMATHEDL_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
    java --enable-native-access=ALL-UNNAMED -cp "$JAR_DIR/ricemath-edl.jar:$JAR_DIR/test" ReplayTest
