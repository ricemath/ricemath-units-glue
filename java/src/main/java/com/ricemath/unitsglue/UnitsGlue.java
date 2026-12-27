package com.ricemath.unitsglue;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.math.BigInteger;
import java.util.List;
import java.util.ArrayList;

/** Checked unit operations over the C library. Each operation owns a confined arena.
 * All returned records contain Java values; no native memory escapes a call.
 */
public final class UnitsGlue {
    private UnitsGlue() { }

    /** Seven SI base exponents in kg, m, s, A, K, mol, cd order.
     * @param kg kg value
     * @param m m value
     * @param s s value
     * @param ampere ampere value
     * @param kelvin kelvin value
     * @param mol mol value
     * @param cd cd value
     */
    public record Dimension(int kg, int m, int s, int ampere, int kelvin, int mol, int cd) { }

    /** An exact signed 128-bit numerator and denominator.
     * @param num num value
     * @param den den value
     */
    public record Rational(BigInteger num, BigInteger den) { }

    /** A double precision unit: SI = (value + offset) * factor * pi^pi.
     * @param exponents exponents value
     * @param pi pi value
     * @param factor factor value
     * @param offset offset value
     * @param value value value
     */
    public record Unit(Dimension exponents, int pi, Rational factor, Rational offset, double value) { }

    /** A single precision unit: SI = (value + offset) * factor * pi^pi.
     * @param exponents exponents value
     * @param pi pi value
     * @param factor factor value
     * @param offset offset value
     * @param value value value
     */
    public record UnitF32(Dimension exponents, int pi, Rational factor, Rational offset, float value) { }

    /** An exact map: result = (value - zero) * ratio * pi^pi.
     * @param ratio ratio value
     * @param pi pi value
     * @param zero zero value
     */
    public record Conversion(Rational ratio, int pi, Rational zero) { }

    /** An SI prefix.
     * @param symbol symbol value
     * @param name name value
     * @param exponent exponent value
     */
    public record Prefix(String symbol, String name, int exponent) { }

    /** A signature argument; role 0 is input and 1 is output.
     * @param krate krate value
     * @param function function value
     * @param variant variant value
     * @param name name value
     * @param stated stated value
     * @param expression expression value
     * @param role role value
     * @param unit unit value
     */
    public record Argument(String krate, String function, String variant, String name, String stated, String expression, int role, Unit unit) { }

    /** A single precision signature argument; role 0 is input and 1 is output.
     * @param krate krate value
     * @param function function value
     * @param variant variant value
     * @param name name value
     * @param stated stated value
     * @param expression expression value
     * @param role role value
     * @param unit unit value
     */
    public record ArgumentF32(String krate, String function, String variant, String name, String stated, String expression, int role, UnitF32 unit) { }

