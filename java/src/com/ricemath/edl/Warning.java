package com.ricemath.edl;

/**
 * A warning of an uncertain result.
 *
 * @param kind {@code NearLimit} or {@code OutsideCalibration}
 * @param input the name of the input that caused it
 */
public record Warning(String kind, String input) {
}
