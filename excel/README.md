# Excel (Office.js)

The add-in exposes custom functions in the `UNITSGLUE` namespace over the WebAssembly wrapper.
See the [Excel guide](../docs/excel.md) for installation, the complete function list, errors and the checked example.

| Function                           | Result                                                                        |
| ---------------------------------- | ----------------------------------------------------------------------------- |
| `UNITSGLUE.BULK_FIND(name)`        | Bulk id for `convert`, `convert_u` or `factor_value`; -1 for an unknown name. |
| `UNITSGLUE.BULK_SHAPE(functionId)` | Input count plus 256 times output count; -1 for an unknown id.                |

For example, `=UNITSGLUE.BULK_FIND("convert")` returns 0 and
`=UNITSGLUE.BULK_SHAPE(0)` returns 259. Ids must be unsigned 32-bit integers;
invalid ids give `#NUM!`.

Bulk execution and table conversion return multi-result records (columns, row status and statistics),
which the cell API does not expose. The individual conversions remain cell functions.
Summary access and merging require caller-owned opaque blocks or module-owned handles;
a worksheet value cannot preserve that ownership and lifetime. See the function-by-function
[coverage reasons](../docs/language-coverage.md).

Tests live in `tests/`. `coverage.test.ts` checks all fourteen bulk/table/statistics coverage decisions
and replays scalar metadata against the Rust bulk table. The other tests replay native fixtures over
WebAssembly and check registration, metadata, errors and documentation.
