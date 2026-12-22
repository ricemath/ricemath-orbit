import com.ricemath.orbit.Orbit;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Lists the functions of the C header. Each has a Java method (and a float form when the
 * header has one) or a line in the exception list of java/README.md.
 */
public final class CoverageTest {
    private CoverageTest() {
    }

    private static String camel(String s) {
        String[] p = s.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    private static boolean hasForm(String name, boolean f32) {
        for (Method m : Orbit.class.getMethods()) {
            if (!m.getName().equals(name) || !Modifier.isStatic(m.getModifiers())) {
                continue;
            }
            boolean isFloat = m.getReturnType().getSimpleName().endsWith("F32")
                    || m.getReturnType() == float.class;
            for (Class<?> p : m.getParameterTypes()) {
                isFloat |= p == float.class || p == float[].class
                        || p.getSimpleName().endsWith("F32");
            }
            boolean noArgs = m.getParameterCount() == 0;
            if (noArgs || isFloat == f32) {
                return true;
            }
        }
        return false;
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of(Check.root("capi/include/ricemath_orbit.h")),
                StandardCharsets.UTF_8);
        String readme = Files.readString(Path.of(Check.root("java/README.md")),
                StandardCharsets.UTF_8);
        Matcher m = Pattern.compile("(?m)^(?:int32_t|const char \\*) ?(rm_orbit_\\w+)\\(")
                .matcher(header);
        List<String> missing = new ArrayList<>();
        int count = 0;
        int listed = 0;
        while (m.find()) {
            String c = m.group(1);
            count++;
            String base = c.substring("rm_orbit_".length());
            boolean f32 = base.endsWith("_f32");
            if (f32) {
                base = base.substring(0, base.length() - 4);
            }
            if (hasForm(camel(base), f32)) {
                continue;
            }
            if (readme.contains("\n- `" + c + "`: ")) {
                listed++;
                continue;
            }
            missing.add(c);
        }
        Check.that(count > 100, "functions " + count);
        Check.that(missing.isEmpty(), "no Java method and no reason: " + missing);
        System.out.println("CoverageTest ok: " + count + " functions, " + listed + " listed");
    }
}
