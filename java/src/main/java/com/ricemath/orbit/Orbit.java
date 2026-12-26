package com.ricemath.orbit;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_BYTE;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.nio.charset.StandardCharsets;

/**
 * Orbit calculations over the C library. Each method has a {@code double} form and a
 * {@code float} form. Write literals as {@code 0.0}: a call with only {@code int}
 * arguments picks the {@code float} form.
 */
public final class Orbit {
    private Orbit() {
    }

    /**
     * Gives the version text of the C library.
     *
     * @return the version text
     */
    @SuppressWarnings("restricted")
    public static String version() {
        try {
            MemorySegment text = (MemorySegment) Native.handle("rm_orbit_version",
                    FunctionDescriptor.of(ADDRESS)).invoke();
            return text.reinterpret(64).getString(0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }


    /**
     * Result or input struct rm_orbit_vector.
     *
     * @param vx the field vx
     * @param vy the field vy
     * @param vz the field vz
     */
    public record Vector(double vx, double vy, double vz) {
        static Vector read(MemorySegment s) {
            return new Vector(s.getAtIndex(JAVA_DOUBLE, 0), s.getAtIndex(JAVA_DOUBLE, 1), s.getAtIndex(JAVA_DOUBLE, 2));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_DOUBLE, 0, vx);
            s.setAtIndex(JAVA_DOUBLE, 1, vy);
            s.setAtIndex(JAVA_DOUBLE, 2, vz);
        }
    }

    /**
     * Result or input struct rm_orbit_vector_f32.
     *
     * @param vx the field vx
     * @param vy the field vy
     * @param vz the field vz
     */
    public record VectorF32(float vx, float vy, float vz) {
        static VectorF32 read(MemorySegment s) {
            return new VectorF32(s.getAtIndex(JAVA_FLOAT, 0), s.getAtIndex(JAVA_FLOAT, 1), s.getAtIndex(JAVA_FLOAT, 2));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_FLOAT, 0, vx);
            s.setAtIndex(JAVA_FLOAT, 1, vy);
            s.setAtIndex(JAVA_FLOAT, 2, vz);
        }
    }

