import com.ricemath.orbit.Orbit;

/** Checks loader diagnostics in a fresh process without a bundled platform. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Requires a failure that identifies the unavailable platform and override.
     *
     * @param args OS name, architecture, and expected normalized platform
     * @throws ClassNotFoundException if the binding is absent
     */
    public static void main(String[] args) throws ClassNotFoundException {
        Class.forName("com.ricemath.orbit.Native");
        System.setProperty("os.name", args[0].replace('_', ' '));
        System.setProperty("os.arch", args[1]);
        try {
            Orbit.version();
            throw new AssertionError("unsupported platform loaded a library");
        } catch (UnsatisfiedLinkError e) {
            Check.that(e.getMessage().contains(args[2]), "missing platform: " + e);
            Check.that(e.getMessage().contains("ricemath.orbit.lib"), "missing override: " + e);
        }
        System.out.println("LoaderTest OK " + args[2]);
    }
}
