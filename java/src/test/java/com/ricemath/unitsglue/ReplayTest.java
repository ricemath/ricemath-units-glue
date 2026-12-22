package com.ricemath.unitsglue;

import com.ricemath.unitsglue.UnitsGlue.*;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Replay all repository rows against the native reference, including errors and exact bits. */
public final class ReplayTest {
    private static final String[] NAMES = {"product", "quotient", "power", "root", "factorValue",
        "conversion", "convert", "convertExact", "formatBase", "symbolOf", "findUnit", "findPrefix",
        "parseUnit", "convertText", "arguments", "findArgument", "checkArgument"};
    private static final String[] INPUTS = {"uu", "uu", "un", "un", "u", "uu", "vuu", "ruu",
        "nnnnnnnn", "u", "t", "t", "t", "vlt", "llt", "lllt", "uu"};
    private static final String OUTPUTS = "uuuuvcvrttupuvAac";
    private ReplayTest() { }

    private static final class Decoder {
        private final double[] data;
        private final boolean f32;
        private int position;
        Decoder(String hex, boolean f32) {
            this.f32 = f32;
            String[] words = hex.equals("-") ? new String[0] : hex.split(",");
            data = new double[words.length];
            for (int i = 0; i < words.length; i++) data[i] = Double.longBitsToDouble(Long.parseUnsignedLong(words[i], 16));
        }
        double next() { return data[position++]; }
        BigInteger big() {
            BigInteger value = BigInteger.ZERO;
            for (int i = 0; i < 4; i++) value = value.add(BigInteger.valueOf((long) next()).shiftLeft(32 * i));
            return value.testBit(127) ? value.subtract(BigInteger.ONE.shiftLeft(128)) : value;
        }
        Rational rational() { return new Rational(big(), big()); }
        Dimension dimension() { return new Dimension((int) next(), (int) next(), (int) next(), (int) next(), (int) next(), (int) next(), (int) next()); }
        Object unit() {
            Dimension d = dimension();
            int pi = (int) next();
            Rational factor = rational(), offset = rational();
            double value = next();
            if (f32) return new UnitF32(d, pi, factor, offset, (float) value);
            return new Unit(d, pi, factor, offset, value);
        }
        String text(boolean prefixed) {
            int count = prefixed ? (int) next() : data.length - position;
            byte[] bytes = new byte[count];
            for (int i = 0; i < count; i++) bytes[i] = (byte) next();
            return new String(bytes, java.nio.charset.StandardCharsets.UTF_8);
        }
        Object argument() {
            int role = (int) next();
            Object unit = unit();
            String k = text(true), f = text(true), v = text(true), n = text(true), s = text(true), e = text(true);
            if (f32) return new ArgumentF32(k, f, v, n, s, e, role, (UnitF32) unit);
            return new Argument(k, f, v, n, s, e, role, (Unit) unit);
        }
        Object read(char codec) {
            return switch (codec) {
                case 'n' -> (int) next();
                case 'v' -> number();
                case 'u' -> unit();
                case 'r' -> rational();
                case 'c' -> new Conversion(rational(), (int) next(), rational());
                case 't' -> text(false);
                case 'l' -> text(true);
                case 'p' -> { int exponent = (int) next(); yield new Prefix(text(true), text(false), exponent); }
                case 'a' -> argument();
                case 'A' -> {
                    int count = (int) next();
                    List<Object> rows = new ArrayList<>();
                    for (int i = 0; i < count; i++) rows.add(argument());
                    yield List.copyOf(rows);
                }
                default -> throw new AssertionError("Unknown codec " + codec);
            };
        }
        Object number() {
            if (f32) return Float.valueOf((float) next());
            return Double.valueOf(next());
        }
        void finished() { BindingTest.check(position == data.length, "Unconsumed replay data"); }
    }

    private static boolean matches(Class<?> type, Object value) {
        return type.isInstance(value) || type == int.class && value instanceof Integer
                || type == double.class && value instanceof Double || type == float.class && value instanceof Float;
    }

    private static Object invoke(String name, List<Object> inputs) {
        for (Method method : UnitsGlue.class.getDeclaredMethods()) {
            if (!method.getName().equals(name) || method.getParameterCount() != inputs.size()) continue;
            Class<?>[] types = method.getParameterTypes();
            boolean match = true;
            for (int i = 0; i < types.length; i++) match &= matches(types[i], inputs.get(i));
            if (!match) continue;
            try {
                return method.invoke(null, inputs.toArray());
            } catch (InvocationTargetException error) {
                if (error.getCause() instanceof RuntimeException runtime) throw runtime;
                throw new AssertionError(error.getCause());
            } catch (IllegalAccessException error) {
                throw new AssertionError(error);
            }
        }
        throw new AssertionError("No Java method for " + name + inputs);
    }

    private static void row(String[] columns) {
        boolean f32 = columns[1].equals("f32");
        int function = Integer.parseInt(columns[2]);
        Decoder input = new Decoder(columns[4], f32);
        List<Object> args = new ArrayList<>();
        for (char c : INPUTS[function].toCharArray()) args.add(input.read(c));
        input.finished();
        if (function == 8) {
            args = new ArrayList<>(List.of(new Dimension((int) args.get(0), (int) args.get(1),
                    (int) args.get(2), (int) args.get(3), (int) args.get(4), (int) args.get(5), (int) args.get(6)), args.get(7)));
        }
        if (function == 16) {
            Object u = args.get(0);
            args.set(0, f32 ? new ArgumentF32("", "", "", "", "", "", 0, (UnitF32) u)
                    : new Argument("", "", "", "", "", "", 0, (Unit) u));
        }
        String name = NAMES[function];
        if (f32 && Set.of(8, 10, 11, 12, 14, 15).contains(function)) name += "F32";
        int code = Integer.parseInt(columns[6]);
        try {
            Object actual = invoke(name, args);
            BindingTest.check(code == 0, "Expected C error " + code);
            Decoder output = new Decoder(columns[5], f32);
            Object expected = output.read(OUTPUTS.charAt(function));
            output.finished();
            BindingTest.check(expected.equals(actual), name + ": " + actual + " != " + expected);
        } catch (UnitsGlueException error) {
            BindingTest.check(code != 0 && error.detail().code() == code, "Unexpected C error " + error);
            BindingTest.check(error.detail().field().equals(columns[7].equals("-") ? "" : columns[7]), "C error field " + error);
            BindingTest.check(error.kind() == UnitsGlueException.Kind.of(code), "C error kind");
        }
    }

    /** Run every reference row.
     * @param args path to the reference results file
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        int count = 0, end = -1;
        Set<String> seen = new HashSet<>();
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            if (line.startsWith("END ")) end = Integer.parseInt(line.substring(4));
            if (!line.startsWith("R\t")) continue;
            String[] columns = line.split("\t", -1);
            try { row(columns); } catch (AssertionError error) { throw new AssertionError(columns[1] + " function " + columns[2] + " case " + columns[3], error); }
            seen.add(columns[1] + ":" + columns[2]);
            count++;
        }
        BindingTest.check(count > 0 && count == end, "Replay count and END differ");
        for (int i = 0; i < NAMES.length; i++) {
            BindingTest.check(seen.contains("f32:" + i) || seen.contains("exact:" + i), "Missing single precision operation " + i);
            BindingTest.check(seen.contains("f64:" + i) || seen.contains("exact:" + i), "Missing double precision operation " + i);
        }
        BindingTest.check(System.nanoTime() - start < 60_000_000_000L, "Replay exceeded one minute");
        System.out.println("Java replay: " + count + " rows, exact results and equal float bits");
    }
}
