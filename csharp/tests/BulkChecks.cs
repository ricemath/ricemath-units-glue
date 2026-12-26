using RiceMath.UnitsGlue;

namespace RiceMath.UnitsGlue.Tests;

/// <summary>The bulk column call: one C call, bits of the plain call, a bad row, a constant, edge lengths.</summary>
internal static class BulkChecks
{
    private static double IndexOf(string symbol)
    {
        // The metre is row 0 of the unit table; find the row whose conversion to metres equals the plain call.
        var want = UnitsGlue.Convert(1.0, UnitsGlue.FindUnit(symbol), UnitsGlue.FindUnit("m"));
        for (var i = 0; i < 200; i++)
        {
            var o = new double[1];
            var st = new int[1];
            UnitsGlue.CallBatch(0, [[1.0], [i], [0.0]], [o], st);
            if (st[0] == 4) break;
            if (st[0] == 0 && BitConverter.DoubleToInt64Bits(o[0]) == BitConverter.DoubleToInt64Bits(want)) return i;
        }
        throw new CheckFailed("no index for " + symbol);
    }

    public static void Run()
    {
        var ft = IndexOf("ft");
        var id = (uint)UnitsGlue.BulkFind("convert");
        Check.That(id == 0 && UnitsGlue.BulkFind("none") == -1 && UnitsGlue.BulkShape(id) == 3 + 256, "bulk table");
        const int n = 1000;
        var values = new double[n];
        for (var i = 0; i < n; i++) values[i] = i * 0.25;
        values[7] = double.NaN;
        var output = new double[n];
        var status = new int[n];
        Check.That(UnitsGlue.CallBatch(id, [values, [ft], [0.0]], [output], status) == 0, "bulk call");
        var foot = UnitsGlue.FindUnit("ft");
        var metre = UnitsGlue.FindUnit("m");
        for (var i = 0; i < n; i++)
        {
            if (i == 7) { Check.That(status[i] == 1 && double.IsNaN(output[i]), "bad row"); continue; }
            var want = UnitsGlue.Convert(values[i], foot, metre);
            Check.That(status[i] == 0 && BitConverter.DoubleToInt64Bits(output[i]) == BitConverter.DoubleToInt64Bits(want), "row " + i);
        }
        var fts = Enumerable.Repeat(ft, n).ToArray();
        var ms = new double[n];
        var again = new double[n];
        Check.That(UnitsGlue.CallBatch(id, [values, fts, ms], [again], new int[n]) == 0, "repeat call");
        for (var i = 0; i < n; i++) Check.That(i == 7 || output[i] == again[i], "constant row " + i);
        Check.That(UnitsGlue.CallBatch(id, [[], [ft], [0.0]], [[]], []) == 0, "empty column");
        Check.That(UnitsGlue.CallBatch(id, [[1, 2, 3], [ft], [0.0]], [new double[2]], new int[2]) == -4, "length");
        Check.That(UnitsGlue.CallBatch(99, [], [], []) == -1, "unknown function");
    }
}
