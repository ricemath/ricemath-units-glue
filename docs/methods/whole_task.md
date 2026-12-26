# Methods: whole_task

## convert_table

Converts a table of values, each with its own unit text, to one target unit.

Steps in the code: check the lengths of `from_units`, `out` and `errors`; parse `to_unit` one time with `parse_unit`; for each row parse the row text (the parsed unit is used again when the text equals the text of the row before), check that the value is finite, and call `convert`. A bad row gets NaN in `out`, its error in `errors`, and is counted. A good row gets `None` in `errors`.

**Derivation.** The function calls public functions of the crate in a loop and writes no formula of its own. Each result has the same bits as `convert_text` for that row. The dimension in the summary is the dimension of the target unit.

## convert_table_u

Same steps as `convert_table`, with `convert_u` for each row.

**Derivation.** Each result is the result of `convert_u`; the standard deviation is scaled by the absolute value of the rounded ratio and never gets the offset. A bad row gets a `Measured` with value NaN and standard deviation 0.
