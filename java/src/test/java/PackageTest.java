import java.io.StringReader;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.xpath.XPath;
import javax.xml.xpath.XPathFactory;
import org.w3c.dom.Document;
import org.xml.sax.InputSource;

/** Checks Central metadata offline, including the Cargo version and attached jars. */
public final class PackageTest {
    private PackageTest() {
    }

    private static String value(XPath xpath, Document doc, String path) throws Exception {
        return xpath.evaluate(path, doc).strip();
    }

    private static void validate(String xml, String version) throws Exception {
        DocumentBuilderFactory factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        Document doc = factory.newDocumentBuilder().parse(new InputSource(new StringReader(xml)));
        XPath xpath = XPathFactory.newInstance().newXPath();
        Check.that(value(xpath, doc, "/project/groupId").equals("com.ricemath"), "groupId");
        Check.that(value(xpath, doc, "/project/artifactId").equals("ricemath-orbit"), "artifactId");
        Check.that(value(xpath, doc, "/project/version").equals(version), "Cargo version mismatch");
        for (String field : new String[] {"name", "description", "url", "developers/developer/name",
                "scm/connection", "scm/developerConnection", "scm/url"}) {
            Check.that(!value(xpath, doc, "/project/" + field).isEmpty(), "missing " + field);
        }
        Check.that(value(xpath, doc, "/project/url").equals("https://ricemath.com"), "url");
        for (String license : new String[] {"MIT", "Apache-2.0"}) {
            Check.that(!value(xpath, doc, "/project/licenses/license[name='" + license
                    + "']/url").isEmpty(), "missing license " + license);
        }
        Check.that(value(xpath, doc, "count(/project/dependencies/dependency)").equals("0"),
                "runtime dependencies");
        for (String pair : new String[] {"maven-source-plugin:jar-no-fork", "maven-javadoc-plugin:jar"}) {
            String[] parts = pair.split(":");
            Check.that(!value(xpath, doc, "/project/build/plugins/plugin[artifactId='" + parts[0]
                    + "']/executions/execution/goals/goal[text()='" + parts[1] + "']").isEmpty(),
                    "missing attached jar " + pair);
        }
        Check.that(value(xpath, doc, "/project/properties/maven.compiler.release").equals("22"),
                "Java release");
    }

    /**
     * Checks the real metadata and rejects a mismatched version and missing license.
     *
     * @param args not used
     * @throws Exception when metadata cannot be read or parsed
     */
    public static void main(String[] args) throws Exception {
        String cargo = Files.readString(Path.of(Check.root("Cargo.toml")));
        Matcher matcher = Pattern.compile("(?m)^version = \"([^\"]+)\"$").matcher(cargo);
        Check.that(matcher.find(), "missing Cargo version");
        String version = matcher.group(1);
        String xml = Files.readString(Path.of(Check.root("java/pom.xml")));
        validate(xml, version);
        for (String bad : new String[] {
                xml.replace("<version>" + version + "</version>", "<version>wrong</version>"),
                xml.replace("<name>MIT</name>", "<name>other</name>"),
                xml.replace("<goal>jar-no-fork</goal>", "<goal>other</goal>")}) {
            boolean rejected = false;
            try {
                validate(bad, version);
            } catch (AssertionError e) {
                rejected = true;
            }
            Check.that(rejected, "invalid metadata accepted");
        }
        System.out.println("PackageTest OK version " + version);
    }
}
