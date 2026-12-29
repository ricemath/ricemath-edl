import com.ricemath.edl.Call;
import com.ricemath.edl.Edl;
import com.ricemath.edl.EdlException;
import com.ricemath.edl.Measured;
import com.ricemath.edl.Options;
import com.ricemath.edl.Spec;
import com.ricemath.edl.Uncertain;
import java.util.Arrays;
import java.util.Map;

/** One invalid input for each function, and the rules of uncertain numbers. */
public final class ErrorsTest {
    private ErrorsTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Map<String, String> keys = Map.of("convective_heat_flux", "tr_r376_air",
            "convective_heat_flux_enthalpy", "tr_r376_air");
        for (Map.Entry<String, Spec> e : Edl.SPECS.entrySet()) {
            Spec spec = e.getValue();
            Options options = keys.containsKey(e.getKey()) ? Options.NONE.withCalibration(keys.get(e.getKey()))
                : Options.NONE;
            double[] x = new double[spec.nin()];
            Arrays.fill(x, 1.0);
            x[0] = Double.NaN;
            try {
                Call.plain(spec, options, x);
                T.check(false, "no error for NaN in " + e.getKey());
            } catch (EdlException ex) {
                T.check(!ex.kind().isEmpty() && !ex.reason().isEmpty(), "error text of " + e.getKey());
            }
            Measured[] m = new Measured[spec.nin()];
            Arrays.fill(m, Measured.exact(1.0));
            m[0] = Measured.exact(Double.NaN);
            try {
                Call.uncertain(spec, options, m);
                T.check(false, "no uncertain error for NaN in " + e.getKey());
            } catch (EdlException ex) {
                T.check(true, "ok");
            }
        }
        // a negative standard deviation
        try {
            Edl.canopyDiameterU(new Measured(40.0, -1.0), Measured.exact(0.8));
            T.check(false, "negative standard deviation");
        } catch (EdlException ex) {
            T.equal(ex.kind(), "BadStdDev", "kind of a negative standard deviation");
        }
        // a calibration key is needed, and an unknown key is an error
        try {
            Edl.convectiveHeatFlux(1e-4, 5e3, 1.0);
            T.check(false, "key needed");
        } catch (EdlException ex) {
            T.equal(ex.kind(), "UnknownSet", "kind without a key");
        }
        double a = Edl.convectiveHeatFlux(Options.NONE.withCalibration("sutton_graves_mars"), 1e-4, 5e3, 1.0);
        double b = Edl.convectiveHeatFlux(Options.NONE.withCalibration("tr_r376_air"), 1e-4, 5e3, 1.0);
        T.check(a != b, "two calibration sets give two values");
        try {
            Edl.convectiveHeatFlux(Options.NONE.withCalibration("no_such_set"), 1e-4, 5e3, 1.0);
            T.check(false, "unknown set");
        } catch (EdlException ex) {
            T.equal(ex.kind(), "UnknownSet", "kind of an unknown set");
        }
        // standard deviation, correlation, note
        Measured[] in = {new Measured(40.0, 1.0), new Measured(0.8, 0.02)};
        Uncertain plain = Edl.canopyDiameterU(in[0], in[1]);
        T.check(plain.stdDev() > 0.0, "std dev of the result");
        T.check(plain.warning() == null, "no warning");
        Uncertain id = Edl.canopyDiameterU(Options.NONE.withCorrelation(new double[][] {{1, 0}, {0, 1}}), in[0], in[1]);
        Uncertain co = Edl.canopyDiameterU(Options.NONE.withCorrelation(new double[][] {{1, 0.9}, {0.9, 1}}),
            in[0], in[1]);
        T.equal(id.stdDev(), plain.stdDev(), "identity correlation");
        T.check(co.stdDev() != plain.stdDev(), "correlation changes the std dev");
        for (double[][] bad : new double[][][] {{{1, 2}, {2, 1}}, {{1}}}) {
            try {
                Edl.canopyDiameterU(Options.NONE.withCorrelation(bad), in[0], in[1]);
                T.check(false, "bad correlation");
            } catch (EdlException ex) {
                T.equal(ex.kind(), "BadCorrelation", "kind of a bad correlation");
            }
        }
        // a pair result
        var z = Edl.plasmaRefractiveIndex(1e17, 1e10, 1e9);
        var zu = Edl.plasmaRefractiveIndexU(new Measured(1e17, 1e15), Measured.exact(1e10), Measured.exact(1e9));
        T.equal(zu.re().value(), z.re(), "real part");
        T.equal(zu.im().value(), z.im(), "imaginary part");
        T.done("ErrorsTest");
    }
}
