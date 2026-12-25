package com.ricemath.unitsglue;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Given the Rust rows of measured conversions, replay them with equal bits and named errors. */
public final class MeasuredTest {
    private MeasuredTest() { }

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static double number(String hex) {
        return Double.longBitsToDouble(Long.parseUnsignedLong(hex, 16));
    }

    private static boolean namesStdDev(Measured value, String from, String to) {
        try {
            UnitsGlue.convertText(value, from, to);
            return false;
        } catch (UnitsGlueException error) {
            return error.kind() == UnitsGlueException.Kind.INVALID_INPUT
                    && error.detail().field().equals("std_dev") && error.getMessage().contains("std_dev");
        }
    }

    private static void replay(String file) throws Exception {
        List<String> lines = Files.readAllLines(Path.of(file));
        check(lines.get(lines.size() - 1).equals("END " + (lines.size() - 1)) && lines.size() > 1000, "END line");
        for (String line : lines.subList(0, lines.size() - 1)) {
            String[] f = line.split("\t");
            Measured in = new Measured(number(f[3]), number(f[4]));
            if (f[5].equals("ok")) {
                Measured got = UnitsGlue.convertText(in, f[1], f[2]);
                check(Double.doubleToRawLongBits(got.value()) == Double.doubleToRawLongBits(number(f[6]))
                        && Double.doubleToRawLongBits(got.stdDev()) == Double.doubleToRawLongBits(number(f[7])), line);
            } else {
                check(namesStdDev(in, f[1], f[2]), line);
            }
        }
    }

    private static void edges() {
        double plain = UnitsGlue.convertText(2.5, "km", "m");
        Measured exact = UnitsGlue.convertText(Measured.exact(2.5), "km", "m");
        check(exact.stdDev() == 0.0 && Double.doubleToRawLongBits(exact.value()) == Double.doubleToRawLongBits(plain), "std_dev 0");
        Measured t = UnitsGlue.convertText(new Measured(32.0, 1.8), "degF", "degC");
        check(t.value() == 0.0 && Math.abs(t.stdDev() - 1.0) < 1e-12, "temperature difference");
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            check(namesStdDev(new Measured(1.0, bad), "m", "km"), "bad std_dev " + bad);
        }
    }

    /** Run the checks.
     * @param args the path of measured_results.tsv
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        replay(args[0]);
        edges();
        System.out.println("Java measured: ok");
    }
}
