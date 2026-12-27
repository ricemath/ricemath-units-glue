using System.Numerics;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.UnitsGlue;

/// <summary>Unit algebra, conversion, lookup and signature checks over the C library.</summary>
public static unsafe class UnitsGlue
{
    static UnitsGlue() => Native.Install();

    // ---- marshalling helpers -------------------------------------------------
    private static BigInteger Big(NI128 v) => new BigInteger(v.Lo) + (new BigInteger(v.Hi) << 64);
    private static NI128 Wide(BigInteger v)
    {
        var mask = (BigInteger.One << 64) - 1;
        return new NI128 { Lo = (ulong)(v & mask), Hi = (long)(v >> 64) };
    }
    private static Rational Rat(NRational r) => new(Big(r.Num), Big(r.Den));
    private static NRational Nat(Rational r) => new() { Num = Wide(r.Numerator), Den = Wide(r.Denominator) };
    private static Dimension Dim(in Exp7 e) => new(e[0], e[1], e[2], e[3], e[4], e[5], e[6]);
    private static Exp7 Exps(Dimension d)
    {
        var e = new Exp7();
        e[0] = d.Mass; e[1] = d.Length; e[2] = d.Time; e[3] = d.Current; e[4] = d.Temperature; e[5] = d.Amount; e[6] = d.Luminosity;
        return e;
    }
    private static Conversion Conv(NConversion c) => new(Rat(c.Ratio), c.Pi, Rat(c.Zero));
    private static string Str(NText t) => t.Ptr == null ? "" : Encoding.UTF8.GetString(t.Ptr, checked((int)t.Len));
    private static byte[] Bytes(string s)
    {
        ArgumentNullException.ThrowIfNull(s);
        var b = Encoding.UTF8.GetBytes(s);
        return b.Length == 0 ? new byte[1] : b;
    }
    private static nuint Len(string s) => (nuint)Encoding.UTF8.GetByteCount(s);
    private static string CString(IntPtr p) => Marshal.PtrToStringUTF8(p) ?? "";

    private static NUnit N(Unit u) => new() { Exponents = Exps(u.Dimension), Pi = u.Pi, FactorNum = Wide(u.Factor.Numerator), FactorDen = Wide(u.Factor.Denominator), OffsetNum = Wide(u.Offset.Numerator), OffsetDen = Wide(u.Offset.Denominator), Value = u.Value };
    private static NUnitF32 N(UnitF32 u) => new() { Exponents = Exps(u.Dimension), Pi = u.Pi, FactorNum = Wide(u.Factor.Numerator), FactorDen = Wide(u.Factor.Denominator), OffsetNum = Wide(u.Offset.Numerator), OffsetDen = Wide(u.Offset.Denominator), Value = u.Value };
    private static Unit U(in NUnit n) => new(Dim(n.Exponents), n.Pi, new(Big(n.FactorNum), Big(n.FactorDen)), new(Big(n.OffsetNum), Big(n.OffsetDen)), n.Value);
    private static UnitF32 U(in NUnitF32 n) => new(Dim(n.Exponents), n.Pi, new(Big(n.FactorNum), Big(n.FactorDen)), new(Big(n.OffsetNum), Big(n.OffsetDen)), n.Value);
    private static Argument A(in NArgument a) => new(Str(a.Krate), Str(a.Function), Str(a.Variant), Str(a.Name), Str(a.Stated), Str(a.Expression), a.Role, U(a.Unit));
    private static ArgumentF32 A(in NArgumentF32 a) => new(Str(a.Krate), Str(a.Function), Str(a.Variant), Str(a.Name), Str(a.Stated), Str(a.Expression), a.Role, U(a.Unit));
    private static NArgument N(Argument a) => new() { Role = a.Role, Unit = N(a.Unit) };
    private static NArgumentF32 N(ArgumentF32 a) => new() { Role = a.Role, Unit = N(a.Unit) };

    private static string Fixed(ReadOnlySpan<byte> bytes)
    {
        int n = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(n < 0 ? bytes : bytes[..n]);
    }

