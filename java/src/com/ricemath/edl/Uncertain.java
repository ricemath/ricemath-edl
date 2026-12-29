package com.ricemath.edl;

/**
 * An uncertain result.
 *
 * @param value the value
 * @param stdDev the standard deviation
 * @param warning the warning, or null
 */
public record Uncertain(double value, double stdDev, Warning warning) {
}
