| Function | Arguments | What it does |
|---|---|---|
| `UNITSGLUE_PRODUCT` | a, b | Multiply two linear units. |
| `UNITSGLUE_QUOTIENT` | a, b | Divide two linear units. |
| `UNITSGLUE_POWER` | u, k | Raise a linear unit to an integer power. |
| `UNITSGLUE_ROOT` | u, n | Take an exact integer root of a linear unit. |
| `UNITSGLUE_FACTOR_VALUE` | u | Evaluate a linear unit factor. |
| `UNITSGLUE_CONVERSION` | from, to | Find the exact conversion map. |
| `UNITSGLUE_CONVERT` | value, from, to | Convert a finite value between units. |
| `UNITSGLUE_CONVERT_EXACT` | value, from, to | Convert an exact rational value. |
| `UNITSGLUE_FORMAT_BASE` | d, buf | Format a dimension in SI base units. |
| `UNITSGLUE_SYMBOL_OF` | u | Find the first matching table symbol. |
| `UNITSGLUE_FIND_UNIT` | symbol | Look up a case-sensitive unit symbol. |
| `UNITSGLUE_FIND_PREFIX` | symbol | Look up a case-sensitive SI prefix. |
| `UNITSGLUE_PARSE_UNIT` | text | Parse a unit expression. |
| `UNITSGLUE_CONVERT_TEXT` | value, from, to | Convert a value between unit expressions. |
| `UNITSGLUE_ARGUMENTS` | krate, fn, variant | List the stated arguments in table order. |
| `UNITSGLUE_FIND_ARGUMENT` | krate, fn, variant, name | Find one stated argument. |
| `UNITSGLUE_CHECK_ARGUMENT` | argument, unit | Check a caller unit against a stated argument. |
| `UNITSGLUE_BULK_FIND` | name | Find the id of a bulk function by its exact name. |
| `UNITSGLUE_BULK_SHAPE` | functionId | Read the packed column counts of a bulk function. |

Not offered:
- `CONVERT_TEXT_U`: the C header has no function rm_unitsglue_convert_text_u