    private static void Check(int code, in NDetail d)
    {
        if (code == 0) return;
        var field = d.Field;
        var reason = d.Reason;
        var detail = new ErrorDetail(d.Set, d.Expected, d.Found, d.Index, d.ExpectedValue, d.FoundValue,
            Fixed(((ReadOnlySpan<byte>)field)), Fixed(((ReadOnlySpan<byte>)reason)));
        int kind = Native.ErrorKind(code);
        var k = kind >= 0 && kind <= (int)ErrorKind.Panic ? (ErrorKind)kind : ErrorKind.UnknownError;
        int pos = code >> 8;
        throw new UnitsGlueException(k, detail) { ArgumentPosition = pos > 0 ? pos - 1 : null };
    }

    // ---- version -------------------------------------------------------------
    /// <summary>The version of the C library.</summary>
    public static string Version() => CString(Native.Version());

    /// <summary>The name of an error kind as the C library writes it.</summary>
    public static string KindName(ErrorKind kind) => CString(Native.ErrorKindName((int)kind));

    // ---- algebra -------------------------------------------------------------
    /// <summary>Run a bulk function on many rows with one call of the C library.
    /// The number of rows is <c>status.Length</c>. An input of length 1 is used for every row.
    /// A bad row is NaN in each result with its code in <c>status</c>.
    /// With <paramref name="statistics"/> the same pass fills the statistics of each result column (the
    /// library calculates them); <paramref name="firstRow"/> is the number of the first row of this call in the whole file.</summary>
    /// <returns>0, or a negative code of the C call (-1 unknown function, -2 input count, -3 output count, -4 a column of a wrong length, -6 or -7 a bad statistics part).</returns>
    public static int CallBatch(uint function, double[][] inputs, double[][] outputs, int[] status,
        BulkStatistics? statistics = null, ulong firstRow = 0)
    {
        var rows = status.Length;
        var inPtr = (double**)NativeMemory.AllocZeroed((nuint)(inputs.Length + 1), (nuint)sizeof(double*));
        var lens = (nuint*)NativeMemory.AllocZeroed((nuint)(inputs.Length + 1), (nuint)sizeof(nuint));
        var outPtr = (double**)NativeMemory.AllocZeroed((nuint)(outputs.Length + 1), (nuint)sizeof(double*));
        var codes = (int*)NativeMemory.AllocZeroed((nuint)(rows + 1), sizeof(int));
        var statCount = statistics is null ? 0 : statistics.Columns;
        var statPtr = (NStats**)NativeMemory.AllocZeroed((nuint)(statCount + 1), (nuint)sizeof(NStats*));
        var statBlocks = (NStats*)NativeMemory.AllocZeroed((nuint)(statCount + 1), (nuint)sizeof(NStats));
        var summaries = (ulong*)NativeMemory.AllocZeroed((nuint)(statCount + 1), 80);
        try
        {
            for (int i = 0; i < inputs.Length; i++)
            {
                inPtr[i] = (double*)NativeMemory.AllocZeroed((nuint)(inputs[i].Length + 1), sizeof(double));
                inputs[i].AsSpan().CopyTo(new Span<double>(inPtr[i], inputs[i].Length));
                lens[i] = (nuint)inputs[i].Length;
            }
            for (int i = 0; i < outputs.Length; i++) outPtr[i] = (double*)NativeMemory.AllocZeroed((nuint)(rows + 1), sizeof(double));
            for (int i = 0; i < statCount; i++)
            {
                statistics!.State[i].AsSpan().CopyTo(new Span<ulong>(summaries + i * 10, 10));
                statBlocks[i].Size = (nuint)sizeof(NStats);
                statBlocks[i].Summary = summaries + i * 10;
                statPtr[i] = statBlocks + i;
            }
            var code = statistics is null
                ? Native.CallBatch(function, (nuint)rows, inPtr, lens, outPtr, codes)
                : Native.CallBatchStats(function, (nuint)rows, firstRow, inPtr, lens, outPtr, codes, statPtr);
            if (code == 0)
            {
                for (int i = 0; i < outputs.Length; i++) new Span<double>(outPtr[i], rows).CopyTo(outputs[i]);
                new Span<int>(codes, rows).CopyTo(status);
                for (int i = 0; i < statCount; i++) new Span<ulong>(summaries + i * 10, 10).CopyTo(statistics!.State[i]);
            }
            return code;
        }
        finally
        {
            for (int i = 0; i < inputs.Length; i++) NativeMemory.Free(inPtr[i]);
            for (int i = 0; i < outputs.Length; i++) NativeMemory.Free(outPtr[i]);
            NativeMemory.Free(inPtr); NativeMemory.Free(lens); NativeMemory.Free(outPtr); NativeMemory.Free(codes);
            NativeMemory.Free(statPtr); NativeMemory.Free(statBlocks); NativeMemory.Free(summaries);
        }
    }

