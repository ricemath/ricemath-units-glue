package com.ricemath.unitsglue;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;

/** Finds the C library inside the jar at native/OS-ARCH/FILE and copies it to a private folder. */
final class Bundled {
    private static final String PROPERTY = "ricemath.units-glue.lib";
    private static final String BASE = "ricemath_units_glue_capi";

    private Bundled() { }

    /** Return the platform name such as linux-x86_64.
     * @param osName the os.name value
     * @param archName the os.arch value
     * @return the platform name
     * @throws UnsatisfiedLinkError when the platform is not one of the supported ones
     */
    static String platform(String osName, String archName) {
        String os = osName == null ? "" : osName.toLowerCase(Locale.ROOT);
        String arch = archName == null ? "" : archName.toLowerCase(Locale.ROOT);
        String osPart = os.contains("linux") ? "linux" : os.contains("mac") || os.contains("darwin") ? "macos"
                : os.contains("windows") ? "windows" : null;
        String archPart = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
                : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : null;
        if (osPart == null || archPart == null) {
            throw new UnsatisfiedLinkError("The jar holds no C library for platform " + osName + "-" + archName
                    + "; set -D" + PROPERTY + "=/path/to/the/library");
        }
        return osPart + "-" + archPart;
    }

    /** Return the file name of the C library on a platform.
     * @param platform the platform name
     * @return the file name
     */
    static String file(String platform) {
        if (platform.startsWith("windows")) return BASE + ".dll";
        if (platform.startsWith("macos")) return "lib" + BASE + ".dylib";
        return "lib" + BASE + ".so";
    }

    /** Copy the library of a platform from the jar to a private temporary folder of this process.
     * @param osName the os.name value
     * @param archName the os.arch value
     * @return the path of the copy
     * @throws IOException when the copy fails
     * @throws UnsatisfiedLinkError when the jar holds no library for the platform
     */
    static Path extract(String osName, String archName) throws IOException {
        String platform = platform(osName, archName);
        String file = file(platform);
        try (InputStream resource = Bundled.class.getResourceAsStream("/native/" + platform + "/" + file)) {
            if (resource == null) {
                throw new UnsatisfiedLinkError("The jar holds no C library for platform " + platform
                        + "; set -D" + PROPERTY + "=/path/to/" + file);
            }
            Path folder = Files.createTempDirectory("unitsglue-");
            Path target = folder.resolve(file);
            // The folder is registered first, so it is removed last.
            folder.toFile().deleteOnExit();
            target.toFile().deleteOnExit();
            Files.copy(resource, target);
            return target;
        }
    }
}
