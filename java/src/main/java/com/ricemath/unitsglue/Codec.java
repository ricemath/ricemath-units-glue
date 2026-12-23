package com.ricemath.unitsglue;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.math.BigInteger;
import com.ricemath.unitsglue.UnitsGlue.*;

final class Codec {
    private Codec() { }

    private static BigInteger integer(MemorySegment segment, long offset) {
        BigInteger low = BigInteger.valueOf(segment.get(ValueLayout.JAVA_LONG, offset));
        if (low.signum() < 0) low = low.add(BigInteger.ONE.shiftLeft(64));
        return BigInteger.valueOf(segment.get(ValueLayout.JAVA_LONG, offset + 8)).shiftLeft(64).add(low);
    }

    private static void integer(MemorySegment segment, long offset, BigInteger value) {
        if (value.bitLength() > 127) throw new IllegalArgumentException("Integer outside signed 128-bit range");
        segment.set(ValueLayout.JAVA_LONG, offset, value.longValue());
        segment.set(ValueLayout.JAVA_LONG, offset + 8, value.shiftRight(64).longValue());
    }

    static Rational rational(MemorySegment segment) {
        return new Rational(integer(segment, 0), integer(segment, 16));
    }

    static MemorySegment rational(Arena arena, Rational value) {
        MemorySegment segment = arena.allocate(32, 8);
        rational(segment, value);
        return segment;
    }

    private static void rational(MemorySegment segment, Rational value) {
        integer(segment, 0, value.num());
        integer(segment, 16, value.den());
    }

    static Conversion conversion(MemorySegment segment) {
        return new Conversion(rational(segment), segment.get(ValueLayout.JAVA_INT, 32), rational(segment.asSlice(40)));
    }

    private static Dimension dimension(MemorySegment segment) {
        return new Dimension(segment.get(ValueLayout.JAVA_INT, 0), segment.get(ValueLayout.JAVA_INT, 4),
                segment.get(ValueLayout.JAVA_INT, 8), segment.get(ValueLayout.JAVA_INT, 12),
                segment.get(ValueLayout.JAVA_INT, 16), segment.get(ValueLayout.JAVA_INT, 20), segment.get(ValueLayout.JAVA_INT, 24));
    }

    static MemorySegment dimension(Arena arena, Dimension d) {
        return arena.allocateFrom(ValueLayout.JAVA_INT, d.kg(), d.m(), d.s(), d.ampere(), d.kelvin(), d.mol(), d.cd());
    }

    static Unit unit(MemorySegment segment) {
        return new Unit(dimension(segment), segment.get(ValueLayout.JAVA_INT, 28),
                rational(segment.asSlice(32)), rational(segment.asSlice(64)), segment.get(ValueLayout.JAVA_DOUBLE, 96));
    }

    static MemorySegment unit(Arena arena, Unit unit) {
        MemorySegment segment = arena.allocate(104, 8);
        MemorySegment.copy(dimension(arena, unit.exponents()), 0, segment, 0, 28);
        segment.set(ValueLayout.JAVA_INT, 28, unit.pi());
        rational(segment.asSlice(32), unit.factor());
        rational(segment.asSlice(64), unit.offset());
        segment.set(ValueLayout.JAVA_DOUBLE, 96, unit.value());
        return segment;
    }

    static Argument argument(MemorySegment segment) {
        return new Argument(Native.text(segment), Native.text(segment.asSlice(16)), Native.text(segment.asSlice(32)),
                Native.text(segment.asSlice(48)), Native.text(segment.asSlice(64)), Native.text(segment.asSlice(80)),
                segment.get(ValueLayout.JAVA_INT, 96), unit(segment.asSlice(104)));
    }

    static MemorySegment argument(Arena arena, Argument argument) {
        MemorySegment segment = arena.allocate(208, 8);
        String[] texts = {argument.krate(), argument.function(), argument.variant(), argument.name(), argument.stated(), argument.expression()};
        for (int i = 0; i < texts.length; i++) {
            MemorySegment text = arena.allocateFrom(texts[i]);
            segment.set(ValueLayout.ADDRESS, 16L * i, text);
            segment.set(ValueLayout.JAVA_LONG, 16L * i + 8, text.byteSize() - 1);
        }
        segment.set(ValueLayout.JAVA_INT, 96, argument.role());
        MemorySegment.copy(unit(arena, argument.unit()), 0, segment, 104, 104);
        return segment;
    }

    static UnitF32 unitF32(MemorySegment segment) {
        return new UnitF32(dimension(segment), segment.get(ValueLayout.JAVA_INT, 28),
                rational(segment.asSlice(32)), rational(segment.asSlice(64)), segment.get(ValueLayout.JAVA_FLOAT, 96));
    }

    static MemorySegment unit(Arena arena, UnitF32 unit) {
        MemorySegment segment = arena.allocate(104, 8);
        MemorySegment.copy(dimension(arena, unit.exponents()), 0, segment, 0, 28);
        segment.set(ValueLayout.JAVA_INT, 28, unit.pi());
        rational(segment.asSlice(32), unit.factor());
        rational(segment.asSlice(64), unit.offset());
        segment.set(ValueLayout.JAVA_FLOAT, 96, unit.value());
        return segment;
    }

    static ArgumentF32 argumentF32(MemorySegment segment) {
        return new ArgumentF32(Native.text(segment), Native.text(segment.asSlice(16)), Native.text(segment.asSlice(32)),
                Native.text(segment.asSlice(48)), Native.text(segment.asSlice(64)), Native.text(segment.asSlice(80)),
                segment.get(ValueLayout.JAVA_INT, 96), unitF32(segment.asSlice(104)));
    }

    static MemorySegment argument(Arena arena, ArgumentF32 argument) {
        MemorySegment segment = arena.allocate(208, 8);
        String[] texts = {argument.krate(), argument.function(), argument.variant(), argument.name(), argument.stated(), argument.expression()};
        for (int i = 0; i < texts.length; i++) {
            MemorySegment text = arena.allocateFrom(texts[i]);
            segment.set(ValueLayout.ADDRESS, 16L * i, text);
            segment.set(ValueLayout.JAVA_LONG, 16L * i + 8, text.byteSize() - 1);
        }
        segment.set(ValueLayout.JAVA_INT, 96, argument.role());
        MemorySegment.copy(unit(arena, argument.unit()), 0, segment, 104, 104);
        return segment;
    }
}