    /** Decode a C error code into an error kind.
     * @param code code input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_error_kind")
    public static UnitsGlueException.Kind errorKind(int code) {
        return UnitsGlueException.Kind.of((int) Native.invoke("error_kind", ValueLayout.JAVA_INT, code));
    }

    /** Read the name of a C error kind.
     * @param code code input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_error_kind_name")
    public static String errorKindName(int code) {
        return Native.cString((MemorySegment) Native.invoke("error_kind_name", ValueLayout.ADDRESS, code));
    }

    /** Read the C library version.
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_version")
    public static String version() {
        return Native.cString((MemorySegment) Native.invoke("version", ValueLayout.ADDRESS));
    }

    /** Call the C product operation with double precision.
     * @param a a input
     * @param b b input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_product")
    public static Unit product(Unit a, Unit b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            Native.call(arena, "product", out, Codec.unit(arena, a), Codec.unit(arena, b));
            return Codec.unit(out);
        }
    }

    /** Call the C quotient operation with double precision.
     * @param a a input
     * @param b b input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_quotient")
    public static Unit quotient(Unit a, Unit b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            Native.call(arena, "quotient", out, Codec.unit(arena, a), Codec.unit(arena, b));
            return Codec.unit(out);
        }
    }

    /** Call the C power operation with double precision.
     * @param u u input
     * @param k k input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_power")
    public static Unit power(Unit u, int k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            Native.call(arena, "power", out, Codec.unit(arena, u), k);
            return Codec.unit(out);
        }
    }

    /** Call the C root operation with double precision.
     * @param u u input
     * @param n n input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_root")
    public static Unit root(Unit u, int n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            Native.call(arena, "root", out, Codec.unit(arena, u), n);
            return Codec.unit(out);
        }
    }

    /** Call the C factor_value operation with double precision.
     * @param u u input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_factor_value")
    public static double factorValue(Unit u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "factor_value", out, Codec.unit(arena, u));
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call the C conversion operation with double precision.
     * @param from from input
     * @param to to input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_conversion")
    public static Conversion conversion(Unit from, Unit to) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(72, 8);
            Native.call(arena, "conversion", out, Codec.unit(arena, from), Codec.unit(arena, to));
            return Codec.conversion(out);
        }
    }

    /** Call the C convert operation with double precision.
     * @param value value input
     * @param from from input
     * @param to to input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_convert")
    public static double convert(double value, Unit from, Unit to) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "convert", out, value, Codec.unit(arena, from), Codec.unit(arena, to));
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Run a bulk function on many rows with one call of the C library.
     * The number of rows is {@code status.length}. An input of length 1 is used for every row.
     * A bad row has NaN in each result and its code in {@code status}.
     * @param function the id of the function (see {@link #bulkFind})
     * @param inputs one array for each input of the function
     * @param outputs one array of {@code status.length} values for each result
     * @param status receives the status code of each row
     * @return 0, or a negative code of the C call (-1 unknown function, -2 input count,
     *         -3 output count, -4 a column of a wrong length)
     */
    @NativeExport("rm_unitsglue_call_batch")
    public static int callBatch(int function, double[][] inputs, double[][] outputs, int[] status) {
        try (Arena arena = Arena.ofConfined()) {
            long rows = status.length;
            MemorySegment in = arena.allocate(8L * Math.max(1, inputs.length), 8);
            MemorySegment lens = arena.allocate(8L * Math.max(1, inputs.length), 8);
            for (int i = 0; i < inputs.length; i++) {
                MemorySegment column = arena.allocate(8L * Math.max(1, inputs[i].length), 8);
                MemorySegment.copy(inputs[i], 0, column, ValueLayout.JAVA_DOUBLE, 0, inputs[i].length);
                in.setAtIndex(ValueLayout.ADDRESS, i, column);
                lens.setAtIndex(ValueLayout.JAVA_LONG, i, inputs[i].length);
            }
            MemorySegment out = arena.allocate(8L * Math.max(1, outputs.length), 8);
            MemorySegment[] results = new MemorySegment[outputs.length];
            for (int i = 0; i < outputs.length; i++) {
                results[i] = arena.allocate(8L * Math.max(1, rows), 8);
                out.setAtIndex(ValueLayout.ADDRESS, i, results[i]);
            }
            MemorySegment codes = arena.allocate(4L * Math.max(1, rows), 4);
            int code = (int) Native.invoke("call_batch", ValueLayout.JAVA_INT, function, rows, in, lens, out, codes);
            if (code == 0) {
                for (int i = 0; i < outputs.length; i++) {
                    MemorySegment.copy(results[i], ValueLayout.JAVA_DOUBLE, 0, outputs[i], 0, (int) rows);
                }
                MemorySegment.copy(codes, ValueLayout.JAVA_INT, 0, status, 0, (int) rows);
            }
            return code;
        }
    }

