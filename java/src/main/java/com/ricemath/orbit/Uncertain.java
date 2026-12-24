package com.ricemath.orbit;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_INT;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.invoke.MethodHandle;

/** Calls the C {@code _propagate} functions and builds the results. */
final class Uncertain {
    /** The reason given for an output that the C library marks unavailable. */
    static final String UNAVAILABLE = "the step across a nearby seam is too large for this output";

    private Uncertain() {
    }

    private static FunctionDescriptor descriptor(boolean revs) {
        return revs
                ? FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, ADDRESS,
                        ADDRESS, ADDRESS, ADDRESS, ADDRESS)
                : FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS,
                        ADDRESS, ADDRESS, ADDRESS);
    }

    /**
     * Runs one C propagation.
     *
     * @param symbol the C function
     * @param inputs the input names in plain order
     * @param outputs the output names
     * @param values the nominal values
     * @param stdDevs the standard deviations
     * @param corr the correlation matrix or null for the identity
     * @param revs the exact integer argument, or -1 when the function has none
     * @return one result for each output
     * @throws OrbitException on a native error or an input that does not fit the function
     */
    static UncertainResult[] run(String symbol, String[] inputs, String[] outputs,
            double[] values, double[] stdDevs, double[][] corr, int revs) {
        int n = inputs.length;
        int m = outputs.length;
        Native.notNull("values", values);
        Native.notNull("std_devs", stdDevs);
        if (values.length != n) {
            throw OrbitException.invalid("values", "the array must have " + n + " numbers");
        }
        if (stdDevs.length != n) {
            throw OrbitException.invalid("std_devs", "the array must have " + n + " numbers");
        }
        if (corr != null) {
            if (corr.length != n) {
                throw OrbitException.invalid("corr", "the matrix must have " + n + " rows");
            }
            for (double[] row : corr) {
                if (row == null || row.length != n) {
                    throw OrbitException.invalid("corr", "each row must have " + n + " numbers");
                }
            }
        }
        boolean hasRevs = revs >= 0 || symbol.contains("phasing");
        if (hasRevs) {
            Native.unsigned("revs", revs);
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocateFrom(JAVA_DOUBLE, values);
            MemorySegment s = arena.allocateFrom(JAVA_DOUBLE, stdDevs);
            MemorySegment c = MemorySegment.NULL;
            if (corr != null) {
                c = arena.allocate(8L * n * n, 8);
                for (int i = 0; i < n; i++) {
                    for (int j = 0; j < n; j++) {
                        c.setAtIndex(JAVA_DOUBLE, (long) i * n + j, corr[i][j]);
                    }
                }
            }
            MemorySegment ov = arena.allocate(8L * m, 8);
            MemorySegment os = arena.allocate(8L * m, 8);
            MemorySegment on = arena.allocate(4L * m, 4);
            MemorySegment og = arena.allocate(8L * m * n, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            MethodHandle h = Native.handle(symbol, descriptor(hasRevs));
            int status = hasRevs
                    ? (int) h.invoke(v, s, c, revs, ov, os, on, og, detail)
                    : (int) h.invoke(v, s, c, ov, os, on, og, detail);
            Native.check(status, detail);
            UncertainResult[] out = new UncertainResult[m];
            for (int k = 0; k < m; k++) {
                int note = on.getAtIndex(JAVA_INT, k);
                int at = note < 0 ? -1 : note / 256 - 1;
                String input = at >= 0 && at < n ? inputs[at] : "";
                double[] g = new double[n];
                for (int j = 0; j < n; j++) {
                    g[j] = og.getAtIndex(JAVA_DOUBLE, (long) k * n + j);
                }
                out[k] = UncertainResult.fromNative(outputs[k], 0, note,
                        ov.getAtIndex(JAVA_DOUBLE, k), os.getAtIndex(JAVA_DOUBLE, k), g, input,
                        UNAVAILABLE);
            }
            return out;
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }
}
