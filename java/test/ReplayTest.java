import com.ricemath.edl.Call;
import com.ricemath.edl.Edl;
import com.ricemath.edl.Measured;
import com.ricemath.edl.Options;
import com.ricemath.edl.Spec;
import com.ricemath.edl.Uncertain;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;
import java.util.Map;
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
        T.done("ReplayTest (" + count + " rows)");
    }
}