    /** Run a bulk function like {@link #callBatch} and fill statistics of the results in the same pass.
     * The library calculates the statistics. A failed row is counted and left out of the mean and the limits.
     * @param function the id of the function (see {@link #bulkFind})
     * @param inputs one array for each input of the function
     * @param outputs one array of {@code status.length} values for each result
     * @param status receives the status code of each row
     * @param statistics the statistics, one column for each result; it continues over chunks
     * @param firstRow the number of the first row of this call in the whole file
     * @return 0, or a negative code of the C call (the codes of {@link #callBatch}, -6 or -7 for a bad statistics part)
     */
    @NativeExport("rm_unitsglue_call_batch_stats")
    public static int callBatchStats(int function, double[][] inputs, double[][] outputs, int[] status,
            BulkStatistics statistics, long firstRow) {
        try (Arena arena = Arena.ofConfined()) {
            long rows = status.length;
            MemorySegment in = arena.allocate(8L * Math.max(1, inputs.length), 8);
            MemorySegment lens = arena.allocate(8L * Math.max(1, inputs.length), 8);
            for (int i = 0; i < inputs.length; i++) {
                MemorySegment column = arena.allocate(8L * Math.max(1, inputs[i].length), 8);
                MemorySegment.copy(inputs[i], 0, column, ValueLayout.JAVA_DOUBLE, 0, inputs[i].length);
                in.setAtIndex(ValueLayout.ADDRESS, i, column);
                lens.setAtIndex(ValueLayout.JAVA_LONG, i, inputs[i].length);
            }
            MemorySegment out = arena.allocate(8L * Math.max(1, outputs.length), 8);
            MemorySegment[] results = new MemorySegment[outputs.length];
            for (int i = 0; i < outputs.length; i++) {
                results[i] = arena.allocate(8L * Math.max(1, rows), 8);
                out.setAtIndex(ValueLayout.ADDRESS, i, results[i]);
            }
            MemorySegment codes = arena.allocate(4L * Math.max(1, rows), 4);
            int count = statistics.columns();
            MemorySegment pointers = arena.allocate(8L * Math.max(1, count), 8);
            MemorySegment[] summaries = new MemorySegment[count];
            for (int i = 0; i < count; i++) {
                summaries[i] = BulkStatistics.load(arena, statistics.words(i));
                MemorySegment block = arena.allocate(112, 8);
                block.set(ValueLayout.JAVA_LONG, 0, 112);
                block.set(ValueLayout.ADDRESS, 8, summaries[i]);
                pointers.setAtIndex(ValueLayout.ADDRESS, i, block);
            }
            int code = (int) Native.invoke("call_batch_stats", ValueLayout.JAVA_INT, function, rows, firstRow, in, lens, out,
                    codes, pointers);
            if (code == 0) {
                for (int i = 0; i < outputs.length; i++) {
                    MemorySegment.copy(results[i], ValueLayout.JAVA_DOUBLE, 0, outputs[i], 0, (int) rows);
                }
                MemorySegment.copy(codes, ValueLayout.JAVA_INT, 0, status, 0, (int) rows);
                for (int i = 0; i < count; i++) {
                    long[] words = statistics.words(i);
                    MemorySegment.copy(summaries[i], ValueLayout.JAVA_LONG, 0, words, 0, words.length);
                }
            }
            return code;
        }
    }

    /** Merge the statistics {@code other} into {@code into} with the C library.
     * @param into the statistics that receive the merge
     * @param other the statistics to add, with the same column count
     * @return 0, or a negative code of the C call
     */
    @NativeExport("rm_unitsglue_stats_merge")
    public static int statsMerge(BulkStatistics into, BulkStatistics other) {
        if (into.columns() != other.columns()) throw new IllegalArgumentException("different column counts");
        int result = 0;
        try (Arena arena = Arena.ofConfined()) {
            for (int i = 0; i < into.columns(); i++) {
                MemorySegment a = BulkStatistics.load(arena, into.words(i));
                MemorySegment b = BulkStatistics.load(arena, other.words(i));
                MemorySegment sa = arena.allocate(112, 8);
                MemorySegment sb = arena.allocate(112, 8);
                sa.set(ValueLayout.JAVA_LONG, 0, 112);
                sa.set(ValueLayout.ADDRESS, 8, a);
                sb.set(ValueLayout.JAVA_LONG, 0, 112);
                sb.set(ValueLayout.ADDRESS, 8, b);
                int code = (int) Native.invoke("stats_merge", ValueLayout.JAVA_INT, sa, sb);
                if (code != 0) result = code;
                else MemorySegment.copy(a, ValueLayout.JAVA_LONG, 0, into.words(i), 0, 10);
            }
        }
        return result;
    }

