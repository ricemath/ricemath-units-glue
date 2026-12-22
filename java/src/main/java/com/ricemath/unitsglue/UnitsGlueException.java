package com.ricemath.unitsglue;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;

/** A rejected C call. Numeric presence bits follow the C error detail contract. */
public final class UnitsGlueException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** The copied error detail, retained for Java serialization. */
    private final ErrorDetail detail;

    /** Construct an exception from copied error detail.
     * @param detail the C detail
      */
    public UnitsGlueException(ErrorDetail detail) {
        super(detail.kind() + " field=" + detail.field() + " reason=" + detail.reason()
                + " set=" + detail.set() + " expected=" + Long.toUnsignedString(detail.expected())
                + " found=" + Long.toUnsignedString(detail.found()) + " index=" + Long.toUnsignedString(detail.index())
                + " expectedValue=" + detail.expectedValue() + " foundValue=" + detail.foundValue());
        this.detail = detail;
    }

    /** Return the error kind.
     * @return the kind
      */
    public Kind kind() { return detail.kind(); }

    /** Return every field of the C error detail.
     * @return copied detail
      */
    public ErrorDetail detail() { return detail; }

    /** The C error kinds, in their ABI order. */
    public enum Kind {
        /** Success. */ OK,
        /** Invalid argument. */ INVALID_INPUT,
        /** Invalid unit expression. */ SYNTAX,
        /** Unknown symbol. */ UNKNOWN_UNIT,
        /** Prefix is forbidden. */ PREFIX_NOT_ALLOWED,
        /** Absolute temperature in a compound. */ AFFINE_IN_COMPOUND,
        /** Incompatible dimensions. */ DIMENSION_MISMATCH,
        /** Unrepresentable result. */ NO_VALUE,
        /** Null C pointer. */ NULL_POINTER,
        /** C library panic. */ PANIC,
        /** Unrecognised error. */ UNKNOWN_ERROR;

        static Kind of(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }

    /** Copied C error fields. Unsigned integers retain their raw bits in a long.
     * @param kind error kind
     * @param code encoded C detail code
     * @param set bit mask of present numeric fields
     * @param expected expected count
     * @param found actual count
     * @param index failing index
     * @param expectedValue expected numeric value
     * @param foundValue actual numeric value
     * @param field C parameter name
     * @param reason description
     */
    public record ErrorDetail(Kind kind, int code, int set, long expected, long found,
            long index, double expectedValue, double foundValue, String field, String reason) implements java.io.Serializable {
        private static final long serialVersionUID = 1L;
    }

    private static String string(MemorySegment detail, long offset, long length) {
        byte[] bytes = detail.asSlice(offset, length).toArray(ValueLayout.JAVA_BYTE);
        int end = 0;
        while (end < bytes.length && bytes[end] != 0) end++;
        return new String(bytes, 0, end, StandardCharsets.UTF_8);
    }

    static UnitsGlueException read(int code, MemorySegment detail) {
        return new UnitsGlueException(new ErrorDetail(Kind.of(code), detail.get(ValueLayout.JAVA_INT, 0),
                detail.get(ValueLayout.JAVA_INT, 4), detail.get(ValueLayout.JAVA_LONG, 8),
                detail.get(ValueLayout.JAVA_LONG, 16), detail.get(ValueLayout.JAVA_LONG, 24),
                detail.get(ValueLayout.JAVA_DOUBLE, 32), detail.get(ValueLayout.JAVA_DOUBLE, 40),
                string(detail, 48, 32), string(detail, 80, 128)));
    }
}
