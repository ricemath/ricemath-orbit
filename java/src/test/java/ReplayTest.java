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

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws Exception when a row fails
     */
    public static void main(String[] args) throws Exception {
        int a = replay("values.tsv", false);
        int b = replay("values_f32.tsv", true);
        System.out.println("ReplayTest ok: " + a + " + " + b + " rows");
    }
}
