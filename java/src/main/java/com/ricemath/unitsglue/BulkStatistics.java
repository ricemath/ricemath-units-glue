package com.ricemath.unitsglue;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** Running statistics of the result columns of a bulk call. The C library calculates every value.
 * One object continues over the chunks of a file when it is passed to each
 * {@link UnitsGlue#callBatchStats} call.
 */
public final class BulkStatistics {
    /** The size in bytes of one summary block of the C library. */
    static final int SUMMARY_BYTES = 80;

    /** The statistics of one result column. A failed row is counted in {@code failed} and left out of the other fields.
     * @param count the number of good rows
     * @param failed the number of failed rows
     * @param mean the mean of the good rows, or NaN when there is none
     * @param stdDev the sample standard deviation, or NaN when there are fewer than two good rows
     * @param minRow the row number in the whole file of the smallest result, or 0
     * @param min the smallest result, or NaN when there is none
     * @param maxRow the row number in the whole file of the largest result, or 0
     * @param max the largest result, or NaN when there is none
     */
    public record Column(long count, long failed, double mean, double stdDev, long minRow, double min, long maxRow, double max) { }

    private final long[][] state;

    /** Make empty statistics.
     * @param columns the number of result columns of the bulk function
     */
    public BulkStatistics(int columns) {
        if (columns < 0) throw new IllegalArgumentException("columns");
        state = new long[columns][SUMMARY_BYTES / 8];
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment block = arena.allocate(SUMMARY_BYTES, 8);
            for (long[] words : state) {
                Native.invoke("summary_init", ValueLayout.JAVA_INT, block);
                MemorySegment.copy(block, ValueLayout.JAVA_LONG, 0, words, 0, words.length);
            }
        }
    }

    /** The number of result columns.
     * @return the column count
     */
    public int columns() {
        return state.length;
    }

    /** The statistics of one result column.
     * @param index the result column, from 0
     * @return the named fields
     */
    public Column column(int index) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment block = load(arena, state[index]);
            MemorySegment d = arena.allocate(8, 8);
            MemorySegment row = arena.allocate(8, 8);
            long count = (long) Native.invoke("summary_count", ValueLayout.JAVA_LONG, block);
            long failed = (long) Native.invoke("summary_failed", ValueLayout.JAVA_LONG, block);
            double mean = (int) Native.invoke("summary_mean", ValueLayout.JAVA_INT, block, d) == 0
                    ? d.get(ValueLayout.JAVA_DOUBLE, 0) : Double.NaN;
            double sd = (int) Native.invoke("summary_std_dev", ValueLayout.JAVA_INT, block, d) == 0
                    ? d.get(ValueLayout.JAVA_DOUBLE, 0) : Double.NaN;
            long minRow = 0;
            double min = Double.NaN;
            if ((int) Native.invoke("summary_min", ValueLayout.JAVA_INT, block, row, d) == 0) {
                minRow = row.get(ValueLayout.JAVA_LONG, 0);
                min = d.get(ValueLayout.JAVA_DOUBLE, 0);
            }
            long maxRow = 0;
            double max = Double.NaN;
            if ((int) Native.invoke("summary_max", ValueLayout.JAVA_INT, block, row, d) == 0) {
                maxRow = row.get(ValueLayout.JAVA_LONG, 0);
                max = d.get(ValueLayout.JAVA_DOUBLE, 0);
            }
            return new Column(count, failed, mean, sd, minRow, min, maxRow, max);
        }
    }

    /** Merge two statistics into a new object. The library does the merge; the inputs do not change.
     * @param a the first statistics
     * @param b the second statistics, with the same column count
     * @return the statistics of the joined input
     */
    public static BulkStatistics merge(BulkStatistics a, BulkStatistics b) {
        if (a.columns() != b.columns()) throw new IllegalArgumentException("different column counts");
        BulkStatistics result = new BulkStatistics(a.columns());
        try (Arena arena = Arena.ofConfined()) {
            for (int i = 0; i < a.columns(); i++) {
                MemorySegment into = load(arena, a.state[i]);
                MemorySegment other = load(arena, b.state[i]);
                Native.invoke("summary_merge", ValueLayout.JAVA_INT, into, other);
                MemorySegment.copy(into, ValueLayout.JAVA_LONG, 0, result.state[i], 0, result.state[i].length);
            }
        }
        return result;
    }

    /** Copy a summary into native memory.
     * @param arena the owner of the memory
     * @param words the ten words of the summary
     * @return the block
     */
    static MemorySegment load(Arena arena, long[] words) {
        MemorySegment block = arena.allocate(SUMMARY_BYTES, 8);
        MemorySegment.copy(words, 0, block, ValueLayout.JAVA_LONG, 0, words.length);
        return block;
    }

    /** The ten words of one summary, for the call binding.
     * @param index the result column
     * @return the live array
     */
    long[] words(int index) {
        return state[index];
    }
}
