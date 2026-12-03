Plan: port src/unit.rs and src/table.rs to Perl (Unit.pm, Table.pm), test in perl/t/14-unit.t, edit UnitsGlue.pm and MANIFEST.
Why: part 4 of the pure-Perl port; 0 generated functions, so replay is 0 fixture rows (like 12-dimension.t).
pi powers are computed with Math::BigFloat from a pi literal; the test compares them with the bit tables in src/generated/units.rs.
- 2026-12-03T10:06:48Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-bd9032d4ac6d4bcfa433363d5bad792a.md, perl/MANIFEST, perl/lib/Math/RiceMath/UnitsGlue.pm, perl/lib/Math/RiceMath/UnitsGlue/Table.pm, perl/lib/Math/RiceMath/UnitsGlue/Unit.pm, perl/t/14-unit.t.
- 2026-12-03T10:07:48Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-bd9032d4ac6d4bcfa433363d5bad792a.md, perl/MANIFEST, perl/lib/Math/RiceMath/UnitsGlue.pm, perl/lib/Math/RiceMath/UnitsGlue/Table.pm, perl/lib/Math/RiceMath/UnitsGlue/Unit.pm, perl/t/14-unit.t.