    /// <summary>Find the id of a bulk function from its name, or -1.</summary>
    public static int BulkFind(string name) { var b = Encoding.UTF8.GetBytes(name); return Native.BulkFind(b, (nuint)b.Length); }

    /// <summary>The number of inputs plus 256 times the number of results of a bulk function, or -1.</summary>
    public static int BulkShape(uint function) => Native.BulkShape(function);

    /// <summary>The product a * b of two linear units.</summary>
    public static Unit Product(Unit a, Unit b) { Check(Native.Product(N(a), N(b), out var o, out var d), d); return U(o); }
    /// <summary>The product a * b of two linear units.</summary>
    public static UnitF32 Product(UnitF32 a, UnitF32 b) { Check(Native.Product(N(a), N(b), out var o, out var d), d); return U(o); }
    /// <summary>The quotient a / b of two linear units.</summary>
    public static Unit Quotient(Unit a, Unit b) { Check(Native.Quotient(N(a), N(b), out var o, out var d), d); return U(o); }
    /// <summary>The quotient a / b of two linear units.</summary>
    public static UnitF32 Quotient(UnitF32 a, UnitF32 b) { Check(Native.Quotient(N(a), N(b), out var o, out var d), d); return U(o); }
    /// <summary>The power u ^ k of a linear unit.</summary>
    public static Unit Power(Unit u, int k) { Check(Native.Power(N(u), k, out var o, out var d), d); return U(o); }
    /// <summary>The power u ^ k of a linear unit.</summary>
    public static UnitF32 Power(UnitF32 u, int k) { Check(Native.Power(N(u), k, out var o, out var d), d); return U(o); }
    /// <summary>The root of order n of a linear unit.</summary>
    public static Unit Root(Unit u, int n) { Check(Native.Root(N(u), n, out var o, out var d), d); return U(o); }
    /// <summary>The root of order n of a linear unit.</summary>
    public static UnitF32 Root(UnitF32 u, int n) { Check(Native.Root(N(u), n, out var o, out var d), d); return U(o); }
    /// <summary>The value of the factor of a unit.</summary>
    public static double FactorValue(Unit u) { Check(Native.FactorValue(N(u), out double o, out var d), d); return o; }
    /// <summary>The value of the factor of a unit.</summary>
    public static float FactorValue(UnitF32 u) { Check(Native.FactorValue(N(u), out float o, out var d), d); return o; }

