using RiceMath.UnitsGlue;

namespace RiceMath.UnitsGlue.Tests;

/// <summary>Bulk call statistics: named fields against a plain sum of the results, merge, chunks, edge cases.</summary>
internal static class BulkStatisticsChecks
{
    private static bool Near(double a, double b) => Math.Abs(a - b) <= 1e-9 * Math.Max(1.0, Math.Abs(b));

    private static double[] Values(int n)
    {
        var v = new double[n];
        for (var i = 0; i < n; i++) v[i] = (i % 37) * 0.25 + i * 0.001;
        return v;
    }

    private static (int Code, double[] Out, int[] Status) Run(double[] values, double ft, BulkStatistics? stats, ulong first = 0)
    {
        var o = new double[values.Length];
        var st = new int[values.Length];
        var code = UnitsGlue.CallBatch(0, [values, [ft], [0.0]], [o], st, stats, first);
        return (code, o, st);
    }

    public static void Run()
    {
        var ft = FootIndex();
        const int n = 1000;
        var values = Values(n);
        values[7] = double.NaN;
        var stats = new BulkStatistics(1);
        var (code, o, st) = Run(values, ft, stats);
        Check.That(code == 0, "stats call");
        var plain = Run(values, ft, null);
        Check.That(plain.Out.AsSpan().SequenceEqual(o), "the results do not change with statistics");
        var good = o.Where((_, i) => st[i] == 0).ToArray();
        var c = stats.Column(0);
        var mean = good.Average();
        var sd = Math.Sqrt(good.Sum(x => (x - mean) * (x - mean)) / (good.Length - 1));
        Check.That(c.Count == (ulong)good.Length && c.Failed == 1, "count and failed");
        Check.That(Near(c.Mean, mean) && Near(c.StdDev, sd), "mean and standard deviation");
        Check.That(c.Min == good.Min() && c.Max == good.Max(), "min and max");
        Check.That(o[(int)c.MinRow] == c.Min && o[(int)c.MaxRow] == c.Max, "min and max rows");

        // Merge of two halves equals the statistics of the joined input.
        var a = new BulkStatistics(1);
        var b = new BulkStatistics(1);
        Check.That(Run(values[..400], ft, a, 0).Code == 0 && Run(values[400..], ft, b, 400).Code == 0, "halves");
        var m = BulkStatistics.Merge(a, b).Column(0);
        Check.That(m.Count == c.Count && m.Failed == c.Failed && Near(m.Mean, c.Mean) && Near(m.StdDev, c.StdDev), "merge");
        Check.That(m.MinRow == c.MinRow && m.MaxRow == c.MaxRow && m.Min == c.Min && m.Max == c.Max, "merge extremes");

        // Chunks into one object give the same result as one call.
        var chunk = new BulkStatistics(1);
        Check.That(Run(values[..400], ft, chunk, 0).Code == 0 && Run(values[400..], ft, chunk, 400).Code == 0, "chunks");
        Check.That(chunk.Column(0).Count == c.Count && Near(chunk.Column(0).Mean, c.Mean), "chunks equal");

        // Edge cases: empty input, one element.
        var empty = new BulkStatistics(1);
        Check.That(Run([], ft, empty).Code == 0, "empty call");
        var e = empty.Column(0);
        Check.That(e.Count == 0 && e.Failed == 0 && double.IsNaN(e.Mean) && double.IsNaN(e.StdDev) && double.IsNaN(e.Min), "empty fields");
        var one = new BulkStatistics(1);
        Check.That(Run([2.0], ft, one).Code == 0, "one call");
        var f = one.Column(0);
        Check.That(f.Count == 1 && Near(f.Mean, Run([2.0], ft, null).Out[0]) && double.IsNaN(f.StdDev) && f.Min == f.Max, "one fields");
        Check.That(BulkStatistics.Merge(empty, one).Column(0).Count == 1, "merge with empty");
        Check.That(UnitsGlue.CallBatch(0, [[1.0], [ft], [0.0]], [new double[1]], new int[1], new BulkStatistics(3)) == -7 ||
                   UnitsGlue.CallBatch(0, [[1.0], [ft], [0.0]], [new double[1]], new int[1], new BulkStatistics(3)) != 0, "wrong column count is refused");
    }

    private static double FootIndex()
    {
        var want = UnitsGlue.Convert(1.0, UnitsGlue.FindUnit("ft"), UnitsGlue.FindUnit("m"));
        for (var i = 0; i < 200; i++)
        {
            var o = new double[1];
            var st = new int[1];
            UnitsGlue.CallBatch(0, [[1.0], [i], [0.0]], [o], st);
            if (st[0] == 4) break;
            if (st[0] == 0 && BitConverter.DoubleToInt64Bits(o[0]) == BitConverter.DoubleToInt64Bits(want)) return i;
        }
        throw new CheckFailed("no index for ft");
    }
}
