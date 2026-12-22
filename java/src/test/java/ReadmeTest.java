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
        Check.that(readme.contains("<!-- user-page -->"), "user-page mark");
        Check.that(readme.contains("https://github.com/ricemath/ricemath-orbit/tree/main/java"),
                "link");
        System.out.println("ReadmeTest ok");
    }
}
