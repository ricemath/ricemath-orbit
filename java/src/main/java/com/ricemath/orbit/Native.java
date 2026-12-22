package com.ricemath.orbit;

import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** Loads the C library and checks the status of each call. */
@SuppressWarnings("restricted")
final class Native {
    /** The name of the system property that names the library file. */
    static final String PROPERTY = "ricemath.orbit.lib";
    /** The name of the environment variable that names the library file. */
    static final String ENVIRONMENT = "RICEMATH_ORBIT_LIB";
    /** The size in bytes of the C error detail. */
    static final long DETAIL_SIZE = 208;

    private static final class NativeLinker {
        private static final Linker INSTANCE = Linker.nativeLinker();
    }

    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static volatile SymbolLookup lookup;

    private Native() {
    }

    private static String os() {
        String name = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (name.startsWith("windows")) {
            return "windows";
        }
        if (name.startsWith("mac") || name.equals("darwin")) {
            return "macos";
        }
        return name.replace(' ', '-');
    }

    private static String platform() {
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x64" -> "x86_64";
            case "arm64" -> "aarch64";
            default -> arch;
        };
        return os() + "-" + arch;
    }

    static String fileName() {
        return switch (os()) {
            case "windows" -> "ricemath_orbit_capi.dll";
            case "macos" -> "libricemath_orbit_capi.dylib";
            default -> "libricemath_orbit_capi.so";
        };
    }

    private static void cleanup(Arena arena, Path target, Path dir) {
        try {
            arena.close();
        } finally {
            try {
                Files.deleteIfExists(target);
                Files.deleteIfExists(dir);
            } catch (IOException e) {
                // A locked file can be retried by the JVM's exit cleanup.
                dir.toFile().deleteOnExit();
                target.toFile().deleteOnExit();
            }
        }
    }

    private static SymbolLookup bundled(InputStream in, String file) throws IOException {
        Path dir = Files.createTempDirectory("ricemath-orbit-");
        Path target = dir.resolve(file);
        Arena arena = Arena.ofShared();
        try {
            Files.copy(in, target);
            SymbolLookup symbols = SymbolLookup.libraryLookup(target, arena);
            Runtime.getRuntime().addShutdownHook(new Thread(
                    () -> cleanup(arena, target, dir), "ricemath-orbit-cleanup"));
            return symbols;
        } catch (IOException | RuntimeException | Error e) {
            cleanup(arena, target, dir);
            throw e;
        }
    }

    private static SymbolLookup find() {
        String file = fileName();
        String platform = platform();
        StringBuilder tried = new StringBuilder();
        String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(property), Arena.global());
            } catch (RuntimeException | UnsatisfiedLinkError e) {
                tried.append("; property ").append(PROPERTY).append('=').append(property)
                        .append(" failed");
            }
        }
        String env = System.getenv(ENVIRONMENT);
        if (env != null && !env.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(env), Arena.global());
            } catch (RuntimeException | UnsatisfiedLinkError e) {
                tried.append("; variable ").append(ENVIRONMENT).append('=').append(env)
                        .append(" failed");
            }
        }
        String resource = "/native/" + platform + "/" + file;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in != null) {
                return bundled(in, file);
            }
            tried.append("; jar does not contain ").append(resource);
        } catch (IOException | RuntimeException | UnsatisfiedLinkError e) {
            tried.append("; jar resource ").append(resource).append(" failed: ")
                    .append(e.getMessage());
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (RuntimeException | UnsatisfiedLinkError e) {
            throw new UnsatisfiedLinkError("cannot load the ricemath orbit C library for platform "
                    + platform + ": set the system property " + PROPERTY
                    + " or the environment variable " + ENVIRONMENT + " to the file " + file + tried);
        }
    }

    static MethodHandle handle(String name, FunctionDescriptor descriptor) {
        MethodHandle cached = HANDLES.get(name);
        if (cached != null) {
            return cached;
        }
        SymbolLookup symbols = lookup;
        if (symbols == null) {
            synchronized (Native.class) {
                if (lookup == null) {
                    lookup = find();
                }
                symbols = lookup;
            }
        }
        MemorySegment address = symbols.find(name).orElseThrow(
                () -> new UnsatisfiedLinkError("the library has no function " + name));
        MethodHandle made = NativeLinker.INSTANCE.downcallHandle(address, descriptor);
        MethodHandle previous = HANDLES.putIfAbsent(name, made);
        return previous == null ? made : previous;
    }

    static RuntimeException rethrow(Throwable t) {
        if (t instanceof RuntimeException e) {
            return e;
        }
        if (t instanceof Error e) {
            throw e;
        }
        return new IllegalStateException(t);
    }

    static void notNull(String name, Object value) {
        if (value == null) {
            throw OrbitException.invalid(name, "the argument is null");
        }
    }

    static void unsigned(String name, int value) {
        if (value < 0) {
            throw OrbitException.invalid(name, "the argument must not be negative");
        }
    }

    static MemorySegment vector(Arena arena, String name, double[] value) {
        notNull(name, value);
        if (value.length != 3) {
            throw OrbitException.invalid(name, "the array must have 3 numbers");
        }
        return arena.allocateFrom(JAVA_DOUBLE, value);
    }

    static MemorySegment vector(Arena arena, String name, float[] value) {
        notNull(name, value);
        if (value.length != 3) {
            throw OrbitException.invalid(name, "the array must have 3 numbers");
        }
        return arena.allocateFrom(JAVA_FLOAT, value);
    }

    /** Throws the Java exception for a non-zero status. */
    static void check(int status, MemorySegment detail) throws Throwable {
        if (status == 0) {
            return;
        }
        int kindCode = (int) handle("rm_orbit_error_kind",
                FunctionDescriptor.of(JAVA_INT, JAVA_INT)).invoke(status);
        int argument = (status >>> 8) - 1;
        int set = detail.get(JAVA_INT, 4);
        long[] longs = {detail.get(JAVA_LONG, 8), detail.get(JAVA_LONG, 16),
            detail.get(JAVA_LONG, 24)};
        double[] doubles = {detail.get(JAVA_DOUBLE, 32), detail.get(JAVA_DOUBLE, 40)};
        String field = detail.asSlice(48, 32).getString(0);
        String reason = detail.asSlice(80, 128).getString(0);
        throw new OrbitException(ErrorKind.ofCode(kindCode), argument, field, reason, set,
                longs, doubles);
    }
}