    /**
     * Result or input struct rm_orbit_pair.
     *
     * @param axis the field axis
     * @param time the field time
     */
    public record Pair(double axis, double time) {
        static Pair read(MemorySegment s) {
            return new Pair(s.getAtIndex(JAVA_DOUBLE, 0), s.getAtIndex(JAVA_DOUBLE, 1));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_DOUBLE, 0, axis);
            s.setAtIndex(JAVA_DOUBLE, 1, time);
        }
    }

    /**
     * Result or input struct rm_orbit_pair_f32.
     *
     * @param axis the field axis
     * @param time the field time
     */
    public record PairF32(float axis, float time) {
        static PairF32 read(MemorySegment s) {
            return new PairF32(s.getAtIndex(JAVA_FLOAT, 0), s.getAtIndex(JAVA_FLOAT, 1));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_FLOAT, 0, axis);
            s.setAtIndex(JAVA_FLOAT, 1, time);
        }
    }

    /**
     * Result or input struct rm_orbit_delaunay.
     *
     * @param bigL the field bigL
     * @param bigG the field bigG
     * @param bigH the field bigH
     * @param l the field l
     * @param g the field g
     * @param h the field h
     */
    public record Delaunay(double bigL, double bigG, double bigH, double l, double g, double h) {
        static Delaunay read(MemorySegment s) {
            return new Delaunay(s.getAtIndex(JAVA_DOUBLE, 0), s.getAtIndex(JAVA_DOUBLE, 1), s.getAtIndex(JAVA_DOUBLE, 2), s.getAtIndex(JAVA_DOUBLE, 3), s.getAtIndex(JAVA_DOUBLE, 4), s.getAtIndex(JAVA_DOUBLE, 5));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_DOUBLE, 0, bigL);
            s.setAtIndex(JAVA_DOUBLE, 1, bigG);
            s.setAtIndex(JAVA_DOUBLE, 2, bigH);
            s.setAtIndex(JAVA_DOUBLE, 3, l);
            s.setAtIndex(JAVA_DOUBLE, 4, g);
            s.setAtIndex(JAVA_DOUBLE, 5, h);
        }
    }

    /**
     * Result or input struct rm_orbit_delaunay_f32.
     *
     * @param bigL the field bigL
     * @param bigG the field bigG
     * @param bigH the field bigH
     * @param l the field l
     * @param g the field g
     * @param h the field h
     */
    public record DelaunayF32(float bigL, float bigG, float bigH, float l, float g, float h) {
        static DelaunayF32 read(MemorySegment s) {
            return new DelaunayF32(s.getAtIndex(JAVA_FLOAT, 0), s.getAtIndex(JAVA_FLOAT, 1), s.getAtIndex(JAVA_FLOAT, 2), s.getAtIndex(JAVA_FLOAT, 3), s.getAtIndex(JAVA_FLOAT, 4), s.getAtIndex(JAVA_FLOAT, 5));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_FLOAT, 0, bigL);
            s.setAtIndex(JAVA_FLOAT, 1, bigG);
            s.setAtIndex(JAVA_FLOAT, 2, bigH);
            s.setAtIndex(JAVA_FLOAT, 3, l);
            s.setAtIndex(JAVA_FLOAT, 4, g);
            s.setAtIndex(JAVA_FLOAT, 5, h);
        }
    }

    /**
     * Result or input struct rm_orbit_state.
     *
     * @param rx the field rx
     * @param ry the field ry
     * @param rz the field rz
     * @param vx the field vx
     * @param vy the field vy
     * @param vz the field vz
     */
    public record State(double rx, double ry, double rz, double vx, double vy, double vz) {
        static State read(MemorySegment s) {
            return new State(s.getAtIndex(JAVA_DOUBLE, 0), s.getAtIndex(JAVA_DOUBLE, 1), s.getAtIndex(JAVA_DOUBLE, 2), s.getAtIndex(JAVA_DOUBLE, 3), s.getAtIndex(JAVA_DOUBLE, 4), s.getAtIndex(JAVA_DOUBLE, 5));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_DOUBLE, 0, rx);
            s.setAtIndex(JAVA_DOUBLE, 1, ry);
            s.setAtIndex(JAVA_DOUBLE, 2, rz);
            s.setAtIndex(JAVA_DOUBLE, 3, vx);
            s.setAtIndex(JAVA_DOUBLE, 4, vy);
            s.setAtIndex(JAVA_DOUBLE, 5, vz);
        }
    }

    /**
     * Result or input struct rm_orbit_state_f32.
     *
     * @param rx the field rx
     * @param ry the field ry
     * @param rz the field rz
     * @param vx the field vx
     * @param vy the field vy
     * @param vz the field vz
     */
    public record StateF32(float rx, float ry, float rz, float vx, float vy, float vz) {
        static StateF32 read(MemorySegment s) {
            return new StateF32(s.getAtIndex(JAVA_FLOAT, 0), s.getAtIndex(JAVA_FLOAT, 1), s.getAtIndex(JAVA_FLOAT, 2), s.getAtIndex(JAVA_FLOAT, 3), s.getAtIndex(JAVA_FLOAT, 4), s.getAtIndex(JAVA_FLOAT, 5));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_FLOAT, 0, rx);
            s.setAtIndex(JAVA_FLOAT, 1, ry);
            s.setAtIndex(JAVA_FLOAT, 2, rz);
            s.setAtIndex(JAVA_FLOAT, 3, vx);
            s.setAtIndex(JAVA_FLOAT, 4, vy);
            s.setAtIndex(JAVA_FLOAT, 5, vz);
        }
    }

    /**
     * Result or input struct rm_orbit_classical.
     *
     * @param p the field p
     * @param e the field e
     * @param i the field i
     * @param raan the field raan
     * @param argp the field argp
     * @param nu the field nu
     */
    public record Classical(double p, double e, double i, double raan, double argp, double nu) {
        static Classical read(MemorySegment s) {
            return new Classical(s.getAtIndex(JAVA_DOUBLE, 0), s.getAtIndex(JAVA_DOUBLE, 1), s.getAtIndex(JAVA_DOUBLE, 2), s.getAtIndex(JAVA_DOUBLE, 3), s.getAtIndex(JAVA_DOUBLE, 4), s.getAtIndex(JAVA_DOUBLE, 5));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_DOUBLE, 0, p);
            s.setAtIndex(JAVA_DOUBLE, 1, e);
            s.setAtIndex(JAVA_DOUBLE, 2, i);
            s.setAtIndex(JAVA_DOUBLE, 3, raan);
            s.setAtIndex(JAVA_DOUBLE, 4, argp);
            s.setAtIndex(JAVA_DOUBLE, 5, nu);
        }
    }

    /**
     * Result or input struct rm_orbit_classical_f32.
     *
     * @param p the field p
     * @param e the field e
     * @param i the field i
     * @param raan the field raan
     * @param argp the field argp
     * @param nu the field nu
     */
    public record ClassicalF32(float p, float e, float i, float raan, float argp, float nu) {
        static ClassicalF32 read(MemorySegment s) {
            return new ClassicalF32(s.getAtIndex(JAVA_FLOAT, 0), s.getAtIndex(JAVA_FLOAT, 1), s.getAtIndex(JAVA_FLOAT, 2), s.getAtIndex(JAVA_FLOAT, 3), s.getAtIndex(JAVA_FLOAT, 4), s.getAtIndex(JAVA_FLOAT, 5));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_FLOAT, 0, p);
            s.setAtIndex(JAVA_FLOAT, 1, e);
            s.setAtIndex(JAVA_FLOAT, 2, i);
            s.setAtIndex(JAVA_FLOAT, 3, raan);
            s.setAtIndex(JAVA_FLOAT, 4, argp);
            s.setAtIndex(JAVA_FLOAT, 5, nu);
        }
    }

    /**
     * Result or input struct rm_orbit_equinoctial.
     *
     * @param p the field p
     * @param f the field f
     * @param g the field g
     * @param h the field h
     * @param k the field k
     * @param l the field l
     */
    public record Equinoctial(double p, double f, double g, double h, double k, double l) {
        static Equinoctial read(MemorySegment s) {
            return new Equinoctial(s.getAtIndex(JAVA_DOUBLE, 0), s.getAtIndex(JAVA_DOUBLE, 1), s.getAtIndex(JAVA_DOUBLE, 2), s.getAtIndex(JAVA_DOUBLE, 3), s.getAtIndex(JAVA_DOUBLE, 4), s.getAtIndex(JAVA_DOUBLE, 5));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_DOUBLE, 0, p);
            s.setAtIndex(JAVA_DOUBLE, 1, f);
            s.setAtIndex(JAVA_DOUBLE, 2, g);
            s.setAtIndex(JAVA_DOUBLE, 3, h);
            s.setAtIndex(JAVA_DOUBLE, 4, k);
            s.setAtIndex(JAVA_DOUBLE, 5, l);
        }
    }

    /**
     * Result or input struct rm_orbit_equinoctial_f32.
     *
     * @param p the field p
     * @param f the field f
     * @param g the field g
     * @param h the field h
     * @param k the field k
     * @param l the field l
     */
    public record EquinoctialF32(float p, float f, float g, float h, float k, float l) {
        static EquinoctialF32 read(MemorySegment s) {
            return new EquinoctialF32(s.getAtIndex(JAVA_FLOAT, 0), s.getAtIndex(JAVA_FLOAT, 1), s.getAtIndex(JAVA_FLOAT, 2), s.getAtIndex(JAVA_FLOAT, 3), s.getAtIndex(JAVA_FLOAT, 4), s.getAtIndex(JAVA_FLOAT, 5));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_FLOAT, 0, p);
            s.setAtIndex(JAVA_FLOAT, 1, f);
            s.setAtIndex(JAVA_FLOAT, 2, g);
            s.setAtIndex(JAVA_FLOAT, 3, h);
            s.setAtIndex(JAVA_FLOAT, 4, k);
            s.setAtIndex(JAVA_FLOAT, 5, l);
        }
    }

    /**
     * Result or input struct rm_orbit_lambert_result.
     *
     * @param v1x the field v1x
     * @param v1y the field v1y
     * @param v1z the field v1z
     * @param v2x the field v2x
     * @param v2y the field v2y
     * @param v2z the field v2z
     */
    public record LambertResult(double v1x, double v1y, double v1z, double v2x, double v2y, double v2z) {
        static LambertResult read(MemorySegment s) {
            return new LambertResult(s.getAtIndex(JAVA_DOUBLE, 0), s.getAtIndex(JAVA_DOUBLE, 1), s.getAtIndex(JAVA_DOUBLE, 2), s.getAtIndex(JAVA_DOUBLE, 3), s.getAtIndex(JAVA_DOUBLE, 4), s.getAtIndex(JAVA_DOUBLE, 5));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_DOUBLE, 0, v1x);
            s.setAtIndex(JAVA_DOUBLE, 1, v1y);
            s.setAtIndex(JAVA_DOUBLE, 2, v1z);
            s.setAtIndex(JAVA_DOUBLE, 3, v2x);
            s.setAtIndex(JAVA_DOUBLE, 4, v2y);
            s.setAtIndex(JAVA_DOUBLE, 5, v2z);
        }
    }

    /**
     * Result or input struct rm_orbit_lambert_result_f32.
     *
     * @param v1x the field v1x
     * @param v1y the field v1y
     * @param v1z the field v1z
     * @param v2x the field v2x
     * @param v2y the field v2y
     * @param v2z the field v2z
     */
    public record LambertResultF32(float v1x, float v1y, float v1z, float v2x, float v2y, float v2z) {
        static LambertResultF32 read(MemorySegment s) {
            return new LambertResultF32(s.getAtIndex(JAVA_FLOAT, 0), s.getAtIndex(JAVA_FLOAT, 1), s.getAtIndex(JAVA_FLOAT, 2), s.getAtIndex(JAVA_FLOAT, 3), s.getAtIndex(JAVA_FLOAT, 4), s.getAtIndex(JAVA_FLOAT, 5));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_FLOAT, 0, v1x);
            s.setAtIndex(JAVA_FLOAT, 1, v1y);
            s.setAtIndex(JAVA_FLOAT, 2, v1z);
            s.setAtIndex(JAVA_FLOAT, 3, v2x);
            s.setAtIndex(JAVA_FLOAT, 4, v2y);
            s.setAtIndex(JAVA_FLOAT, 5, v2z);
        }
    }

    /**
     * Result or input struct rm_orbit_hohmann_result.
     *
     * @param dv1 the field dv1
     * @param dv2 the field dv2
     * @param tof the field tof
     */
    public record HohmannResult(double dv1, double dv2, double tof) {
        static HohmannResult read(MemorySegment s) {
            return new HohmannResult(s.getAtIndex(JAVA_DOUBLE, 0), s.getAtIndex(JAVA_DOUBLE, 1), s.getAtIndex(JAVA_DOUBLE, 2));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_DOUBLE, 0, dv1);
            s.setAtIndex(JAVA_DOUBLE, 1, dv2);
            s.setAtIndex(JAVA_DOUBLE, 2, tof);
        }
    }

    /**
     * Result or input struct rm_orbit_hohmann_result_f32.
     *
     * @param dv1 the field dv1
     * @param dv2 the field dv2
     * @param tof the field tof
     */
    public record HohmannResultF32(float dv1, float dv2, float tof) {
        static HohmannResultF32 read(MemorySegment s) {
            return new HohmannResultF32(s.getAtIndex(JAVA_FLOAT, 0), s.getAtIndex(JAVA_FLOAT, 1), s.getAtIndex(JAVA_FLOAT, 2));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_FLOAT, 0, dv1);
            s.setAtIndex(JAVA_FLOAT, 1, dv2);
            s.setAtIndex(JAVA_FLOAT, 2, tof);
        }
    }

    /**
     * Result or input struct rm_orbit_bielliptic_result.
     *
     * @param dv1 the field dv1
     * @param dv2 the field dv2
     * @param dv3 the field dv3
     * @param tof the field tof
     */
    public record BiellipticResult(double dv1, double dv2, double dv3, double tof) {
        static BiellipticResult read(MemorySegment s) {
            return new BiellipticResult(s.getAtIndex(JAVA_DOUBLE, 0), s.getAtIndex(JAVA_DOUBLE, 1), s.getAtIndex(JAVA_DOUBLE, 2), s.getAtIndex(JAVA_DOUBLE, 3));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_DOUBLE, 0, dv1);
            s.setAtIndex(JAVA_DOUBLE, 1, dv2);
            s.setAtIndex(JAVA_DOUBLE, 2, dv3);
            s.setAtIndex(JAVA_DOUBLE, 3, tof);
        }
    }

    /**
     * Result or input struct rm_orbit_bielliptic_result_f32.
     *
     * @param dv1 the field dv1
     * @param dv2 the field dv2
     * @param dv3 the field dv3
     * @param tof the field tof
     */
    public record BiellipticResultF32(float dv1, float dv2, float dv3, float tof) {
        static BiellipticResultF32 read(MemorySegment s) {
            return new BiellipticResultF32(s.getAtIndex(JAVA_FLOAT, 0), s.getAtIndex(JAVA_FLOAT, 1), s.getAtIndex(JAVA_FLOAT, 2), s.getAtIndex(JAVA_FLOAT, 3));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_FLOAT, 0, dv1);
            s.setAtIndex(JAVA_FLOAT, 1, dv2);
            s.setAtIndex(JAVA_FLOAT, 2, dv3);
            s.setAtIndex(JAVA_FLOAT, 3, tof);
        }
    }

    /**
     * Result or input struct rm_orbit_j2_rates_result.
     *
     * @param raanDot the field raanDot
     * @param argpDot the field argpDot
     * @param meanAnomalyDot the field meanAnomalyDot
     */
    public record J2RatesResult(double raanDot, double argpDot, double meanAnomalyDot) {
        static J2RatesResult read(MemorySegment s) {
            return new J2RatesResult(s.getAtIndex(JAVA_DOUBLE, 0), s.getAtIndex(JAVA_DOUBLE, 1), s.getAtIndex(JAVA_DOUBLE, 2));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_DOUBLE, 0, raanDot);
            s.setAtIndex(JAVA_DOUBLE, 1, argpDot);
            s.setAtIndex(JAVA_DOUBLE, 2, meanAnomalyDot);
        }
    }

    /**
     * Result or input struct rm_orbit_j2_rates_result_f32.
     *
     * @param raanDot the field raanDot
     * @param argpDot the field argpDot
     * @param meanAnomalyDot the field meanAnomalyDot
     */
    public record J2RatesResultF32(float raanDot, float argpDot, float meanAnomalyDot) {
        static J2RatesResultF32 read(MemorySegment s) {
            return new J2RatesResultF32(s.getAtIndex(JAVA_FLOAT, 0), s.getAtIndex(JAVA_FLOAT, 1), s.getAtIndex(JAVA_FLOAT, 2));
        }

        void write(MemorySegment s) {
            s.setAtIndex(JAVA_FLOAT, 0, raanDot);
            s.setAtIndex(JAVA_FLOAT, 1, argpDot);
            s.setAtIndex(JAVA_FLOAT, 2, meanAnomalyDot);
        }
    }

    /**
     * Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.
     *
     * @param eccentricAnomaly eccentric anomaly in rad; any finite value
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @return True anomaly in rad, with full turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double trueFromEccentric(double eccentricAnomaly, double e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_from_eccentric",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(eccentricAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.
     *
     * @param eccentricAnomaly eccentric anomaly in rad; any finite value
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @return True anomaly in rad, with full turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float trueFromEccentric(float eccentricAnomaly, float e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_from_eccentric_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(eccentricAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.
     *
     * @param trueAnomaly true anomaly in rad; any finite value
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @return Eccentric anomaly in rad, with full turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double eccentricFromTrue(double trueAnomaly, double e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_eccentric_from_true",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(trueAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.
     *
     * @param trueAnomaly true anomaly in rad; any finite value
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @return Eccentric anomaly in rad, with full turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float eccentricFromTrue(float trueAnomaly, float e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_eccentric_from_true_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(trueAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Turns an oval path location into a time coordinate. Use it to connect that location to time.
     *
     * @param eccentricAnomaly eccentric anomaly in rad; any finite value
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @return Elliptic mean anomaly in rad, with full turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double meanFromEccentric(double eccentricAnomaly, double e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_mean_from_eccentric",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(eccentricAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Turns an oval path location into a time coordinate. Use it to connect that location to time.
     *
     * @param eccentricAnomaly eccentric anomaly in rad; any finite value
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @return Elliptic mean anomaly in rad, with full turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float meanFromEccentric(float eccentricAnomaly, float e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_mean_from_eccentric_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(eccentricAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.
     *
     * @param hyperbolicAnomaly dimensionless hyperbolic anomaly; any finite value
     * @param e dimensionless eccentricity; finite and greater than one
     * @return True anomaly in rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double trueFromHyperbolic(double hyperbolicAnomaly, double e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_from_hyperbolic",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(hyperbolicAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.
     *
     * @param hyperbolicAnomaly dimensionless hyperbolic anomaly; any finite value
     * @param e dimensionless eccentricity; finite and greater than one
     * @return True anomaly in rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float trueFromHyperbolic(float hyperbolicAnomaly, float e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_from_hyperbolic_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(hyperbolicAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.
     *
     * @param trueAnomaly true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value
     * @param e dimensionless eccentricity; finite and greater than one
     * @return Dimensionless hyperbolic anomaly
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double hyperbolicFromTrue(double trueAnomaly, double e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_hyperbolic_from_true",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(trueAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.
     *
     * @param trueAnomaly true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value
     * @param e dimensionless eccentricity; finite and greater than one
     * @return Dimensionless hyperbolic anomaly
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float hyperbolicFromTrue(float trueAnomaly, float e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_hyperbolic_from_true_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(trueAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.
     *
     * @param hyperbolicAnomaly dimensionless hyperbolic anomaly; any finite value
     * @param e dimensionless eccentricity; finite and greater than one
     * @return Dimensionless hyperbolic mean anomaly
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double meanFromHyperbolic(double hyperbolicAnomaly, double e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_mean_from_hyperbolic",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(hyperbolicAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.
     *
     * @param hyperbolicAnomaly dimensionless hyperbolic anomaly; any finite value
     * @param e dimensionless eccentricity; finite and greater than one
     * @return Dimensionless hyperbolic mean anomaly
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float meanFromHyperbolic(float hyperbolicAnomaly, float e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_mean_from_hyperbolic_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(hyperbolicAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.
     *
     * @param meanAnomaly elliptic mean anomaly in rad; any finite value
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @return Eccentric anomaly in rad, with full turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double eccentricFromMean(double meanAnomaly, double e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_eccentric_from_mean",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(meanAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.
     *
     * @param meanAnomaly elliptic mean anomaly in rad; any finite value
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @return Eccentric anomaly in rad, with full turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float eccentricFromMean(float meanAnomaly, float e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_eccentric_from_mean_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(meanAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.
     *
     * @param meanAnomaly dimensionless hyperbolic mean anomaly; any finite value
     * @param e dimensionless eccentricity; finite and greater than one
     * @return Dimensionless hyperbolic anomaly
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double hyperbolicFromMean(double meanAnomaly, double e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_hyperbolic_from_mean",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(meanAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.
     *
     * @param meanAnomaly dimensionless hyperbolic mean anomaly; any finite value
     * @param e dimensionless eccentricity; finite and greater than one
     * @return Dimensionless hyperbolic anomaly
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float hyperbolicFromMean(float meanAnomaly, float e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_hyperbolic_from_mean_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(meanAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.
     *
     * @param meanAnomaly dimensionless parabolic mean anomaly from Barker's equation; any finite value
     * @return True anomaly in rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double trueFromParabolicMean(double meanAnomaly) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_from_parabolic_mean",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(meanAnomaly, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.
     *
     * @param meanAnomaly dimensionless parabolic mean anomaly from Barker's equation; any finite value
     * @return True anomaly in rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float trueFromParabolicMean(float meanAnomaly) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_from_parabolic_mean_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(meanAnomaly, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.
     *
     * @param trueAnomaly true anomaly, with magnitude less than mathematical pi in rad; any finite value
     * @return Dimensionless parabolic mean anomaly
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double parabolicMeanFromTrue(double trueAnomaly) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_parabolic_mean_from_true",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(trueAnomaly, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.
     *
     * @param trueAnomaly true anomaly, with magnitude less than mathematical pi in rad; any finite value
     * @return Dimensionless parabolic mean anomaly
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float parabolicMeanFromTrue(float trueAnomaly) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_parabolic_mean_from_true_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(trueAnomaly, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.
     *
     * @param meanAnomaly finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola
     * @param e dimensionless eccentricity; finite and at least zero
     * @return True anomaly in rad; full turns are retained for an ellipse
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double trueFromMean(double meanAnomaly, double e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_from_mean",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(meanAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.
     *
     * @param meanAnomaly finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola
     * @param e dimensionless eccentricity; finite and at least zero
     * @return True anomaly in rad; full turns are retained for an ellipse
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float trueFromMean(float meanAnomaly, float e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_from_mean_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(meanAnomaly, e, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
     *
     * @param psi dimensionless universal-variable argument `alpha * chi^2`; any finite value
     * @return Dimensionless helper value; at zero the value is one half
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double stumpffC2(double psi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_stumpff_c2",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(psi, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
     *
     * @param psi dimensionless universal-variable argument `alpha * chi^2`; any finite value
     * @return Dimensionless helper value; at zero the value is one half
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float stumpffC2(float psi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_stumpff_c2_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(psi, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
     *
     * @param psi dimensionless universal-variable argument `alpha * chi^2`; any finite value
     * @return Dimensionless helper value; at zero the value is one sixth
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double stumpffC3(double psi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_stumpff_c3",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(psi, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
     *
     * @param psi dimensionless universal-variable argument `alpha * chi^2`; any finite value
     * @return Dimensionless helper value; at zero the value is one sixth
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float stumpffC3(float psi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_stumpff_c3_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(psi, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.
     *
     * @param elements classical input, with the fields and limits above
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return A state with position in `L` and velocity in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static State classicalToState(Classical elements, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_classical_to_state",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(elementsSeg, mu, out, detail);
            Native.check(status, detail);
            return State.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.
     *
     * @param elements classical input, with the fields and limits above
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return A state with position in `L` and velocity in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static StateF32 classicalToState(ClassicalF32 elements, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_classical_to_state_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(elementsSeg, mu, out, detail);
            Native.check(status, detail);
            return StateF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.
     *
     * @param state state input, with the fields and limits above
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Classical elements with the units and principal angle ranges above
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Classical stateToClassical(State state, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_state_to_classical",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(stateSeg, mu, out, detail);
            Native.check(status, detail);
            return Classical.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.
     *
     * @param state state input, with the fields and limits above
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Classical elements with the units and principal angle ranges above
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static ClassicalF32 stateToClassical(StateF32 state, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_state_to_classical_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(stateSeg, mu, out, detail);
            Native.check(status, detail);
            return ClassicalF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.
     *
     * @param elements equinoctial input, with the fields and limits above
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return A state with position in `L` and velocity in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static State equinoctialToState(Equinoctial elements, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_equinoctial_to_state",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(elementsSeg, mu, out, detail);
            Native.check(status, detail);
            return State.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.
     *
     * @param elements equinoctial input, with the fields and limits above
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return A state with position in `L` and velocity in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static StateF32 equinoctialToState(EquinoctialF32 elements, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_equinoctial_to_state_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(elementsSeg, mu, out, detail);
            Native.check(status, detail);
            return StateF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.
     *
     * @param state state input, with the fields and limits above
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Equinoctial stateToEquinoctial(State state, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_state_to_equinoctial",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(stateSeg, mu, out, detail);
            Native.check(status, detail);
            return Equinoctial.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.
     *
     * @param state state input, with the fields and limits above
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static EquinoctialF32 stateToEquinoctial(StateF32 state, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_state_to_equinoctial_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(stateSeg, mu, out, detail);
            Native.check(status, detail);
            return EquinoctialF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.
     *
     * @param elements classical input, with the fields and limits above
     * @return Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Equinoctial classicalToEquinoctial(Classical elements) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_classical_to_equinoctial",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS)).invoke(elementsSeg, out, detail);
            Native.check(status, detail);
            return Equinoctial.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.
     *
     * @param elements classical input, with the fields and limits above
     * @return Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static EquinoctialF32 classicalToEquinoctial(ClassicalF32 elements) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_classical_to_equinoctial_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS)).invoke(elementsSeg, out, detail);
            Native.check(status, detail);
            return EquinoctialF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.
     *
     * @param elements equinoctial input, with the fields and limits above
     * @return Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Classical equinoctialToClassical(Equinoctial elements) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_equinoctial_to_classical",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS)).invoke(elementsSeg, out, detail);
            Native.check(status, detail);
            return Classical.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.
     *
     * @param elements equinoctial input, with the fields and limits above
     * @return Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static ClassicalF32 equinoctialToClassical(EquinoctialF32 elements) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_equinoctial_to_classical_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS)).invoke(elementsSeg, out, detail);
            Native.check(status, detail);
            return ClassicalF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.
     *
     * @param state state input, with the fields and limits above
     * @param dt time step in `t`; finite, with either sign or zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return A state with position in `L` and velocity in `L/t`, in the input frame
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static State propagate(State state, double dt, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_propagate",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(stateSeg, dt, mu, out, detail);
            Native.check(status, detail);
            return State.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.
     *
     * @param state state input, with the fields and limits above
     * @param dt time step in `t`; finite, with either sign or zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return A state with position in `L` and velocity in `L/t`, in the input frame
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static StateF32 propagate(StateF32 state, float dt, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_propagate_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(stateSeg, dt, mu, out, detail);
            Native.check(status, detail);
            return StateF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.
     *
     * @param a semi-major axis in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
     * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
     * @return `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static J2RatesResult j2Rates(double a, double e, double i, double mu, double j2, double rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(3 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_j2_rates",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(a, e, i, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return J2RatesResult.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.
     *
     * @param a semi-major axis in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
     * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
     * @return `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static J2RatesResultF32 j2Rates(float a, float e, float i, float mu, float j2, float rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(3 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_j2_rates_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(a, e, i, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return J2RatesResultF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.
     *
     * @param r1 starting circular radius in `L`; finite and greater than zero
     * @param r2 ending circular radius in `L`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static HohmannResult hohmann(double r1, double r2, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(3 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_hohmann",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(r1, r2, mu, out, detail);
            Native.check(status, detail);
            return HohmannResult.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.
     *
     * @param r1 starting circular radius in `L`; finite and greater than zero
     * @param r2 ending circular radius in `L`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static HohmannResultF32 hohmann(float r1, float r2, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(3 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_hohmann_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(r1, r2, mu, out, detail);
            Native.check(status, detail);
            return HohmannResultF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.
     *
     * @param r1 starting circular radius in `L`; finite and greater than zero
     * @param rb intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`
     * @param r2 ending circular radius in `L`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static BiellipticResult bielliptic(double r1, double rb, double r2, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_bielliptic",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(r1, rb, r2, mu, out, detail);
            Native.check(status, detail);
            return BiellipticResult.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.
     *
     * @param r1 starting circular radius in `L`; finite and greater than zero
     * @param rb intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`
     * @param r2 ending circular radius in `L`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static BiellipticResultF32 bielliptic(float r1, float rb, float r2, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_bielliptic_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(r1, rb, r2, mu, out, detail);
            Native.check(status, detail);
            return BiellipticResultF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.
     *
     * @param v speed before and after the turn in `L/t`; finite and at least zero
     * @param angle angle between the old and new velocity directions in rad; finite in `[0, pi]`
     * @return Nonnegative delta-v magnitude in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double planeChange(double v, double angle) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_plane_change",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(v, angle, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.
     *
     * @param v speed before and after the turn in `L/t`; finite and at least zero
     * @param angle angle between the old and new velocity directions in rad; finite in `[0, pi]`
     * @return Nonnegative delta-v magnitude in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float planeChange(float v, float angle) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_plane_change_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(v, angle, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.
     *
     * @param v1 speed before the burn in `L/t`; finite and at least zero
     * @param v2 speed after the burn in `L/t`; finite and at least zero
     * @param angle angle between the old and new velocity directions in rad; finite in `[0, pi]`
     * @return Nonnegative delta-v magnitude in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double combinedPlaneChange(double v1, double v2, double angle) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_combined_plane_change",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(v1, v2, angle, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.
     *
     * @param v1 speed before the burn in `L/t`; finite and at least zero
     * @param v2 speed after the burn in `L/t`; finite and at least zero
     * @param angle angle between the old and new velocity directions in rad; finite in `[0, pi]`
     * @return Nonnegative delta-v magnitude in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float combinedPlaneChange(float v1, float v2, float angle) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_combined_plane_change_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(v1, v2, angle, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.
     *
     * @param r0 starting radius in `L`; finite and greater than zero
     * @param rv0 starting position dot velocity in `L^2/t`; any finite value
     * @param alpha reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value
     * @param dt time step in `t`; finite, with either sign or zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Universal anomaly `chi` in `sqrt(L)`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double universalAnomaly(double r0, double rv0, double alpha, double dt, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_universal_anomaly",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(r0, rv0, alpha, dt, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.
     *
     * @param r0 starting radius in `L`; finite and greater than zero
     * @param rv0 starting position dot velocity in `L^2/t`; any finite value
     * @param alpha reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value
     * @param dt time step in `t`; finite, with either sign or zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Universal anomaly `chi` in `sqrt(L)`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float universalAnomaly(float r0, float rv0, float alpha, float dt, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_universal_anomaly_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(r0, rv0, alpha, dt, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.
     *
     * @param a semi-major axis in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @param raanDot desired node longitude rate in `rad/t`; any finite value
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
     * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
     * @return Inclination in `[0, pi]` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double sunSynchronousInclination(double a, double e, double raanDot, double mu, double j2, double rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_sun_synchronous_inclination",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(a, e, raanDot, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.
     *
     * @param a semi-major axis in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @param raanDot desired node longitude rate in `rad/t`; any finite value
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
     * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
     * @return Inclination in `[0, pi]` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float sunSynchronousInclination(float a, float e, float raanDot, float mu, float j2, float rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_sun_synchronous_inclination_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(a, e, raanDot, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param tof travel time in `t`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static LambertResult lambert(double[] r1, double[] r2, double tof, double mu, Direction direction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, tof, mu, direction.code(), out, detail);
            Native.check(status, detail);
            return LambertResult.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param tof travel time in `t`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static LambertResultF32 lambert(float[] r1, float[] r2, float tof, float mu, Direction direction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, tof, mu, direction.code(), out, detail);
            Native.check(status, detail);
            return LambertResultF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.
     *
     * @param a semi-major axis in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
     * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
     * @return Node-to-node period in `t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double nodalPeriod(double a, double e, double i, double mu, double j2, double rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_nodal_period",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(a, e, i, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.
     *
     * @param a semi-major axis in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
     * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
     * @return Node-to-node period in `t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float nodalPeriod(float a, float e, float i, float mu, float j2, float rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_nodal_period_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(a, e, i, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.
     *
     * @param a semi-major axis in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
     * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
     * @return Periapsis rotation period in `t`, using the magnitude of its rate
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double apsidalPeriod(double a, double e, double i, double mu, double j2, double rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_apsidal_period",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(a, e, i, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.
     *
     * @param a semi-major axis in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
     * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
     * @return Periapsis rotation period in `t`, using the magnitude of its rate
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float apsidalPeriod(float a, float e, float i, float mu, float j2, float rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_apsidal_period_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(a, e, i, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.
     *
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
     * @param raanDot desired node longitude rate in `rad/t`; any finite value
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
     * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
     * @return Semi-major axis in `L`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double sunSynchronousSemiMajorAxis(double e, double i, double raanDot, double mu, double j2, double rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_sun_synchronous_semi_major_axis",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(e, i, raanDot, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.
     *
     * @param e dimensionless eccentricity; finite in `[0, 1)`
     * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
     * @param raanDot desired node longitude rate in `rad/t`; any finite value
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
     * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
     * @return Semi-major axis in `L`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float sunSynchronousSemiMajorAxis(float e, float i, float raanDot, float mu, float j2, float rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_sun_synchronous_semi_major_axis_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(e, i, raanDot, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.
     *
     * @param p semi-latus rectum in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite and at least zero
     * @param nu1 starting true anomaly in rad; any finite value
     * @param nu2 ending true anomaly in rad; any finite value
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Time in `t`; in `[0, period)` for an ellipse, and signed for an open path
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double timeOfFlight(double p, double e, double nu1, double nu2, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_time_of_flight",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(p, e, nu1, nu2, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.
     *
     * @param p semi-latus rectum in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite and at least zero
     * @param nu1 starting true anomaly in rad; any finite value
     * @param nu2 ending true anomaly in rad; any finite value
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Time in `t`; in `[0, period)` for an ellipse, and signed for an open path
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float timeOfFlight(float p, float e, float nu1, float nu2, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_time_of_flight_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(p, e, nu1, nu2, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the direction to a body after a time step. Use it when you know its path and starting direction.
     *
     * @param p semi-latus rectum in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite and at least zero
     * @param nu0 starting true anomaly in rad; any finite value
     * @param dt time step in `t`; finite, with either sign or zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return True anomaly in `(-pi, pi]` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double trueAtTime(double p, double e, double nu0, double dt, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_at_time",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(p, e, nu0, dt, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the direction to a body after a time step. Use it when you know its path and starting direction.
     *
     * @param p semi-latus rectum in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite and at least zero
     * @param nu0 starting true anomaly in rad; any finite value
     * @param dt time step in `t`; finite, with either sign or zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return True anomaly in `(-pi, pi]` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float trueAtTime(float p, float e, float nu0, float dt, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_at_time_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(p, e, nu0, dt, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.
     *
     * @param r starting circular radius in `L`; finite and greater than zero
     * @param vInf speed remaining far from the central body in `L/t`; finite and at least zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Departure delta-v magnitude in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double departureDeltaV(double r, double vInf, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_departure_delta_v",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(r, vInf, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.
     *
     * @param r starting circular radius in `L`; finite and greater than zero
     * @param vInf speed remaining far from the central body in `L/t`; finite and at least zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Departure delta-v magnitude in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float departureDeltaV(float r, float vInf, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_departure_delta_v_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(r, vInf, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.
     *
     * @param r1 starting circular radius in `L`; finite and greater than zero
     * @param r2 target circular radius in `L`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Target lead angle in rad, without wrapping; a negative value means the target is behind
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double rendezvousPhaseAngle(double r1, double r2, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_rendezvous_phase_angle",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(r1, r2, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.
     *
     * @param r1 starting circular radius in `L`; finite and greater than zero
     * @param r2 target circular radius in `L`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Target lead angle in rad, without wrapping; a negative value means the target is behind
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float rendezvousPhaseAngle(float r1, float r2, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_rendezvous_phase_angle_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(r1, r2, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.
     *
     * @param r circular radius in `L`; finite and greater than zero
     * @param phase target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period
     * @param revs temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static HohmannResult phasing(double r, double phase, int revs, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            Native.unsigned("revs", revs);
            MemorySegment out = arena.allocate(3 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_phasing",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(r, phase, revs, mu, out, detail);
            Native.check(status, detail);
            return HohmannResult.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.
     *
     * @param r circular radius in `L`; finite and greater than zero
     * @param phase target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period
     * @param revs temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static HohmannResultF32 phasing(float r, float phase, int revs, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            Native.unsigned("revs", revs);
            MemorySegment out = arena.allocate(3 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_phasing_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(r, phase, revs, mu, out, detail);
            Native.check(status, detail);
            return HohmannResultF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.
     *
     * @param e dimensionless eccentricity; finite and at least zero
     * @param nu true anomaly in rad; any finite value
     * @return Flight-path angle in rad; positive for motion away from the centre
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double flightPathAngle(double e, double nu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_flight_path_angle",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(e, nu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.
     *
     * @param e dimensionless eccentricity; finite and at least zero
     * @param nu true anomaly in rad; any finite value
     * @return Flight-path angle in rad; positive for motion away from the centre
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float flightPathAngle(float e, float nu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_flight_path_angle_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(e, nu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.
     *
     * @param p semi-latus rectum in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite and at least zero
     * @param nu true anomaly in rad; any finite value
     * @return Radius in `L`, measured from the centre rather than the surface
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double radiusAtTrue(double p, double e, double nu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_radius_at_true",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(p, e, nu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.
     *
     * @param p semi-latus rectum in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite and at least zero
     * @param nu true anomaly in rad; any finite value
     * @return Radius in `L`, measured from the centre rather than the surface
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float radiusAtTrue(float p, float e, float nu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_radius_at_true_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(p, e, nu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.
     *
     * @param p semi-latus rectum in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite and at least zero
     * @param nu true anomaly in rad; any finite value
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Speed in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double speedAtTrue(double p, double e, double nu, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_speed_at_true",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(p, e, nu, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.
     *
     * @param p semi-latus rectum in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite and at least zero
     * @param nu true anomaly in rad; any finite value
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Speed in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float speedAtTrue(float p, float e, float nu, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_speed_at_true_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(p, e, nu, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.
     *
     * @param p semi-latus rectum in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite and at least zero
     * @param r required radius in `L`; finite and greater than zero
     * @return Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double trueAtRadius(double p, double e, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_at_radius",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(p, e, r, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.
     *
     * @param p semi-latus rectum in `L`; finite and greater than zero
     * @param e dimensionless eccentricity; finite and at least zero
     * @param r required radius in `L`; finite and greater than zero
     * @return Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float trueAtRadius(float p, float e, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_at_radius_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(p, e, r, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.
     *
     * @param f the argument f
     * @param g the argument g
     * @param trueLongitude true longitude in rad; any finite value
     * @return Mean longitude in `[0, 2 pi)` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double meanLongitudeFromTrue(double f, double g, double trueLongitude) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_mean_longitude_from_true",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(f, g, trueLongitude, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.
     *
     * @param f the argument f
     * @param g the argument g
     * @param trueLongitude true longitude in rad; any finite value
     * @return Mean longitude in `[0, 2 pi)` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float meanLongitudeFromTrue(float f, float g, float trueLongitude) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_mean_longitude_from_true_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(f, g, trueLongitude, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.
     *
     * @param f the argument f
     * @param g the argument g
     * @param meanLongitude mean longitude in rad; any finite value
     * @return Eccentric longitude in `[0, 2 pi)` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double eccentricLongitudeFromMean(double f, double g, double meanLongitude) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_eccentric_longitude_from_mean",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(f, g, meanLongitude, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.
     *
     * @param f the argument f
     * @param g the argument g
     * @param meanLongitude mean longitude in rad; any finite value
     * @return Eccentric longitude in `[0, 2 pi)` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float eccentricLongitudeFromMean(float f, float g, float meanLongitude) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_eccentric_longitude_from_mean_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(f, g, meanLongitude, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.
     *
     * @param f the argument f
     * @param g the argument g
     * @param meanLongitude mean longitude in rad; any finite value
     * @return True longitude in `[0, 2 pi)` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double trueLongitudeFromMean(double f, double g, double meanLongitude) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_longitude_from_mean",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(f, g, meanLongitude, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.
     *
     * @param f the argument f
     * @param g the argument g
     * @param meanLongitude mean longitude in rad; any finite value
     * @return True longitude in `[0, 2 pi)` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float trueLongitudeFromMean(float f, float g, float meanLongitude) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_true_longitude_from_mean_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(f, g, meanLongitude, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.
     *
     * @param elements elliptic classical input, with the fields and limits above
     * @param dt time step in `t`; finite, with either sign or zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value
     * @param rEq central body equatorial radius in `L`; finite and greater than zero
     * @return Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Classical propagateJ2Secular(Classical elements, double dt, double mu, double j2, double rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_propagate_j2_secular",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(elementsSeg, dt, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return Classical.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.
     *
     * @param elements elliptic classical input, with the fields and limits above
     * @param dt time step in `t`; finite, with either sign or zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param j2 dimensionless bulge coefficient; any finite value
     * @param rEq central body equatorial radius in `L`; finite and greater than zero
     * @return Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static ClassicalF32 propagateJ2Secular(ClassicalF32 elements, float dt, float mu, float j2, float rEq) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_propagate_j2_secular_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(elementsSeg, dt, mu, j2, rEq, out, detail);
            Native.check(status, detail);
            return ClassicalF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Adds two directed amounts. Use it to combine two position changes or two velocity changes.
     *
     * @param a the argument a (an array of 3 numbers)
     * @param b the argument b (an array of 3 numbers)
     * @return Three-part sum in the input unit
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Vector add(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment bSeg = Native.vector(arena, "b", b);
            MemorySegment out = arena.allocate(3 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_add",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS)).invoke(aSeg, bSeg, out, detail);
            Native.check(status, detail);
            return Vector.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Adds two directed amounts. Use it to combine two position changes or two velocity changes.
     *
     * @param a the argument a (an array of 3 numbers)
     * @param b the argument b (an array of 3 numbers)
     * @return Three-part sum in the input unit
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static VectorF32 add(float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment bSeg = Native.vector(arena, "b", b);
            MemorySegment out = arena.allocate(3 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_add_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS)).invoke(aSeg, bSeg, out, detail);
            Native.check(status, detail);
            return VectorF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the directed change from one amount to another. Use the new vector first and the old vector second.
     *
     * @param a the argument a (an array of 3 numbers)
     * @param b the argument b (an array of 3 numbers)
     * @return Three-part difference in the input unit
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Vector sub(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment bSeg = Native.vector(arena, "b", b);
            MemorySegment out = arena.allocate(3 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_sub",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS)).invoke(aSeg, bSeg, out, detail);
            Native.check(status, detail);
            return Vector.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the directed change from one amount to another. Use the new vector first and the old vector second.
     *
     * @param a the argument a (an array of 3 numbers)
     * @param b the argument b (an array of 3 numbers)
     * @return Three-part difference in the input unit
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static VectorF32 sub(float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment bSeg = Native.vector(arena, "b", b);
            MemorySegment out = arena.allocate(3 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_sub_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS)).invoke(aSeg, bSeg, out, detail);
            Native.check(status, detail);
            return VectorF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.
     *
     * @param s multiplier; any float value, with the unit needed for the calculation
     * @param a three-part vector; any float parts in a common unit. (an array of 3 numbers)
     * @return A vector whose unit is the product of the input units
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Vector scale(double s, double[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment out = arena.allocate(3 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_scale",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS)).invoke(s, aSeg, out, detail);
            Native.check(status, detail);
            return Vector.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.
     *
     * @param s multiplier; any float value, with the unit needed for the calculation
     * @param a three-part vector; any float parts in a common unit. (an array of 3 numbers)
     * @return A vector whose unit is the product of the input units
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static VectorF32 scale(float s, float[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment out = arena.allocate(3 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_scale_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS, ADDRESS)).invoke(s, aSeg, out, detail);
            Native.check(status, detail);
            return VectorF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.
     *
     * @param a the argument a (an array of 3 numbers)
     * @param b the argument b (an array of 3 numbers)
     * @return One number with the product of the input units
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double dot(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment bSeg = Native.vector(arena, "b", b);
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_dot",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS)).invoke(aSeg, bSeg, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.
     *
     * @param a the argument a (an array of 3 numbers)
     * @param b the argument b (an array of 3 numbers)
     * @return One number with the product of the input units
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float dot(float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment bSeg = Native.vector(arena, "b", b);
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_dot_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS)).invoke(aSeg, bSeg, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.
     *
     * @param a the argument a (an array of 3 numbers)
     * @param b the argument b (an array of 3 numbers)
     * @return A perpendicular vector with the product of the input units
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Vector cross(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment bSeg = Native.vector(arena, "b", b);
            MemorySegment out = arena.allocate(3 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_cross",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS)).invoke(aSeg, bSeg, out, detail);
            Native.check(status, detail);
            return Vector.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.
     *
     * @param a the argument a (an array of 3 numbers)
     * @param b the argument b (an array of 3 numbers)
     * @return A perpendicular vector with the product of the input units
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static VectorF32 cross(float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment bSeg = Native.vector(arena, "b", b);
            MemorySegment out = arena.allocate(3 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_cross_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS)).invoke(aSeg, bSeg, out, detail);
            Native.check(status, detail);
            return VectorF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.
     *
     * @param a three-part vector with a common unit; no range checks. (an array of 3 numbers)
     * @return Nonnegative vector length in the input unit for finite inputs
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double norm(double[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_norm",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS)).invoke(aSeg, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.
     *
     * @param a three-part vector with a common unit; no range checks. (an array of 3 numbers)
     * @return Nonnegative vector length in the input unit for finite inputs
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float norm(float[] a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.vector(arena, "a", a);
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_norm_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS)).invoke(aSeg, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.
     *
     * @param elements elliptic classical input, with the fields and limits above
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Delaunay classicalToDelaunay(Classical elements, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_classical_to_delaunay",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(elementsSeg, mu, out, detail);
            Native.check(status, detail);
            return Delaunay.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.
     *
     * @param elements elliptic classical input, with the fields and limits above
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static DelaunayF32 classicalToDelaunay(ClassicalF32 elements, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment elementsSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("elements", elements);
            elements.write(elementsSeg);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_classical_to_delaunay_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(elementsSeg, mu, out, detail);
            Native.check(status, detail);
            return DelaunayF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.
     *
     * @param d the argument d
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Classical delaunayToClassical(Delaunay d, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment dSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("d", d);
            d.write(dSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_delaunay_to_classical",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(dSeg, mu, out, detail);
            Native.check(status, detail);
            return Classical.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.
     *
     * @param d the argument d
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static ClassicalF32 delaunayToClassical(DelaunayF32 d, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment dSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("d", d);
            d.write(dSeg);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_delaunay_to_classical_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(dSeg, mu, out, detail);
            Native.check(status, detail);
            return ClassicalF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param tof travel time in `t`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @param revs number of full revolutions; integer in `[0, 4294967295]`, dimensionless
     * @param rightBranch true for the right branch, false for the left branch
     * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static LambertResult lambertMulti(double[] r1, double[] r2, double tof, double mu, Direction direction, int revs, boolean rightBranch) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            Native.unsigned("revs", revs);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_multi",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, tof, mu, direction.code(), revs, (rightBranch ? 1 : 0), out, detail);
            Native.check(status, detail);
            return LambertResult.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param tof travel time in `t`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @param revs number of full revolutions; integer in `[0, 4294967295]`, dimensionless
     * @param rightBranch true for the right branch, false for the left branch
     * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static LambertResultF32 lambertMulti(float[] r1, float[] r2, float tof, float mu, Direction direction, int revs, boolean rightBranch) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            Native.unsigned("revs", revs);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_multi_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, tof, mu, direction.code(), revs, (rightBranch ? 1 : 0), out, detail);
            Native.check(status, detail);
            return LambertResultF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param tof travel time in `t`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static LambertResult lambertIzzo(double[] r1, double[] r2, double tof, double mu, Direction direction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_izzo",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, tof, mu, direction.code(), out, detail);
            Native.check(status, detail);
            return LambertResult.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param tof travel time in `t`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static LambertResultF32 lambertIzzo(float[] r1, float[] r2, float tof, float mu, Direction direction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_izzo_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, tof, mu, direction.code(), out, detail);
            Native.check(status, detail);
            return LambertResultF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param tof travel time in `t`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @param revs number of full revolutions; integer in `[0, 65535]`, dimensionless
     * @param rightBranch true for the right branch, false for the left branch
     * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static LambertResult lambertIzzoMulti(double[] r1, double[] r2, double tof, double mu, Direction direction, int revs, boolean rightBranch) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            Native.unsigned("revs", revs);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_izzo_multi",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, tof, mu, direction.code(), revs, (rightBranch ? 1 : 0), out, detail);
            Native.check(status, detail);
            return LambertResult.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param tof travel time in `t`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @param revs number of full revolutions; integer in `[0, 65535]`, dimensionless
     * @param rightBranch true for the right branch, false for the left branch
     * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static LambertResultF32 lambertIzzoMulti(float[] r1, float[] r2, float tof, float mu, Direction direction, int revs, boolean rightBranch) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            Native.unsigned("revs", revs);
            MemorySegment out = arena.allocate(6 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_izzo_multi_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, tof, mu, direction.code(), revs, (rightBranch ? 1 : 0), out, detail);
            Native.check(status, detail);
            return LambertResultF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @return A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static Pair lambertMinEnergy(double[] r1, double[] r2, double mu, Direction direction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            MemorySegment out = arena.allocate(2 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_min_energy",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, mu, direction.code(), out, detail);
            Native.check(status, detail);
            return Pair.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @return A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static PairF32 lambertMinEnergy(float[] r1, float[] r2, float mu, Direction direction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            MemorySegment out = arena.allocate(2 * 4L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_min_energy_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, mu, direction.code(), out, detail);
            Native.check(status, detail);
            return PairF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @return Parabolic transfer time in `t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double lambertParabolicTime(double[] r1, double[] r2, double mu, Direction direction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_parabolic_time",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, mu, direction.code(), out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.
     *
     * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @param direction the direction of travel
     * @return Parabolic transfer time in `t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float lambertParabolicTime(float[] r1, float[] r2, float mu, Direction direction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment r1Seg = Native.vector(arena, "r1", r1);
            MemorySegment r2Seg = Native.vector(arena, "r2", r2);
            Native.notNull("direction", direction);
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lambert_parabolic_time_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, JAVA_INT, ADDRESS, ADDRESS)).invoke(r1Seg, r2Seg, mu, direction.code(), out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /** Gravity model code for WGS-72, the default of the published SGP4 cases. */
    public static final int GRAVITY_WGS72 = 0;

    /** Gravity model code for WGS-84. */
    public static final int GRAVITY_WGS84 = 1;

    /**
     * The fields of a two-line element set, in the units of the file.
     *
     * @param satnum catalog number
     * @param classification classification character code
     * @param designator launch designator, 8 ASCII characters
     * @param epochYear epoch year with 4 digits
     * @param epochDay epoch day of the year with fraction
     * @param ndot first derivative of the mean motion over 2, in rev/day^2
     * @param nddot second derivative of the mean motion over 6, in rev/day^3
     * @param bstar drag term in 1/earth radii
     * @param ephemerisType ephemeris type digit
     * @param elementNumber element set number
     * @param inclination inclination in degrees
     * @param raan right ascension of the ascending node in degrees
     * @param eccentricity eccentricity
     * @param argPerigee argument of perigee in degrees
     * @param meanAnomaly mean anomaly in degrees
     * @param meanMotion mean motion in revolutions per day
     * @param revNumber revolution number at epoch
     */
    public record Tle(int satnum, int classification, String designator, int epochYear,
            double epochDay, double ndot, double nddot, double bstar, int ephemerisType,
            int elementNumber, double inclination, double raan, double eccentricity,
            double argPerigee, double meanAnomaly, double meanMotion, int revNumber) {
        static final long SIZE = 120;

        static Tle read(MemorySegment s) {
            byte[] d = new byte[8];
            MemorySegment.copy(s, JAVA_BYTE, 5, d, 0, 8);
            return new Tle(s.get(JAVA_INT, 0), s.get(JAVA_BYTE, 4) & 255,
                    new String(d, StandardCharsets.US_ASCII), s.get(JAVA_INT, 16),
                    s.get(JAVA_DOUBLE, 24), s.get(JAVA_DOUBLE, 32), s.get(JAVA_DOUBLE, 40),
                    s.get(JAVA_DOUBLE, 48), s.get(JAVA_BYTE, 56) & 255, s.get(JAVA_INT, 60),
                    s.get(JAVA_DOUBLE, 64), s.get(JAVA_DOUBLE, 72), s.get(JAVA_DOUBLE, 80),
                    s.get(JAVA_DOUBLE, 88), s.get(JAVA_DOUBLE, 96), s.get(JAVA_DOUBLE, 104),
                    s.get(JAVA_INT, 112));
        }

        void write(MemorySegment s) {
            byte[] d = designator == null ? new byte[0] : designator.getBytes(StandardCharsets.US_ASCII);
            for (int i = 0; i < 8; i++) {
                s.set(JAVA_BYTE, 5 + i, i < d.length ? d[i] : (byte) ' ');
            }
            s.set(JAVA_INT, 0, satnum);
            s.set(JAVA_BYTE, 4, (byte) classification);
            s.set(JAVA_INT, 16, epochYear);
            s.set(JAVA_DOUBLE, 24, epochDay);
            s.set(JAVA_DOUBLE, 32, ndot);
            s.set(JAVA_DOUBLE, 40, nddot);
            s.set(JAVA_DOUBLE, 48, bstar);
            s.set(JAVA_BYTE, 56, (byte) ephemerisType);
            s.set(JAVA_INT, 60, elementNumber);
            s.set(JAVA_DOUBLE, 64, inclination);
            s.set(JAVA_DOUBLE, 72, raan);
            s.set(JAVA_DOUBLE, 80, eccentricity);
            s.set(JAVA_DOUBLE, 88, argPerigee);
            s.set(JAVA_DOUBLE, 96, meanAnomaly);
            s.set(JAVA_DOUBLE, 104, meanMotion);
            s.set(JAVA_INT, 112, revNumber);
        }
    }

    /** An initialized SGP4 model. Make it with {@link #sgp4Init}; it holds opaque words. */
    public static final class Sgp4Model {
        private final long[] words;

        Sgp4Model(long[] words) {
            this.words = words;
        }

        long[] words() {
            return words.clone();
        }
    }

    private static MemorySegment text(Arena arena, String name, String line) {
        Native.notNull(name, line);
        byte[] b = line.getBytes(StandardCharsets.UTF_8);
        MemorySegment seg = arena.allocate(Math.max(1, b.length), 1);
        MemorySegment.copy(b, 0, seg, JAVA_BYTE, 0, b.length);
        return seg;
    }

    /**
     * Gives the check digit of a two-line element line. Use it to test a line or to finish one you build.
     *
     * @param line the first 68 characters of the line; no end mark needed
     * @return the digit, 0 to 9
     * @throws OrbitException when the C library rejects the input
     */
    public static int tleChecksum(String line) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment seg = text(arena, "line", line);
            long length = line.getBytes(StandardCharsets.UTF_8).length;
            MemorySegment out = arena.allocate(1, 1);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_tle_checksum",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS)).invoke(seg, length, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_BYTE, 0) & 255;
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Reads the two lines of a two-line element set. Angles stay in degrees and the mean motion in revolutions per day.
     *
     * @param line1 first line, 69 ASCII characters
     * @param line2 second line, 69 ASCII characters
     * @return the fields of the element set
     * @throws OrbitException when a line is not a valid element line
     */
    public static Tle parseTle(String line1, String line2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = text(arena, "line1", line1);
            MemorySegment b = text(arena, "line2", line2);
            long n1 = line1.getBytes(StandardCharsets.UTF_8).length;
            long n2 = line2.getBytes(StandardCharsets.UTF_8).length;
            MemorySegment out = arena.allocate(Tle.SIZE, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_parse_tle",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS)).invoke(a, n1, b, n2, out, detail);
            Native.check(status, detail);
            return Tle.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Prepares a near-Earth SGP4 model from an element set. Use it once, then propagate at many times.
     *
     * @param tle the element set; angles in degrees
     * @param gravity {@link #GRAVITY_WGS72} (default) or {@link #GRAVITY_WGS84}
     * @return the model
     * @throws OrbitException when an element is out of range or the period is 225 minutes or more
     */
    public static Sgp4Model sgp4Init(Tle tle, int gravity) {
        try (Arena arena = Arena.ofConfined()) {
            Native.notNull("tle", tle);
            MemorySegment in = arena.allocate(Tle.SIZE, 8);
            tle.write(in);
            MemorySegment out = arena.allocate(64 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_sgp4_init",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS, ADDRESS)).invoke(in, gravity, out, detail);
            Native.check(status, detail);
            long[] words = new long[64];
            MemorySegment.copy(out, JAVA_LONG, 0, words, 0, 64);
            return new Sgp4Model(words);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives the position and velocity of the satellite in the TEME frame at a time from the element epoch.
     *
     * @param model a model from {@link #sgp4Init}
     * @param minutes minutes from the epoch; any finite value, also negative
     * @return position in km and velocity in km/s
     * @throws OrbitException when the satellite has decayed or the time is not valid
     */
    public static State sgp4Propagate(Sgp4Model model, double minutes) {
        try (Arena arena = Arena.ofConfined()) {
            Native.notNull("model", model);
            MemorySegment in = arena.allocate(64 * 8L, 8);
            MemorySegment.copy(model.words(), 0, in, JAVA_LONG, 0, 64);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_sgp4_propagate",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(in, minutes, out, detail);
            Native.check(status, detail);
            return State.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Propagates the uncertainty of {@code trueFromEccentric}; inputs are independent.
     *
     * @param eccentricAnomaly the measured input eccentric_anomaly
     * @param e the measured input e
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult trueFromEccentric(Measured eccentricAnomaly, Measured e) {
        return Uncertain.run("rm_orbit_true_from_eccentric_propagate", new String[] {"eccentric_anomaly", "e"}, new String[] {"true_from_eccentric"}, new double[] {eccentricAnomaly.value(), e.value()}, new double[] {eccentricAnomaly.stdDev(), e.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code trueFromEccentric} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs true_from_eccentric
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] trueFromEccentricPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_true_from_eccentric_propagate", new String[] {"eccentric_anomaly", "e"}, new String[] {"true_from_eccentric"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code eccentricFromTrue}; inputs are independent.
     *
     * @param trueAnomaly the measured input true_anomaly
     * @param e the measured input e
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult eccentricFromTrue(Measured trueAnomaly, Measured e) {
        return Uncertain.run("rm_orbit_eccentric_from_true_propagate", new String[] {"true_anomaly", "e"}, new String[] {"eccentric_from_true"}, new double[] {trueAnomaly.value(), e.value()}, new double[] {trueAnomaly.stdDev(), e.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code eccentricFromTrue} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs eccentric_from_true
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] eccentricFromTruePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_eccentric_from_true_propagate", new String[] {"true_anomaly", "e"}, new String[] {"eccentric_from_true"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code meanFromEccentric}; inputs are independent.
     *
     * @param eccentricAnomaly the measured input eccentric_anomaly
     * @param e the measured input e
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult meanFromEccentric(Measured eccentricAnomaly, Measured e) {
        return Uncertain.run("rm_orbit_mean_from_eccentric_propagate", new String[] {"eccentric_anomaly", "e"}, new String[] {"mean_from_eccentric"}, new double[] {eccentricAnomaly.value(), e.value()}, new double[] {eccentricAnomaly.stdDev(), e.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code meanFromEccentric} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs mean_from_eccentric
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] meanFromEccentricPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_mean_from_eccentric_propagate", new String[] {"eccentric_anomaly", "e"}, new String[] {"mean_from_eccentric"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code trueFromHyperbolic}; inputs are independent.
     *
     * @param hyperbolicAnomaly the measured input hyperbolic_anomaly
     * @param e the measured input e
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult trueFromHyperbolic(Measured hyperbolicAnomaly, Measured e) {
        return Uncertain.run("rm_orbit_true_from_hyperbolic_propagate", new String[] {"hyperbolic_anomaly", "e"}, new String[] {"true_from_hyperbolic"}, new double[] {hyperbolicAnomaly.value(), e.value()}, new double[] {hyperbolicAnomaly.stdDev(), e.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code trueFromHyperbolic} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs true_from_hyperbolic
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] trueFromHyperbolicPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_true_from_hyperbolic_propagate", new String[] {"hyperbolic_anomaly", "e"}, new String[] {"true_from_hyperbolic"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code hyperbolicFromTrue}; inputs are independent.
     *
     * @param trueAnomaly the measured input true_anomaly
     * @param e the measured input e
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult hyperbolicFromTrue(Measured trueAnomaly, Measured e) {
        return Uncertain.run("rm_orbit_hyperbolic_from_true_propagate", new String[] {"true_anomaly", "e"}, new String[] {"hyperbolic_from_true"}, new double[] {trueAnomaly.value(), e.value()}, new double[] {trueAnomaly.stdDev(), e.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code hyperbolicFromTrue} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs hyperbolic_from_true
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] hyperbolicFromTruePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_hyperbolic_from_true_propagate", new String[] {"true_anomaly", "e"}, new String[] {"hyperbolic_from_true"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code meanFromHyperbolic}; inputs are independent.
     *
     * @param hyperbolicAnomaly the measured input hyperbolic_anomaly
     * @param e the measured input e
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult meanFromHyperbolic(Measured hyperbolicAnomaly, Measured e) {
        return Uncertain.run("rm_orbit_mean_from_hyperbolic_propagate", new String[] {"hyperbolic_anomaly", "e"}, new String[] {"mean_from_hyperbolic"}, new double[] {hyperbolicAnomaly.value(), e.value()}, new double[] {hyperbolicAnomaly.stdDev(), e.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code meanFromHyperbolic} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs mean_from_hyperbolic
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] meanFromHyperbolicPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_mean_from_hyperbolic_propagate", new String[] {"hyperbolic_anomaly", "e"}, new String[] {"mean_from_hyperbolic"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code eccentricFromMean}; inputs are independent.
     *
     * @param meanAnomaly the measured input mean_anomaly
     * @param e the measured input e
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult eccentricFromMean(Measured meanAnomaly, Measured e) {
        return Uncertain.run("rm_orbit_eccentric_from_mean_propagate", new String[] {"mean_anomaly", "e"}, new String[] {"eccentric_from_mean"}, new double[] {meanAnomaly.value(), e.value()}, new double[] {meanAnomaly.stdDev(), e.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code eccentricFromMean} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs eccentric_from_mean
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] eccentricFromMeanPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_eccentric_from_mean_propagate", new String[] {"mean_anomaly", "e"}, new String[] {"eccentric_from_mean"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code hyperbolicFromMean}; inputs are independent.
     *
     * @param meanAnomaly the measured input mean_anomaly
     * @param e the measured input e
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult hyperbolicFromMean(Measured meanAnomaly, Measured e) {
        return Uncertain.run("rm_orbit_hyperbolic_from_mean_propagate", new String[] {"mean_anomaly", "e"}, new String[] {"hyperbolic_from_mean"}, new double[] {meanAnomaly.value(), e.value()}, new double[] {meanAnomaly.stdDev(), e.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code hyperbolicFromMean} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs hyperbolic_from_mean
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] hyperbolicFromMeanPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_hyperbolic_from_mean_propagate", new String[] {"mean_anomaly", "e"}, new String[] {"hyperbolic_from_mean"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code trueFromParabolicMean}; inputs are independent.
     *
     * @param meanAnomaly the measured input mean_anomaly
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult trueFromParabolicMean(Measured meanAnomaly) {
        return Uncertain.run("rm_orbit_true_from_parabolic_mean_propagate", new String[] {"mean_anomaly"}, new String[] {"true_from_parabolic_mean"}, new double[] {meanAnomaly.value()}, new double[] {meanAnomaly.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code trueFromParabolicMean} from arrays, with a correlation matrix.
     *
     * @param values the 1 nominal values in plain argument order
     * @param stdDevs the 1 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs true_from_parabolic_mean
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] trueFromParabolicMeanPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_true_from_parabolic_mean_propagate", new String[] {"mean_anomaly"}, new String[] {"true_from_parabolic_mean"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code parabolicMeanFromTrue}; inputs are independent.
     *
     * @param trueAnomaly the measured input true_anomaly
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult parabolicMeanFromTrue(Measured trueAnomaly) {
        return Uncertain.run("rm_orbit_parabolic_mean_from_true_propagate", new String[] {"true_anomaly"}, new String[] {"parabolic_mean_from_true"}, new double[] {trueAnomaly.value()}, new double[] {trueAnomaly.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code parabolicMeanFromTrue} from arrays, with a correlation matrix.
     *
     * @param values the 1 nominal values in plain argument order
     * @param stdDevs the 1 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs parabolic_mean_from_true
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] parabolicMeanFromTruePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_parabolic_mean_from_true_propagate", new String[] {"true_anomaly"}, new String[] {"parabolic_mean_from_true"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code trueFromMean}; inputs are independent.
     *
     * @param meanAnomaly the measured input mean_anomaly
     * @param e the measured input e
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult trueFromMean(Measured meanAnomaly, Measured e) {
        return Uncertain.run("rm_orbit_true_from_mean_propagate", new String[] {"mean_anomaly", "e"}, new String[] {"true_from_mean"}, new double[] {meanAnomaly.value(), e.value()}, new double[] {meanAnomaly.stdDev(), e.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code trueFromMean} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs true_from_mean
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] trueFromMeanPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_true_from_mean_propagate", new String[] {"mean_anomaly", "e"}, new String[] {"true_from_mean"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code timeOfFlight}; inputs are independent.
     *
     * @param p the measured input p
     * @param e the measured input e
     * @param nu1 the measured input nu1
     * @param nu2 the measured input nu2
     * @param mu the measured input mu
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult timeOfFlight(Measured p, Measured e, Measured nu1, Measured nu2, Measured mu) {
        return Uncertain.run("rm_orbit_time_of_flight_propagate", new String[] {"p", "e", "nu1", "nu2", "mu"}, new String[] {"time_of_flight"}, new double[] {p.value(), e.value(), nu1.value(), nu2.value(), mu.value()}, new double[] {p.stdDev(), e.stdDev(), nu1.stdDev(), nu2.stdDev(), mu.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code timeOfFlight} from arrays, with a correlation matrix.
     *
     * @param values the 5 nominal values in plain argument order
     * @param stdDevs the 5 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs time_of_flight
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] timeOfFlightPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_time_of_flight_propagate", new String[] {"p", "e", "nu1", "nu2", "mu"}, new String[] {"time_of_flight"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code trueAtTime}; inputs are independent.
     *
     * @param p the measured input p
     * @param e the measured input e
     * @param nu0 the measured input nu0
     * @param dt the measured input dt
     * @param mu the measured input mu
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult trueAtTime(Measured p, Measured e, Measured nu0, Measured dt, Measured mu) {
        return Uncertain.run("rm_orbit_true_at_time_propagate", new String[] {"p", "e", "nu0", "dt", "mu"}, new String[] {"true_at_time"}, new double[] {p.value(), e.value(), nu0.value(), dt.value(), mu.value()}, new double[] {p.stdDev(), e.stdDev(), nu0.stdDev(), dt.stdDev(), mu.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code trueAtTime} from arrays, with a correlation matrix.
     *
     * @param values the 5 nominal values in plain argument order
     * @param stdDevs the 5 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs true_at_time
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] trueAtTimePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_true_at_time_propagate", new String[] {"p", "e", "nu0", "dt", "mu"}, new String[] {"true_at_time"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code stumpffC2}; inputs are independent.
     *
     * @param psi the measured input psi
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult stumpffC2(Measured psi) {
        return Uncertain.run("rm_orbit_stumpff_c2_propagate", new String[] {"psi"}, new String[] {"stumpff_c2"}, new double[] {psi.value()}, new double[] {psi.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code stumpffC2} from arrays, with a correlation matrix.
     *
     * @param values the 1 nominal values in plain argument order
     * @param stdDevs the 1 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs stumpff_c2
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] stumpffC2Propagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_stumpff_c2_propagate", new String[] {"psi"}, new String[] {"stumpff_c2"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code stumpffC3}; inputs are independent.
     *
     * @param psi the measured input psi
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult stumpffC3(Measured psi) {
        return Uncertain.run("rm_orbit_stumpff_c3_propagate", new String[] {"psi"}, new String[] {"stumpff_c3"}, new double[] {psi.value()}, new double[] {psi.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code stumpffC3} from arrays, with a correlation matrix.
     *
     * @param values the 1 nominal values in plain argument order
     * @param stdDevs the 1 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs stumpff_c3
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] stumpffC3Propagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_stumpff_c3_propagate", new String[] {"psi"}, new String[] {"stumpff_c3"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code flightPathAngle}; inputs are independent.
     *
     * @param e the measured input e
     * @param nu the measured input nu
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult flightPathAngle(Measured e, Measured nu) {
        return Uncertain.run("rm_orbit_flight_path_angle_propagate", new String[] {"e", "nu"}, new String[] {"flight_path_angle"}, new double[] {e.value(), nu.value()}, new double[] {e.stdDev(), nu.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code flightPathAngle} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs flight_path_angle
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] flightPathAnglePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_flight_path_angle_propagate", new String[] {"e", "nu"}, new String[] {"flight_path_angle"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code radiusAtTrue}; inputs are independent.
     *
     * @param p the measured input p
     * @param e the measured input e
     * @param nu the measured input nu
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult radiusAtTrue(Measured p, Measured e, Measured nu) {
        return Uncertain.run("rm_orbit_radius_at_true_propagate", new String[] {"p", "e", "nu"}, new String[] {"radius_at_true"}, new double[] {p.value(), e.value(), nu.value()}, new double[] {p.stdDev(), e.stdDev(), nu.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code radiusAtTrue} from arrays, with a correlation matrix.
     *
     * @param values the 3 nominal values in plain argument order
     * @param stdDevs the 3 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs radius_at_true
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] radiusAtTruePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_radius_at_true_propagate", new String[] {"p", "e", "nu"}, new String[] {"radius_at_true"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code speedAtTrue}; inputs are independent.
     *
     * @param p the measured input p
     * @param e the measured input e
     * @param nu the measured input nu
     * @param mu the measured input mu
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult speedAtTrue(Measured p, Measured e, Measured nu, Measured mu) {
        return Uncertain.run("rm_orbit_speed_at_true_propagate", new String[] {"p", "e", "nu", "mu"}, new String[] {"speed_at_true"}, new double[] {p.value(), e.value(), nu.value(), mu.value()}, new double[] {p.stdDev(), e.stdDev(), nu.stdDev(), mu.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code speedAtTrue} from arrays, with a correlation matrix.
     *
     * @param values the 4 nominal values in plain argument order
     * @param stdDevs the 4 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs speed_at_true
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] speedAtTruePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_speed_at_true_propagate", new String[] {"p", "e", "nu", "mu"}, new String[] {"speed_at_true"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code trueAtRadius}; inputs are independent.
     *
     * @param p the measured input p
     * @param e the measured input e
     * @param r the measured input r
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult trueAtRadius(Measured p, Measured e, Measured r) {
        return Uncertain.run("rm_orbit_true_at_radius_propagate", new String[] {"p", "e", "r"}, new String[] {"true_at_radius"}, new double[] {p.value(), e.value(), r.value()}, new double[] {p.stdDev(), e.stdDev(), r.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code trueAtRadius} from arrays, with a correlation matrix.
     *
     * @param values the 3 nominal values in plain argument order
     * @param stdDevs the 3 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs true_at_radius
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] trueAtRadiusPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_true_at_radius_propagate", new String[] {"p", "e", "r"}, new String[] {"true_at_radius"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code classicalToState}; inputs are independent.
     *
     * @param p the measured input p
     * @param e the measured input e
     * @param i the measured input i
     * @param raan the measured input raan
     * @param argp the measured input argp
     * @param nu the measured input nu
     * @param mu the measured input mu
     * @return the outputs rx, ry, rz, vx, vy, vz
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] classicalToState(Measured p, Measured e, Measured i, Measured raan, Measured argp, Measured nu, Measured mu) {
        return Uncertain.run("rm_orbit_classical_to_state_propagate", new String[] {"p", "e", "i", "raan", "argp", "nu", "mu"}, new String[] {"rx", "ry", "rz", "vx", "vy", "vz"}, new double[] {p.value(), e.value(), i.value(), raan.value(), argp.value(), nu.value(), mu.value()}, new double[] {p.stdDev(), e.stdDev(), i.stdDev(), raan.stdDev(), argp.stdDev(), nu.stdDev(), mu.stdDev()}, null, -1);
    }

    /**
     * Propagates the uncertainty of {@code classicalToState} from arrays, with a correlation matrix.
     *
     * @param values the 7 nominal values in plain argument order
     * @param stdDevs the 7 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs rx, ry, rz, vx, vy, vz
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] classicalToStatePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_classical_to_state_propagate", new String[] {"p", "e", "i", "raan", "argp", "nu", "mu"}, new String[] {"rx", "ry", "rz", "vx", "vy", "vz"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code equinoctialToState}; inputs are independent.
     *
     * @param p the measured input p
     * @param f the measured input f
     * @param g the measured input g
     * @param h the measured input h
     * @param k the measured input k
     * @param l the measured input l
     * @param mu the measured input mu
     * @return the outputs rx, ry, rz, vx, vy, vz
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] equinoctialToState(Measured p, Measured f, Measured g, Measured h, Measured k, Measured l, Measured mu) {
        return Uncertain.run("rm_orbit_equinoctial_to_state_propagate", new String[] {"p", "f", "g", "h", "k", "l", "mu"}, new String[] {"rx", "ry", "rz", "vx", "vy", "vz"}, new double[] {p.value(), f.value(), g.value(), h.value(), k.value(), l.value(), mu.value()}, new double[] {p.stdDev(), f.stdDev(), g.stdDev(), h.stdDev(), k.stdDev(), l.stdDev(), mu.stdDev()}, null, -1);
    }

    /**
     * Propagates the uncertainty of {@code equinoctialToState} from arrays, with a correlation matrix.
     *
     * @param values the 7 nominal values in plain argument order
     * @param stdDevs the 7 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs rx, ry, rz, vx, vy, vz
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] equinoctialToStatePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_equinoctial_to_state_propagate", new String[] {"p", "f", "g", "h", "k", "l", "mu"}, new String[] {"rx", "ry", "rz", "vx", "vy", "vz"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code classicalToEquinoctial}; inputs are independent.
     *
     * @param p the measured input p
     * @param e the measured input e
     * @param i the measured input i
     * @param raan the measured input raan
     * @param argp the measured input argp
     * @param nu the measured input nu
     * @return the outputs p, f, g, h, k, l
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] classicalToEquinoctial(Measured p, Measured e, Measured i, Measured raan, Measured argp, Measured nu) {
        return Uncertain.run("rm_orbit_classical_to_equinoctial_propagate", new String[] {"p", "e", "i", "raan", "argp", "nu"}, new String[] {"p", "f", "g", "h", "k", "l"}, new double[] {p.value(), e.value(), i.value(), raan.value(), argp.value(), nu.value()}, new double[] {p.stdDev(), e.stdDev(), i.stdDev(), raan.stdDev(), argp.stdDev(), nu.stdDev()}, null, -1);
    }

    /**
     * Propagates the uncertainty of {@code classicalToEquinoctial} from arrays, with a correlation matrix.
     *
     * @param values the 6 nominal values in plain argument order
     * @param stdDevs the 6 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs p, f, g, h, k, l
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] classicalToEquinoctialPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_classical_to_equinoctial_propagate", new String[] {"p", "e", "i", "raan", "argp", "nu"}, new String[] {"p", "f", "g", "h", "k", "l"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code equinoctialToClassical}; inputs are independent.
     *
     * @param p the measured input p
     * @param f the measured input f
     * @param g the measured input g
     * @param h the measured input h
     * @param k the measured input k
     * @param l the measured input l
     * @return the outputs p, e, i, raan, argp, nu
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] equinoctialToClassical(Measured p, Measured f, Measured g, Measured h, Measured k, Measured l) {
        return Uncertain.run("rm_orbit_equinoctial_to_classical_propagate", new String[] {"p", "f", "g", "h", "k", "l"}, new String[] {"p", "e", "i", "raan", "argp", "nu"}, new double[] {p.value(), f.value(), g.value(), h.value(), k.value(), l.value()}, new double[] {p.stdDev(), f.stdDev(), g.stdDev(), h.stdDev(), k.stdDev(), l.stdDev()}, null, -1);
    }

    /**
     * Propagates the uncertainty of {@code equinoctialToClassical} from arrays, with a correlation matrix.
     *
     * @param values the 6 nominal values in plain argument order
     * @param stdDevs the 6 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs p, e, i, raan, argp, nu
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] equinoctialToClassicalPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_equinoctial_to_classical_propagate", new String[] {"p", "f", "g", "h", "k", "l"}, new String[] {"p", "e", "i", "raan", "argp", "nu"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code classicalToDelaunay}; inputs are independent.
     *
     * @param p the measured input p
     * @param e the measured input e
     * @param i the measured input i
     * @param raan the measured input raan
     * @param argp the measured input argp
     * @param nu the measured input nu
     * @param mu the measured input mu
     * @return the outputs big_l, big_g, big_h, l, g, h
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] classicalToDelaunay(Measured p, Measured e, Measured i, Measured raan, Measured argp, Measured nu, Measured mu) {
        return Uncertain.run("rm_orbit_classical_to_delaunay_propagate", new String[] {"p", "e", "i", "raan", "argp", "nu", "mu"}, new String[] {"big_l", "big_g", "big_h", "l", "g", "h"}, new double[] {p.value(), e.value(), i.value(), raan.value(), argp.value(), nu.value(), mu.value()}, new double[] {p.stdDev(), e.stdDev(), i.stdDev(), raan.stdDev(), argp.stdDev(), nu.stdDev(), mu.stdDev()}, null, -1);
    }

    /**
     * Propagates the uncertainty of {@code classicalToDelaunay} from arrays, with a correlation matrix.
     *
     * @param values the 7 nominal values in plain argument order
     * @param stdDevs the 7 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs big_l, big_g, big_h, l, g, h
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] classicalToDelaunayPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_classical_to_delaunay_propagate", new String[] {"p", "e", "i", "raan", "argp", "nu", "mu"}, new String[] {"big_l", "big_g", "big_h", "l", "g", "h"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code delaunayToClassical}; inputs are independent.
     *
     * @param bigL the measured input big_l
     * @param bigG the measured input big_g
     * @param bigH the measured input big_h
     * @param l the measured input l
     * @param g the measured input g
     * @param h the measured input h
     * @param mu the measured input mu
     * @return the outputs p, e, i, raan, argp, nu
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] delaunayToClassical(Measured bigL, Measured bigG, Measured bigH, Measured l, Measured g, Measured h, Measured mu) {
        return Uncertain.run("rm_orbit_delaunay_to_classical_propagate", new String[] {"big_l", "big_g", "big_h", "l", "g", "h", "mu"}, new String[] {"p", "e", "i", "raan", "argp", "nu"}, new double[] {bigL.value(), bigG.value(), bigH.value(), l.value(), g.value(), h.value(), mu.value()}, new double[] {bigL.stdDev(), bigG.stdDev(), bigH.stdDev(), l.stdDev(), g.stdDev(), h.stdDev(), mu.stdDev()}, null, -1);
    }

    /**
     * Propagates the uncertainty of {@code delaunayToClassical} from arrays, with a correlation matrix.
     *
     * @param values the 7 nominal values in plain argument order
     * @param stdDevs the 7 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs p, e, i, raan, argp, nu
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] delaunayToClassicalPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_delaunay_to_classical_propagate", new String[] {"big_l", "big_g", "big_h", "l", "g", "h", "mu"}, new String[] {"p", "e", "i", "raan", "argp", "nu"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code meanLongitudeFromTrue}; inputs are independent.
     *
     * @param f the measured input f
     * @param g the measured input g
     * @param trueLongitude the measured input true_longitude
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult meanLongitudeFromTrue(Measured f, Measured g, Measured trueLongitude) {
        return Uncertain.run("rm_orbit_mean_longitude_from_true_propagate", new String[] {"f", "g", "true_longitude"}, new String[] {"mean_longitude_from_true"}, new double[] {f.value(), g.value(), trueLongitude.value()}, new double[] {f.stdDev(), g.stdDev(), trueLongitude.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code meanLongitudeFromTrue} from arrays, with a correlation matrix.
     *
     * @param values the 3 nominal values in plain argument order
     * @param stdDevs the 3 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs mean_longitude_from_true
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] meanLongitudeFromTruePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_mean_longitude_from_true_propagate", new String[] {"f", "g", "true_longitude"}, new String[] {"mean_longitude_from_true"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code eccentricLongitudeFromMean}; inputs are independent.
     *
     * @param f the measured input f
     * @param g the measured input g
     * @param meanLongitude the measured input mean_longitude
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult eccentricLongitudeFromMean(Measured f, Measured g, Measured meanLongitude) {
        return Uncertain.run("rm_orbit_eccentric_longitude_from_mean_propagate", new String[] {"f", "g", "mean_longitude"}, new String[] {"eccentric_longitude_from_mean"}, new double[] {f.value(), g.value(), meanLongitude.value()}, new double[] {f.stdDev(), g.stdDev(), meanLongitude.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code eccentricLongitudeFromMean} from arrays, with a correlation matrix.
     *
     * @param values the 3 nominal values in plain argument order
     * @param stdDevs the 3 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs eccentric_longitude_from_mean
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] eccentricLongitudeFromMeanPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_eccentric_longitude_from_mean_propagate", new String[] {"f", "g", "mean_longitude"}, new String[] {"eccentric_longitude_from_mean"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code trueLongitudeFromMean}; inputs are independent.
     *
     * @param f the measured input f
     * @param g the measured input g
     * @param meanLongitude the measured input mean_longitude
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult trueLongitudeFromMean(Measured f, Measured g, Measured meanLongitude) {
        return Uncertain.run("rm_orbit_true_longitude_from_mean_propagate", new String[] {"f", "g", "mean_longitude"}, new String[] {"true_longitude_from_mean"}, new double[] {f.value(), g.value(), meanLongitude.value()}, new double[] {f.stdDev(), g.stdDev(), meanLongitude.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code trueLongitudeFromMean} from arrays, with a correlation matrix.
     *
     * @param values the 3 nominal values in plain argument order
     * @param stdDevs the 3 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs true_longitude_from_mean
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] trueLongitudeFromMeanPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_true_longitude_from_mean_propagate", new String[] {"f", "g", "mean_longitude"}, new String[] {"true_longitude_from_mean"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code j2Rates}; inputs are independent.
     *
     * @param a the measured input a
     * @param e the measured input e
     * @param i the measured input i
     * @param mu the measured input mu
     * @param j2 the measured input j2
     * @param rEq the measured input r_eq
     * @return the outputs raan_dot, argp_dot, mean_anomaly_dot
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] j2Rates(Measured a, Measured e, Measured i, Measured mu, Measured j2, Measured rEq) {
        return Uncertain.run("rm_orbit_j2_rates_propagate", new String[] {"a", "e", "i", "mu", "j2", "r_eq"}, new String[] {"raan_dot", "argp_dot", "mean_anomaly_dot"}, new double[] {a.value(), e.value(), i.value(), mu.value(), j2.value(), rEq.value()}, new double[] {a.stdDev(), e.stdDev(), i.stdDev(), mu.stdDev(), j2.stdDev(), rEq.stdDev()}, null, -1);
    }

    /**
     * Propagates the uncertainty of {@code j2Rates} from arrays, with a correlation matrix.
     *
     * @param values the 6 nominal values in plain argument order
     * @param stdDevs the 6 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs raan_dot, argp_dot, mean_anomaly_dot
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] j2RatesPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_j2_rates_propagate", new String[] {"a", "e", "i", "mu", "j2", "r_eq"}, new String[] {"raan_dot", "argp_dot", "mean_anomaly_dot"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code nodalPeriod}; inputs are independent.
     *
     * @param a the measured input a
     * @param e the measured input e
     * @param i the measured input i
     * @param mu the measured input mu
     * @param j2 the measured input j2
     * @param rEq the measured input r_eq
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult nodalPeriod(Measured a, Measured e, Measured i, Measured mu, Measured j2, Measured rEq) {
        return Uncertain.run("rm_orbit_nodal_period_propagate", new String[] {"a", "e", "i", "mu", "j2", "r_eq"}, new String[] {"nodal_period"}, new double[] {a.value(), e.value(), i.value(), mu.value(), j2.value(), rEq.value()}, new double[] {a.stdDev(), e.stdDev(), i.stdDev(), mu.stdDev(), j2.stdDev(), rEq.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code nodalPeriod} from arrays, with a correlation matrix.
     *
     * @param values the 6 nominal values in plain argument order
     * @param stdDevs the 6 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs nodal_period
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] nodalPeriodPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_nodal_period_propagate", new String[] {"a", "e", "i", "mu", "j2", "r_eq"}, new String[] {"nodal_period"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code apsidalPeriod}; inputs are independent.
     *
     * @param a the measured input a
     * @param e the measured input e
     * @param i the measured input i
     * @param mu the measured input mu
     * @param j2 the measured input j2
     * @param rEq the measured input r_eq
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult apsidalPeriod(Measured a, Measured e, Measured i, Measured mu, Measured j2, Measured rEq) {
        return Uncertain.run("rm_orbit_apsidal_period_propagate", new String[] {"a", "e", "i", "mu", "j2", "r_eq"}, new String[] {"apsidal_period"}, new double[] {a.value(), e.value(), i.value(), mu.value(), j2.value(), rEq.value()}, new double[] {a.stdDev(), e.stdDev(), i.stdDev(), mu.stdDev(), j2.stdDev(), rEq.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code apsidalPeriod} from arrays, with a correlation matrix.
     *
     * @param values the 6 nominal values in plain argument order
     * @param stdDevs the 6 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs apsidal_period
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] apsidalPeriodPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_apsidal_period_propagate", new String[] {"a", "e", "i", "mu", "j2", "r_eq"}, new String[] {"apsidal_period"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code sunSynchronousInclination}; inputs are independent.
     *
     * @param a the measured input a
     * @param e the measured input e
     * @param raanDot the measured input raan_dot
     * @param mu the measured input mu
     * @param j2 the measured input j2
     * @param rEq the measured input r_eq
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult sunSynchronousInclination(Measured a, Measured e, Measured raanDot, Measured mu, Measured j2, Measured rEq) {
        return Uncertain.run("rm_orbit_sun_synchronous_inclination_propagate", new String[] {"a", "e", "raan_dot", "mu", "j2", "r_eq"}, new String[] {"sun_synchronous_inclination"}, new double[] {a.value(), e.value(), raanDot.value(), mu.value(), j2.value(), rEq.value()}, new double[] {a.stdDev(), e.stdDev(), raanDot.stdDev(), mu.stdDev(), j2.stdDev(), rEq.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code sunSynchronousInclination} from arrays, with a correlation matrix.
     *
     * @param values the 6 nominal values in plain argument order
     * @param stdDevs the 6 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs sun_synchronous_inclination
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] sunSynchronousInclinationPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_sun_synchronous_inclination_propagate", new String[] {"a", "e", "raan_dot", "mu", "j2", "r_eq"}, new String[] {"sun_synchronous_inclination"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code sunSynchronousSemiMajorAxis}; inputs are independent.
     *
     * @param e the measured input e
     * @param i the measured input i
     * @param raanDot the measured input raan_dot
     * @param mu the measured input mu
     * @param j2 the measured input j2
     * @param rEq the measured input r_eq
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult sunSynchronousSemiMajorAxis(Measured e, Measured i, Measured raanDot, Measured mu, Measured j2, Measured rEq) {
        return Uncertain.run("rm_orbit_sun_synchronous_semi_major_axis_propagate", new String[] {"e", "i", "raan_dot", "mu", "j2", "r_eq"}, new String[] {"sun_synchronous_semi_major_axis"}, new double[] {e.value(), i.value(), raanDot.value(), mu.value(), j2.value(), rEq.value()}, new double[] {e.stdDev(), i.stdDev(), raanDot.stdDev(), mu.stdDev(), j2.stdDev(), rEq.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code sunSynchronousSemiMajorAxis} from arrays, with a correlation matrix.
     *
     * @param values the 6 nominal values in plain argument order
     * @param stdDevs the 6 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs sun_synchronous_semi_major_axis
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] sunSynchronousSemiMajorAxisPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_sun_synchronous_semi_major_axis_propagate", new String[] {"e", "i", "raan_dot", "mu", "j2", "r_eq"}, new String[] {"sun_synchronous_semi_major_axis"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code hohmann}; inputs are independent.
     *
     * @param r1 the measured input r1
     * @param r2 the measured input r2
     * @param mu the measured input mu
     * @return the outputs dv1, dv2, tof
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] hohmann(Measured r1, Measured r2, Measured mu) {
        return Uncertain.run("rm_orbit_hohmann_propagate", new String[] {"r1", "r2", "mu"}, new String[] {"dv1", "dv2", "tof"}, new double[] {r1.value(), r2.value(), mu.value()}, new double[] {r1.stdDev(), r2.stdDev(), mu.stdDev()}, null, -1);
    }

    /**
     * Propagates the uncertainty of {@code hohmann} from arrays, with a correlation matrix.
     *
     * @param values the 3 nominal values in plain argument order
     * @param stdDevs the 3 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs dv1, dv2, tof
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] hohmannPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_hohmann_propagate", new String[] {"r1", "r2", "mu"}, new String[] {"dv1", "dv2", "tof"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code bielliptic}; inputs are independent.
     *
     * @param r1 the measured input r1
     * @param rb the measured input rb
     * @param r2 the measured input r2
     * @param mu the measured input mu
     * @return the outputs dv1, dv2, dv3, tof
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] bielliptic(Measured r1, Measured rb, Measured r2, Measured mu) {
        return Uncertain.run("rm_orbit_bielliptic_propagate", new String[] {"r1", "rb", "r2", "mu"}, new String[] {"dv1", "dv2", "dv3", "tof"}, new double[] {r1.value(), rb.value(), r2.value(), mu.value()}, new double[] {r1.stdDev(), rb.stdDev(), r2.stdDev(), mu.stdDev()}, null, -1);
    }

    /**
     * Propagates the uncertainty of {@code bielliptic} from arrays, with a correlation matrix.
     *
     * @param values the 4 nominal values in plain argument order
     * @param stdDevs the 4 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs dv1, dv2, dv3, tof
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] biellipticPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_bielliptic_propagate", new String[] {"r1", "rb", "r2", "mu"}, new String[] {"dv1", "dv2", "dv3", "tof"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code planeChange}; inputs are independent.
     *
     * @param v the measured input v
     * @param angle the measured input angle
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult planeChange(Measured v, Measured angle) {
        return Uncertain.run("rm_orbit_plane_change_propagate", new String[] {"v", "angle"}, new String[] {"plane_change"}, new double[] {v.value(), angle.value()}, new double[] {v.stdDev(), angle.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code planeChange} from arrays, with a correlation matrix.
     *
     * @param values the 2 nominal values in plain argument order
     * @param stdDevs the 2 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs plane_change
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] planeChangePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_plane_change_propagate", new String[] {"v", "angle"}, new String[] {"plane_change"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code combinedPlaneChange}; inputs are independent.
     *
     * @param v1 the measured input v1
     * @param v2 the measured input v2
     * @param angle the measured input angle
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult combinedPlaneChange(Measured v1, Measured v2, Measured angle) {
        return Uncertain.run("rm_orbit_combined_plane_change_propagate", new String[] {"v1", "v2", "angle"}, new String[] {"combined_plane_change"}, new double[] {v1.value(), v2.value(), angle.value()}, new double[] {v1.stdDev(), v2.stdDev(), angle.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code combinedPlaneChange} from arrays, with a correlation matrix.
     *
     * @param values the 3 nominal values in plain argument order
     * @param stdDevs the 3 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs combined_plane_change
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] combinedPlaneChangePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_combined_plane_change_propagate", new String[] {"v1", "v2", "angle"}, new String[] {"combined_plane_change"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code departureDeltaV}; inputs are independent.
     *
     * @param r the measured input r
     * @param vInf the measured input v_inf
     * @param mu the measured input mu
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult departureDeltaV(Measured r, Measured vInf, Measured mu) {
        return Uncertain.run("rm_orbit_departure_delta_v_propagate", new String[] {"r", "v_inf", "mu"}, new String[] {"departure_delta_v"}, new double[] {r.value(), vInf.value(), mu.value()}, new double[] {r.stdDev(), vInf.stdDev(), mu.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code departureDeltaV} from arrays, with a correlation matrix.
     *
     * @param values the 3 nominal values in plain argument order
     * @param stdDevs the 3 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs departure_delta_v
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] departureDeltaVPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_departure_delta_v_propagate", new String[] {"r", "v_inf", "mu"}, new String[] {"departure_delta_v"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code rendezvousPhaseAngle}; inputs are independent.
     *
     * @param r1 the measured input r1
     * @param r2 the measured input r2
     * @param mu the measured input mu
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult rendezvousPhaseAngle(Measured r1, Measured r2, Measured mu) {
        return Uncertain.run("rm_orbit_rendezvous_phase_angle_propagate", new String[] {"r1", "r2", "mu"}, new String[] {"rendezvous_phase_angle"}, new double[] {r1.value(), r2.value(), mu.value()}, new double[] {r1.stdDev(), r2.stdDev(), mu.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code rendezvousPhaseAngle} from arrays, with a correlation matrix.
     *
     * @param values the 3 nominal values in plain argument order
     * @param stdDevs the 3 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs rendezvous_phase_angle
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] rendezvousPhaseAnglePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_rendezvous_phase_angle_propagate", new String[] {"r1", "r2", "mu"}, new String[] {"rendezvous_phase_angle"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code universalAnomaly}; inputs are independent.
     *
     * @param r0 the measured input r0
     * @param rv0 the measured input rv0
     * @param alpha the measured input alpha
     * @param dt the measured input dt
     * @param mu the measured input mu
     * @return the output
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult universalAnomaly(Measured r0, Measured rv0, Measured alpha, Measured dt, Measured mu) {
        return Uncertain.run("rm_orbit_universal_anomaly_propagate", new String[] {"r0", "rv0", "alpha", "dt", "mu"}, new String[] {"universal_anomaly"}, new double[] {r0.value(), rv0.value(), alpha.value(), dt.value(), mu.value()}, new double[] {r0.stdDev(), rv0.stdDev(), alpha.stdDev(), dt.stdDev(), mu.stdDev()}, null, -1)[0];
    }

    /**
     * Propagates the uncertainty of {@code universalAnomaly} from arrays, with a correlation matrix.
     *
     * @param values the 5 nominal values in plain argument order
     * @param stdDevs the 5 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs universal_anomaly
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] universalAnomalyPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_universal_anomaly_propagate", new String[] {"r0", "rv0", "alpha", "dt", "mu"}, new String[] {"universal_anomaly"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code propagateJ2Secular}; inputs are independent.
     *
     * @param p the measured input p
     * @param e the measured input e
     * @param i the measured input i
     * @param raan the measured input raan
     * @param argp the measured input argp
     * @param nu the measured input nu
     * @param dt the measured input dt
     * @param mu the measured input mu
     * @param j2 the measured input j2
     * @param rEq the measured input r_eq
     * @return the outputs p, e, i, raan, argp, nu
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] propagateJ2Secular(Measured p, Measured e, Measured i, Measured raan, Measured argp, Measured nu, Measured dt, Measured mu, Measured j2, Measured rEq) {
        return Uncertain.run("rm_orbit_propagate_j2_secular_propagate", new String[] {"p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "r_eq"}, new String[] {"p", "e", "i", "raan", "argp", "nu"}, new double[] {p.value(), e.value(), i.value(), raan.value(), argp.value(), nu.value(), dt.value(), mu.value(), j2.value(), rEq.value()}, new double[] {p.stdDev(), e.stdDev(), i.stdDev(), raan.stdDev(), argp.stdDev(), nu.stdDev(), dt.stdDev(), mu.stdDev(), j2.stdDev(), rEq.stdDev()}, null, -1);
    }

    /**
     * Propagates the uncertainty of {@code propagateJ2Secular} from arrays, with a correlation matrix.
     *
     * @param values the 10 nominal values in plain argument order
     * @param stdDevs the 10 standard deviations
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs p, e, i, raan, argp, nu
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] propagateJ2SecularPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.run("rm_orbit_propagate_j2_secular_propagate", new String[] {"p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "r_eq"}, new String[] {"p", "e", "i", "raan", "argp", "nu"}, values, stdDevs, correlation, -1);
    }

    /**
     * Propagates the uncertainty of {@code phasing}; inputs are independent.
     *
     * @param r the measured input r
     * @param phase the measured input phase
     * @param revs the exact number of revolutions, not measured
     * @param mu the measured input mu
     * @return the outputs dv1, dv2, tof
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] phasing(Measured r, Measured phase, int revs, Measured mu) {
        return Uncertain.run("rm_orbit_phasing_propagate", new String[] {"r", "phase", "mu"}, new String[] {"dv1", "dv2", "tof"}, new double[] {r.value(), phase.value(), mu.value()}, new double[] {r.stdDev(), phase.stdDev(), mu.stdDev()}, null, revs);
    }

    /**
     * Propagates the uncertainty of {@code phasing} from arrays, with a correlation matrix.
     *
     * @param values the 3 nominal values in plain argument order
     * @param stdDevs the 3 standard deviations
     * @param revs the exact number of revolutions
     * @param correlation the correlation matrix, or null for the identity
     * @return the outputs dv1, dv2, tof
     * @throws OrbitException when the C library rejects an input or every output is unavailable
     */
    public static UncertainResult[] phasingPropagate(double[] values, double[] stdDevs, int revs, double[][] correlation) {
        return Uncertain.run("rm_orbit_phasing_propagate", new String[] {"r", "phase", "mu"}, new String[] {"dv1", "dv2", "tof"}, values, stdDevs, correlation, revs);
    }

    /**
     * Five Lagrange equilibrium points in CR3BP rotating coordinates.
     *
     * @param l1 the L1 collinear point
     * @param l2 the L2 collinear point
     * @param l3 the L3 collinear point
     * @param l4 the L4 triangular point
     * @param l5 the L5 triangular point
     */
    public record Lagrange(Vector l1, Vector l2, Vector l3, Vector l4, Vector l5) {
        static Lagrange read(MemorySegment s) {
            return new Lagrange(
                    Vector.read(s.asSlice(0, 24)),
                    Vector.read(s.asSlice(24, 24)),
                    Vector.read(s.asSlice(48, 24)),
                    Vector.read(s.asSlice(72, 24)),
                    Vector.read(s.asSlice(96, 24)));
        }
    }

    /**
     * Single-precision five Lagrange equilibrium points in CR3BP rotating coordinates.
     *
     * @param l1 the L1 collinear point
     * @param l2 the L2 collinear point
     * @param l3 the L3 collinear point
     * @param l4 the L4 triangular point
     * @param l5 the L5 triangular point
     */
    public record LagrangeF32(VectorF32 l1, VectorF32 l2, VectorF32 l3, VectorF32 l4, VectorF32 l5) {
        static LagrangeF32 read(MemorySegment s) {
            return new LagrangeF32(
                    VectorF32.read(s.asSlice(0, 12)),
                    VectorF32.read(s.asSlice(12, 12)),
                    VectorF32.read(s.asSlice(24, 12)),
                    VectorF32.read(s.asSlice(36, 12)),
                    VectorF32.read(s.asSlice(48, 12)));
        }
    }

    private static MemorySegment matrix6(Arena arena, String name, double[] value) {
        Native.notNull(name, value);
        if (value.length != 36) {
            throw OrbitException.invalid(name, "the array must have 36 numbers");
        }
        return arena.allocateFrom(JAVA_DOUBLE, value);
    }

    private static MemorySegment matrix6(Arena arena, String name, float[] value) {
        Native.notNull(name, value);
        if (value.length != 36) {
            throw OrbitException.invalid(name, "the array must have 36 numbers");
        }
        return arena.allocateFrom(JAVA_FLOAT, value);
    }

    private static double[] readMatrix6(MemorySegment s) {
        double[] out = new double[36];
        for (int i = 0; i < 36; i++) {
            out[i] = s.getAtIndex(JAVA_DOUBLE, i);
        }
        return out;
    }

    private static float[] readMatrix6F32(MemorySegment s) {
        float[] out = new float[36];
        for (int i = 0; i < 36; i++) {
            out[i] = s.getAtIndex(JAVA_FLOAT, i);
        }
        return out;
    }

    private static double scalar2(String symbol, double a, double b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle(symbol,
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS))
                    .invoke(a, b, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    private static float scalar2F32(String symbol, float a, float b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle(symbol,
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS))
                    .invoke(a, b, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    private static State state2(String symbol, State state, double a, double n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(6 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle(symbol,
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS))
                    .invoke(stateSeg, a, n, out, detail);
            Native.check(status, detail);
            return State.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    private static StateF32 state2F32(String symbol, StateF32 state, float a, float n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 4L, 4);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(6 * 4L, 4);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle(symbol,
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS))
                    .invoke(stateSeg, a, n, out, detail);
            Native.check(status, detail);
            return StateF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives the mass ratio of a two-body system for the three-body problem.
     *
     * @param m1 mass of the larger body in any one unit; finite and greater than zero
     * @param m2 mass of the smaller body in the same unit; finite, greater than zero and at most m1
     * @return the mass ratio m2 / (m1 + m2) in (0, 1/2]
     * @throws OrbitException when the C library rejects the input
     */
    public static double cr3bpMassRatio(double m1, double m2) {
        return scalar2("rm_orbit_cr3bp_mass_ratio", m1, m2);
    }

    /**
     * Single-precision form of {@link #cr3bpMassRatio(double, double)}.
     *
     * @param m1 mass of the larger body in any one unit; finite and greater than zero
     * @param m2 mass of the smaller body in the same unit; finite, greater than zero and at most m1
     * @return the mass ratio m2 / (m1 + m2) in (0, 1/2]
     * @throws OrbitException when the C library rejects the input
     */
    public static float cr3bpMassRatio(float m1, float m2) {
        return scalar2F32("rm_orbit_cr3bp_mass_ratio_f32", m1, m2);
    }

    /**
     * Gives the angular rate of two bodies on a circular orbit around each other.
     *
     * @param muTotal summed gravity strength in m^3/s^2; finite and greater than zero
     * @param a distance between the bodies in m; finite and greater than zero
     * @return the angular rate in rad/s
     * @throws OrbitException when the C library rejects the input
     */
    public static double cr3bpAngularRate(double muTotal, double a) {
        return scalar2("rm_orbit_cr3bp_angular_rate", muTotal, a);
    }

    /**
     * Single-precision form of {@link #cr3bpAngularRate(double, double)}.
     *
     * @param muTotal summed gravity strength in m^3/s^2; finite and greater than zero
     * @param a distance between the bodies in m; finite and greater than zero
     * @return the angular rate in rad/s
     * @throws OrbitException when the C library rejects the input
     */
    public static float cr3bpAngularRate(float muTotal, float a) {
        return scalar2F32("rm_orbit_cr3bp_angular_rate_f32", muTotal, a);
    }

    /**
     * Changes a time from three-body units to seconds.
     *
     * @param t time in three-body units; finite
     * @param n angular rate in rad/s; finite and greater than zero
     * @return the time in seconds
     * @throws OrbitException when the C library rejects the input
     */
    public static double cr3bpTimeToSi(double t, double n) {
        return scalar2("rm_orbit_cr3bp_time_to_si", t, n);
    }

    /**
     * Single-precision form of {@link #cr3bpTimeToSi(double, double)}.
     *
     * @param t time in three-body units; finite
     * @param n angular rate in rad/s; finite and greater than zero
     * @return the time in seconds
     * @throws OrbitException when the C library rejects the input
     */
    public static float cr3bpTimeToSi(float t, float n) {
        return scalar2F32("rm_orbit_cr3bp_time_to_si_f32", t, n);
    }

    /**
     * Changes a time from seconds to three-body units.
     *
     * @param t time in seconds; finite
     * @param n angular rate in rad/s; finite and greater than zero
     * @return the time in three-body units
     * @throws OrbitException when the C library rejects the input
     */
    public static double cr3bpTimeFromSi(double t, double n) {
        return scalar2("rm_orbit_cr3bp_time_from_si", t, n);
    }

    /**
     * Single-precision form of {@link #cr3bpTimeFromSi(double, double)}.
     *
     * @param t time in seconds; finite
     * @param n angular rate in rad/s; finite and greater than zero
     * @return the time in three-body units
     * @throws OrbitException when the C library rejects the input
     */
    public static float cr3bpTimeFromSi(float t, float n) {
        return scalar2F32("rm_orbit_cr3bp_time_from_si_f32", t, n);
    }

    /**
     * Changes a state from three-body units to metres and metres per second.
     *
     * @param state position and velocity in three-body units; finite numbers
     * @param a distance between the bodies in m; finite and greater than zero
     * @param n angular rate in rad/s; finite and greater than zero
     * @return the state in m and m/s
     * @throws OrbitException when the C library rejects the input
     */
    public static State cr3bpToSi(State state, double a, double n) {
        return state2("rm_orbit_cr3bp_to_si", state, a, n);
    }

    /**
     * Single-precision form of {@link #cr3bpToSi(State, double, double)}.
     *
     * @param state position and velocity in three-body units; finite numbers
     * @param a distance between the bodies in m; finite and greater than zero
     * @param n angular rate in rad/s; finite and greater than zero
     * @return the state in m and m/s
     * @throws OrbitException when the C library rejects the input
     */
    public static StateF32 cr3bpToSi(StateF32 state, float a, float n) {
        return state2F32("rm_orbit_cr3bp_to_si_f32", state, a, n);
    }

    /**
     * Changes a state from metres and metres per second to three-body units.
     *
     * @param state position in m and velocity in m/s; finite numbers
     * @param a distance between the bodies in m; finite and greater than zero
     * @param n angular rate in rad/s; finite and greater than zero
     * @return the state in three-body units
     * @throws OrbitException when the C library rejects the input
     */
    public static State cr3bpFromSi(State state, double a, double n) {
        return state2("rm_orbit_cr3bp_from_si", state, a, n);
    }

    /**
     * Single-precision form of {@link #cr3bpFromSi(State, double, double)}.
     *
     * @param state position in m and velocity in m/s; finite numbers
     * @param a distance between the bodies in m; finite and greater than zero
     * @param n angular rate in rad/s; finite and greater than zero
     * @return the state in three-body units
     * @throws OrbitException when the C library rejects the input
     */
    public static StateF32 cr3bpFromSi(StateF32 state, float a, float n) {
        return state2F32("rm_orbit_cr3bp_from_si_f32", state, a, n);
    }

    /**
     * Gives the acceleration of a small body in the rotating frame of two large bodies.
     *
     * @param r position in distance units; three finite numbers, not at a body
     * @param v velocity in the rotating frame; three finite numbers
     * @param m mass ratio; finite, greater than zero and at most 1/2
     * @return the acceleration vector in the same units
     * @throws OrbitException when the C library rejects the input
     */
    public static Vector cr3bpAcceleration(double[] r, double[] v, double m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment rSeg = Native.vector(arena, "r", r);
            MemorySegment vSeg = Native.vector(arena, "v", v);
            MemorySegment out = arena.allocate(3 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_cr3bp_acceleration",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS))
                    .invoke(rSeg, vSeg, m, out, detail);
            Native.check(status, detail);
            return Vector.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Single-precision form of {@link #cr3bpAcceleration(double[], double[], double)}.
     *
     * @param r position in distance units; three finite numbers, not at a body
     * @param v velocity in the rotating frame; three finite numbers
     * @param m mass ratio; finite, greater than zero and at most 1/2
     * @return the acceleration vector in the same units
     * @throws OrbitException when the C library rejects the input
     */
    public static VectorF32 cr3bpAcceleration(float[] r, float[] v, float m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment rSeg = Native.vector(arena, "r", r);
            MemorySegment vSeg = Native.vector(arena, "v", v);
            MemorySegment out = arena.allocate(3 * 4L, 4);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_cr3bp_acceleration_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS))
                    .invoke(rSeg, vSeg, m, out, detail);
            Native.check(status, detail);
            return VectorF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives the Jacobi constant of a small body near two large bodies.
     *
     * @param r position in distance units; three finite numbers, not at a body
     * @param v velocity in the rotating frame; three finite numbers
     * @param m mass ratio; finite, greater than zero and at most 1/2
     * @return the Jacobi constant
     * @throws OrbitException when the C library rejects the input
     */
    public static double jacobiConstant(double[] r, double[] v, double m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment rSeg = Native.vector(arena, "r", r);
            MemorySegment vSeg = Native.vector(arena, "v", v);
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_jacobi_constant",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS))
                    .invoke(rSeg, vSeg, m, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Single-precision form of {@link #jacobiConstant(double[], double[], double)}.
     *
     * @param r position in distance units; three finite numbers, not at a body
     * @param v velocity in the rotating frame; three finite numbers
     * @param m mass ratio; finite, greater than zero and at most 1/2
     * @return the Jacobi constant
     * @throws OrbitException when the C library rejects the input
     */
    public static float jacobiConstant(float[] r, float[] v, float m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment rSeg = Native.vector(arena, "r", r);
            MemorySegment vSeg = Native.vector(arena, "v", v);
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_jacobi_constant_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS))
                    .invoke(rSeg, vSeg, m, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Finds the five Lagrange points of two large bodies.
     *
     * @param m mass ratio; finite, greater than zero and at most 1/2
     * @return the five Lagrange points L1 to L5
     * @throws OrbitException when the C library rejects the input or does not converge
     */
    public static Lagrange lagrangePoints(double m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(15 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lagrange_points",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS))
                    .invoke(m, out, detail);
            Native.check(status, detail);
            return Lagrange.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Single-precision form of {@link #lagrangePoints(double)}.
     *
     * @param m mass ratio; finite, greater than zero and at most 1/2
     * @return the five Lagrange points L1 to L5
     * @throws OrbitException when the C library rejects the input or does not converge
     */
    public static LagrangeF32 lagrangePoints(float m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(15 * 4L, 4);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_lagrange_points_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS))
                    .invoke(m, out, detail);
            Native.check(status, detail);
            return LagrangeF32.read(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives the two-body state transition matrix after a time step.
     *
     * @param state position in L and velocity in L/t; finite, position not zero
     * @param dt time step in t; finite, may be negative
     * @param mu gravity strength in L^3/t^2; finite and greater than zero
     * @return a 36-element row-major 6 by 6 matrix
     * @throws OrbitException when the C library rejects the input
     */
    public static double[] stateTransitionMatrix(State state, double dt, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(36 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_state_transition_matrix",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS))
                    .invoke(stateSeg, dt, mu, out, detail);
            Native.check(status, detail);
            return readMatrix6(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Single-precision form of {@link #stateTransitionMatrix(State, double, double)}.
     *
     * @param state position in L and velocity in L/t; finite, position not zero
     * @param dt time step in t; finite, may be negative
     * @param mu gravity strength in L^3/t^2; finite and greater than zero
     * @return a 36-element row-major 6 by 6 matrix
     * @throws OrbitException when the C library rejects the input
     */
    public static float[] stateTransitionMatrix(StateF32 state, float dt, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 4L, 4);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(36 * 4L, 4);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_state_transition_matrix_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS))
                    .invoke(stateSeg, dt, mu, out, detail);
            Native.check(status, detail);
            return readMatrix6F32(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives the covariance of an orbit state after a time step.
     *
     * @param state position in L and velocity in L/t; finite, position not zero
     * @param cov 36-element row-major 6 by 6 covariance matrix; finite, symmetric, no negative diagonal
     * @param dt time step in t; finite, may be negative
     * @param mu gravity strength in L^3/t^2; finite and greater than zero
     * @return a 36-element row-major 6 by 6 covariance matrix after dt
     * @throws OrbitException when the C library rejects the input
     */
    public static double[] propagateCovariance(State state, double[] cov, double dt, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment covSeg = matrix6(arena, "cov", cov);
            MemorySegment out = arena.allocate(36 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_propagate_covariance",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS))
                    .invoke(stateSeg, covSeg, dt, mu, out, detail);
            Native.check(status, detail);
            return readMatrix6(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Single-precision form of {@link #propagateCovariance(State, double[], double, double)}.
     *
     * @param state position in L and velocity in L/t; finite, position not zero
     * @param cov 36-element row-major 6 by 6 covariance matrix; finite, symmetric, no negative diagonal
     * @param dt time step in t; finite, may be negative
     * @param mu gravity strength in L^3/t^2; finite and greater than zero
     * @return a 36-element row-major 6 by 6 covariance matrix after dt
     * @throws OrbitException when the C library rejects the input
     */
    public static float[] propagateCovariance(StateF32 state, float[] cov, float dt, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 4L, 4);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment covSeg = matrix6(arena, "cov", cov);
            MemorySegment out = arena.allocate(36 * 4L, 4);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_propagate_covariance_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS))
                    .invoke(stateSeg, covSeg, dt, mu, out, detail);
            Native.check(status, detail);
            return readMatrix6F32(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives the covariance of an orbit state after a time step with process noise added.
     *
     * @param state position in L and velocity in L/t; finite, position not zero
     * @param cov 36-element row-major 6 by 6 covariance matrix; finite, symmetric, no negative diagonal
     * @param noise 36-element row-major 6 by 6 process noise matrix; finite, symmetric, no negative diagonal
     * @param dt time step in t; finite, may be negative
     * @param mu gravity strength in L^3/t^2; finite and greater than zero
     * @return a 36-element row-major 6 by 6 covariance matrix after dt
     * @throws OrbitException when the C library rejects the input
     */
    public static double[] propagateCovarianceWithNoise(
            State state, double[] cov, double[] noise, double dt, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment covSeg = matrix6(arena, "cov", cov);
            MemorySegment noiseSeg = matrix6(arena, "noise", noise);
            MemorySegment out = arena.allocate(36 * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_propagate_covariance_with_noise",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS))
                    .invoke(stateSeg, covSeg, noiseSeg, dt, mu, out, detail);
            Native.check(status, detail);
            return readMatrix6(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Single-precision form of {@link #propagateCovarianceWithNoise(State, double[], double[], double, double)}.
     *
     * @param state position in L and velocity in L/t; finite, position not zero
     * @param cov 36-element row-major 6 by 6 covariance matrix; finite, symmetric, no negative diagonal
     * @param noise 36-element row-major 6 by 6 process noise matrix; finite, symmetric, no negative diagonal
     * @param dt time step in t; finite, may be negative
     * @param mu gravity strength in L^3/t^2; finite and greater than zero
     * @return a 36-element row-major 6 by 6 covariance matrix after dt
     * @throws OrbitException when the C library rejects the input
     */
    public static float[] propagateCovarianceWithNoise(
            StateF32 state, float[] cov, float[] noise, float dt, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 4L, 4);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment covSeg = matrix6(arena, "cov", cov);
            MemorySegment noiseSeg = matrix6(arena, "noise", noise);
            MemorySegment out = arena.allocate(36 * 4L, 4);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_propagate_covariance_with_noise_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS))
                    .invoke(stateSeg, covSeg, noiseSeg, dt, mu, out, detail);
            Native.check(status, detail);
            return readMatrix6F32(out);
        } catch (Throwable t) {
            throw Native.rethrow(t);
        }
    }

    /**
     * Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.
     *
     * @param n mean motion of the target in rad/t; finite and greater than zero
     * @param t time in `t`; finite and not negative
     * @return A numeric vector of 36 numbers, row by row
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double[][] cwStateTransition(double n, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(288L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_cw_state_transition",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(n, t, out, detail);
            Native.check(status, detail);
            double[][] m = new double[6][6];
            for (int k = 0; k < 36; k++) {
                m[k / 6][k % 6] = out.getAtIndex(JAVA_DOUBLE, k);
            }
            return m;
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.
     *
     * @param n mean motion of the target in rad/t; finite and greater than zero
     * @param t time in `t`; finite and not negative
     * @return A numeric vector of 36 numbers, row by row
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float[][] cwStateTransition(float n, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(144L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_cw_state_transition_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(n, t, out, detail);
            Native.check(status, detail);
            float[][] m = new float[6][6];
            for (int k = 0; k < 36; k++) {
                m[k / 6][k % 6] = out.getAtIndex(JAVA_FLOAT, k);
            }
            return m;
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.
     *
     * @param state start position `r` in `L` and velocity `v` in `L/t` in the frame of the target
     * @param n mean motion of the target in rad/t; finite and greater than zero
     * @param t time in `t`; finite and not negative
     * @return A list with `r` and `v`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static State cwPropagate(State state, double n, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(48L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_cw_propagate",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(stateSeg, n, t, out, detail);
            Native.check(status, detail);
            return State.read(out);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.
     *
     * @param state start position `r` in `L` and velocity `v` in `L/t` in the frame of the target
     * @param n mean motion of the target in rad/t; finite and greater than zero
     * @param t time in `t`; finite and not negative
     * @return A list with `r` and `v`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static StateF32 cwPropagate(StateF32 state, float n, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(24L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_cw_propagate_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(stateSeg, n, t, out, detail);
            Native.check(status, detail);
            return StateF32.read(out);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.
     *
     * @param state start position `r` in `L` and velocity `v` in `L/t` in the frame of the target
     * @param n mean motion of the target in rad/t; finite and greater than zero
     * @param tof flight time in `t`; finite and greater than zero. A value near a multiple of half an orbit gives `RM_ORBIT_NO_VALUE`
     * @return A list with `r` and `v`: the first burn `r` and the second burn `v`, in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static LambertResult cwTwoImpulse(State state, double n, double tof) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 8L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(48L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_cw_two_impulse",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(stateSeg, n, tof, out, detail);
            Native.check(status, detail);
            return LambertResult.read(out);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.
     *
     * @param state start position `r` in `L` and velocity `v` in `L/t` in the frame of the target
     * @param n mean motion of the target in rad/t; finite and greater than zero
     * @param tof flight time in `t`; finite and greater than zero. A value near a multiple of half an orbit gives `RM_ORBIT_NO_VALUE`
     * @return A list with `r` and `v`: the first burn `r` and the second burn `v`, in `L/t`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static LambertResultF32 cwTwoImpulse(StateF32 state, float n, float tof) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateSeg = arena.allocate(6 * 4L, 8);
            Native.notNull("state", state);
            state.write(stateSeg);
            MemorySegment out = arena.allocate(24L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_cw_two_impulse_f32",
                    FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(stateSeg, n, tof, out, detail);
            Native.check(status, detail);
            return LambertResultF32.read(out);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.
     *
     * @param da difference of semi-major axis, chaser minus target, in `L`; finite and not zero is allowed
     * @return Along-track drift per orbit in L (negative when the chaser is lower)
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double hillDriftPerOrbit(double da) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_hill_drift_per_orbit",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(da, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.
     *
     * @param da difference of semi-major axis, chaser minus target, in `L`; finite and not zero is allowed
     * @return Along-track drift per orbit in L (negative when the chaser is lower)
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float hillDriftPerOrbit(float da) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_hill_drift_per_orbit_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(da, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.
     *
     * @param n mean motion of the target in rad/t; finite and greater than zero
     * @param da difference of semi-major axis, chaser minus target, in `L`; finite
     * @return Along-track drift speed in L/t
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double hillDriftRate(double n, double da) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_hill_drift_rate",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(n, da, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.
     *
     * @param n mean motion of the target in rad/t; finite and greater than zero
     * @param da difference of semi-major axis, chaser minus target, in `L`; finite
     * @return Along-track drift speed in L/t
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float hillDriftRate(float n, float da) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_hill_drift_rate_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(n, da, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.
     *
     * @param v0 start circular speed in `L/t`; finite and greater than zero
     * @param vf end circular speed in `L/t`; finite and greater than zero
     * @param di change of inclination in rad; finite
     * @return Total speed change in L/t
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double edelbaumDeltaV(double v0, double vf, double di) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_edelbaum_delta_v",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(v0, vf, di, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.
     *
     * @param v0 start circular speed in `L/t`; finite and greater than zero
     * @param vf end circular speed in `L/t`; finite and greater than zero
     * @param di change of inclination in rad; finite
     * @return Total speed change in L/t
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float edelbaumDeltaV(float v0, float vf, float di) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_edelbaum_delta_v_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(v0, vf, di, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.
     *
     * @param v0 start circular speed in `L/t`; finite and greater than zero
     * @param vf end circular speed in `L/t`; finite and greater than zero
     * @param di change of inclination in rad; finite
     * @return Start yaw angle in rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double edelbaumStartYaw(double v0, double vf, double di) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_edelbaum_start_yaw",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(v0, vf, di, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.
     *
     * @param v0 start circular speed in `L/t`; finite and greater than zero
     * @param vf end circular speed in `L/t`; finite and greater than zero
     * @param di change of inclination in rad; finite
     * @return Start yaw angle in rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float edelbaumStartYaw(float v0, float vf, float di) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_edelbaum_start_yaw_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(v0, vf, di, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.
     *
     * @param dv speed change in `L/t`; finite and greater than zero
     * @param a acceleration in `L/t^2`; finite and greater than zero
     * @return Time in t
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double constantAccelerationTime(double dv, double a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_constant_acceleration_time",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(dv, a, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.
     *
     * @param dv speed change in `L/t`; finite and greater than zero
     * @param a acceleration in `L/t^2`; finite and greater than zero
     * @return Time in t
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float constantAccelerationTime(float dv, float a) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_constant_acceleration_time_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(dv, a, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.
     *
     * @param vInf excess speed before the burn in `L/t`; finite and not negative
     * @param dv speed change of the burn in `L/t`; finite
     * @param rp distance of the closest point in `L`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Excess speed after the burn in L/t. A burn that leaves a bound orbit gives `RM_ORBIT_NO_VALUE`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double oberthExcessSpeed(double vInf, double dv, double rp, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_oberth_excess_speed",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(vInf, dv, rp, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.
     *
     * @param vInf excess speed before the burn in `L/t`; finite and not negative
     * @param dv speed change of the burn in `L/t`; finite
     * @param rp distance of the closest point in `L`; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Excess speed after the burn in L/t. A burn that leaves a bound orbit gives `RM_ORBIT_NO_VALUE`
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float oberthExcessSpeed(float vInf, float dv, float rp, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_oberth_excess_speed_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(vInf, dv, rp, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives how far west the ground track moves in one orbit. Use it to see how passes line up.
     *
     * @param period orbit period in `t`; finite and greater than zero
     * @param omega rotation rate of the central body in rad/t; finite
     * @return Shift of the track per orbit in rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double groundTrackShift(double period, double omega) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_ground_track_shift",
                    FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(period, omega, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives how far west the ground track moves in one orbit. Use it to see how passes line up.
     *
     * @param period orbit period in `t`; finite and greater than zero
     * @param omega rotation rate of the central body in rad/t; finite
     * @return Shift of the track per orbit in rad
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float groundTrackShift(float period, float omega) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_ground_track_shift_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(period, omega, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.
     *
     * @param revs number of revolutions; greater than zero
     * @param days number of days; greater than zero
     * @param omega rotation rate of the central body in rad/t; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Semi-major axis in L
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static double repeatGroundTrackSemiMajorAxis(int revs, int days, double omega, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            Native.unsigned("revs", revs);
            Native.unsigned("days", days);
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_repeat_ground_track_semi_major_axis",
                    FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS)).invoke(revs, days, omega, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }

    /**
     * Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.
     *
     * @param revs number of revolutions; greater than zero
     * @param days number of days; greater than zero
     * @param omega rotation rate of the central body in rad/t; finite and greater than zero
     * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
     * @return Semi-major axis in L
     * @throws OrbitException when the C library rejects the input or finds no value
     */
    public static float repeatGroundTrackSemiMajorAxis(int revs, int days, float omega, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            Native.unsigned("revs", revs);
            Native.unsigned("days", days);
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8L);
            int status = (int) Native.handle("rm_orbit_repeat_ground_track_semi_major_axis_f32",
                    FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS)).invoke(revs, days, omega, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        } catch (Throwable failure) {
            throw Native.rethrow(failure);
        }
    }
}
