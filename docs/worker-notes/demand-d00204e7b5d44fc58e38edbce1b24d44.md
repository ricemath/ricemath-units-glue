Plan: port src/rational.rs to Perl (Rational.pm with Math::BigInt), test in perl/t/13-rational.t, export in UnitsGlue.pm, add both to MANIFEST.
The three fixture files hold no rational function rows (0 functions), so the test checks that count and replays the Rust unit-test edge inputs.
Wrote all four files. The permission system refused `prove` and `perl` runs, so the test and tools/gate.sh were NOT run here.
Next: the owner or the launcher runs tools/gate.sh; perltidy/perlcritic output is unchecked.
