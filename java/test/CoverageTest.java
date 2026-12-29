import com.ricemath.edl.Edl;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.util.Arrays;
import java.util.Set;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Reads the C header and checks that each function with an uncertain form is in Edl. */
public final class CoverageTest {
    private CoverageTest() {
    }

    private static String camel(String name) {
        String[] parts = name.split("_");
        StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when the header cannot be read
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(T.root().resolve("capi/include/ricemath_edl.h"));
        Matcher m = Pattern.compile("int32_t rm_edl_(entry|heating|plasma|parachute)_(\\w+)\\(").matcher(header);
        Set<String> all = new TreeSet<>();
        while (m.find()) {
            all.add(m.group(1) + "_" + m.group(2));
        }
        T.check(!all.isEmpty(), "no function found in the header");
        Set<String> methods = new TreeSet<>();
        for (Method method : Edl.class.getMethods()) {
            methods.add(method.getName());
        }
        int found = 0;
        for (String name : all) {
            if (!name.endsWith("_u")) {
                continue;
            }
            String fn = name.substring(name.indexOf('_') + 1, name.length() - 2);
            String full = name.substring(0, name.length() - 2);
            T.check(all.contains(full + "_propagate"), "no correlated form in the header for " + full);
            if (Edl.NOT_WRITTEN.contains(fn)) {
                continue;
            }
            T.check(methods.contains(camel(fn)), "no method " + camel(fn) + " for " + full);
            T.check(methods.contains(camel(fn) + "U"), "no method " + camel(fn) + "U for " + full);
            T.check(Edl.SPECS.containsKey(fn), "no table for " + fn);
            found++;
        }
        T.check(found > 0, "no function with an uncertain form found");
        T.equal(Edl.SPECS.size() + Edl.NOT_WRITTEN.size(), found + Edl.NOT_WRITTEN.size(), "table count");
        // each function without an uncertain form is a method of Edl too (no test counts it)
        for (String name : all) {
            if (name.endsWith("_u") || name.endsWith("_propagate") || name.endsWith("_batch") || name.endsWith("_with")
                || all.contains(name + "_u")) {
                continue;
            }
            T.check(methods.contains(camel(name.substring(name.indexOf('_') + 1))), "no method for " + name);
        }
        T.done("CoverageTest (" + found + " functions, header has " + all.size() + " symbols); "
            + Arrays.toString(Edl.NOT_WRITTEN.toArray()));
    }
}
