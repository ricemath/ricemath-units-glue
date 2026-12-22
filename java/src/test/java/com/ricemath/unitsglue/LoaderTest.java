package com.ricemath.unitsglue;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;

/** Given loader locations and the user page, check loading and the exact example output. */
public final class LoaderTest {
    private LoaderTest() { }

    private static String process(List<String> options, String environment, String main, String classpath, boolean success) throws Exception {
        List<String> command = new ArrayList<>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        command.addAll(options);
        command.addAll(List.of("-cp", classpath, main));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_UNITS_GLUE_LIB");
        builder.environment().remove("LD_LIBRARY_PATH");
        builder.environment().remove("DYLD_LIBRARY_PATH");
        if (environment != null) builder.environment().put("RICEMATH_UNITS_GLUE_LIB", environment);
        Process child = builder.start();
        if (!child.waitFor(10, TimeUnit.SECONDS)) {
            child.destroyForcibly();
            throw new AssertionError("Java subprocess exceeded ten seconds");
        }
        String output = new String(child.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        BindingTest.check((child.exitValue() == 0) == success, "Unexpected subprocess result: " + output);
        return output.replace("\r\n", "\n");
    }

    /** Probe a library in a fresh JVM. */
    public static final class Probe {
        private Probe() { }
        /** Print the loaded library version.
         * @param args unused
         */
        public static void main(String[] args) { System.out.println(UnitsGlue.version()); }
    }

    private static String block(String text, String language) {
        String start = "```" + language + "\n";
        int offset = text.indexOf(start);
        BindingTest.check(offset >= 0, "Missing " + language + " block");
        return text.substring(offset + start.length(), text.indexOf("```", offset + start.length()));
    }

    /** Run loader and page checks.
     * @param args unused
     * @throws Exception when a subprocess or file fails
     */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        String library = System.getProperty("ricemath.units-glue.lib");
        String classpath = System.getProperty("java.class.path");
        String probe = Probe.class.getName();
        String version = UnitsGlue.version();
        String missing = Path.of("target", "missing-java-native-library").toAbsolutePath().toString();
        BindingTest.check(process(List.of("-Dricemath.units-glue.lib=" + library), missing, probe, classpath, true).contains(version), "Property loader");
        BindingTest.check(process(List.of("-Dricemath.units-glue.lib=" + missing), library, probe, classpath, true).contains(version), "Environment loader fallback");
        String filename = System.mapLibraryName("ricemath_units_glue_capi");
        Path resources = Files.createTempDirectory(Path.of("target"), "java-loader-");
        Path jarPath = resources.resolve("native.jar");
        try (var jar = new java.util.jar.JarOutputStream(Files.newOutputStream(jarPath))) {
            jar.putNextEntry(new java.util.jar.JarEntry("com/ricemath/unitsglue/native/" + filename));
            Files.copy(Path.of(library), jar);
            jar.closeEntry();
        }
        BindingTest.check(process(List.of("-Dricemath.units-glue.lib=" + missing), missing, probe,
                classpath + java.io.File.pathSeparator + jarPath, true).contains(version), "Jar resource loader");
        BindingTest.check(process(List.of("-Djava.library.path=" + Path.of(library).getParent()), null,
                probe, classpath, true).contains(version), "System library path loader");
        String failure = process(List.of("-Djava.library.path=" + missing, "-Dricemath.units-glue.lib=" + missing),
                missing, probe, classpath, false);
        BindingTest.check(failure.contains("ricemath.units-glue.lib") && failure.contains(filename), "Missing library diagnostic");
        String page = Files.readString(Path.of("java/README.md"));
        BindingTest.check(block(page, "java").equals(Files.readString(Path.of("java/examples/Example.java"))), "Page example differs from executable source");
        String actual = process(List.of("-Dricemath.units-glue.lib=" + library), null, "Example", classpath, true);
        BindingTest.check(actual.equals(block(page, "text")), "Page example output differs: " + actual);
        BindingTest.check(page.contains("<!-- user-page -->") && page.contains("## Release notes")
                && page.contains("https://github.com/ricemath/ricemath-units-glue/tree/main/java"), "Missing page sections");
        BindingTest.check(System.nanoTime() - start < 60_000_000_000L, "Loader checks exceeded one minute");
        System.out.println("Java loader and README example passed");
    }
}
