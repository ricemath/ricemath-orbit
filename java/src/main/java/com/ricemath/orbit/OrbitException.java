package com.ricemath.orbit;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/**
 * The error of a call. It holds the error kind and the fields of the error detail of the C
 * library. A field that the library did not set is empty.
 */
public final class OrbitException extends RuntimeException {
    /** The version of the serial form. */
    private static final long serialVersionUID = 1L;

    /** The value of kind. */
    private final ErrorKind kind;
    /** The value of argument. */
    private final int argument;
    /** The value of field. */
    private final String field;
    /** The value of reason. */
    private final String reason;
    /** The value of hasExpected. */
    private final boolean hasExpected;
    /** The value of hasFound. */
    private final boolean hasFound;
    /** The value of hasIndex. */
    private final boolean hasIndex;
    /** The value of hasExpectedValue. */
    private final boolean hasExpectedValue;
    /** The value of hasFoundValue. */
    private final boolean hasFoundValue;
    /** The value of expected. */
    private final long expected;
    /** The value of found. */
    private final long found;
    /** The value of index. */
    private final long index;
    /** The value of expectedValue. */
    private final double expectedValue;
    /** The value of foundValue. */
    private final double foundValue;

    OrbitException(ErrorKind kind, int argument, String field, String reason, int set,
            long[] longs, double[] doubles) {
        super(kind.name().toLowerCase(java.util.Locale.ROOT)
                + (field.isEmpty() ? "" : " (" + field + ")")
                + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.argument = argument;
        this.field = field;
        this.reason = reason;
        this.hasExpected = (set & 1) != 0;
        this.hasFound = (set & 2) != 0;
        this.hasIndex = (set & 4) != 0;
        this.hasExpectedValue = (set & 8) != 0;
        this.hasFoundValue = (set & 16) != 0;
        this.expected = longs[0];
        this.found = longs[1];
        this.index = longs[2];
        this.expectedValue = doubles[0];
        this.foundValue = doubles[1];
    }

    static OrbitException invalid(String field, String reason) {
        return new OrbitException(ErrorKind.INVALID_INPUT, -1, field, reason, 0,
                new long[3], new double[2]);
    }

    static OrbitException of(ErrorKind kind, String field, String reason) {
        return new OrbitException(kind, -1, field, reason, 0, new long[3], new double[2]);
    }

    /**
     * Gives the error kind.
     *
     * @return the error kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the position of the argument that failed, counted from zero.
     *
     * @return the position, or -1 when the error names no argument
     */
    public int argument() {
        return argument;
    }

    /**
     * Gives the name of the field or argument that failed.
     *
     * @return the name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Gives the reason in plain words.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives the expected count, when the library set it.
     *
     * @return the expected count
     */
    public OptionalLong expected() {
        return hasExpected ? OptionalLong.of(expected) : OptionalLong.empty();
    }

    /**
     * Gives the count found, when the library set it.
     *
     * @return the count found
     */
    public OptionalLong found() {
        return hasFound ? OptionalLong.of(found) : OptionalLong.empty();
    }

    /**
     * Gives the index of the failing item, when the library set it.
     *
     * @return the index
     */
    public OptionalLong index() {
        return hasIndex ? OptionalLong.of(index) : OptionalLong.empty();
    }

    /**
     * Gives the expected value, when the library set it.
     *
     * @return the expected value
     */
    public OptionalDouble expectedValue() {
        return hasExpectedValue ? OptionalDouble.of(expectedValue) : OptionalDouble.empty();
    }

    /**
     * Gives the value found, when the library set it.
     *
     * @return the value found
     */
    public OptionalDouble foundValue() {
        return hasFoundValue ? OptionalDouble.of(foundValue) : OptionalDouble.empty();
    }
}
