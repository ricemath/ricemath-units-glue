namespace RiceMath.UnitsGlue.Tests;

/// <summary>Replays the measured rows of the repository (RICEMATH_UNITS_GLUE_MEASURED names measured_results.tsv).</summary>
internal static class MeasuredReplay
{
    private static double Number(string hex) => BitConverter.UInt64BitsToDouble(Convert.ToUInt64(hex, 16));

    private static long Bits(double value) => BitConverter.DoubleToInt64Bits(value);

    private static bool NamesStdDev(Measured value, string from, string to)
    {
        var e = Assert.Throws(() => UnitsGlue.ConvertText(value, from, to));
        return e.Kind == ErrorKind.InvalidInput && e.Detail.Field == "std_dev" && e.Message.Contains("std_dev");
    }

    public static void Run()
    {
        var name = Environment.GetEnvironmentVariable("RICEMATH_UNITS_GLUE_MEASURED");
        Check.That(!string.IsNullOrEmpty(name), "RICEMATH_UNITS_GLUE_MEASURED must name measured_results.tsv");
        var lines = File.ReadAllLines(name!);
        Check.That(lines[^1] == $"END {lines.Length - 1}" && lines.Length > 1000, "END line");
        foreach (var line in lines[..^1])
        {
            var f = line.Split('\t');
            var input = new Measured(Number(f[3]), Number(f[4]));
            if (f[5] == "ok")
            {
                var got = UnitsGlue.ConvertText(input, f[1], f[2]);
                Check.That(Bits(got.Value) == Bits(Number(f[6])) && Bits(got.StdDev) == Bits(Number(f[7])), line);
            }
            else
            {
                Check.That(NamesStdDev(input, f[1], f[2]), line);
            }
        }
    }

    public static void Edges()
    {
        var plain = UnitsGlue.ConvertText(2.5, "km", "m");
        var exact = UnitsGlue.ConvertText(new Measured(2.5, 0.0), "km", "m");
        Check.That(exact.StdDev == 0.0 && Bits(exact.Value) == Bits(plain), "std_dev 0 is exact");
        var t = UnitsGlue.ConvertText(new Measured(32.0, 1.8), "degF", "degC");
        Check.That(t.Value == 0.0 && Math.Abs(t.StdDev - 1.0) < 1e-12, "temperature difference has no offset");
        foreach (var bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            Check.That(NamesStdDev(new Measured(1.0, bad), "m", "km"), $"bad std_dev {bad}");
        }
    }
}
