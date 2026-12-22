package com.ricemath.orbit;

/** The direction of travel round the central body. */
public enum Direction {
    /** The same sense as the rotation of the central body. */
    PROGRADE(0),
    /** The opposite sense. */
    RETROGRADE(1);

    private final int code;

    Direction(int code) {
        this.code = code;
    }

    int code() {
        return code;
    }
}