    /** Find the id of a bulk function from its name.
     * @param name the name of the plain function
     * @return the id, or -1 when the name is not in the table
     */
    @NativeExport("rm_unitsglue_bulk_find")
    public static int bulkFind(String name) {
        try (Arena arena = Arena.ofConfined()) {
            byte[] bytes = name.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            MemorySegment text = arena.allocate(Math.max(1, bytes.length), 1);
            MemorySegment.copy(bytes, 0, text, ValueLayout.JAVA_BYTE, 0, bytes.length);
            return (int) Native.invoke("bulk_find", ValueLayout.JAVA_INT, text, (long) bytes.length);
        }
    }

    /** Give the shape of a bulk function.
     * @param function the id of the function
     * @return the number of inputs plus 256 times the number of results, or -1 for an unknown id
     */
    @NativeExport("rm_unitsglue_bulk_shape")
    public static int bulkShape(int function) {
        return (int) Native.invoke("bulk_shape", ValueLayout.JAVA_INT, function);
    }

    /** Call the C convert_exact operation with double precision.
     * @param value value input
     * @param from from input
     * @param to to input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_convert_exact")
    public static Rational convertExact(Rational value, Unit from, Unit to) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "convert_exact", out, Codec.rational(arena, value), Codec.unit(arena, from), Codec.unit(arena, to));
            return Codec.rational(out);
        }
    }

    /** Call the C symbol_of operation with double precision.
     * @param u u input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_symbol_of")
    public static String symbolOf(Unit u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "symbol_of", out, Codec.unit(arena, u));
            return Native.text(out);
        }
    }

    /** Call the C find_unit operation with double precision.
     * @param symbol symbol input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_find_unit")
    public static Unit findUnit(String symbol) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            MemorySegment symbolText = arena.allocateFrom(symbol);
            Native.call(arena, "find_unit", out, symbolText, symbolText.byteSize() - 1);
            return Codec.unit(out);
        }
    }

    /** Call the C find_prefix operation with double precision.
     * @param symbol symbol input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_find_prefix")
    public static Prefix findPrefix(String symbol) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment symbolText = arena.allocateFrom(symbol);
            Native.call(arena, "find_prefix", out, symbolText, symbolText.byteSize() - 1);
            return new Prefix(Native.text(out), Native.text(out.asSlice(16)), out.get(ValueLayout.JAVA_INT, 32));
        }
    }

    /** Call the C parse_unit operation with double precision.
     * @param text text input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_parse_unit")
    public static Unit parseUnit(String text) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            MemorySegment textText = arena.allocateFrom(text);
            Native.call(arena, "parse_unit", out, textText, textText.byteSize() - 1);
            return Codec.unit(out);
        }
    }

    /** Call the C convert_text operation with double precision.
     * @param value value input
     * @param from from input
     * @param to to input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_convert_text")
    public static double convertText(double value, String from, String to) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment fromText = arena.allocateFrom(from);
            MemorySegment toText = arena.allocateFrom(to);
            Native.call(arena, "convert_text", out, value, fromText, fromText.byteSize() - 1, toText, toText.byteSize() - 1);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Convert a value with its standard deviation between two unit expressions.
     * The value has the bits of the plain call. The standard deviation is multiplied by the absolute
     * value of the ratio; an offset is never added to it.
     * @param value value and standard deviation
     * @param from from input
     * @param to to input
     * @return the converted value and standard deviation
     * @throws UnitsGlueException when the C library rejects the input; a bad standard deviation names std_dev
     */
    public static Measured convertText(Measured value, String from, String to) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment fromText = arena.allocateFrom(from);
            MemorySegment toText = arena.allocateFrom(to);
            Native.call(arena, "convert_text_u", out, value.value(), value.stdDev(), fromText, fromText.byteSize() - 1, toText, toText.byteSize() - 1);
            return new Measured(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /** Call the C find_argument operation with double precision.
     * @param krate krate input
     * @param function function input
     * @param variant variant input
     * @param name name input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_find_argument")
    public static Argument findArgument(String krate, String function, String variant, String name) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(208, 8);
            MemorySegment krateText = arena.allocateFrom(krate);
            MemorySegment functionText = arena.allocateFrom(function);
            MemorySegment variantText = arena.allocateFrom(variant);
            MemorySegment nameText = arena.allocateFrom(name);
            Native.call(arena, "find_argument", out, krateText, krateText.byteSize() - 1, functionText, functionText.byteSize() - 1, variantText, variantText.byteSize() - 1, nameText, nameText.byteSize() - 1);
            return Codec.argument(out);
        }
    }

    /** Call the C check_argument operation with double precision.
     * @param argument argument input
     * @param unit unit input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_check_argument")
    public static Conversion checkArgument(Argument argument, Unit unit) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(72, 8);
            Native.call(arena, "check_argument", out, Codec.argument(arena, argument), Codec.unit(arena, unit));
            return Codec.conversion(out);
        }
    }

    /** Format seven exponents in SI base units into a bounded buffer.
     * @param d d input
     * @param capacity capacity input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_format_base")
    public static String formatBase(Dimension d, int capacity) {
        if (capacity < 0) throw new IllegalArgumentException("Negative buffer capacity");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment buffer = arena.allocate(Math.max(1, capacity));
            Native.call(arena, "format_base", out, Codec.dimension(arena, d), buffer, (long) capacity);
            long length = out.get(ValueLayout.JAVA_LONG, 0);
            return new String(buffer.asSlice(0, length).toArray(ValueLayout.JAVA_BYTE), java.nio.charset.StandardCharsets.UTF_8);
        }
    }

    /** Copy all signature arguments of a function and variant.
     * @param krate krate input
     * @param function function input
     * @param variant variant input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_arguments")
    public static List<Argument> arguments(String krate, String function, String variant) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment krateText = arena.allocateFrom(krate);
            MemorySegment functionText = arena.allocateFrom(function);
            MemorySegment variantText = arena.allocateFrom(variant);
            MemorySegment out = arena.allocate(8, 8);
            int capacity = 1;
            while (true) {
                MemorySegment buffer = arena.allocate(208L * capacity, 8);
                try {
                    Native.call(arena, "arguments", out, krateText, krateText.byteSize() - 1,
                            functionText, functionText.byteSize() - 1, variantText, variantText.byteSize() - 1,
                            buffer, (long) capacity);
                } catch (UnitsGlueException error) {
                    if (error.kind() != UnitsGlueException.Kind.INVALID_INPUT || !error.detail().field().equals("buf_cap")) throw error;
                    capacity = Math.multiplyExact(capacity, 2);
                    continue;
                }
                int count = Math.toIntExact(out.get(ValueLayout.JAVA_LONG, 0));
                List<Argument> result = new ArrayList<>(count);
                for (int i = 0; i < count; i++) result.add(Codec.argument(buffer.asSlice(208L * i, 208)));
                return List.copyOf(result);
            }
        }
    }

    /** Convert a list in place; if any conversion fails the list is unchanged.
     * @param values values input
     * @param from from input
     * @param to to input
     * @throws UnitsGlueException when the C library rejects the input
     */
    public static void convertSlice(double[] values, Unit from, Unit to) {
        double[] converted = new double[values.length];
        conversion(from, to);
        if (values.length == 0) convert(0.0, from, to);
        for (int i = 0; i < values.length; i++) converted[i] = convert(values[i], from, to);
        System.arraycopy(converted, 0, values, 0, values.length);
    }

    /** Call the C product operation with single precision.
     * @param a a input
     * @param b b input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_product_f32")
    public static UnitF32 product(UnitF32 a, UnitF32 b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            Native.call(arena, "product_f32", out, Codec.unit(arena, a), Codec.unit(arena, b));
            return Codec.unitF32(out);
        }
    }

    /** Call the C quotient operation with single precision.
     * @param a a input
     * @param b b input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_quotient_f32")
    public static UnitF32 quotient(UnitF32 a, UnitF32 b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            Native.call(arena, "quotient_f32", out, Codec.unit(arena, a), Codec.unit(arena, b));
            return Codec.unitF32(out);
        }
    }

    /** Call the C power operation with single precision.
     * @param u u input
     * @param k k input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_power_f32")
    public static UnitF32 power(UnitF32 u, int k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            Native.call(arena, "power_f32", out, Codec.unit(arena, u), k);
            return Codec.unitF32(out);
        }
    }

    /** Call the C root operation with single precision.
     * @param u u input
     * @param n n input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_root_f32")
    public static UnitF32 root(UnitF32 u, int n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            Native.call(arena, "root_f32", out, Codec.unit(arena, u), n);
            return Codec.unitF32(out);
        }
    }

    /** Call the C factor_value operation with single precision.
     * @param u u input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_factor_value_f32")
    public static float factorValue(UnitF32 u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "factor_value_f32", out, Codec.unit(arena, u));
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call the C conversion operation with single precision.
     * @param from from input
     * @param to to input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_conversion_f32")
    public static Conversion conversion(UnitF32 from, UnitF32 to) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(72, 8);
            Native.call(arena, "conversion_f32", out, Codec.unit(arena, from), Codec.unit(arena, to));
            return Codec.conversion(out);
        }
    }

    /** Call the C convert operation with single precision.
     * @param value value input
     * @param from from input
     * @param to to input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_convert_f32")
    public static float convert(float value, UnitF32 from, UnitF32 to) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.call(arena, "convert_f32", out, value, Codec.unit(arena, from), Codec.unit(arena, to));
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call the C convert_exact operation with single precision.
     * @param value value input
     * @param from from input
     * @param to to input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_convert_exact_f32")
    public static Rational convertExact(Rational value, UnitF32 from, UnitF32 to) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(32, 8);
            Native.call(arena, "convert_exact_f32", out, Codec.rational(arena, value), Codec.unit(arena, from), Codec.unit(arena, to));
            return Codec.rational(out);
        }
    }

    /** Call the C symbol_of operation with single precision.
     * @param u u input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_symbol_of_f32")
    public static String symbolOf(UnitF32 u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            Native.call(arena, "symbol_of_f32", out, Codec.unit(arena, u));
            return Native.text(out);
        }
    }

    /** Call the C find_unit operation with single precision.
     * @param symbol symbol input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_find_unit_f32")
    public static UnitF32 findUnitF32(String symbol) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            MemorySegment symbolText = arena.allocateFrom(symbol);
            Native.call(arena, "find_unit_f32", out, symbolText, symbolText.byteSize() - 1);
            return Codec.unitF32(out);
        }
    }

    /** Call the C find_prefix operation with single precision.
     * @param symbol symbol input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_find_prefix_f32")
    public static Prefix findPrefixF32(String symbol) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment symbolText = arena.allocateFrom(symbol);
            Native.call(arena, "find_prefix_f32", out, symbolText, symbolText.byteSize() - 1);
            return new Prefix(Native.text(out), Native.text(out.asSlice(16)), out.get(ValueLayout.JAVA_INT, 32));
        }
    }

    /** Call the C parse_unit operation with single precision.
     * @param text text input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_parse_unit_f32")
    public static UnitF32 parseUnitF32(String text) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(104, 8);
            MemorySegment textText = arena.allocateFrom(text);
            Native.call(arena, "parse_unit_f32", out, textText, textText.byteSize() - 1);
            return Codec.unitF32(out);
        }
    }

    /** Call the C convert_text operation with single precision.
     * @param value value input
     * @param from from input
     * @param to to input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_convert_text_f32")
    public static float convertText(float value, String from, String to) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment fromText = arena.allocateFrom(from);
            MemorySegment toText = arena.allocateFrom(to);
            Native.call(arena, "convert_text_f32", out, value, fromText, fromText.byteSize() - 1, toText, toText.byteSize() - 1);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call the C find_argument operation with single precision.
     * @param krate krate input
     * @param function function input
     * @param variant variant input
     * @param name name input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_find_argument_f32")
    public static ArgumentF32 findArgumentF32(String krate, String function, String variant, String name) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(208, 8);
            MemorySegment krateText = arena.allocateFrom(krate);
            MemorySegment functionText = arena.allocateFrom(function);
            MemorySegment variantText = arena.allocateFrom(variant);
            MemorySegment nameText = arena.allocateFrom(name);
            Native.call(arena, "find_argument_f32", out, krateText, krateText.byteSize() - 1, functionText, functionText.byteSize() - 1, variantText, variantText.byteSize() - 1, nameText, nameText.byteSize() - 1);
            return Codec.argumentF32(out);
        }
    }

    /** Call the C check_argument operation with single precision.
     * @param argument argument input
     * @param unit unit input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_check_argument_f32")
    public static Conversion checkArgument(ArgumentF32 argument, UnitF32 unit) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(72, 8);
            Native.call(arena, "check_argument_f32", out, Codec.argument(arena, argument), Codec.unit(arena, unit));
            return Codec.conversion(out);
        }
    }

    /** Format seven exponents in SI base units into a bounded buffer.
     * @param d d input
     * @param capacity capacity input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_format_base_f32")
    public static String formatBaseF32(Dimension d, int capacity) {
        if (capacity < 0) throw new IllegalArgumentException("Negative buffer capacity");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment buffer = arena.allocate(Math.max(1, capacity));
            Native.call(arena, "format_base_f32", out, Codec.dimension(arena, d), buffer, (long) capacity);
            long length = out.get(ValueLayout.JAVA_LONG, 0);
            return new String(buffer.asSlice(0, length).toArray(ValueLayout.JAVA_BYTE), java.nio.charset.StandardCharsets.UTF_8);
        }
    }

    /** Copy all signature arguments of a function and variant.
     * @param krate krate input
     * @param function function input
     * @param variant variant input
     * @return the copied result
     * @throws UnitsGlueException when the C library rejects the input
     */
    @NativeExport("rm_unitsglue_arguments_f32")
    public static List<ArgumentF32> argumentsF32(String krate, String function, String variant) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment krateText = arena.allocateFrom(krate);
            MemorySegment functionText = arena.allocateFrom(function);
            MemorySegment variantText = arena.allocateFrom(variant);
            MemorySegment out = arena.allocate(8, 8);
            int capacity = 1;
            while (true) {
                MemorySegment buffer = arena.allocate(208L * capacity, 8);
                try {
                    Native.call(arena, "arguments_f32", out, krateText, krateText.byteSize() - 1,
                            functionText, functionText.byteSize() - 1, variantText, variantText.byteSize() - 1,
                            buffer, (long) capacity);
                } catch (UnitsGlueException error) {
                    if (error.kind() != UnitsGlueException.Kind.INVALID_INPUT || !error.detail().field().equals("buf_cap")) throw error;
                    capacity = Math.multiplyExact(capacity, 2);
                    continue;
                }
                int count = Math.toIntExact(out.get(ValueLayout.JAVA_LONG, 0));
                List<ArgumentF32> result = new ArrayList<>(count);
                for (int i = 0; i < count; i++) result.add(Codec.argumentF32(buffer.asSlice(208L * i, 208)));
                return List.copyOf(result);
            }
        }
    }

    /** Convert a list in place; if any conversion fails the list is unchanged.
     * @param values values input
     * @param from from input
     * @param to to input
     * @throws UnitsGlueException when the C library rejects the input
     */
    public static void convertSlice(float[] values, UnitF32 from, UnitF32 to) {
        float[] converted = new float[values.length];
        conversion(from, to);
        if (values.length == 0) convert(0.0f, from, to);
        for (int i = 0; i < values.length; i++) converted[i] = convert(values[i], from, to);
        System.arraycopy(converted, 0, values, 0, values.length);
    }

}