    // ---- conversion ----------------------------------------------------------
    /// <summary>The conversion map from one unit to another.</summary>
    public static Conversion Conversion(Unit from, Unit to) { Check(Native.Conversion(N(from), N(to), out var o, out var d), d); return Conv(o); }
    /// <summary>The conversion map from one unit to another.</summary>
    public static Conversion Conversion(UnitF32 from, UnitF32 to) { Check(Native.Conversion(N(from), N(to), out var o, out var d), d); return Conv(o); }
    /// <summary>Converts a value from one unit to another.</summary>
    public static double Convert(double value, Unit from, Unit to) { Check(Native.Convert(value, N(from), N(to), out double o, out var d), d); return o; }
    /// <summary>Converts a value from one unit to another.</summary>
    public static float Convert(float value, UnitF32 from, UnitF32 to) { Check(Native.Convert(value, N(from), N(to), out float o, out var d), d); return o; }
    /// <summary>Converts an exact fraction from one unit to another.</summary>
    public static Rational ConvertExact(Rational value, Unit from, Unit to) { Check(Native.ConvertExact(Nat(value), N(from), N(to), out var o, out var d), d); return Rat(o); }
    /// <summary>Converts an exact fraction from one unit to another.</summary>
    public static Rational ConvertExact(Rational value, UnitF32 from, UnitF32 to) { Check(Native.ConvertExact(Nat(value), N(from), N(to), out var o, out var d), d); return Rat(o); }
    /// <summary>Converts a value between two unit expressions.</summary>
    public static double ConvertText(double value, string from, string to)
    { Check(Native.ConvertText(value, Bytes(from), Len(from), Bytes(to), Len(to), out double o, out var d), d); return o; }
    /// <summary>Converts a value between two unit expressions.</summary>
    public static float ConvertText(float value, string from, string to)
    { Check(Native.ConvertText(value, Bytes(from), Len(from), Bytes(to), Len(to), out float o, out var d), d); return o; }
    /// <summary>Converts a value with its standard deviation between two unit expressions. The value has the bits of the plain call; the standard deviation is multiplied by the absolute value of the ratio and no offset is added. A bad standard deviation throws an error that names std_dev.</summary>
    public static Measured ConvertText(Measured value, string from, string to)
    { Check(Native.ConvertTextU(value.Value, value.StdDev, Bytes(from), Len(from), Bytes(to), Len(to), out Measured o, out var d), d); return o; }

    /// <summary>Converts each value of a slice. If one conversion fails, the destination is not changed.</summary>
    public static void ConvertSlice(ReadOnlySpan<double> values, Unit from, Unit to, Span<double> destination)
    {
        if (destination.Length < values.Length) throw new ArgumentException("The destination is too short.", nameof(destination));
        var tmp = new double[values.Length];
        for (int i = 0; i < values.Length; i++) tmp[i] = Convert(values[i], from, to);
        tmp.CopyTo(destination);
    }
    /// <summary>Converts each value of a slice. If one conversion fails, the destination is not changed.</summary>
    public static void ConvertSlice(ReadOnlySpan<float> values, UnitF32 from, UnitF32 to, Span<float> destination)
    {
        if (destination.Length < values.Length) throw new ArgumentException("The destination is too short.", nameof(destination));
        var tmp = new float[values.Length];
        for (int i = 0; i < values.Length; i++) tmp[i] = Convert(values[i], from, to);
        tmp.CopyTo(destination);
    }

    // ---- format and lookup ---------------------------------------------------
    /// <summary>The base form of 7 exponents, for example "kg m s^-2".</summary>
    public static string FormatBase(Dimension dimension, int capacity = 256)
    {
        if (capacity < 0) throw new ArgumentOutOfRangeException(nameof(capacity));
        var buf = new byte[Math.Max(1, capacity)];
        Check(Native.FormatBase(Exps(dimension), buf, (nuint)capacity, out nuint n, out var d), d);
        return Encoding.UTF8.GetString(buf, 0, (int)n);
    }
    /// <summary>The base form of 7 exponents (the single precision entry of the library).</summary>
    public static string FormatBaseF32(Dimension dimension, int capacity = 256)
    {
        if (capacity < 0) throw new ArgumentOutOfRangeException(nameof(capacity));
        var buf = new byte[Math.Max(1, capacity)];
        Check(Native.FormatBaseF32(Exps(dimension), buf, (nuint)capacity, out nuint n, out var d), d);
        return Encoding.UTF8.GetString(buf, 0, (int)n);
    }
    /// <summary>The symbol of a unit of the table.</summary>
    public static string SymbolOf(Unit u) { Check(Native.SymbolOf(N(u), out var o, out var d), d); return Str(o); }
    /// <summary>The symbol of a unit of the table.</summary>
    public static string SymbolOf(UnitF32 u) { Check(Native.SymbolOf(N(u), out var o, out var d), d); return Str(o); }
    /// <summary>The unit of a symbol, with or without a prefix.</summary>
    public static Unit FindUnit(string symbol) { Check(Native.FindUnit(Bytes(symbol), Len(symbol), out NUnit o, out var d), d); return U(o); }
    /// <summary>The unit of a symbol, with or without a prefix.</summary>
    public static UnitF32 FindUnitF32(string symbol) { Check(Native.FindUnit(Bytes(symbol), Len(symbol), out NUnitF32 o, out var d), d); return U(o); }
    /// <summary>The prefix of a symbol.</summary>
    public static Prefix FindPrefix(string symbol) { Check(Native.FindPrefix(Bytes(symbol), Len(symbol), out var o, out var d), d); return new(Str(o.Symbol), Str(o.Name), o.Exponent); }
    /// <summary>The prefix of a symbol (the single precision entry of the library).</summary>
    public static Prefix FindPrefixF32(string symbol) { Check(Native.FindPrefixF32(Bytes(symbol), Len(symbol), out var o, out var d), d); return new(Str(o.Symbol), Str(o.Name), o.Exponent); }
    /// <summary>The unit of a unit expression.</summary>
    public static Unit ParseUnit(string text) { Check(Native.ParseUnit(Bytes(text), Len(text), out NUnit o, out var d), d); return U(o); }
    /// <summary>The unit of a unit expression.</summary>
    public static UnitF32 ParseUnitF32(string text) { Check(Native.ParseUnit(Bytes(text), Len(text), out NUnitF32 o, out var d), d); return U(o); }

