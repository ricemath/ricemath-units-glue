package com.ricemath.unitsglue;

import com.ricemath.unitsglue.UnitsGlue.*;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Given the C ABI, verify coverage, copied records, failures, arrays and concurrency. */
public final class BindingTest {
    private BindingTest() { }
    static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_unitsglue.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Set<String> declared = new HashSet<>();
        Matcher matcher = Pattern.compile("\\b(rm_unitsglue_[a-z0-9_]+)\\s*\\(").matcher(header);
        while (matcher.find()) declared.add(matcher.group(1));
        Set<String> implemented = new HashSet<>();
        for (Method method : UnitsGlue.class.getDeclaredMethods()) {
            NativeExport export = method.getAnnotation(NativeExport.class);
            if (export == null) continue;
            check(implemented.add(export.value()), "Duplicate export " + export.value());
            String[] words = export.value().substring("rm_unitsglue_".length()).replace("_f32", "").split("_");
            StringBuilder expected = new StringBuilder(words[0]);
            for (int i = 1; i < words.length; i++) expected.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
            check(method.getName().equals(expected.toString()) || method.getName().equals(expected + "F32"), "Method name " + method);
            check(readme.contains("`" + method.getName() + "`"), "Undocumented Java method " + method.getName());
        }
        for (String symbol : declared) {
            check(implemented.contains(symbol) || readme.contains("Unavailable: `" + symbol + "` — "), "Uncovered C function " + symbol);
        }
        check(declared.containsAll(implemented) && !declared.isEmpty(), "Java exports differ from C header");
        System.out.println("Java coverage: " + implemented.size() + " C exports");
    }

    private static UnitsGlueException rejected(Runnable call, UnitsGlueException.Kind kind) {
        try { call.run(); } catch (UnitsGlueException error) {
            check(error.kind() == kind, "Wrong kind: " + error);
            check(error.getMessage().contains(kind.name()) && error.getMessage().contains("field="), "Missing diagnostic");
            return error;
        }
        throw new AssertionError("Expected " + kind);
    }

    private static void errorsAndArrays() {
        Unit foot = UnitsGlue.findUnit("ft"), metre = UnitsGlue.findUnit("m");
        UnitsGlueException finite = rejected(() -> UnitsGlue.convert(Double.NaN, foot, metre), UnitsGlueException.Kind.INVALID_INPUT);
        check(finite.detail().field().equals("value") && !finite.detail().reason().isEmpty(), "Finite value detail");
        rejected(() -> UnitsGlue.convertText(1.0, "m", "kg"), UnitsGlueException.Kind.DIMENSION_MISMATCH);
        UnitsGlueException syntax = rejected(() -> UnitsGlue.parseUnit("m^"), UnitsGlueException.Kind.SYNTAX);
        check((syntax.detail().set() & 4) != 0 && syntax.detail().index() == 2, "Syntax byte position");
        UnitsGlueException capacity = rejected(() -> UnitsGlue.formatBase(metre.exponents(), 0), UnitsGlueException.Kind.INVALID_INPUT);
        check(capacity.detail().field().equals("buf") && capacity.detail().set() == 0
                && capacity.detail().reason().equals("is too short for the text"), "Buffer size detail: " + capacity);
        double[] values = {3, 0, -3};
        double[] expected = Arrays.stream(values).map(v -> UnitsGlue.convert(v, foot, metre)).toArray();
        UnitsGlue.convertSlice(values, foot, metre);
        check(Arrays.equals(values, expected), "Double slice conversion");
        double[] invalid = {1, Double.NaN, 2};
        double[] before = invalid.clone();
        rejected(() -> UnitsGlue.convertSlice(invalid, foot, metre), UnitsGlueException.Kind.INVALID_INPUT);
        check(Arrays.equals(before, invalid), "Slice changed on failure");
        float[] singles = {3, 0, -3};
        UnitF32 f = UnitsGlue.findUnitF32("ft"), m = UnitsGlue.findUnitF32("m");
        float first = UnitsGlue.convert(singles[0], f, m);
        UnitsGlue.convertSlice(singles, f, m);
        check(singles[0] == first, "Single slice conversion");
        float[] invalidSingles = {1, Float.POSITIVE_INFINITY};
        float[] original = invalidSingles.clone();
        rejected(() -> UnitsGlue.convertSlice(invalidSingles, f, m), UnitsGlueException.Kind.INVALID_INPUT);
        check(Arrays.equals(original, invalidSingles), "Single slice changed on failure");
        UnitsGlue.convertSlice(new double[0], foot, metre);
        UnitsGlue.convertSlice(new float[0], f, m);
        check(UnitsGlue.errorKind(finite.detail().code()) == finite.kind(), "Fixed error kind");
        check(UnitsGlue.errorKindName(finite.detail().code()).replaceAll("[^A-Za-z]", "").equalsIgnoreCase("InvalidInput"), "Fixed error kind name");
        check(!UnitsGlue.version().isEmpty(), "Missing version");
        check(UnitsGlue.convertText(32.0, "degF", "degC") == 0.0, "Process did not recover after errors");
    }

    private static void singlePrecisionRecords() {
        UnitF32 metre = UnitsGlue.findUnitF32("m"), second = UnitsGlue.findUnitF32("s");
        UnitF32 area = UnitsGlue.power(metre, 2);
        check(UnitsGlue.product(metre, metre).equals(area), "Single precision product");
        check(UnitsGlue.root(area, 2).equals(metre), "Single precision root");
        check(UnitsGlue.quotient(metre, second).equals(UnitsGlue.parseUnitF32("m/s")), "Single precision quotient");
        check(UnitsGlue.symbolOf(metre).equals("m"), "Single precision symbol");
        check(UnitsGlue.formatBaseF32(metre.exponents(), 64).equals("m"), "Single precision base format");
        check(UnitsGlue.findPrefixF32("k").equals(UnitsGlue.findPrefix("k")), "Single precision prefix");
        Rational one = new Rational(java.math.BigInteger.ONE, java.math.BigInteger.ONE);
        check(UnitsGlue.convertExact(one, metre, metre).equals(one), "Single precision exact conversion");
        check(UnitsGlue.conversion(metre, metre).ratio().equals(one), "Single precision conversion map");
        try {
            // Pick an actual signature from the shared reference, rather than an invented table row.
            for (String line : Files.readAllLines(Path.of("tests/fixtures/exact.tsv"))) {
                if (!line.startsWith("arguments\t")) continue;
                String[] fields = line.split("\t");
                if (!fields[2].equals("-")) continue;
                String[] names = fields[1].split(",");
                var doubles = UnitsGlue.arguments(names[0], names[1], names[2]);
                var singles = UnitsGlue.argumentsF32(names[0], names[1], names[2]);
                check(doubles.size() == singles.size() && !singles.isEmpty(), "Single precision argument count");
                for (int i = 0; i < singles.size(); i++) {
                    ArgumentF32 argument = singles.get(i);
                    check(argument.name().equals(doubles.get(i).name()), "Single precision argument text");
                    check(argument.equals(UnitsGlue.findArgumentF32(names[0], names[1], names[2], argument.name())), "Single precision argument lookup");
                    if (argument.unit().offset().num().signum() == 0) {
                        check(UnitsGlue.checkArgument(argument, argument.unit()).ratio().equals(one), "Single precision argument check");
                    } else {
                        rejected(() -> UnitsGlue.checkArgument(argument, argument.unit()), UnitsGlueException.Kind.INVALID_INPUT);
                    }
                }
                return;
            }
        } catch (java.io.IOException error) { throw new AssertionError(error); }
        throw new AssertionError("Missing argument reference row");
    }

    private static void threads() throws Exception {
        Unit foot = UnitsGlue.findUnit("ft"), metre = UnitsGlue.findUnit("m");
        UnitF32 single = UnitsGlue.parseUnitF32("kg*m/s^2");
        double expected = UnitsGlue.convert(3.0, foot, metre);
        CountDownLatch start = new CountDownLatch(1);
        try (var executor = Executors.newFixedThreadPool(4)) {
            var futures = new java.util.ArrayList<Future<?>>();
            for (int t = 0; t < 4; t++) futures.add(executor.submit(() -> {
                start.await();
                for (int i = 0; i < 100; i++) {
                    check(UnitsGlue.convert(3.0, foot, metre) == expected, "Concurrent conversion");
                    check(UnitsGlue.parseUnitF32("kg*m/s^2").equals(single), "Concurrent struct copy");
                    check(UnitsGlue.findPrefix("µ").exponent() == -6, "Concurrent UTF-8 text");
                    rejected(() -> UnitsGlue.convertText(1.0, "m", "kg"), UnitsGlueException.Kind.DIMENSION_MISMATCH);
                }
                return null;
            }));
            start.countDown();
            for (Future<?> future : futures) future.get(15, TimeUnit.SECONDS);
        }
        System.out.println("Java concurrency: 4 threads passed");
    }

    private static void bulk() {
        // Given a column, when callBatch runs once, then rows equal the plain call and a bad row has code 1.
        int ft = unitIndex("ft"), m = unitIndex("m"), id = UnitsGlue.bulkFind("convert");
        check(id == 0 && UnitsGlue.bulkFind("none") == -1 && UnitsGlue.bulkShape(id) == 3 + 256, "bulk table");
        int n = 1000;
        double[] values = new double[n], out = new double[n];
        int[] status = new int[n];
        for (int i = 0; i < n; i++) values[i] = i * 0.25;
        values[7] = Double.NaN;
        check(UnitsGlue.callBatch(id, new double[][]{values, {ft}, {m}}, new double[][]{out}, status) == 0, "bulk call");
        Unit foot = UnitsGlue.findUnit("ft"), metre = UnitsGlue.findUnit("m");
        for (int i = 0; i < n; i++) {
            if (i == 7) { check(status[i] == 1 && Double.isNaN(out[i]), "bad row"); continue; }
            check(status[i] == 0 && Double.doubleToLongBits(out[i]) == Double.doubleToLongBits(UnitsGlue.convert(values[i], foot, metre)), "row " + i);
        }
        // Given a constant repeated for each row, then the result is the same.
        double[] fts = new double[n], ms = new double[n], again = new double[n];
        java.util.Arrays.fill(fts, ft);
        java.util.Arrays.fill(ms, m);
        check(UnitsGlue.callBatch(id, new double[][]{values, fts, ms}, new double[][]{again}, new int[n]) == 0, "repeat call");
        for (int i = 0; i < n; i++) check(i == 7 || out[i] == again[i], "constant row " + i);
        // Given an empty column or columns of different length, then the code is the one of the C call.
        check(UnitsGlue.callBatch(id, new double[][]{{}, {ft}, {m}}, new double[][]{{}}, new int[0]) == 0, "empty");
        check(UnitsGlue.callBatch(id, new double[][]{{1, 2, 3}, {ft}, {m}}, new double[][]{new double[2]}, new int[2]) == -4, "length");
        check(UnitsGlue.callBatch(99, new double[][]{}, new double[][]{}, new int[0]) == -1, "unknown");
        System.out.println("Java bulk: passed");
    }

    private static boolean near(double a, double b) {
        return Math.abs(a - b) <= 1e-9 * Math.max(1.0, Math.abs(b));
    }

    private static int[] statsCall(double[] values, int ft, int m, BulkStatistics stats, long first, double[] out) {
        int[] status = new int[values.length];
        int code = stats == null
                ? UnitsGlue.callBatch(0, new double[][]{values, {ft}, {m}}, new double[][]{out}, status)
                : UnitsGlue.callBatchStats(0, new double[][]{values, {ft}, {m}}, new double[][]{out}, status, stats, first);
        check(code == 0, "stats call code " + code);
        return status;
    }

    private static void statistics() {
        // Given a column with one bad row, when callBatchStats runs, then the named fields equal a plain sum.
        int ft = unitIndex("ft"), m = unitIndex("m"), n = 1000;
        double[] values = new double[n], out = new double[n], plain = new double[n];
        for (int i = 0; i < n; i++) values[i] = (i % 37) * 0.25 + i * 0.001;
        values[7] = Double.NaN;
        BulkStatistics stats = new BulkStatistics(1);
        int[] status = statsCall(values, ft, m, stats, 0, out);
        statsCall(values, ft, m, null, 0, plain);
        check(java.util.Arrays.equals(out, plain), "results do not change with statistics");
        double sum = 0, min = Double.POSITIVE_INFINITY, max = Double.NEGATIVE_INFINITY;
        int good = 0;
        for (int i = 0; i < n; i++) {
            if (status[i] != 0) continue;
            good++;
            sum += out[i];
            min = Math.min(min, out[i]);
            max = Math.max(max, out[i]);
        }
        double mean = sum / good, sq = 0;
        for (int i = 0; i < n; i++) if (status[i] == 0) sq += (out[i] - mean) * (out[i] - mean);
        BulkStatistics.Column c = stats.column(0);
        check(c.count() == good && c.failed() == 1, "count and failed");
        check(near(c.mean(), mean) && near(c.stdDev(), Math.sqrt(sq / (good - 1))), "mean and std dev");
        check(c.min() == min && c.max() == max && out[(int) c.minRow()] == min && out[(int) c.maxRow()] == max, "extremes");
        // Given two halves, when merged, then the merge equals the joined input; the C merge agrees.
        BulkStatistics a = new BulkStatistics(1), b = new BulkStatistics(1);
        statsCall(java.util.Arrays.copyOfRange(values, 0, 400), ft, m, a, 0, new double[400]);
        statsCall(java.util.Arrays.copyOfRange(values, 400, n), ft, m, b, 400, new double[n - 400]);
        BulkStatistics.Column merged = BulkStatistics.merge(a, b).column(0);
        check(merged.count() == c.count() && merged.failed() == c.failed() && near(merged.mean(), c.mean())
                && near(merged.stdDev(), c.stdDev()) && merged.minRow() == c.minRow() && merged.maxRow() == c.maxRow(), "merge");
        check(UnitsGlue.statsMerge(a, b) == 0 && a.column(0).count() == c.count() && near(a.column(0).mean(), c.mean()), "statsMerge");
        // Given an empty input or one element, then the fields are the edge case of the C library.
        BulkStatistics empty = new BulkStatistics(1), one = new BulkStatistics(1);
        statsCall(new double[0], ft, m, empty, 0, new double[0]);
        BulkStatistics.Column e = empty.column(0);
        check(e.count() == 0 && e.failed() == 0 && Double.isNaN(e.mean()) && Double.isNaN(e.stdDev()) && Double.isNaN(e.min()), "empty");
        double[] one1 = new double[1];
        statsCall(new double[]{2.0}, ft, m, one, 0, one1);
        BulkStatistics.Column f = one.column(0);
        check(f.count() == 1 && near(f.mean(), one1[0]) && Double.isNaN(f.stdDev()) && f.min() == f.max(), "one element");
        System.out.println("Java bulk statistics: passed");
    }

    private static int unitIndex(String symbol) {
        // The metre is row 0 of the unit table; find the row whose conversion to metres equals the plain call.
        double want = UnitsGlue.convert(1.0, UnitsGlue.findUnit(symbol), UnitsGlue.findUnit("m"));
        for (int i = 0; i < 200; i++) {
            double[] out = new double[1];
            int[] st = new int[1];
            UnitsGlue.callBatch(0, new double[][]{{1.0}, {i}, {0}}, new double[][]{out}, st);
            if (st[0] == 4) break;
            if (st[0] == 0 && Double.doubleToLongBits(out[0]) == Double.doubleToLongBits(want)) return i;
        }
        throw new AssertionError("no index for " + symbol);
    }

    /** Run all binding checks.
     * @param args unused
     * @throws Exception when a check cannot run
     */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        coverage();
        errorsAndArrays();
        singlePrecisionRecords();
        threads();
        bulk();
        statistics();
        check(System.nanoTime() - start < 60_000_000_000L, "Binding checks exceeded one minute");
        System.out.println("Java binding checks passed");
    }
}
