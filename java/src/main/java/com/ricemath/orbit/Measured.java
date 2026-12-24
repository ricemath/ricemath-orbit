package com.ricemath.orbit;

/**
 * A measured input: a value and its standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /**
     * Checks the standard deviation.
     *
     * @throws OrbitException of kind INVALID_STD_DEV, naming std_dev, when the standard deviation
     *     is negative, infinite or not a number
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw OrbitException.of(ErrorKind.INVALID_STD_DEV, "std_dev",
                    "must be finite and not negative");
        }
    }

    /**
     * Makes an input with no uncertainty.
     *
     * @param x the value
     * @return the input with standard deviation zero
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
