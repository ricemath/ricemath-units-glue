# Ada library

Native Ada 2022; instantiate each generic package with the same Algebra instance.
See [the Ada guide](../docs/ada.md) for setup, units, errors and examples.

The Bulk package offers:

- `Bulk_Find`: Finds the id of convert, convert_u or factor_value.
- `Bulk_Shape`: Gives the input and output column counts for a bulk function.
- `Call_Batch`: Converts many rows in one call, with one status per row.
- `Call_Batch_Stats`: Runs bulk rows and collects summaries, limits, histograms and groups.
- `Summary_Init`: Clears counts and values so a summary can be reused.
- `Summary_Count`: Counts the successful rows in a summary.
- `Summary_Failed`: Counts the failed rows excluded from the other statistics.
- `Summary_Mean`: Gives the mean of successful result values.
- `Summary_Std_Dev`: Gives the sample standard deviation of successful results.
- `Summary_Min`: Gives the smallest result and its absolute row number.
- `Summary_Max`: Gives the largest result and its absolute row number.
- `Summary_Merge`: Joins two independently accumulated summaries.
- `Stats_Merge`: Joins statistics for matching result columns.

The Whole_Task package offers `Convert_Table` for mixed unit texts, per-row errors and a table summary.
Statistics count failed rows separately and describe result values rather than input uncertainty.
