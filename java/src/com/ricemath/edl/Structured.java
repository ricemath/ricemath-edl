package com.ricemath.edl;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * The functions with an array or a record as argument. {@link Edl} calls these methods; use
 * {@code Edl.windDrift(...)} and the others there.
 */
public final class Structured {
    private Structured() {
    }

    /**
     * Limits of the caller for the deployment of a parachute.
     *
     * @param machMin the lowest Mach number
     * @param machMax the highest Mach number
     * @param dynamicPressureMinPa the lowest dynamic pressure in Pa
     * @param dynamicPressureMaxPa the highest dynamic pressure in Pa
     */
    public record DeploymentLimits(double machMin, double machMax, double dynamicPressureMinPa,
            double dynamicPressureMaxPa) {
    }

    /**
     * The answer of {@code withinDeploymentLimits}: true for each limit that is passed.
     *
     * @param machMin the Mach number is not below its lowest limit
     * @param machMax the Mach number is not above its highest limit
     * @param dynamicPressureMin the dynamic pressure is not below its lowest limit
     * @param dynamicPressureMax the dynamic pressure is not above its highest limit
     * @param all all four limits are passed
     */
    public record LimitCheck(boolean machMin, boolean machMax, boolean dynamicPressureMin,
            boolean dynamicPressureMax, boolean all) {
    }

    /**
     * The drift over layers.
     *
     * @param eastM the drift to the east in m
     * @param northM the drift to the north in m
     * @param timeS the descent time in s
     */
    public record WindDrift(double eastM, double northM, double timeS) {
    }

    /**
     * The landing ellipse.
     *
     * @param majorM the half major axis in m
     * @param minorM the half minor axis in m
     * @param angleRad the angle of the major axis in rad
     * @param shareInside the share of the landings inside
     */
    public record LandingEllipse(double majorM, double minorM, double angleRad, double shareInside) {
    }

    private static MemorySegment array(Arena arena, double[] values) {
        MemorySegment seg = arena.allocate(Math.max(8L, 8L * values.length), 8);
        for (int i = 0; i < values.length; i++) {
            seg.setAtIndex(ValueLayout.JAVA_DOUBLE, i, values[i]);
        }
        return seg;
    }

    private static void check(int status, MemorySegment detail) {
        if (status != 0) {
            throw Native.error(status, detail, null, "", null);
        }
    }

    /**
     * Gives the coefficient K of a gas mixture.
     *
     * @param keys the calibration key of each base gas
     * @param massFractions the mass fraction of each base gas
     * @return the coefficient with its standard deviation
     */
    public static Measured mixtureCoefficient(String[] keys, double[] massFractions) {
        if (keys.length != massFractions.length) {
            throw new EdlException("LengthMismatch", "mass_fractions", "keys and mass fractions differ in length");
        }
        try (Arena arena = Arena.ofConfined()) {
            int n = keys.length;
            MemorySegment ptrs = arena.allocate(Math.max(8L, 8L * n), 8);
            MemorySegment lens = arena.allocate(Math.max(8L, 8L * n), 8);
            for (int i = 0; i < n; i++) {
                ptrs.setAtIndex(ValueLayout.ADDRESS, i, Native.bytes(arena, keys[i]));
                lens.setAtIndex(ValueLayout.JAVA_LONG, i, Native.length(keys[i]));
            }
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            check(Native.call("rm_edl_heating_mixture_coefficient", "PPPLPP", ptrs, lens,
                array(arena, massFractions), (long) n, out, detail), detail);
            return new Measured(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /**
     * Tells whether the radio is blacked out: the frequency is below the plasma frequency.
     *
     * @param options the optional arguments (the settings)
     * @param electronDensityPerM3 the electron density in 1/m^3
     * @param frequencyHz the frequency in Hz
     * @return true for a blackout
     */
    public static boolean isBlackedOut(Options options, double electronDensityPerM3, double frequencyHz) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            if (options.settings() == null) {
                check(Native.call("rm_edl_plasma_is_blacked_out", "DDPP", electronDensityPerM3, frequencyHz,
                    out, detail), detail);
            } else {
                check(Native.call("rm_edl_plasma_is_blacked_out_with", "PDDPP", options.settings().segment(),
                    electronDensityPerM3, frequencyHz, out, detail), detail);
            }
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Checks a Mach number and a dynamic pressure against the limits of the caller.
     *
     * @param mach the Mach number
     * @param dynamicPressurePa the dynamic pressure in Pa
     * @param limits the limits
     * @return the check
     */
    public static LimitCheck withinDeploymentLimits(double mach, double dynamicPressurePa,
            DeploymentLimits limits) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = array(arena, new double[] {limits.machMin(), limits.machMax(),
                limits.dynamicPressureMinPa(), limits.dynamicPressureMaxPa()});
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            check(Native.call("rm_edl_parachute_within_deployment_limits", "DDPPP", mach, dynamicPressurePa, in,
                out, detail), detail);
            return new LimitCheck(out.get(ValueLayout.JAVA_INT, 0) != 0, out.get(ValueLayout.JAVA_INT, 4) != 0,
                out.get(ValueLayout.JAVA_INT, 8) != 0, out.get(ValueLayout.JAVA_INT, 12) != 0,
                out.get(ValueLayout.JAVA_INT, 16) != 0);
        }
    }

    /**
     * Gives the drift over layers.
     *
     * @param layerHeightsM the height of each layer in m
     * @param descentRatesMPerS the descent rate in each layer in m/s
     * @param windEastMPerS the wind to the east in each layer in m/s
     * @param windNorthMPerS the wind to the north in each layer in m/s
     * @return the drift and the descent time
     */
    public static WindDrift windDrift(double[] layerHeightsM, double[] descentRatesMPerS,
            double[] windEastMPerS, double[] windNorthMPerS) {
        int n = layerHeightsM.length;
        if (descentRatesMPerS.length != n || windEastMPerS.length != n || windNorthMPerS.length != n) {
            throw new EdlException("LengthMismatch", "layer_heights_m", "the four arrays differ in length");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            check(Native.call("rm_edl_parachute_wind_drift", "PPPPLPP", array(arena, layerHeightsM),
                array(arena, descentRatesMPerS), array(arena, windEastMPerS), array(arena, windNorthMPerS),
                (long) n, out, detail), detail);
            return new WindDrift(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8),
                out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /**
     * Gives the ellipse of k standard deviations of a 2 by 2 covariance.
     *
     * @param covarianceM2 the 4 numbers of the covariance in m^2, row by row
     * @param k the number of standard deviations
     * @return the ellipse
     */
    public static LandingEllipse landingEllipse(double[] covarianceM2, double k) {
        if (covarianceM2.length != 4) {
            throw new EdlException("BadArgument", "covariance_m2", "the covariance has 4 numbers");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            check(Native.call("rm_edl_parachute_landing_ellipse", "PDPP", array(arena, covarianceM2), k, out,
                detail), detail);
            return new LandingEllipse(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8),
                out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24));
        }
    }
}
