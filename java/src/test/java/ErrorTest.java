import com.ricemath.orbit.Direction;
import com.ricemath.orbit.ErrorKind;
import com.ricemath.orbit.Orbit;
import com.ricemath.orbit.OrbitException;

/** Checks that a rejected input gives a Java exception with the error fields. */
public final class ErrorTest {
    private ErrorTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        OrbitException bad = null;
        try {
            Orbit.trueFromEccentric(Double.NaN, 0.5);
        } catch (OrbitException e) {
            bad = e;
        }
        Check.that(bad != null, "no exception");
        Check.that(bad.kind() == ErrorKind.INVALID_INPUT, "kind " + bad.kind());
        Check.that(bad.field().equals("eccentric_anomaly"), "field " + bad.field());
        Check.that(bad.argument() == 0, "argument " + bad.argument());
        Check.that(!bad.reason().isEmpty(), "reason");
        Check.that(bad.getMessage().contains("invalid_input"), "message " + bad.getMessage());

        try {
            Orbit.hyperbolicFromTrue(3.144734225148885, 1.0000000000000002);
            throw new AssertionError("no value error expected");
        } catch (OrbitException e) {
            Check.that(e.kind() == ErrorKind.NO_VALUE, "no value kind " + e.kind());
        }
        try {
            Orbit.trueFromEccentric(Float.NaN, 0.5f);
        } catch (OrbitException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "float kind");
        }
        try {
            Orbit.add(new double[] {1.0, 2.0}, new double[] {1.0, 2.0, 3.0});
            throw new AssertionError("short array");
        } catch (OrbitException e) {
            Check.that(e.field().equals("a"), "short array field " + e.field());
        }
        try {
            Orbit.lambertMulti(new double[] {1, 0, 0}, new double[] {0, 1, 0}, 1.0, 1.0,
                    Direction.PROGRADE, -1, false);
            throw new AssertionError("negative revs");
        } catch (OrbitException e) {
            Check.that(e.field().equals("revs"), "revs field " + e.field());
        }
        try {
            Orbit.lambert(new double[] {1, 0, 0}, new double[] {0, 1, 0}, 1.0, 1.0, null);
            throw new AssertionError("null direction");
        } catch (OrbitException e) {
            Check.that(e.field().equals("direction"), "direction field " + e.field());
        }
        System.out.println("ErrorTest ok");
    }
}
