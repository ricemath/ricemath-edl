import com.ricemath.edl.Edl;
import com.ricemath.edl.EdlException;
import com.ricemath.edl.Measured;
import com.ricemath.edl.Options;
import com.ricemath.edl.Settings;
import com.ricemath.edl.Structured;
import java.nio.file.Files;

/** The functions with an array or a record as argument. */
public final class StructuredTest {
    private StructuredTest() {
    }

    private static void fails(Runnable r, String what) {
        try {
            r.run();
            T.check(false, what + ": no error");
        } catch (EdlException e) {
            T.check(!e.kind().isEmpty(), what);
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        double want = 0;
        for (String line : Files.readAllLines(T.root().resolve("tests/data/heating.tsv"))) {
            if (line.startsWith("check_mixture_co2_n2\t")) {
                want = Double.parseDouble(line.split("\t")[2]);
            }
        }
        T.check(want > 0, "reference of the mixture");
        Measured k = Edl.mixtureCoefficient(new String[] {"tr_r376_co2", "tr_r376_n2"}, new double[] {0.5, 0.5});
        T.check(Math.abs(k.value() - want) <= want * 1e-12, "mixture " + k);
        fails(() -> Edl.mixtureCoefficient(new String[] {"tr_r376_co2"}, new double[] {0.5}), "mixture sum");
        fails(() -> Edl.mixtureCoefficient(new String[] {"no_such"}, new double[] {1.0}), "mixture key");

        T.check(Edl.isBlackedOut(1e18, 1e9), "blackout");
        T.check(!Edl.isBlackedOut(1e18, 1e11), "no blackout");
        T.check(Edl.isBlackedOut(Options.NONE.withSettings(Settings.defaults()), 1e18, 1e9), "blackout with settings");
        fails(() -> Edl.isBlackedOut(Double.NaN, 1e9), "blackout NaN");

        Structured.DeploymentLimits limits = new Structured.DeploymentLimits(0.5, 2.0, 100.0, 5000.0);
        Structured.LimitCheck ok = Edl.withinDeploymentLimits(1.0, 1000.0, limits);
        T.check(ok.all() && ok.machMax() && ok.machMin(), "inside the limits");
        Structured.LimitCheck high = Edl.withinDeploymentLimits(3.0, 1000.0, limits);
        T.check(!high.all() && !high.machMax() && high.dynamicPressureMax(), "Mach above the limit");
        fails(() -> Edl.withinDeploymentLimits(Double.NaN, 1000.0, limits), "limits NaN");

        Structured.WindDrift drift = Edl.windDrift(new double[] {100.0}, new double[] {5.0}, new double[] {2.0},
            new double[] {0.0});
        T.equal(drift.eastM(), 40.0, "east drift");
        T.equal(drift.timeS(), 20.0, "descent time");
        fails(() -> Edl.windDrift(new double[] {100.0}, new double[] {5.0, 1.0}, new double[] {2.0},
            new double[] {0.0}), "drift length");
        fails(() -> Edl.windDrift(new double[] {100.0}, new double[] {0.0}, new double[] {2.0}, new double[] {0.0}),
            "drift rate 0");

        Structured.LandingEllipse e = Edl.landingEllipse(new double[] {1, 0, 0, 1}, 1.0);
        T.equal(e.majorM(), 1.0, "major axis");
        T.equal(e.minorM(), 1.0, "minor axis");
        T.check(Math.abs(e.shareInside() - (1 - Math.exp(-0.5))) < 1e-12, "share inside");
        fails(() -> Edl.landingEllipse(new double[] {1, 0, 0, 1}, -1.0), "ellipse k");
        fails(() -> Edl.landingEllipse(new double[] {1, 0, 0}, 1.0), "ellipse size");
        T.done("StructuredTest");
    }
}
