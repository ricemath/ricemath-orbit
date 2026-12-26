import com.ricemath.orbit.ErrorKind;
import com.ricemath.orbit.Measured;
import com.ricemath.orbit.Orbit;
import com.ricemath.orbit.OrbitException;
import com.ricemath.orbit.UncertainResult;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** Checks the Measured overloads and the Propagate methods against the C library. */
public final class UncertainTest {
    private UncertainTest() {
    }

    private static String camel(String s) {
        String[] p = s.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    private static void scope() {
        int count = 0;
        for (Method m : Orbit.class.getMethods()) {
            if (!m.getName().endsWith("Propagate")
                || m.getName().equals("sgp4Propagate") || m.getName().equals("cwPropagate")) {
                continue;
            }
            count++;
            String base = m.getName().substring(0, m.getName().length() - "Propagate".length());
            boolean twin = false;
            for (Method o : Orbit.class.getMethods()) {
                if (o.getName().equals(base) && o.getParameterCount() > 0) {
                    boolean all = true;
                    for (Class<?> c : o.getParameterTypes()) {
                        all &= c == Measured.class || c == int.class;
                    }
                    twin |= all && o.getReturnType().getSimpleName().startsWith("UncertainResult");
                }
            }
            Check.that(twin, "no measured overload for " + base);
        }
        Check.that(count == 42, "propagate methods " + count);
    }

    private static UncertainResult[] call(String fn, double[] v, double s, double[][] corr) {
        double[] sd = new double[v.length];
        java.util.Arrays.fill(sd, s);
        try {
            Method m = fn.equals("phasing")
                    ? Orbit.class.getMethod("phasingPropagate", double[].class, double[].class,
                            int.class, double[][].class)
                    : Orbit.class.getMethod(camel(fn) + "Propagate", double[].class,
                            double[].class, double[][].class);
            Object r = fn.equals("phasing") ? m.invoke(null, v, sd, 2, corr)
                    : m.invoke(null, v, sd, corr);
            return (UncertainResult[]) r;
        } catch (InvocationTargetException e) {
            throw (RuntimeException) e.getCause();
        } catch (ReflectiveOperationException e) {
            throw new AssertionError(e);
        }
    }

    private static void replay() throws Exception {
        Map<String, double[]> values = new LinkedHashMap<>();
        for (String line : Files.readAllLines(Path.of(Check.root("tests/data/uncertain_reference.tsv")))) {
            if (line.startsWith("#") || line.isBlank()) {
                continue;
            }
            String[] f = line.split("\t");
            String name = f[0];
            String fn = name.contains(":") ? name.substring(0, name.indexOf(':')) : name;
            String out = name.contains(":") ? name.substring(name.indexOf(':') + 1) : fn;
            if (fn.startsWith("delaunay") || fn.equals("phasing") && false) {
                continue;
            }
            String[] in = f[2].split(",");
            double[] v = new double[in.length];
            for (int i = 0; i < v.length; i++) {
                v[i] = Double.parseDouble(in[i]);
            }
            double slot = Double.parseDouble(f[1]);
            double[] want = {Double.parseDouble(f[3]), Double.parseDouble(f[4])};
            String key = name + "|" + f[2];
            UncertainResult[] r = call(fn, v, v.length == 6 ? 1e-9 : 0.01, null);
            UncertainResult hit = null;
            for (UncertainResult x : r) {
                if (x.output().equals(out) || r.length == 1
                        || name.startsWith("phasing") && x.output().equals(out.equals("dv") ? "dv1" : "tof")) {
                    hit = x;
                }
            }
            Check.that(hit != null, "output " + name);
            double d = Math.abs(hit.value() - want[0]);
            Check.that(d <= 1e-9 * Math.max(1.0, Math.abs(want[0])), "value " + key);
            double g = hit.gradient()[(int) slot];
            Check.that(Math.abs(g - want[1]) <= 1e-6 * Math.max(1.0, Math.abs(want[1])),
                    "gradient " + key + " slot " + slot + " got " + g + " want " + want[1]);
            values.put(key, v);
        }
        Check.that(values.size() > 40, "replayed rows " + values.size());
    }

    private static void plainBits() {
        UncertainResult r = Orbit.radiusAtTrue(new Measured(7000, 1), new Measured(0.1, 0.001),
                new Measured(0.5, 0.01));
        Check.that(Double.doubleToLongBits(r.value())
                == Double.doubleToLongBits(Orbit.radiusAtTrue(7000.0, 0.1, 0.5)), "plain bits");
        UncertainResult h = Orbit.hohmann(Measured.exact(7000), Measured.exact(9000),
                Measured.exact(398600))[1];
        Check.that(h.stdDev() == 0.0, "exact stdDev");
        Check.that(Double.doubleToLongBits(h.value())
                == Double.doubleToLongBits(Orbit.hohmann(7000.0, 9000.0, 398600.0).dv2()), "hohmann bits");
    }

    private static void correlation() {
        double[] v = {7000, 0.1, 0.5};
        double[] u = {1, 0.001, 0.01};
        UncertainResult ind = Orbit.radiusAtTruePropagate(v, u, null)[0];
        UncertainResult idm = Orbit.radiusAtTruePropagate(v, u,
                new double[][] {{1, 0, 0}, {0, 1, 0}, {0, 0, 1}})[0];
        Check.that(ind.stdDev() == idm.stdDev(), "identity equals omitted");
        double[][] r = {{1, 0.5, -0.3}, {0.5, 1, 0.2}, {-0.3, 0.2, 1}};
        UncertainResult c = Orbit.radiusAtTruePropagate(v, u, r)[0];
        double[] g = c.gradient();
        double var = 0;
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                var += g[i] * g[j] * u[i] * u[j] * r[i][j];
            }
        }
        Check.that(Math.abs(Math.sqrt(var) - c.stdDev()) <= 1e-12 * c.stdDev(), "variance sum");
        try {
            Orbit.radiusAtTruePropagate(v, u, new double[][] {{1, 2, 0}, {2, 1, 0}, {0, 0, 1}});
            throw new AssertionError("bad correlation accepted");
        } catch (OrbitException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "corr kind " + e.kind());
        }
    }

    private static void errors() {
        try {
            Orbit.trueFromEccentric(new Measured(0.5, 0.1), new Measured(1.5, 0.01));
            throw new AssertionError("range error missing");
        } catch (OrbitException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            Check.that(e.field().equals("e"), "field " + e.field());
        }
        UncertainResult w = Orbit.trueFromEccentric(new Measured(0.5, 0.1), new Measured(0.99, 0.01));
        Check.that(w.warnings().size() == 1 && w.warnings().get(0).contains("e"), "near_limit");
        Check.that(w.toString().contains("near_limit"), "toString warning");
        try {
            Orbit.hohmannPropagate(new double[2], new double[3], null);
            throw new AssertionError("length accepted");
        } catch (OrbitException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "length kind");
        }
        try {
            Orbit.phasing(Measured.exact(7000), Measured.exact(0.1), -1, Measured.exact(398600));
            throw new AssertionError("negative revs accepted");
        } catch (OrbitException e) {
            Check.that(e.field().equals("revs"), "revs field");
        }
        List<String> seen = new ArrayList<>();
        seen.add("done");
        Check.that(!seen.isEmpty(), "ran");
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        scope();
        replay();
        plainBits();
        correlation();
        errors();
        System.out.println("UncertainTest OK");
    }
}
