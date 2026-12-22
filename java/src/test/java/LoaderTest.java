import com.ricemath.orbit.Orbit;

/** Checks loader diagnostics in a fresh process without a bundled platform. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Requires a failure that identifies the unavailable platform and override.
     *
     * @param args expected normalized platform
     */
    public static void main(String[] args) {
        try {
            Orbit.version();
            throw new AssertionError("unsupported platform loaded a library");
        } catch (UnsatisfiedLinkError e) {
            Check.that(e.getMessage().contains(args[0]), "missing platform: " + e);
            Check.that(e.getMessage().contains("ricemath.orbit.lib"), "missing override: " + e);
        }
        System.out.println("LoaderTest OK " + args[0]);
    }
}
