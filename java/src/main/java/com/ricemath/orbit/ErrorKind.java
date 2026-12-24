package com.ricemath.orbit;

/** The kind of an error that the C library reports. */
public enum ErrorKind {
    /** An input breaks its rule. */
    INVALID_INPUT,
    /** No finite value exists for the input. */
    NO_VALUE,
    /** An iteration did not converge. */
    NO_CONVERGENCE,
    /** A required pointer was null. */
    NULL_POINTER,
    /** A core call panicked. */
    PANIC,
    /** The core reported an error that this version does not know. */
    UNKNOWN_ERROR,
    /** A standard deviation is negative, infinite or not a number. */
    INVALID_STD_DEV,
    /** An uncertainty output has no value, with a native reason. */
    UNAVAILABLE_OUTPUT;

    static ErrorKind ofCode(int code) {
        return switch (code) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NO_CONVERGENCE;
            case 4 -> NULL_POINTER;
            case 5 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
