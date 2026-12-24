import com.ricemath.orbit.Measured;
import com.ricemath.orbit.Orbit;
import com.ricemath.orbit.OrbitException;
import com.ricemath.orbit.UncertainResult;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;

/** Checks that plain double and float calls compile without casts, keep their bits and stay fast. */
public final class CompatTest {
    private CompatTest() {
    }

    private static long bits(double x) {
        return Double.doubleToRawLongBits(x);
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        // Plain calls with no cast: the double form, the float form and a mixed call.
        double d = Orbit.trueFromEccentric(1.0, 0.5);
        float f = Orbit.trueFromEccentric(1.0f, 0.5f);
        double mixed = Orbit.trueFromEccentric(1.0f, 0.5);
        Check.that(bits(mixed) == bits(Orbit.trueFromEccentric(1.0, 0.5)), "mixed widens to double");
        Check.that(Float.floatToRawIntBits(f) == Float.floatToRawIntBits(
                Orbit.trueFromEccentric(1.0f, 0.5f)), "float repeatable");
        Orbit.HohmannResult h = Orbit.hohmann(7000.0, 42164.0, 398600.4418);
        Orbit.HohmannResultF32 hf = Orbit.hohmann(7000.0f, 42164.0f, 398600.4f);
        Orbit.HohmannResultF32 hi = Orbit.hohmann(7000, 42164, 398600);
        Check.that(hf != null && hi != null, "float forms return F32 records");
        Check.that(Orbit.stumpffC2(0.5) > 0.0 && Orbit.stumpffC2(0.5f) > 0.0f, "stumpff");

        // The nominal value of a measured call is the plain result, bit for bit.
        UncertainResult m = Orbit.trueFromEccentric(Measured.exact(1.0), Measured.exact(0.5));
        Check.that(bits(m.value()) == bits(d), "measured nominal equals plain");
        Check.that(m.stdDev() == 0.0, "exact inputs give no deviation");
        UncertainResult[] hm = Orbit.hohmann(Measured.exact(7000.0), Measured.exact(42164.0),
                Measured.exact(398600.4418));
        Check.that(bits(hm[0].value()) == bits(h.dv1()), "hohmann nominal equals plain");

        // The plain error is unchanged.
        try {
            Orbit.trueFromEccentric(Double.NaN, 0.5);
            throw new AssertionError("no error");
        } catch (OrbitException x) {
            Check.that(x.field().equals("eccentric_anomaly") && x.reason().equals("must be finite"),
                    "plain error " + x.field() + " " + x.reason());
        }

        // Signature scan: plain methods take no Measured and return no uncertain result.
        int plain = 0;
        for (Method md : Orbit.class.getMethods()) {
            if (!Modifier.isStatic(md.getModifiers()) || md.getDeclaringClass() != Orbit.class) {
                continue;
            }
            boolean measured = md.getReturnType().getSimpleName().startsWith("UncertainResult");
            for (Class<?> p : md.getParameterTypes()) {
                measured |= p == Measured.class;
            }
            if (md.getName().endsWith("Propagate") && !md.getName().equals("sgp4Propagate")) {
                measured = true;
            }
            if (!measured) {
                plain++;
            }
        }
        Check.that(plain > 100, "plain methods " + plain);

        // Repeatable measurement: plain calls cost less than measured calls.
        double sum = 0.0;
        for (int i = 0; i < 20000; i++) {
            sum += Orbit.trueFromEccentric(1.0 + i * 1e-6, 0.5);
        }
        long start = System.nanoTime();
        for (int i = 0; i < 20000; i++) {
            sum += Orbit.trueFromEccentric(1.0 + i * 1e-6, 0.5);
        }
        long plainNs = System.nanoTime() - start;
        start = System.nanoTime();
        for (int i = 0; i < 20000; i++) {
            sum += Orbit.trueFromEccentric(Measured.exact(1.0 + i * 1e-6), Measured.exact(0.5))
                    .value();
        }
        long measuredNs = System.nanoTime() - start;
        Check.that(sum != 0.0, "sum");
        Check.that(plainNs < measuredNs, "plain " + plainNs + " ns, measured " + measuredNs + " ns");
        System.out.println("CompatTest ok");
    }
}
