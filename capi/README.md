# C library

See [the C API guide](../docs/c-api.md) for installation, errors and the full API.

## Number types

**In plain words:** The plain form uses `double`. The `_f32` form uses `float`
for its values and float unit records. The `_ratio` form takes `rm_ratio`, a pair
of `int64_t` fields named `num` and `den`. Its denominator must not be zero.
The `_i64` form takes `int64_t`; an `int32_t` fits without loss.
C silently changes an `int64_t` to `double`, even above 2^53. Use `_i64` to get
an error when that change would lose a bit. A ratio is reduced first; a whole
value that double cannot hold exactly also gives an error. Other ratios round
once, then use the plain calculation. These conversion results are `double`,
as specified by the number-form list; they are not exact ratios.

For example, with `double d; float f;` and a null optional error detail:

```c
double d;
float f;
rm_unitsglue_convert_text(1000.0, (const uint8_t *)"m", 1,
                         (const uint8_t *)"km", 2, &d, NULL); /* d = 1 */
rm_unitsglue_convert_text_f32(1000.0f, (const uint8_t *)"m", 1,
                             (const uint8_t *)"km", 2, &f, NULL); /* f = 1 */
rm_ratio r = {1000, 1};
rm_unitsglue_convert_text_ratio(r, (const uint8_t *)"m", 1,
                               (const uint8_t *)"km", 2, &d, NULL); /* d = 1 */
rm_unitsglue_convert_text_i64(INT64_C(1000), (const uint8_t *)"m", 1,
                             (const uint8_t *)"km", 2, &d, NULL); /* d = 1 */
printf("%.0f %.0f\n", d, (double)f);
```

```text
1 1
```

`convert` and `convert_text` have ratio and integer forms. Functions with no
real input have no new ratio or integer form. `convert_exact` keeps its existing
128-bit fraction input and result. Table and bulk calls keep their existing
forms: their nested lists and records cannot use scalar ratios without extra
caller storage. All existing float forms keep their names and results.
A float overflow is an error; output is written only on success.

Unavailable: `rm_unitsglue_converter_f32` — C uses scalar conversions or the table API; it has no Rust Converter record.

Unavailable: `rm_unitsglue_convert_slice_f32` — C uses convert_table with caller buffers; it has no Rust Converter record.

