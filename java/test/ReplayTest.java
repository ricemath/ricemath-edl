import com.ricemath.edl.Call;
import com.ricemath.edl.Edl;
import com.ricemath.edl.Measured;
import com.ricemath.edl.Options;
import com.ricemath.edl.Spec;
import com.ricemath.edl.Uncertain;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.stream.Stream;

/** Replay of the reference data of tests/data/*.tsv, read in place. */
public final class ReplayTest {
    private ReplayTest() {
    }

    // fixture row name -> function, calibration key, part of a pair result (-1: none)
    private static final Map<String, Object[]> ROWS = Map.of(
        "convective_mars", new Object[] {"convective_heat_flux", "sutton_graves_mars", -1},
        "convective_air", new Object[] {"convective_heat_flux", "tr_r376_air", -1},
        "convective_enthalpy_air", new Object[] {"convective_heat_flux_enthalpy", "tr_r376_air", -1},
        "plasma_refractive_index_re", new Object[] {"plasma_refractive_index", null, 0},
        "plasma_refractive_index_im", new Object[] {"plasma_refractive_index", null, 1});

    private static double[] numbers(String text) {
        return Arrays.stream(text.split(",")).mapToDouble(Double::parseDouble).toArray();
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        int count = 0;
        List<Path> files;
        try (Stream<Path> s = Files.list(T.root().resolve("tests/data"))) {
            files = s.filter(p -> p.toString().endsWith(".tsv")).sorted().toList();
        }
        for (Path file : files) {
            for (String line : Files.readAllLines(file)) {
                String[] cols = line.split("\t");
                if (line.startsWith("#") || cols.length < 3 || cols[0].startsWith("setting_")
                    || cols[0].startsWith("check_") || cols[0].equals("drift_cov")) {
                    continue;
                }
                Object[] row = ROWS.getOrDefault(cols[0], new Object[] {cols[0], null, -1});
                String fn = (String) row[0];
                Spec spec = Edl.SPECS.get(fn);
                if (spec == null) {
                    continue;
                }
                double[] x = numbers(cols[1]);
                double want = Double.parseDouble(cols[2]);
                Options options = row[1] == null ? Options.NONE : Options.NONE.withCalibration((String) row[1]);
                double[] got = Call.plain(spec, options, x);
                int part = (int) row[2];
                double value = part < 0 ? got[0] : got[part];
                T.check(Math.abs(value - want) <= Math.abs(want) * 1e-12 + 1e-300, cols[0] + " " + cols[1]
                    + ": " + value + " vs " + want);
                // an exact input in the uncertain form gives the same value, with a standard deviation of 0
                Measured[] exact = Arrays.stream(x).mapToObj(Measured::exact).toArray(Measured[]::new);
                Uncertain[] u = Call.uncertain(spec, options.withCalibration(row[1] == null ? null : (String) row[1]),
                    exact);
                T.equal(Double.doubleToLongBits(u[part < 0 ? 0 : part].value()), Double.doubleToLongBits(value),
                    "exact uncertain form " + cols[0]);
                count++;
            }
        }
        T.check(count > 30, "replayed rows: " + count);
        batchReplay(files);
        T.done("ReplayTest (" + count + " rows)");
    }

    private static Method batchMethod(String name, int inputs, boolean options) throws Exception {
        Class<?>[] types = new Class<?>[inputs + (options ? 1 : 0)];
        Arrays.fill(types, double[].class);
        if (options) {
            types[0] = Options.class;
        }
        String[] words = name.split("_");
        StringBuilder method = new StringBuilder(words[0]);
        for (int i = 1; i < words.length; i++) {
            method.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
        }
        return Edl.class.getMethod(method + "Batch", types);
    }

