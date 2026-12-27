using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.UnitsGlue;

[StructLayout(LayoutKind.Sequential)]
internal struct NI128 { public ulong Lo; public long Hi; }

[InlineArray(7)]
internal struct Exp7 { private int _e; }

[InlineArray(32)]
internal struct Field32 { private byte _b; }

[InlineArray(128)]
internal struct Reason128 { private byte _b; }

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NStats
{
    public nuint Size; public ulong* Summary; public nint Limits; public nuint LimitCount;
    public nint HistCounts; public nuint HistBins; public double HistLow; public double HistHigh;
    public ulong HistBelow; public ulong HistAbove; public nint GroupIds; public nuint GroupIdCount;
    public nint Groups; public nuint GroupCount;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NDetail
{
    public int Code; public uint Set; public ulong Expected; public ulong Found; public ulong Index;
    public double ExpectedValue; public double FoundValue; public Field32 Field; public Reason128 Reason;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NUnit { public Exp7 Exponents; public int Pi; public NI128 FactorNum, FactorDen, OffsetNum, OffsetDen; public double Value; }

[StructLayout(LayoutKind.Sequential)]
internal struct NUnitF32 { public Exp7 Exponents; public int Pi; public NI128 FactorNum, FactorDen, OffsetNum, OffsetDen; public float Value; }

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NText { public byte* Ptr; public nuint Len; }

[StructLayout(LayoutKind.Sequential)]
internal struct NRational { public NI128 Num, Den; }

[StructLayout(LayoutKind.Sequential)]
internal struct NConversion { public NRational Ratio; public int Pi; public NRational Zero; }

[StructLayout(LayoutKind.Sequential)]
internal struct NPrefix { public NText Symbol, Name; public int Exponent; }

[StructLayout(LayoutKind.Sequential)]
internal struct NArgument { public NText Krate, Function, Variant, Name, Stated, Expression; public int Role; public NUnit Unit; }

[StructLayout(LayoutKind.Sequential)]
internal struct NArgumentF32 { public NText Krate, Function, Variant, Name, Stated, Expression; public int Role; public NUnitF32 Unit; }

/// <summary>P/Invoke declarations of the C library and its loader.</summary>
internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_units_glue_capi";
    internal const string Variable = "RICEMATH_UNITS_GLUE_LIB";

    private static int _installed;

    /// <summary>Install the resolver once, before the first call into the C library.</summary>
    internal static void Install()
    {
        if (Interlocked.Exchange(ref _installed, 1) == 0)
            NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_units_glue_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_units_glue_capi.dylib" : "libricemath_units_glue_capi.so";

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib) return IntPtr.Zero;
        var file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out var handle)) return handle;
            throw new DllNotFoundException($"The file named by {Variable} ({file}) cannot be loaded; the expected file name is {FileName}.");
        }
        var packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out var h2)) return h2;
        if (NativeLibrary.TryLoad(FileName, assembly, path, out var h3)) return h3;
        throw new DllNotFoundException($"The C library {FileName} was not found. Set the environment variable {Variable} to the full path of {FileName}.");
    }

    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_product")] internal static partial int Product(in NUnit a, in NUnit b, out NUnit o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_product_f32")] internal static partial int Product(in NUnitF32 a, in NUnitF32 b, out NUnitF32 o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_quotient")] internal static partial int Quotient(in NUnit a, in NUnit b, out NUnit o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_quotient_f32")] internal static partial int Quotient(in NUnitF32 a, in NUnitF32 b, out NUnitF32 o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_power")] internal static partial int Power(in NUnit u, int k, out NUnit o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_power_f32")] internal static partial int Power(in NUnitF32 u, int k, out NUnitF32 o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_root")] internal static partial int Root(in NUnit u, int n, out NUnit o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_root_f32")] internal static partial int Root(in NUnitF32 u, int n, out NUnitF32 o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_factor_value")] internal static partial int FactorValue(in NUnit u, out double o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_factor_value_f32")] internal static partial int FactorValue(in NUnitF32 u, out float o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_conversion")] internal static partial int Conversion(in NUnit a, in NUnit b, out NConversion o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_conversion_f32")] internal static partial int Conversion(in NUnitF32 a, in NUnitF32 b, out NConversion o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_convert")] internal static partial int Convert(double v, in NUnit a, in NUnit b, out double o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_convert_f32")] internal static partial int Convert(float v, in NUnitF32 a, in NUnitF32 b, out float o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_convert_exact")] internal static partial int ConvertExact(in NRational v, in NUnit a, in NUnit b, out NRational o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_convert_exact_f32")] internal static partial int ConvertExact(in NRational v, in NUnitF32 a, in NUnitF32 b, out NRational o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_format_base")] internal static partial int FormatBase(in Exp7 e, byte[] buf, nuint cap, out nuint n, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_format_base_f32")] internal static partial int FormatBaseF32(in Exp7 e, byte[] buf, nuint cap, out nuint n, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_symbol_of")] internal static partial int SymbolOf(in NUnit u, out NText o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_symbol_of_f32")] internal static partial int SymbolOf(in NUnitF32 u, out NText o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_find_unit")] internal static partial int FindUnit(byte[] s, nuint n, out NUnit o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_find_unit_f32")] internal static partial int FindUnit(byte[] s, nuint n, out NUnitF32 o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_find_prefix")] internal static partial int FindPrefix(byte[] s, nuint n, out NPrefix o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_find_prefix_f32")] internal static partial int FindPrefixF32(byte[] s, nuint n, out NPrefix o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_parse_unit")] internal static partial int ParseUnit(byte[] s, nuint n, out NUnit o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_parse_unit_f32")] internal static partial int ParseUnit(byte[] s, nuint n, out NUnitF32 o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_convert_text")] internal static partial int ConvertText(double v, byte[] a, nuint an, byte[] b, nuint bn, out double o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_convert_text_f32")] internal static partial int ConvertText(float v, byte[] a, nuint an, byte[] b, nuint bn, out float o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_convert_text_u")] internal static partial int ConvertTextU(double v, double s, byte[] a, nuint an, byte[] b, nuint bn, out Measured o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_arguments")] internal static partial int Arguments(byte[] k, nuint kn, byte[] f, nuint fn, byte[] v, nuint vn, NArgument[] buf, nuint cap, out nuint count, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_arguments_f32")] internal static partial int Arguments(byte[] k, nuint kn, byte[] f, nuint fn, byte[] v, nuint vn, NArgumentF32[] buf, nuint cap, out nuint count, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_find_argument")] internal static partial int FindArgument(byte[] k, nuint kn, byte[] f, nuint fn, byte[] v, nuint vn, byte[] n, nuint nn, out NArgument o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_find_argument_f32")] internal static partial int FindArgument(byte[] k, nuint kn, byte[] f, nuint fn, byte[] v, nuint vn, byte[] n, nuint nn, out NArgumentF32 o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_check_argument")] internal static partial int CheckArgument(in NArgument a, in NUnit u, out NConversion o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_check_argument_f32")] internal static partial int CheckArgument(in NArgumentF32 a, in NUnitF32 u, out NConversion o, out NDetail d);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_call_batch")] internal static partial int CallBatch(uint function, nuint rows, double** inputs, nuint* lens, double** outputs, int* status);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_call_batch_stats")] internal static partial int CallBatchStats(uint function, nuint rows, ulong firstRow, double** inputs, nuint* lens, double** outputs, int* status, NStats** stats);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_summary_init")] internal static partial int SummaryInit(ulong* s);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_summary_merge")] internal static partial int SummaryMerge(ulong* into, ulong* other);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_summary_count")] internal static partial ulong SummaryCount(ulong* s);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_summary_failed")] internal static partial ulong SummaryFailed(ulong* s);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_summary_mean")] internal static partial int SummaryMean(ulong* s, double* o);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_summary_std_dev")] internal static partial int SummaryStdDev(ulong* s, double* o);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_summary_min")] internal static partial int SummaryMin(ulong* s, ulong* row, double* v);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_summary_max")] internal static partial int SummaryMax(ulong* s, ulong* row, double* v);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_bulk_find")] internal static partial int BulkFind(byte[] name, nuint n);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_bulk_shape")] internal static partial int BulkShape(uint function);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_error_kind")] internal static partial int ErrorKind(int code);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_error_kind_name")] internal static partial IntPtr ErrorKindName(int code);
    [LibraryImport(Lib, EntryPoint = "rm_unitsglue_version")] internal static partial IntPtr Version();
}