    // ---- signature table -----------------------------------------------------
    /// <summary>All argument rows of a function and variant.</summary>
    public static IReadOnlyList<Argument> Arguments(string krate, string function, string variant)
    {
        for (int cap = 1; ; cap *= 2)
        {
            var buf = new NArgument[cap];
            int code = Native.Arguments(Bytes(krate), Len(krate), Bytes(function), Len(function), Bytes(variant), Len(variant), buf, (nuint)cap, out nuint n, out var d);
            if (code != 0 && (code & 255) == (int)ErrorKind.InvalidInput && Fixed(((ReadOnlySpan<byte>)d.Field)) == "buf_cap") continue;
            Check(code, d);
            var rows = new Argument[(int)n];
            for (int i = 0; i < rows.Length; i++) rows[i] = A(buf[i]);
            return rows;
        }
    }
    /// <summary>All argument rows of a function and variant.</summary>
    public static IReadOnlyList<ArgumentF32> ArgumentsF32(string krate, string function, string variant)
    {
        for (int cap = 1; ; cap *= 2)
        {
            var buf = new NArgumentF32[cap];
            int code = Native.Arguments(Bytes(krate), Len(krate), Bytes(function), Len(function), Bytes(variant), Len(variant), buf, (nuint)cap, out nuint n, out var d);
            if (code != 0 && (code & 255) == (int)ErrorKind.InvalidInput && Fixed(((ReadOnlySpan<byte>)d.Field)) == "buf_cap") continue;
            Check(code, d);
            var rows = new ArgumentF32[(int)n];
            for (int i = 0; i < rows.Length; i++) rows[i] = A(buf[i]);
            return rows;
        }
    }
    /// <summary>One argument row of a function.</summary>
    public static Argument FindArgument(string krate, string function, string variant, string name)
    { Check(Native.FindArgument(Bytes(krate), Len(krate), Bytes(function), Len(function), Bytes(variant), Len(variant), Bytes(name), Len(name), out NArgument o, out var d), d); return A(o); }
    /// <summary>One argument row of a function.</summary>
    public static ArgumentF32 FindArgumentF32(string krate, string function, string variant, string name)
    { Check(Native.FindArgument(Bytes(krate), Len(krate), Bytes(function), Len(function), Bytes(variant), Len(variant), Bytes(name), Len(name), out NArgumentF32 o, out var d), d); return A(o); }
    /// <summary>The conversion map from a unit to the unit of an argument row.</summary>
    public static Conversion CheckArgument(Argument argument, Unit unit) { Check(Native.CheckArgument(N(argument), N(unit), out var o, out var d), d); return Conv(o); }
    /// <summary>The conversion map from a unit to the unit of an argument row.</summary>
    public static Conversion CheckArgument(ArgumentF32 argument, UnitF32 unit) { Check(Native.CheckArgument(N(argument), N(unit), out var o, out var d), d); return Conv(o); }
}
