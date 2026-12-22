/** Small helpers for the plain test programs. */
final class Check {
    private Check() {
    }

    static void that(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    static String root(String relative) {
        String base = System.getProperty("ricemath.root", ".");
        return base + "/" + relative;
    }
}
