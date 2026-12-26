import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

/** Checks that java/README.md has the example, its output, an error example and each section. */
public final class ReadmeTest {
    private ReadmeTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        String readme = Files.readString(Path.of(Check.root("java/README.md")),
                StandardCharsets.UTF_8);
        String source = Files.readString(Path.of(Check.root("java/src/test/java/Example.java")),
                StandardCharsets.UTF_8);
        PrintStream real = System.out;
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        System.setOut(new PrintStream(buffer, true, StandardCharsets.UTF_8));
        try {
            Example.main(new String[0]);
        } finally {
            System.setOut(real);
        }
        String output = buffer.toString(StandardCharsets.UTF_8).replace("\r\n", "\n");
        String body = source.substring(source.indexOf("public final class Example"));
        Check.that(readme.contains(body.strip()), "README does not hold the example source");
        Check.that(readme.contains("```text\n" + output + "```"),
                "README does not hold the example output:\n" + output);
        Check.that(output.contains("error kind: INVALID_INPUT"), "error example output");
        int quick = readme.indexOf("## Quick start");
        int later = readme.indexOf("## Inputs with uncertainty");
        Check.that(quick > 0 && later > quick, "uncertainty section comes after the quick start");
        String head = readme.substring(quick, readme.indexOf("\n## How to call a function", quick)).toLowerCase(java.util.Locale.ROOT);
        Check.that(!head.contains("uncertain") && !head.contains("measured.exact"),
                "plain part mentions uncertainty");
        Check.that(readme.contains("Plain calls do not change."), "plain calls statement");
        Check.that(readme.contains("Measured.exact(x)") && readme.contains("standard deviation")
                && readme.contains("near_limit") && readme.contains("UNAVAILABLE_OUTPUT"),
                "uncertainty topics");
        for (String name : new String[] {
            "sgp4Init", "sgp4Propagate", "tleChecksum", "parseTle",
            "cr3bpMassRatio", "cr3bpAngularRate", "cr3bpTimeToSi", "cr3bpTimeFromSi",
            "cr3bpToSi", "cr3bpFromSi", "cr3bpAcceleration", "jacobiConstant",
            "lagrangePoints", "stateTransitionMatrix", "propagateCovariance",
            "propagateCovarianceWithNoise"
        }) {
            Check.that(readme.contains("\n### " + name + "\n\n**In plain words:** "),
                    "no section for " + name);
        }
        double m = 0.01215058560962404;
        com.ricemath.orbit.Orbit.Lagrange lp = com.ricemath.orbit.Orbit.lagrangePoints(m);
        double jc = com.ricemath.orbit.Orbit.jacobiConstant(
                new double[] {lp.l1().vx(), lp.l1().vy(), lp.l1().vz()},
                new double[] {0.0, 0.0, 0.0}, m);
        String threeBodyOut = String.format(java.util.Locale.ROOT,
                "L1 x = %.9f, Jacobi constant at L1 = %.9f", lp.l1().vx(), jc);
        Check.that(readme.contains(threeBodyOut),
                "three-body example output not in README: " + threeBodyOut);
        Check.that(readme.contains("checksum: 1\nsatnum: 5\nepoch year: 2000\n"),
                "TLE example output");
        Check.that(readme.contains("<!-- user-page -->"), "user-page mark");
        Check.that(readme.contains("https://github.com/ricemath/ricemath-orbit/tree/main/java"),
                "link");
        System.out.println("ReadmeTest ok");
    }
}
