Mutants not caught before this row: 2; killed by this row: 2; listed as equivalent: 0.

| Location | Mutation | Regression and reason |
|---|---|---|
| `src/format.rs`, `exponent_text`, sign comparison | `<` to `<=` | `format::tests::exponent_sign_at_zero` requires the decimal bytes `0` for zero, whereas the mutation produces `-0`. |
| `src/unit.rs`, `scaled_value`, result check | `&&` to `\|\|` | `pi_scaling_into_subnormal_range_is_refused` and `pi_scaling_into_infinity_is_refused` in `tests/mutants_2_format_unit.rs` require `NoValue` for subnormal and infinite f32 scales, whereas the mutation accepts both. |

No equivalent mutants are listed. The zero-exponent comparison is unreachable through
`format_base`, which omits zero exponents; the private helper is tested directly because
its signed-decimal contract includes zero.

The scale tests use exact powers of two and the bounds `1 < pi < 4` and `pi^2 > 4`.
They also check that these scales remain normal in f64 and that an unscaled `2^-126`
is accepted in f32 with the exact minimum-normal bits.
