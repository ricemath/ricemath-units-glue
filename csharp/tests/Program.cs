using System.Text.RegularExpressions;
using RiceMath.UnitsGlue;
using RiceMath.UnitsGlue.Tests;

// Usage: tests <fixture_results.tsv> <repository root>. Exit code 1 on any failure.
if (args.Length != 2) { Console.Error.WriteLine("usage: tests <fixture_results.tsv> <repository root>"); return 2; }
var failures = 0;
void Run(string name, Action test)
{
    try { test(); Console.WriteLine("ok   " + name); }
    catch (Exception e) { failures++; Console.WriteLine("FAIL " + name + ": " + e.Message); }
}

var root = args[1];

Run("coverage: each header function has a method or a named reason", () =>
{
    // Header function -> public method of UnitsGlue. The exception list names its reason in csharp/README.md.
    var methods = typeof(UnitsGlue).GetMethods().Select(m => m.Name).ToHashSet();
    var special = new Dictionary<string, string>
    {
        ["conversion"] = "Conversion",
        ["conversion_f32"] = "Conversion",
        ["error_kind_name"] = "KindName",
        ["convert_exact"] = "ConvertExact",
        ["convert_exact_f32"] = "ConvertExact",
    };
    var exceptions = new[] { "rm_unitsglue_convert_ratio", "rm_unitsglue_convert_i64", "rm_unitsglue_convert_text_ratio", "rm_unitsglue_convert_text_i64", "rm_unitsglue_error_kind", "rm_unitsglue_summary_init", "rm_unitsglue_summary_merge", "rm_unitsglue_summary_count", "rm_unitsglue_summary_failed", "rm_unitsglue_summary_mean", "rm_unitsglue_summary_std_dev", "rm_unitsglue_summary_min", "rm_unitsglue_summary_max", "rm_unitsglue_call_batch_stats", "rm_unitsglue_stats_merge", "rm_unitsglue_convert_table", "rm_unitsglue_convert_table_f32" };
    var header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_unitsglue.h"));
    var readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
    var names = Regex.Matches(header, @"\b(rm_unitsglue_\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
    Check.That(names.Count >= 30, "header functions not found");
    foreach (var full in names)
    {
        var bare = full["rm_unitsglue_".Length..];
        if (exceptions.Contains(full)) { Check.That(readme.Contains(full), full + " has no reason in README"); continue; }
        bool f32 = bare.EndsWith("_f32");
        var stem = f32 ? bare[..^4] : bare;
        var method = special.TryGetValue(bare, out var s) ? s : string.Concat(stem.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
        var candidates = new[] { method, method + "F32" };
        Check.That(candidates.Any(methods.Contains), full + " has no C# method (" + method + ")");
        if (f32 && stem is "format_base" or "find_prefix") Check.That(methods.Contains(method + "F32"), full + " has no F32 method");
    }
});

Run("bulk column call", BulkChecks.Run);
Run("bulk call statistics", BulkStatisticsChecks.Run);
Run("replay of the repository fixtures", () => Replay.Run(args[0]));
Run("replay of the measured rows", MeasuredReplay.Run);
Run("measured edge cases", MeasuredReplay.Edges);

Run("rejected input throws a C# exception, the process goes on", () =>
{
    var e = Assert.Throws(() => UnitsGlue.ParseUnit("kg*("));
    Check.That(e.Kind == ErrorKind.Syntax, "syntax kind, got " + e.Kind);
    Check.That(e.Detail.Reason.Length > 0 || e.Detail.Field.Length > 0, "detail has field or reason");
    var m = Assert.Throws(() => UnitsGlue.ConvertText(1.0, "m", "s"));
    Check.That(m.Kind == ErrorKind.DimensionMismatch, "mismatch kind, got " + m.Kind);
    var u = Assert.Throws(() => UnitsGlue.FindUnit("notaunit"));
    Check.That(u.Kind == ErrorKind.UnknownUnit, "unknown unit kind, got " + u.Kind);
    Check.That(UnitsGlue.ConvertText(1.0, "km", "m") == 1000.0, "the next call works");
    Check.That(!string.IsNullOrEmpty(UnitsGlue.Version()), "version");
});

Run("the example of csharp/README.md gives its output", () =>
{
    Check.That($"{UnitsGlue.ConvertText(3.0, "ft", "m"):F4}" == "0.9144", "3 ft");
    Check.That($"{UnitsGlue.ConvertText(32.0, "degF", "degC"):F0}" == "0", "32 degF");
    var e = Assert.Throws(() => UnitsGlue.ConvertText(1.0, "m", "kg"));
    Check.That(e.Kind.ToString() == "DimensionMismatch", "error kind name");
});

Run("slice conversion is atomic", () =>
{
    var km = UnitsGlue.ParseUnit("km"); var m = UnitsGlue.ParseUnit("m");
    double[] src = [1, 2, 3]; var dst = new double[3];
    UnitsGlue.ConvertSlice(src, km, m, dst);
    Check.That(dst.SequenceEqual([1000.0, 2000.0, 3000.0]), "values");
    var s = UnitsGlue.ParseUnit("s");
    var before = new double[] { 7, 7, 7 };
    Assert.Throws(() => UnitsGlue.ConvertSlice(src, km, s, before));
    Check.That(before.All(x => x == 7), "destination unchanged");
});

Run("4 threads", () =>
{
    var errors = new List<Exception>();
    var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
    {
        try
        {
            for (int i = 0; i < 2000; i++)
            {
                Check.That(UnitsGlue.ConvertText(i, "km", "m") == i * 1000.0, "thread value");
                Assert.Throws(() => UnitsGlue.ParseUnit("kg*("));
            }
        }
        catch (Exception e) { lock (errors) errors.Add(e); }
    })).ToList();
    threads.ForEach(t => t.Start());
    threads.ForEach(t => t.Join());
    Check.That(errors.Count == 0, errors.Count > 0 ? errors[0].Message : "");
});

Console.WriteLine(failures == 0 ? "C# tests: all passed" : $"C# tests: {failures} failed");
return failures == 0 ? 0 : 1;

internal static class Assert
{
    public static UnitsGlueException Throws(Action action)
    {
        try { action(); }
        catch (UnitsGlueException e) { return e; }
        throw new CheckFailed("expected a UnitsGlueException");
    }
}
