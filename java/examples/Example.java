import com.ricemath.edl.Edl;
import com.ricemath.edl.EdlException;
import com.ricemath.edl.Measured;
import com.ricemath.edl.Options;
import com.ricemath.edl.Settings;
import com.ricemath.edl.Uncertain;

public final class Example {
    public static void main(String[] args) {
        // A plain call: the plasma frequency in Hz for an electron density in 1/m^3.
        System.out.println("plasma frequency: " + Edl.plasmaFrequency(1.0e18) + " Hz");

        // An uncertain call: each input has a standard deviation.
        Uncertain d = Edl.canopyDiameterU(new Measured(40.0, 1.0), new Measured(0.8, 0.02));
        System.out.println("canopy diameter: " + d.value() + " m, std dev " + d.stdDev() + " m");

        // A call with settings: one constant changes.
        Settings settings = Settings.defaults();
        settings.set("vacuum_permittivity", 9.0e-12);
        double length = Edl.debyeLength(Options.NONE.withSettings(settings), 6000.0, 1.0e18);
        System.out.println("Debye length: " + length + " m");

        // An error: the electron density is not valid.
        try {
            Edl.plasmaFrequency(Double.NaN);
        } catch (EdlException e) {
            System.out.println("error kind: " + e.kind() + ", argument: " + e.argument());
        }
    }
}