    private static double[] batch(String name, Options options, double[][] inputs) throws Exception {
        Object[] args = new Object[inputs.length + 1];
        args[0] = options;
        System.arraycopy(inputs, 0, args, 1, inputs.length);
        try {
            return (double[]) batchMethod(name, inputs.length, true).invoke(null, args);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException cause) {
                throw cause;
            }
            throw e;
        }
    }

    private static void batchReplay(List<Path> files) throws Exception {
        // Given oracle rows, when each batch runs, then it matches the oracle and scalar bits.
        Set<String> names = Set.of("ballistic_entry_speed", "convective_heat_flux", "canopy_diameter",
            "descent_rate", "drag_area_for_rate", "filling_time", "plasma_attenuation_db_per_m",
            "plasma_frequency");
        int replayed = 0;
        double maxRelativeError = 0;
        Map<String, List<String[]>> groups = new LinkedHashMap<>();
        Set<String> tested = new java.util.HashSet<>();
        for (Path file : files) {
            for (String line : Files.readAllLines(file)) {
                String[] cols = line.split("\t");
                String fn = (String) ROWS.getOrDefault(cols[0], new Object[] {cols[0], null, -1})[0];
                if (cols.length >= 3 && names.contains(fn)) {
                    groups.computeIfAbsent(cols[0], key -> new ArrayList<>()).add(cols);
                }
            }
        }
        for (var group : groups.entrySet()) {
            Object[] mapping = ROWS.getOrDefault(group.getKey(), new Object[] {group.getKey(), null, -1});
            String fn = (String) mapping[0];
            Options options = mapping[1] == null ? Options.NONE : Options.NONE.withCalibration((String) mapping[1]);
            List<String[]> rows = group.getValue();
            int nin = Edl.SPECS.get(fn).nin();
            double[][] inputs = new double[nin][rows.size()];
            for (int i = 0; i < rows.size(); i++) {
                double[] values = numbers(rows.get(i)[1]);
                for (int j = 0; j < nin; j++) {
                    inputs[j][i] = values[j];
                }
            }
            double[][] original = Arrays.stream(inputs).map(double[]::clone).toArray(double[][]::new);
            double[] got = batch(fn, options, inputs);
            T.equal(got.length, rows.size(), fn + " batch length");
            for (int i = 0; i < got.length; i++) {
                double want = Double.parseDouble(rows.get(i)[2]);
                T.check(Math.abs(got[i] - want) <= Math.abs(want) * 1e-12 + 1e-300, fn + " batch oracle");
                if (want != 0) {
                    maxRelativeError = Math.max(maxRelativeError, Math.abs((got[i] - want) / want));
                }
                replayed++;
                double scalar = Call.plain(Edl.SPECS.get(fn), options, numbers(rows.get(i)[1]))[0];
                T.equal(Double.doubleToLongBits(got[i]), Double.doubleToLongBits(scalar), fn + " batch bits");
            }
            T.check(Arrays.deepEquals(inputs, original), fn + " batch leaves inputs unchanged");
            if (mapping[1] == null) {
                double[] defaults = (double[]) batchMethod(fn, nin, false).invoke(null, (Object[]) inputs);
                T.check(Arrays.equals(got, defaults), fn + " default overload");
            }
            double[][] empty = new double[nin][0];
            T.equal(batch(fn, options, empty).length, 0, fn + " empty batch");
            double[][] single = Arrays.stream(inputs).map(a -> new double[] {a[0]}).toArray(double[][]::new);
            T.equal(batch(fn, options, single).length, 1, fn + " singleton batch");
            if (nin > 1) {
                double[][] wrong = inputs.clone();
                wrong[nin - 1] = new double[0];
                try {
                    batch(fn, options, wrong);
                    throw new AssertionError(fn + " accepted unequal lengths");
                } catch (com.ricemath.edl.EdlException e) {
                    T.equal(e.kind(), "LengthMismatch", fn + " unequal lengths");
                }
            }
            double[][] invalid = Arrays.stream(inputs).map(double[]::clone).toArray(double[][]::new);
            invalid[0][invalid[0].length - 1] = Double.NaN;
            double[][] beforeFailure = Arrays.stream(invalid).map(double[]::clone).toArray(double[][]::new);
            try {
                batch(fn, options, invalid);
                throw new AssertionError(fn + " accepted NaN");
            } catch (com.ricemath.edl.EdlException e) {
                T.check(!e.argument().isEmpty(), fn + " invalid input detail");
                T.check(e.reason().contains("index " + (rows.size() - 1)), fn + " bad element index");
            }
            T.check(Arrays.deepEquals(invalid, beforeFailure), fn + " failure leaves inputs unchanged");
            try {
                batch(fn, options.withCorrelation(new double[nin][nin]), inputs);
                throw new AssertionError(fn + " accepted a correlation matrix");
            } catch (com.ricemath.edl.EdlException e) {
                T.equal(e.kind(), "BadCorrelation", fn + " batch correlation");
            }
            double[][] nullInput = inputs.clone();
            nullInput[nin - 1] = null;
            try {
                batch(fn, options, nullInput);
                throw new AssertionError(fn + " accepted null input");
            } catch (NullPointerException e) {
                T.equal(e.getMessage(), "input column", fn + " null input");
            }
            if (fn.startsWith("plasma_")) {
                com.ricemath.edl.Settings custom = com.ricemath.edl.Settings.defaults();
                custom.set("vacuum_permittivity", custom.get("vacuum_permittivity").value() * 2);
                Options changed = options.withSettings(custom);
                double[] configured = batch(fn, changed, inputs);
                T.check(!Arrays.equals(got, configured), fn + " changed setting has effect");
                for (int i = 0; i < configured.length; i++) {
                    double scalar = Call.plain(Edl.SPECS.get(fn), changed, numbers(rows.get(i)[1]))[0];
                    T.equal(Double.doubleToLongBits(configured[i]), Double.doubleToLongBits(scalar),
                        fn + " configured batch bits");
                }
                com.ricemath.edl.Settings previous = com.ricemath.edl.Settings.getDefault();
                try {
                    com.ricemath.edl.Settings.setDefault(custom);
                    T.check(Arrays.equals(configured, batch(fn, Options.NONE, inputs)), fn + " default settings");
                } finally {
                    com.ricemath.edl.Settings.setDefault(previous);
                }
            }
            if (fn.equals("convective_heat_flux")) {
                for (String key : new String[] {null, "unknown_java_batch_calibration"}) {
                    try {
                        batch(fn, Options.NONE.withCalibration(key), inputs);
                        throw new AssertionError("accepted missing or unknown calibration");
                    } catch (com.ricemath.edl.EdlException e) {
                        T.equal(e.kind(), "UnknownSet", "batch calibration required and checked");
                    }
                }
            }
            tested.add(fn);
        }
        T.equal(tested, names, "all eight batches replayed");
        System.out.println("Batch replay: " + tested.size() + " functions, " + replayed
            + " rows, max relative error " + maxRelativeError + ", scalar bits identical");
    }

}
