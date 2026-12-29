import com.ricemath.edl.Edl;
import com.ricemath.edl.EdlException;
import com.ricemath.edl.Measured;
import com.ricemath.edl.Options;
import com.ricemath.edl.Settings;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;

/** The cases of spec/config_cases.tsv, the order of sources and the calls of settings. */
public final class SettingsTest {
    private SettingsTest() {
    }

    private static String unescape(String s) {
        return s.replace("\\n", "\n").replace("\\r", "\r").replace("\\t", "\t");
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(T.root().resolve("spec/config_cases.tsv"))) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            String[] cols = line.split("\t", -1);
            String id = cols[0];
            String text = unescape(cols[2]);
            String[] words = cols[3].split(" ");
            Settings s = Settings.defaults();
            String before = s.yaml();
            if (words[0].equals("ok")) {
                int n = cols[1].equals("yaml") ? s.applyYaml(text) : s.applyEnvText(text);
                T.equal(n, Integer.parseInt(words[1]), id + " lines applied");
            } else {
                try {
                    if (cols[1].equals("yaml")) {
                        s.applyYaml(text);
                    } else {
                        s.applyEnvText(text);
                    }
                    T.check(false, id + ": no error");
                } catch (EdlException e) {
                    T.equal(e.kind(), words[1], id + " kind");
                    T.equal(e.line(), Integer.parseInt(words[2]), id + " line");
                    T.equal(s.yaml(), before, id + " settings unchanged");
                }
            }
            if (cols.length > 4) {
                for (String check : cols[4].split(";")) {
                    if (check.isEmpty()) {
                        continue;
                    }
                    String[] kv = check.split("=");
                    String[] vs = kv[1].split(" ");
                    Measured got = s.get(kv[0]);
                    T.check(got.value() == Double.parseDouble(vs[0]) && got.stdDev() == Double.parseDouble(vs[1]),
                        id + " " + check + " got " + got);
                }
            }
            count++;
        }
        T.check(count > 40, "cases: " + count);

        Settings a = Settings.defaults();
        Settings b = a.copy();
        T.equal(a.fingerprint(), b.fingerprint(), "copy has the same fingerprint");
        b.set("constants.speed_of_light", 3e8);
        T.check(a.fingerprint() != b.fingerprint(), "a change changes the fingerprint");
        T.equal(a.get("constants.speed_of_light").value(), 299792458.0, "default speed of light");
        Settings c = Settings.defaults();
        c.applyYaml(b.yaml());
        T.equal(c.fingerprint(), b.fingerprint(), "yaml round trip");
        b.set("constants.speed_of_light", 3e8, 5.0);
        T.equal(b.get("constants.speed_of_light").stdDev(), 5.0, "std dev");
        b.setFraction("constants.speed_of_light", 1, 4);
        T.equal(b.get("constants.speed_of_light").value(), 0.25, "fraction");
        try {
            b.set("constants.gravity", 1.0);
            T.check(false, "unknown key");
        } catch (EdlException e) {
            T.equal(e.kind(), "UnknownKey", "unknown key");
        }
        b.validate();

        // settings change a result; the default object of the process is used without an argument
        Settings s = Settings.defaults();
        s.set("vacuum_permittivity", 9e-12);
        T.check(Edl.debyeLength(Options.NONE.withSettings(s), 6000.0, 1e18) != Edl.debyeLength(6000.0, 1e18),
            "settings change the result");
        T.equal(Edl.debyeLength(6000.0, 1e18), Edl.debyeLength(Options.NONE.withSettings(Settings.getDefault()), 6000.0, 1e18),
            "default settings");
        Settings previous = Settings.getDefault();
        Settings.setDefault(s);
        T.equal(Edl.debyeLength(6000.0, 1e18), Edl.debyeLength(Options.NONE.withSettings(s), 6000.0, 1e18),
            "set default");
        Settings.setDefault(previous);

        // from the variables RICEMATH_EDL_*, from a file
        Settings e = Settings.fromEnv(Map.of("RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT", "3e8", "HOME", "/x"));
        T.equal(e.get("constants.speed_of_light").value(), 3e8, "environment variable");
        try {
            Settings.fromEnv(Map.of("RICEMATH_EDL_CONSTANTS__GRAVITY", "1"));
            T.check(false, "bad variable");
        } catch (EdlException ex) {
            T.equal(ex.kind(), "UnknownKey", "bad variable");
        }
        Path file = Files.createTempFile("edl", ".yml");
        Files.writeString(file, "edl:\n  constants.speed_of_light: 3e8\n");
        Settings f = Settings.fromFile(file);
        T.equal(f.get("constants.speed_of_light").value(), 3e8, "file");
        String text = f.describe();
        T.check(text.contains("constants.speed_of_light = 3.0E8") && text.contains("file " + file + ":2"),
            "describe shows the origin: " + text);
        T.check(Settings.defaults().describe().contains("from default"), "default origin");
        T.check(Settings.defaults().describeRows().size() > 5, "describe rows");
        Files.delete(file);
        Path bad = Files.createTempFile("edl", ".yml");
        Files.writeString(bad, "edl:\n  constants.speed_of_light: fast\n");
        try {
            Settings.fromFile(bad);
            T.check(false, "bad file");
        } catch (EdlException ex) {
            T.equal(ex.kind(), "BadNumber", "bad file kind");
            T.equal(ex.line(), 2, "bad file line");
            T.equal(ex.file(), bad.toString(), "bad file name");
        }
        Files.delete(bad);
        T.done("SettingsTest (" + count + " cases)");
    }
}
