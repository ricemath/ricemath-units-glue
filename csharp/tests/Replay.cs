using System.Numerics;
using System.Text;

namespace RiceMath.UnitsGlue.Tests;

/// <summary>Replays the result rows of the repository (target/csharp/fixture_results.tsv).</summary>
internal static class Replay
{
    private const string Inputs = "uu,uu,un,un,u,uu,vuu,ruu,nnnnnnnn,u,t,t,t,vlt,llt,lllt,uu";
    private const string Outputs = "uuuuvcvrttupuvAac";

    private sealed class Decoder
    {
        private readonly double[] _data;
        private readonly bool _f32;
        private int _position;

        public Decoder(string hex, bool f32)
        {
            _f32 = f32;
            _data = hex == "-" ? [] : hex.Split(',').Select(w => BitConverter.UInt64BitsToDouble(Convert.ToUInt64(w, 16))).ToArray();
        }

        private double Next() => _data[_position++];

        private BigInteger Big()
        {
            BigInteger v = 0;
            for (int i = 0; i < 4; i++) v += new BigInteger((long)Next()) << (32 * i);
            return v >= (BigInteger.One << 127) ? v - (BigInteger.One << 128) : v;
        }

        private Rational Rat() { var n = Big(); return new Rational(n, Big()); }

        private Dimension Dim() => new((int)Next(), (int)Next(), (int)Next(), (int)Next(), (int)Next(), (int)Next(), (int)Next());

        private object Unit()
        {
            var d = Dim(); int pi = (int)Next(); var f = Rat(); var o = Rat(); double v = Next();
            return _f32 ? new UnitF32(d, pi, f, o, (float)v) : new Unit(d, pi, f, o, v);
        }

        private string Text(bool prefixed)
        {
            int count = prefixed ? (int)Next() : _data.Length - _position;
            var bytes = new byte[count];
            for (int i = 0; i < count; i++) bytes[i] = (byte)Next();
            return Encoding.UTF8.GetString(bytes);
        }

        private object Arg()
        {
            int role = (int)Next(); var u = Unit();
            string k = Text(true), f = Text(true), v = Text(true), n = Text(true), s = Text(true), e = Text(true);
            return _f32 ? new ArgumentF32(k, f, v, n, s, e, role, (UnitF32)u) : new Argument(k, f, v, n, s, e, role, (Unit)u);
        }

        public object Read(char codec)
        {
            switch (codec)
            {
                case 'n': return (int)Next();
                case 'v': if (_f32) return (float)Next(); return Next();
                case 'u': return Unit();
                case 'r': return Rat();
                case 'c': { var r = Rat(); int p = (int)Next(); return new Conversion(r, p, Rat()); }
                case 't': return Text(false);
                case 'l': return Text(true);
                case 'p': { int e = (int)Next(); var s = Text(true); return new Prefix(s, Text(false), e); }
                case 'a': return Arg();
                case 'A':
                    {
                        int count = (int)Next();
                        var rows = new List<object>();
                        for (int i = 0; i < count; i++) rows.Add(Arg());
                        return rows;
                    }
                default: throw new CheckFailed("Unknown codec " + codec);
            }
        }

        public void Finished() => Check.That(_position == _data.Length, "Unconsumed replay data");
    }

