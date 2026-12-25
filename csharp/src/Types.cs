using System.Numerics;

namespace RiceMath.UnitsGlue;

/// <summary>The exponents of kg, m, s, A, K, mol and cd, in this order.</summary>
public readonly record struct Dimension(int Mass, int Length, int Time, int Current, int Temperature, int Amount, int Luminosity);

/// <summary>An exact fraction.</summary>
public readonly record struct Rational(BigInteger Numerator, BigInteger Denominator);

/// <summary>A unit with double precision value.</summary>
public readonly record struct Unit(Dimension Dimension, int Pi, Rational Factor, Rational Offset, double Value);

/// <summary>A unit with single precision value.</summary>
public readonly record struct UnitF32(Dimension Dimension, int Pi, Rational Factor, Rational Offset, float Value);

/// <summary>A value with its standard deviation, in the unit of the value. A standard deviation of 0 means an exact value.</summary>
public readonly record struct Measured(double Value, double StdDev);

/// <summary>A conversion map (v - Zero) * Ratio * pi^Pi.</summary>
public readonly record struct Conversion(Rational Ratio, int Pi, Rational Zero);

/// <summary>A prefix of the table.</summary>
public readonly record struct Prefix(string Symbol, string Name, int Exponent);

/// <summary>An argument row of the signature table (Role 0 is input, 1 is output).</summary>
public readonly record struct Argument(string Krate, string Function, string Variant, string Name, string Stated, string Expression, int Role, Unit Unit);

/// <summary>An argument row of the signature table with single precision unit.</summary>
public readonly record struct ArgumentF32(string Krate, string Function, string Variant, string Name, string Stated, string Expression, int Role, UnitF32 Unit);

/// <summary>The error kinds of the C library.</summary>
public enum ErrorKind
{
    /// <summary>Success.</summary>
    Ok = 0,
    /// <summary>An argument is invalid.</summary>
    InvalidInput,
    /// <summary>A unit expression has a syntax error.</summary>
    Syntax,
    /// <summary>A symbol is not in the table.</summary>
    UnknownUnit,
    /// <summary>A prefix is not allowed on this unit.</summary>
    PrefixNotAllowed,
    /// <summary>An absolute temperature is in a compound unit.</summary>
    AffineInCompound,
    /// <summary>The dimensions differ.</summary>
    DimensionMismatch,
    /// <summary>The result has no value.</summary>
    NoValue,
    /// <summary>A pointer argument is null.</summary>
    NullPointer,
    /// <summary>The library panicked.</summary>
    Panic,
    /// <summary>An error kind this binding does not know.</summary>
    UnknownError,
}

/// <summary>The fields of the C error detail. Number fields are valid when their bit is in Set.</summary>
public sealed record ErrorDetail(uint Set, ulong Expected, ulong Found, ulong Index, double ExpectedValue, double FoundValue, string Field, string Reason)
{
    /// <summary>Bit of Expected.</summary>
    public const uint ExpectedBit = 1;
    /// <summary>Bit of Found.</summary>
    public const uint FoundBit = 2;
    /// <summary>Bit of Index.</summary>
    public const uint IndexBit = 4;
    /// <summary>Bit of ExpectedValue.</summary>
    public const uint ExpectedValueBit = 8;
    /// <summary>Bit of FoundValue.</summary>
    public const uint FoundValueBit = 16;
}

/// <summary>The one exception of the library: the C library rejected a call.</summary>
public sealed class UnitsGlueException : Exception
{
    /// <summary>Make the exception.</summary>
    public UnitsGlueException(ErrorKind kind, ErrorDetail detail)
        : base($"{kind}: field={detail.Field} reason={detail.Reason}")
    {
        Kind = kind;
        Detail = detail;
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The fields of the C error detail.</summary>
    public ErrorDetail Detail { get; }

    /// <summary>The argument position that failed, when the library names one.</summary>
    public int? ArgumentPosition { get; internal init; }
}
