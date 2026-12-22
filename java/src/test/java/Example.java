import com.ricemath.orbit.Orbit;
import com.ricemath.orbit.OrbitException;

/** The example of java/README.md. */
public final class Example {
    private Example() {
    }

    /**
     * Prints one orbit calculation and one error.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Orbit.State start = new Orbit.State(7000.0, 0.0, 0.0, 0.0, 7.5, 0.0);
        Orbit.State later = Orbit.propagate(start, 600.0, 398600.4418);
        System.out.printf("position after 600 s: %.3f %.3f %.3f km%n",
                later.rx(), later.ry(), later.rz());
        Orbit.HohmannResult burn = Orbit.hohmann(7000.0, 42164.0, 398600.4418);
        System.out.printf("first burn: %.4f km/s%n", burn.dv1());
        try {
            Orbit.trueFromEccentric(Double.NaN, 0.5);
        } catch (OrbitException e) {
            System.out.println("error kind: " + e.kind());
            System.out.println("error field: " + e.field());
            System.out.println("error reason: " + e.reason());
        }
    }
}
