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

Focused verification runs `cargo test --offline --locked -j 2 --test mutants_2_format_unit`
and `cargo test --offline --locked -j 2 --lib format::tests::exponent_sign_at_zero`.
The three integration tests and the private-helper test all pass, with each test
binary reporting 0.00 seconds. No production source changes are required.

Verification with cargo-mutants 27.1.0 used
`CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-units-glue -f src/format.rs -f src/unit.rs --no-shuffle -j 2 -o target/mutants-format-unit`.
Two workers respect the project CPU limit. The initial run tested 74 mutants:
64 caught, 2 missed, 8 unviable, no timeouts. The final run tested the same 74:
66 caught, none missed, 8 unviable, no timeouts.
Revalidation with the inherited regression tests produced the same result:
74 mutants tested in six minutes, 66 caught, 8 unviable, none missed or timed out.

All new tests pass in standard and no_std modes and finish in under 0.01 seconds.
`XDG_CACHE_HOME="$PWD/target/gate-cache" nice -n 10 tools/gate.sh` exits 0 with
`GATE GREEN`; the cache override keeps Go staticcheck writes in the checkout.
