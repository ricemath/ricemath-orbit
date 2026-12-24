package com.ricemath.orbit;

import java.util.List;

/**
 * One propagated output: nominal value, standard deviation, gradient, warnings. An unavailable
 * output has a reason and no value; reading it throws.
 */
public final class UncertainResult {
    /** The native note kind of a near_limit warning. */
    static final int NOTE_NEAR_LIMIT = 1;
    /** The native note kind of an unavailable output. */
    static final int NOTE_UNAVAILABLE = 2;
    /** The default logger. */
    private static final System.Logger DEFAULT_LOGGER = System.getLogger("com.ricemath.orbit");
    /** The logger in use. */
    private static volatile System.Logger logger = DEFAULT_LOGGER;

    /** The output name. */
    private final String output;
    /** The value. */
    private final double value;
    /** The standard deviation. */
    private final double stdDev;
    /** The gradient. */
    private final double[] gradient;
    /** The warnings. */
    private final List<String> warnings;
    /** The reason, or null when available. */
    private final String reason;

    private UncertainResult(String output, double value, double stdDev, double[] gradient,
            List<String> warnings, String reason) {
        this.output = output;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.warnings = warnings;
        this.reason = reason;
    }

    /**
     * Sets the logger that receives the near_limit warnings.
     *
     * @param target the logger, or null for the default
     */
    public static void setLogger(System.Logger target) {
        logger = target == null ? DEFAULT_LOGGER : target;
    }

    /**
     * Makes the result of one output from the native status, note and numbers. It is the shared
     * handling of native errors, unavailable outputs and near_limit warnings.
     *
     * @param output the output name
     * @param status the native status code; not zero throws
     * @param note the native note code
     * @param value the nominal value
     * @param stdDev the standard deviation
     * @param gradient the gradient, copied
     * @param input the input named by a near_limit warning or an error
     * @param reason the native reason text
     * @return the result
     * @throws OrbitException when the status is not zero
     */
    public static UncertainResult fromNative(String output, int status, int note, double value,
            double stdDev, double[] gradient, String input, String reason) {
        if (status != 0) {
            throw OrbitException.of(ErrorKind.ofCode(status & 255), input, reason);
        }
        int kind = note < 0 ? -1 : note % 256;
        if (kind == NOTE_UNAVAILABLE) {
            return new UncertainResult(output, Double.NaN, Double.NaN, new double[0], List.of(),
                    reason);
        }
        List<String> w = List.of();
        if (kind == NOTE_NEAR_LIMIT) {
            w = List.of("near_limit: " + input);
            logger.log(System.Logger.Level.WARNING,
                    "near_limit on output " + output + ", input " + input);
        }
        return new UncertainResult(output, value, stdDev, gradient.clone(), w, null);
    }

    private void need() {
        if (reason != null) {
            throw OrbitException.of(ErrorKind.UNAVAILABLE_OUTPUT, output, reason);
        }
    }

    /**
     * Tells whether the output has a value.
     *
     * @return true when available
     */
    public boolean isAvailable() {
        return reason == null;
    }

    /**
     * Gives the output name.
     *
     * @return the name
     */
    public String output() {
        return output;
    }

    /**
     * Gives the nominal value.
     *
     * @return the value
     * @throws OrbitException when the output is unavailable
     */
    public double value() {
        need();
        return value;
    }

    /**
     * Gives the standard deviation.
     *
     * @return the standard deviation
     * @throws OrbitException when the output is unavailable
     */
    public double stdDev() {
        need();
        return stdDev;
    }

    /**
     * Gives the gradient, one entry for each input.
     *
     * @return a copy of the gradient
     * @throws OrbitException when the output is unavailable
     */
    public double[] gradient() {
        need();
        return gradient.clone();
    }

    /**
     * Gives the warnings.
     *
     * @return the warnings, empty when none
     */
    public List<String> warnings() {
        return warnings;
    }

    @Override
    public String toString() {
        if (reason != null) {
            return output + ": unavailable (" + reason + ")";
        }
        return output + ": " + value + " +- " + stdDev
                + (warnings.isEmpty() ? "" : " " + warnings);
    }
}
