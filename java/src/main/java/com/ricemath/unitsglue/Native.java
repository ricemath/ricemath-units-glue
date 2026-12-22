package com.ricemath.unitsglue;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;

// FFM calls are restricted by design; the runtime requires explicit native access.
@SuppressWarnings("restricted")
final class Native {
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() { }

    private static SymbolLookup load() {
        if (ValueLayout.ADDRESS.byteSize() != 8) {
            throw new UnsatisfiedLinkError("UnitsGlue requires a 64-bit C ABI");
        }
        String filename = System.mapLibraryName("ricemath_units_glue_capi");
        List<String> failures = new ArrayList<>();
        String property = System.getProperty("ricemath.units-glue.lib");
        String environment = System.getenv("RICEMATH_UNITS_GLUE_LIB");
        for (String candidate : new String[] {property, environment}) {
            if (candidate != null && !candidate.isBlank()) {
                try {
                    return SymbolLookup.libraryLookup(Path.of(candidate).toAbsolutePath(), Arena.global());
                } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
                    failures.add(candidate + ": " + error.getMessage());
                }
            }
        }
        try (InputStream resource = Native.class.getResourceAsStream("/com/ricemath/unitsglue/native/" + filename)) {
            if (resource != null) {
                Path temporary = Files.createTempFile("unitsglue-", "-" + filename);
                temporary.toFile().deleteOnExit();
                Files.copy(resource, temporary, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(temporary, Arena.global());
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
            failures.add("jar resource: " + error.getMessage());
        }
        try {
            return SymbolLookup.libraryLookup(filename, Arena.global());
        } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
            failures.add(error.getMessage());
        }
        // libraryLookup uses the platform loader; also honour Java's explicit library path.
        for (String directory : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            try {
                return SymbolLookup.libraryLookup(Path.of(directory, filename).toAbsolutePath(), Arena.global());
            } catch (IllegalArgumentException | UnsatisfiedLinkError error) {
                failures.add(error.getMessage());
            }
        }
        throw new UnsatisfiedLinkError("Cannot load " + filename
                + "; set -Dricemath.units-glue.lib=/path/to/" + filename
                + " or RICEMATH_UNITS_GLUE_LIB. " + String.join("; ", failures));
    }

    private static MemoryLayout layout(Object value) {
        if (value instanceof MemorySegment) return ValueLayout.ADDRESS;
        if (value instanceof Integer) return ValueLayout.JAVA_INT;
        if (value instanceof Long) return ValueLayout.JAVA_LONG;
        if (value instanceof Float) return ValueLayout.JAVA_FLOAT;
        if (value instanceof Double) return ValueLayout.JAVA_DOUBLE;
        throw new IllegalArgumentException("Unsupported C argument type");
    }

    static Object invoke(String name, MemoryLayout result, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
                LIBRARY.find("rm_unitsglue_" + key).orElseThrow(
                        () -> new UnsatisfiedLinkError("Missing C symbol rm_unitsglue_" + key)),
                FunctionDescriptor.of(result, Arrays.stream(args).map(Native::layout).toArray(MemoryLayout[]::new))));
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("C call failed: " + name, error);
        }
    }

    static void call(Arena arena, String name, MemorySegment out, Object... inputs) {
        MemorySegment detail = arena.allocate(208, 8);
        Object[] args = Arrays.copyOf(inputs, inputs.length + 2);
        args[inputs.length] = out;
        args[inputs.length + 1] = detail;
        int code = (int) invoke(name, ValueLayout.JAVA_INT, args);
        if (code != 0) throw UnitsGlueException.read(code, detail);
    }

    static String text(MemorySegment text) {
        long length = text.get(ValueLayout.JAVA_LONG, 8);
        if (length == 0) return "";
        return new String(text.get(ValueLayout.ADDRESS, 0).reinterpret(length).toArray(ValueLayout.JAVA_BYTE),
                java.nio.charset.StandardCharsets.UTF_8);
    }

    static String cString(MemorySegment text) {
        return text.reinterpret(4096).getString(0);
    }
}
