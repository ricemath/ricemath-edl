package com.ricemath.edl;

/**
 * The optional arguments of a call. A null field means: not given.
 *
 * @param settings the settings, or null for the default settings
 * @param calibration the key of a calibration set, or null
 * @param correlation the correlation matrix of the inputs, or null
 */
public record Options(Settings settings, String calibration, double[][] correlation) {
    /** No optional argument. */
    public static final Options NONE = new Options(null, null, null);

    /**
     * Gives a copy with settings.
     *
     * @param value the settings
     * @return the new options
     */
    public Options withSettings(Settings value) {
        return new Options(value, calibration, correlation);
    }

    /**
     * Gives a copy with a calibration set.
     *
     * @param key the key of the set
     * @return the new options
     */
    public Options withCalibration(String key) {
        return new Options(settings, key, correlation);
    }

    /**
     * Gives a copy with a correlation matrix.
     *
     * @param matrix the matrix, one row for each input
     * @return the new options
     */
    public Options withCorrelation(double[][] matrix) {
        return new Options(settings, calibration, matrix);
    }
}
