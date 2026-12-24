import com.ricemath.orbit.ErrorKind;
import com.ricemath.orbit.Measured;
import com.ricemath.orbit.OrbitException;
import com.ricemath.orbit.UncertainResult;
import java.util.ArrayList;
import java.util.List;
import java.util.ResourceBundle;

/** Checks Measured, the result record, unavailable outputs and the near_limit warning. */
public final class MeasuredTest {
    private MeasuredTest() {
    }

    private static final class Capture implements System.Logger {
        private final List<String> lines = new ArrayList<>();

        @Override
        public String getName() {
            return "capture";
        }

        @Override
        public boolean isLoggable(Level level) {
            return true;
        }

        @Override
        public void log(Level level, ResourceBundle bundle, String msg, Throwable thrown) {
            lines.add(level + " " + msg);
        }

        @Override
        public void log(Level level, ResourceBundle bundle, String format, Object... params) {
            lines.add(level + " " + format);
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Measured m = new Measured(2.5, 0.25);
        Check.that(m.value() == 2.5 && m.stdDev() == 0.25, "construct");
        Measured e = Measured.exact(7.0);
        Check.that(e.value() == 7.0 && e.stdDev() == 0.0, "exact");

        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("no error for " + bad);
            } catch (OrbitException x) {
                Check.that(x.field().equals("std_dev"), "field " + x.field());
                Check.that(x.kind() == ErrorKind.INVALID_STD_DEV, "kind " + x.kind());
            }
        }

        Capture log = new Capture();
        UncertainResult.setLogger(log);
        double[] g = {1.0, 2.0};
        UncertainResult ok = UncertainResult.fromNative("dv", 0, 0, 3.0, 0.5, g, "", "");
        g[0] = 9.0;
        Check.that(ok.isAvailable(), "available");
        Check.that(ok.value() == 3.0 && ok.stdDev() == 0.5, "numbers");
        Check.that(ok.gradient().length == 2 && ok.gradient()[0] == 1.0, "gradient");
        Check.that(ok.warnings().isEmpty() && log.lines.isEmpty(), "no warning");

        UncertainResult gone = UncertainResult.fromNative("dv", 0, 2 + 256, 0.0, 0.0, g, "",
                "no finite value");
        Check.that(!gone.isAvailable(), "unavailable");
        try {
            gone.value();
            throw new AssertionError("no error");
        } catch (OrbitException x) {
            Check.that(x.kind() == ErrorKind.UNAVAILABLE_OUTPUT, "unavailable kind");
            Check.that(x.field().equals("dv"), "output identity");
            Check.that(x.reason().equals("no finite value"), "reason");
        }

        UncertainResult near = UncertainResult.fromNative("dv", 0, 1, 3.0, 0.5, g, "radius", "");
        Check.that(near.warnings().size() == 1 && near.warnings().get(0).contains("radius"),
                "warnings " + near.warnings());
        Check.that(near.toString().contains("near_limit") && near.toString().contains("radius"),
                "toString " + near);
        Check.that(log.lines.size() == 1 && log.lines.get(0).startsWith("WARNING"),
                "log " + log.lines);

        try {
            UncertainResult.fromNative("dv", 1, 0, 0.0, 0.0, g, "mu", "bad");
            throw new AssertionError("no error");
        } catch (OrbitException x) {
            Check.that(x.kind() == ErrorKind.INVALID_INPUT, "native kind");
        }
        UncertainResult.setLogger(null);
        System.out.println("MeasuredTest OK");
    }
}
