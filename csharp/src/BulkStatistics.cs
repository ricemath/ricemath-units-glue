namespace RiceMath.UnitsGlue;

/// <summary>The statistics of one result column of a bulk call. A failed row is counted in
/// <see cref="Failed"/> and left out of the other fields. The library calculates every field.</summary>
/// <param name="Count">The number of good rows.</param>
/// <param name="Failed">The number of failed rows.</param>
/// <param name="Mean">The mean of the good rows, or NaN when there is none.</param>
/// <param name="StdDev">The sample standard deviation, or NaN when there are fewer than two good rows.</param>
/// <param name="MinRow">The row number (in the whole file) of the smallest result; 0 when there is none.</param>
/// <param name="Min">The smallest result, or NaN when there is none.</param>
/// <param name="MaxRow">The row number (in the whole file) of the largest result; 0 when there is none.</param>
/// <param name="Max">The largest result, or NaN when there is none.</param>
public readonly record struct ColumnStatistics(ulong Count, ulong Failed, double Mean, double StdDev,
    ulong MinRow, double Min, ulong MaxRow, double Max);

/// <summary>Running statistics of the result columns of a bulk call. Pass one object to
/// <c>UnitsGlue.CallBatch</c>; the same object continues over the chunks of a file.</summary>
public sealed unsafe class BulkStatistics
{
    internal readonly ulong[][] State;

    /// <summary>Make empty statistics for a number of result columns.</summary>
    /// <param name="columns">The number of result columns of the bulk function.</param>
    public BulkStatistics(int columns)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(columns);
        State = new ulong[columns][];
        for (var i = 0; i < columns; i++)
        {
            State[i] = new ulong[10];
            fixed (ulong* p = State[i]) Native.SummaryInit(p);
        }
    }

    /// <summary>The number of result columns.</summary>
    public int Columns => State.Length;

    /// <summary>The statistics of one result column.</summary>
    public ColumnStatistics Column(int index)
    {
        fixed (ulong* p = State[index])
        {
            double mean = double.NaN, sd = double.NaN, min = double.NaN, max = double.NaN;
            ulong minRow = 0, maxRow = 0;
            if (Native.SummaryMean(p, &mean) != 0) mean = double.NaN;
            if (Native.SummaryStdDev(p, &sd) != 0) sd = double.NaN;
            if (Native.SummaryMin(p, &minRow, &min) != 0) { min = double.NaN; minRow = 0; }
            if (Native.SummaryMax(p, &maxRow, &max) != 0) { max = double.NaN; maxRow = 0; }
            return new ColumnStatistics(Native.SummaryCount(p), Native.SummaryFailed(p), mean, sd, minRow, min, maxRow, max);
        }
    }

    /// <summary>Merge two statistics (for example the parts of two threads) into a new object. The
    /// merge is done by the library; the inputs do not change.</summary>
    public static BulkStatistics Merge(BulkStatistics a, BulkStatistics b)
    {
        ArgumentNullException.ThrowIfNull(a);
        ArgumentNullException.ThrowIfNull(b);
        if (a.Columns != b.Columns) throw new ArgumentException("the statistics have different column counts");
        var r = new BulkStatistics(a.Columns);
        for (var i = 0; i < a.Columns; i++)
        {
            a.State[i].CopyTo(r.State[i], 0);
            fixed (ulong* into = r.State[i])
            fixed (ulong* other = b.State[i])
                Native.SummaryMerge(into, other);
        }
        return r;
    }
}
