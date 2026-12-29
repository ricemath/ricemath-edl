import java.nio.file.Path;

/** Small helper of the test programs: checks and the repository root. */
final class T {
    private static int checks;

    private T() {
    }

    static Path root() {
        Path dir = Path.of("").toAbsolutePath();
        while (dir != null && !java.nio.file.Files.exists(dir.resolve("capi/include/ricemath_edl.h"))) {
            dir = dir.getParent();
        }
        if (dir == null) {
            throw new IllegalStateException("repository root not found");
        }
        return dir;
    }

    static void check(boolean ok, String what) {
        checks++;
        if (!ok) {
            throw new AssertionError("FAIL: " + what);
        }
    }

    static void equal(Object a, Object b, String what) {
        check(java.util.Objects.equals(a, b), what + ": " + a + " != " + b);
    }

    static void done(String name) {
        System.out.println(name + ": " + checks + " checks passed");
    }
}
