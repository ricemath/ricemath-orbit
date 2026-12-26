import com.ricemath.orbit.Direction;
import com.ricemath.orbit.ErrorKind;
import com.ricemath.orbit.Orbit;
import com.ricemath.orbit.OrbitException;
import java.lang.reflect.Constructor;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/** Replays the rows of the repository fixtures through the Java methods. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double num(String s) {
        return switch (s) {
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            case "nan" -> Double.NaN;
            default -> Double.parseDouble(s);
        };
    }

    private static String camel(String s) {
        String[] p = s.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    private static String spec(String function) {
        return switch (function) {
            case "classical_to_state" -> "Cs";
            case "state_to_classical" -> "Ts";
            case "equinoctial_to_state" -> "Es";
            case "state_to_equinoctial" -> "Ts";
            case "classical_to_equinoctial" -> "C";
            case "equinoctial_to_classical" -> "E";
            case "propagate" -> "Tss";
            case "lambert" -> "vvssD";
            default -> "";
        };
    }

    private static Class<?> recordClass(char kind, boolean f32) {
        String n = switch (kind) {
            case 'C' -> "Classical";
            case 'E' -> "Equinoctial";
            default -> "State";
        };
        try {
            return Class.forName("com.ricemath.orbit.Orbit$" + n + (f32 ? "F32" : ""));
        } catch (ClassNotFoundException e) {
            throw new AssertionError(e);
        }
    }

    private static Object number(double v, boolean f32) {
        return f32 ? (Object) (float) v : (Object) v;
    }

    private static Object build(Class<?> type, double[] a, int from, boolean f32) throws Exception {
        Constructor<?> c = type.getDeclaredConstructors()[0];
        Object[] args = new Object[c.getParameterCount()];
        for (int i = 0; i < args.length; i++) {
            args[i] = number(a[from + i], f32);
        }
        return c.newInstance(args);
    }

    private static Object call(String function, String variant, double[] a, int n, boolean f32)
            throws Exception {
        String spec = spec(function);
        List<Object> args = new ArrayList<>();
        List<Class<?>> types = new ArrayList<>();
        int at = 0;
        Class<?> sc = f32 ? float.class : double.class;
        if (spec.isEmpty()) {
            for (int i = 0; i < n; i++) {
                args.add(number(a[i], f32));
                types.add(sc);
            }
        }
        for (char k : spec.toCharArray()) {
            switch (k) {
                case 's' -> {
                    args.add(number(a[at++], f32));
                    types.add(sc);
                }
                case 'v' -> {
                    if (f32) {
                        args.add(new float[] {(float) a[at], (float) a[at + 1], (float) a[at + 2]});
                        types.add(float[].class);
                    } else {
                        args.add(new double[] {a[at], a[at + 1], a[at + 2]});
                        types.add(double[].class);
                    }
                    at += 3;
                }
                case 'D' -> {
                    args.add(variant.startsWith("retro") ? Direction.RETROGRADE
                            : Direction.PROGRADE);
                    types.add(Direction.class);
                }
                default -> {
                    Class<?> rc = recordClass(k, f32);
                    args.add(build(rc, a, at, f32));
                    types.add(rc);
                    at += rc.getRecordComponents().length;
                }
            }
        }
        Method m = Orbit.class.getMethod(camel(function), types.toArray(new Class<?>[0]));
        try {
            return m.invoke(null, args.toArray());
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) {
                throw r;
            }
            throw e;
        }
    }

    private static double field(Object result, String name) throws Exception {
        if (result instanceof Number n) {
            return n.doubleValue();
        }
        String want = name.replace("_", "").toLowerCase(Locale.ROOT);
        for (RecordComponent rc : result.getClass().getRecordComponents()) {
            if (rc.getName().toLowerCase(Locale.ROOT).equals(want)) {
                return ((Number) rc.getAccessor().invoke(result)).doubleValue();
            }
        }
        throw new AssertionError("no field " + name);
    }

    private static int replay(String file, boolean f32) throws Exception {
        double eps = f32 ? Math.pow(2, -23) : Math.pow(2, -52);
        int rows = 0;
        int errors = 0;
        for (String line : Files.readAllLines(Path.of(Check.root("tests/fixtures/" + file)),
                StandardCharsets.UTF_8)) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] c = line.split("\t", -1);
            String function = c[0];
            String variant = c[1];
            double[] a = new double[8];
            int n = 0;
            for (int i = 0; i < 8; i++) {
                if (!c[2 + i].equals("-")) {
                    a[n++] = num(c[2 + i]);
                }
            }
            String error = c[10];
            String field = variant.contains("/") ? variant.substring(variant.indexOf('/') + 1)
                    : variant;
            String where = file + " " + function + " " + variant + " " + line;
            rows++;
            if (!error.equals("-")) {
                try {
                    call(function, variant, a, n, f32);
                } catch (OrbitException e) {
                    errors++;
                    if (error.equals("NoValue")) {
                        Check.that(e.kind() == ErrorKind.NO_VALUE, "kind " + where);
                    } else {
                        Check.that(e.kind() == ErrorKind.INVALID_INPUT, "kind " + where);
                        Check.that(e.field().equals(error.substring("InvalidInput:".length())),
                                "field " + e.field() + " " + where);
                    }
                    continue;
                }
                throw new AssertionError("no error " + where);
            }
            double y = field(call(function, variant, a, n, f32), field);
            double o = num(c[11]);
            double scale = num(c[12]);
            double k = num(c[13]);
            boolean hasX = !c[14].equals("-");
            double bound = k * eps * scale;
            double diff;
            if (hasX) {
                bound += Math.abs(num(c[14]) - o);
                diff = Math.abs(y - num(c[14]));
            } else {
                diff = Math.abs(y - o);
            }
            Check.that(diff <= bound, "value " + y + " " + where);
        }
        Check.that(rows > 2000, "rows " + rows);
        Check.that(errors > 100, "error rows " + errors);
        return rows;
    }

    private static Orbit.Vector lagrangePoint(Orbit.Lagrange p, int n) {
        return switch (n) {
            case 1 -> p.l1();
            case 2 -> p.l2();
            case 3 -> p.l3();
            case 4 -> p.l4();
            default -> p.l5();
        };
    }

    private static void expectInvalid(Runnable call, String what) {
        try {
            call.run();
        } catch (OrbitException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, what + " kind " + e.kind());
            return;
        }
        throw new AssertionError("no OrbitException for " + what);
    }

    private static int replayThreeBody() throws Exception {
        double eps = Math.pow(2, -52);
        double[] cov = new double[36];
        double[] diagonal = {1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12};
        for (int i = 0; i < 6; i++) {
            cov[i * 7] = diagonal[i];
        }
        cov[3] = cov[18] = 3e-10;
        cov[10] = cov[25] = -5e-10;
        int rows = 0;
        for (String line : Files.readAllLines(Path.of(Check.root("tests/data/three_body.tsv")),
                StandardCharsets.UTF_8)) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t", -1);
            double[] a = new double[8];
            for (int i = 0; i < 8; i++) {
                a[i] = f[2 + i].equals("-") ? 0.0 : num(f[2 + i]);
            }
            double oracle = num(f[10]);
            double scale = num(f[11]);
            String name = f[0];
            String variant = f[1];
            Orbit.State state = new Orbit.State(a[0], a[1], a[2], a[3], a[4], a[5]);
            int first = Character.isDigit(variant.charAt(0)) ? variant.charAt(0) - '0' : 0;
            int at = 6 * first + (variant.charAt(variant.length() - 1) - '0');
            double got;
            double bound = Math.abs(oracle);
            switch (name) {
                case "lagrange_points" -> {
                    got = lagrangePoint(Orbit.lagrangePoints(a[0]), variant.charAt(1) - '0').vx();
                    bound = Math.max(bound, 1.0);
                }
                case "jacobi_constant" -> {
                    if (variant.charAt(0) == 'L') {
                        Orbit.Vector q = lagrangePoint(Orbit.lagrangePoints(a[0]),
                                variant.charAt(1) - '0');
                        got = Orbit.jacobiConstant(new double[] {q.vx(), q.vy(), q.vz()},
                                new double[] {0.0, 0.0, 0.0}, a[0]);
                    } else {
                        got = Orbit.jacobiConstant(new double[] {a[0], a[1], a[2]},
                                new double[] {a[3], a[4], a[5]}, a[6]);
                    }
                    bound = Math.max(bound, 1.0);
                }
                case "cr3bp_acceleration" -> {
                    Orbit.Vector w = Orbit.cr3bpAcceleration(new double[] {a[0], a[1], a[2]},
                            new double[] {a[3], a[4], a[5]}, a[6]);
                    got = new double[] {w.vx(), w.vy(), w.vz()}[first];
                    bound = Math.max(bound, 1.0);
                }
                case "state_transition_matrix" -> {
                    got = Orbit.stateTransitionMatrix(state, a[6], a[7])[at];
                    bound = scale;
                }
                case "propagate_covariance" -> {
                    got = Orbit.propagateCovariance(state, cov, a[6], a[7])[at];
                    bound = scale;
                }
                case "propagate_covariance_with_noise" -> {
                    got = Orbit.propagateCovarianceWithNoise(state, cov, cov, a[6], a[7])[at];
                    bound = scale;
                }
                case "cr3bp_mass_ratio" -> got = Orbit.cr3bpMassRatio(a[0], a[1]);
                case "cr3bp_angular_rate" -> got = Orbit.cr3bpAngularRate(a[0], a[1]);
                case "cr3bp_time_to_si" -> got = Orbit.cr3bpTimeToSi(a[0], a[1]);
                case "cr3bp_time_from_si" -> got = Orbit.cr3bpTimeFromSi(a[0], a[1]);
                case "cr3bp_to_si" -> {
                    Orbit.State s = Orbit.cr3bpToSi(state, a[6], a[7]);
                    got = new double[] {s.rx(), s.ry(), s.rz(), s.vx(), s.vy(), s.vz()}[first];
                }
                case "cr3bp_from_si" -> {
                    Orbit.State s = Orbit.cr3bpFromSi(state, a[6], a[7]);
                    got = new double[] {s.rx(), s.ry(), s.rz(), s.vx(), s.vy(), s.vz()}[first];
                }
                default -> throw new AssertionError("unknown function " + name);
            }
            Check.that(Math.abs(got - oracle) <= 64.0 * eps * bound,
                    name + " " + variant + ": " + got + " vs " + oracle);
            rows++;
        }
        Check.that(rows > 500, "three_body rows " + rows);

        // Single-precision smoke checks
        Check.that(Orbit.cr3bpMassRatio(1.0f, 1.0f) == 0.5f, "cr3bpMassRatio f32");
        Check.that(Orbit.cr3bpAngularRate(1.0f, 1.0f) == 1.0f, "cr3bpAngularRate f32");
        Check.that(Orbit.cr3bpTimeToSi(2.0f, 0.5f) == 4.0f, "cr3bpTimeToSi f32");
        Check.that(Orbit.cr3bpTimeFromSi(4.0f, 0.5f) == 2.0f, "cr3bpTimeFromSi f32");
        Orbit.StateF32 stF32 = new Orbit.StateF32(1.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f);
        Check.that(Orbit.cr3bpToSi(stF32, 2.0f, 1.0f).rx() == 2.0f, "cr3bpToSi f32");
        Check.that(Orbit.cr3bpFromSi(stF32, 2.0f, 1.0f).rx() == 0.5f, "cr3bpFromSi f32");
        Orbit.LagrangeF32 lpF32 = Orbit.lagrangePoints(0.0121505856f);
        Check.that(Math.abs(lpF32.l1().vx() - 0.8369151f) < 1e-5f, "lagrangePoints f32");
        Orbit.VectorF32 accF32 = Orbit.cr3bpAcceleration(
                new float[] {0.5f, 0.0f, 0.0f}, new float[] {0.0f, 0.0f, 0.0f}, 0.01f);
        Check.that(Float.isFinite(accF32.vx()), "cr3bpAcceleration f32");
        float jcF32 = Orbit.jacobiConstant(
                new float[] {0.5f, 0.0f, 0.0f}, new float[] {0.0f, 0.0f, 0.0f}, 0.01f);
        Check.that(Float.isFinite(jcF32), "jacobiConstant f32");
        float[] covF32 = new float[36];
        for (int i = 0; i < 6; i++) {
            covF32[i * 7] = 1e-6f;
        }
        Check.that(Orbit.stateTransitionMatrix(stF32, 0.0f, 1.0f)[0] == 1.0f, "stm f32");
        Check.that(Orbit.propagateCovariance(stF32, covF32, 0.0f, 1.0f)[0] == 1e-6f, "cov f32");
        Check.that(Orbit.propagateCovarianceWithNoise(stF32, covF32, covF32, 0.0f, 1.0f)[0]
                == 2e-6f, "covNoise f32");

        // One invalid input for each of the 12 functions
        Orbit.State okState = new Orbit.State(1.0, 0.0, 0.0, 0.0, 1.0, 0.0);
        expectInvalid(() -> Orbit.cr3bpMassRatio(1.0, 2.0), "cr3bpMassRatio");
        expectInvalid(() -> Orbit.cr3bpAngularRate(-1.0, 1.0), "cr3bpAngularRate");
        expectInvalid(() -> Orbit.cr3bpTimeToSi(1.0, 0.0), "cr3bpTimeToSi");
        expectInvalid(() -> Orbit.cr3bpTimeFromSi(1.0, 0.0), "cr3bpTimeFromSi");
        expectInvalid(() -> Orbit.cr3bpToSi(okState, 0.0, 1.0), "cr3bpToSi");
        expectInvalid(() -> Orbit.cr3bpFromSi(okState, 0.0, 1.0), "cr3bpFromSi");
        expectInvalid(() -> Orbit.cr3bpAcceleration(
                new double[] {0.5, 0.0, 0.0}, new double[] {0.0, 0.0, 0.0}, 0.0),
                "cr3bpAcceleration");
        expectInvalid(() -> Orbit.jacobiConstant(
                new double[] {0.5, 0.0}, new double[] {0.0, 0.0, 0.0}, 0.1), "jacobiConstant");
        expectInvalid(() -> Orbit.lagrangePoints(0.6), "lagrangePoints");
        expectInvalid(() -> Orbit.stateTransitionMatrix(okState, 1.0, 0.0),
                "stateTransitionMatrix");
        expectInvalid(() -> Orbit.propagateCovariance(okState, new double[3], 1.0, 1.0),
                "propagateCovariance");
        expectInvalid(() -> Orbit.propagateCovarianceWithNoise(
                okState, cov, new double[3], 1.0, 1.0), "propagateCovarianceWithNoise");
        return rows;
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws Exception when a row fails
     */
    public static void main(String[] args) throws Exception {
        int a = replay("values.tsv", false);
        int b = replay("values_f32.tsv", true);
        int c = replayThreeBody();
        System.out.println("ReplayTest ok: " + a + " + " + b + " + " + c + " rows");
    }
}
