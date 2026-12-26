import com.ricemath.orbit.ErrorKind;
import com.ricemath.orbit.Orbit;
import com.ricemath.orbit.OrbitException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays tests/data/relative.tsv (read in place) with the tolerance of tests/relative.rs. */
public final class RelativeTest {
    private static final double EPS = 2.220446049250313e-16;

    private RelativeTest() {
    }

    private static double num(String s) {
        return switch (s) {
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            case "nan" -> Double.NaN;
            default -> Double.parseDouble(s);
        };
    }

    private static Orbit.State pair(double[] a) {
        return new Orbit.State(a[2], a[3], a[4], a[5], a[6], a[7]);
    }

    private static double call(String function, String variant, double[] a) {
        int[] ix = new int[4];
        for (int i = 0; i < Math.min(4, variant.length()); i++) {
            ix[i] = Character.isDigit(variant.charAt(i)) ? variant.charAt(i) - '0' : 0;
        }
        switch (function) {
            case "cw_state_transition":
                return Orbit.cwStateTransition(a[0], a[1])[ix[0]][ix[1]];
            case "cw_propagate": {
                Orbit.State s = Orbit.cwPropagate(pair(a), a[0], a[1]);
                return new double[] {s.rx(), s.ry(), s.rz(), s.vx(), s.vy(), s.vz()}[ix[0]];
            }
            case "cw_two_impulse": {
                Orbit.LambertResult l = Orbit.cwTwoImpulse(pair(a), a[0], a[1]);
                double[] d = variant.startsWith("dv1")
                        ? new double[] {l.v1x(), l.v1y(), l.v1z()}
                        : new double[] {l.v2x(), l.v2y(), l.v2z()};
                return d[ix[3]];
            }
            case "hill_drift_per_orbit":
                return Orbit.hillDriftPerOrbit(a[0]);
            case "hill_drift_rate":
                return Orbit.hillDriftRate(a[0], a[1]);
            case "edelbaum_delta_v":
                return Orbit.edelbaumDeltaV(a[0], a[1], a[2]);
            case "edelbaum_start_yaw":
                return Orbit.edelbaumStartYaw(a[0], a[1], a[2]);
            case "constant_acceleration_time":
                return Orbit.constantAccelerationTime(a[0], a[1]);
            case "oberth_excess_speed":
                return Orbit.oberthExcessSpeed(a[0], a[1], a[2], a[3]);
            case "ground_track_shift":
                return Orbit.groundTrackShift(a[0], a[1]);
            case "repeat_ground_track_semi_major_axis":
                return Orbit.repeatGroundTrackSemiMajorAxis((int) a[0], (int) a[1], a[2], a[3]);
            default:
                throw new AssertionError("unknown function " + function);
        }
    }

    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Path.of(Check.root("tests/data/relative.tsv")));
        int rows = 0;
        int errors = 0;
        boolean header = true;
        for (String line : lines) {
            if (line.startsWith("#")) {
                continue;
            }
            if (header) {
                header = false;
                continue;
            }
            String[] f = line.split("\t", -1);
            Check.that(f.length == 14, "malformed row: " + line);
            double[] a = java.util.Arrays.stream(f, 2, 10).filter(x -> !x.equals("-"))
                    .mapToDouble(RelativeTest::num).toArray();
            rows++;
            if (f[10].equals("-")) {
                double oracle = Double.parseDouble(f[11]);
                double scale = Double.parseDouble(f[12]);
                double k = Double.parseDouble(f[13]);
                double got = call(f[0], f[1], a);
                Check.that(Math.abs(got - oracle) <= k * EPS * scale, line + ": got " + got);
            } else {
                errors++;
                ErrorKind want = f[10].equals("!") ? ErrorKind.NO_VALUE : ErrorKind.INVALID_INPUT;
                try {
                    call(f[0], f[1], a);
                } catch (OrbitException e) {
                    Check.that(e.kind() == want, line + ": kind " + e.kind());
                    continue;
                }
                throw new AssertionError("no error for " + line);
            }
        }
        Check.that(rows > 500 && errors > 10, "rows " + rows + " errors " + errors);

        Orbit.StateF32 s = Orbit.cwPropagate(new Orbit.StateF32(100f, -250f, 40f, 0.2f, -0.1f, 0.05f),
                0.00113f, 1700f);
        Check.that(Math.abs(s.rx() - 431.46f) < 0.05f, "propagate f32");
        Check.that(Orbit.cwStateTransition(0.00113f, 1700f).length == 6, "matrix f32");
        Check.that(Math.abs(Orbit.hillDriftRate(0.00113f, 1f) - Orbit.hillDriftRate(0.00113, 1.0)) < 1e-6,
                "f32 drift rate");
        try {
            Orbit.constantAccelerationTime(1.0, -1.0);
            throw new AssertionError("a negative acceleration must fail");
        } catch (OrbitException e) {
            Check.that(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        }
        System.out.println("RelativeTest OK");
    }
}
