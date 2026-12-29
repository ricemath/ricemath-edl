package com.ricemath.edl;

/**
 * A number with its standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation (0 for an exact number)
 */
public record Measured(double value, double stdDev) {
    /**
     * Makes an exact number.
     *
     * @param value the value
     * @return the number with standard deviation 0
     */
    public static Measured exact(double value) {
        return new Measured(value, 0.0);
    }
}