    private static object Invoke(int fn, bool f32, List<object> a)
    {
        if (!f32)
        {
            switch (fn)
            {
                case 0: return UnitsGlue.Product((Unit)a[0], (Unit)a[1]);
                case 1: return UnitsGlue.Quotient((Unit)a[0], (Unit)a[1]);
                case 2: return UnitsGlue.Power((Unit)a[0], (int)a[1]);
                case 3: return UnitsGlue.Root((Unit)a[0], (int)a[1]);
                case 4: return UnitsGlue.FactorValue((Unit)a[0]);
                case 5: return UnitsGlue.GetConversion((Unit)a[0], (Unit)a[1]);
                case 6: return UnitsGlue.Convert((double)a[0], (Unit)a[1], (Unit)a[2]);
                case 7: return UnitsGlue.ConvertExact((Rational)a[0], (Unit)a[1], (Unit)a[2]);
                case 9: return UnitsGlue.SymbolOf((Unit)a[0]);
                case 10: return UnitsGlue.FindUnit((string)a[0]);
                case 11: return UnitsGlue.FindPrefix((string)a[0]);
                case 12: return UnitsGlue.ParseUnit((string)a[0]);
                case 13: return UnitsGlue.ConvertText((double)a[0], (string)a[1], (string)a[2]);
                case 14: return UnitsGlue.Arguments((string)a[0], (string)a[1], (string)a[2]).Cast<object>().ToList();
                case 15: return UnitsGlue.FindArgument((string)a[0], (string)a[1], (string)a[2], (string)a[3]);
                case 16: return UnitsGlue.CheckArgument((Argument)a[0], (Unit)a[1]);
            }
        }
        else
        {
            switch (fn)
            {
                case 0: return UnitsGlue.Product((UnitF32)a[0], (UnitF32)a[1]);
                case 1: return UnitsGlue.Quotient((UnitF32)a[0], (UnitF32)a[1]);
                case 2: return UnitsGlue.Power((UnitF32)a[0], (int)a[1]);
                case 3: return UnitsGlue.Root((UnitF32)a[0], (int)a[1]);
                case 4: return UnitsGlue.FactorValue((UnitF32)a[0]);
                case 5: return UnitsGlue.GetConversion((UnitF32)a[0], (UnitF32)a[1]);
                case 6: return UnitsGlue.Convert((float)a[0], (UnitF32)a[1], (UnitF32)a[2]);
                case 7: return UnitsGlue.ConvertExact((Rational)a[0], (UnitF32)a[1], (UnitF32)a[2]);
                case 9: return UnitsGlue.SymbolOf((UnitF32)a[0]);
                case 10: return UnitsGlue.FindUnitF32((string)a[0]);
                case 11: return UnitsGlue.FindPrefixF32((string)a[0]);
                case 12: return UnitsGlue.ParseUnitF32((string)a[0]);
                case 13: return UnitsGlue.ConvertText((float)a[0], (string)a[1], (string)a[2]);
                case 14: return UnitsGlue.ArgumentsF32((string)a[0], (string)a[1], (string)a[2]).Cast<object>().ToList();
                case 15: return UnitsGlue.FindArgumentF32((string)a[0], (string)a[1], (string)a[2], (string)a[3]);
                case 16: return UnitsGlue.CheckArgument((ArgumentF32)a[0], (UnitF32)a[1]);
            }
        }
        throw new CheckFailed("No C# method for function " + fn);
    }

    private static bool Same(object expected, object actual) =>
        expected is List<object> e && actual is List<object> a ? e.SequenceEqual(a) : expected.Equals(actual);

    private static void Row(string[] c)
    {
        bool f32 = c[1] == "f32";
        int fn = int.Parse(c[2]);
        var input = new Decoder(c[4], f32);
        var args = Inputs.Split(',')[fn].Select(ch => input.Read(ch)).ToList();
        input.Finished();
        if (fn == 8)
        {
            var d = new Dimension((int)args[0], (int)args[1], (int)args[2], (int)args[3], (int)args[4], (int)args[5], (int)args[6]);
            args = [d, args[7]];
        }
        if (fn == 16)
        {
            var u = args[0];
            args[0] = f32 ? new ArgumentF32("", "", "", "", "", "", 0, (UnitF32)u) : new Argument("", "", "", "", "", "", 0, (Unit)u);
        }
        int code = int.Parse(c[6]);
        try
        {
            object actual = fn == 8
                ? (f32 ? UnitsGlue.FormatBaseF32((Dimension)args[0], (int)args[1]) : UnitsGlue.FormatBase((Dimension)args[0], (int)args[1]))
                : Invoke(fn, f32, args);
            Check.That(code == 0, "Expected C error " + code);
            var output = new Decoder(c[5], f32);
            var expected = output.Read(Outputs[fn]);
            output.Finished();
            Check.That(Same(expected, actual), $"function {fn}: {actual} != {expected}");
        }
        catch (UnitsGlueException error)
        {
            Check.That(code != 0 && (int)error.Kind == (code & 255), "Unexpected C error " + error.Message);
            Check.That(error.Detail.Field == (c[7] == "-" ? "" : c[7]), "C error field " + error.Message);
        }
    }

    public static void Run(string path)
    {
        var watch = System.Diagnostics.Stopwatch.StartNew();
        int count = 0, end = -1;
        var seen = new HashSet<string>();
        foreach (var line in File.ReadLines(path))
        {
            if (line.StartsWith("END ")) end = int.Parse(line[4..]);
            if (!line.StartsWith("R\t")) continue;
            var c = line.Split('\t');
            try { Row(c); }
            catch (CheckFailed e) { throw new CheckFailed($"{c[1]} function {c[2]} case {c[3]}: {e.Message}"); }
            seen.Add(c[1] + ":" + c[2]);
            count++;
        }
        Check.That(count > 0 && count == end, "Replay count and END differ");
        for (int i = 0; i <= 16; i++)
            Check.That((seen.Contains("f32:" + i) || seen.Contains("exact:" + i)) && (seen.Contains("f64:" + i) || seen.Contains("exact:" + i)), "Missing replay of function " + i);
        Check.That(watch.Elapsed < TimeSpan.FromMinutes(1), "Replay exceeded one minute");
        Console.WriteLine($"C# replay: {count} rows, exact results and equal float bits");
    }
}
