Resolve the language coverage merge conflict while preserving both sides.
Read the repository rules and inspect the existing Excel implementation.
Reproduce and fix the retained LibreOffice validation failures within scope.
Run focused language checks and tests; leave the full gate to the factory.
Coverage conflict resolved: retained Excel reasons and incoming numeric-form exceptions, sorted by language.
Reproduced stale LibreOffice generation and missing bulk metadata coverage; added native-table regression before implementing bridge calls.
Native-table regression failed on missing bulkFind as expected. Added C-backed bulk lookups, finite integer validation, and regenerated LibreOffice interface, configuration, table and README.
LibreOffice generation and original seven tests now pass. New regression exposed omitted-argument metadata naming; aligning its expected field before rerun.
Focused Rust and Excel suites running. Language checker passes; Excel gap list has exactly fourteen removals and no additions. Incoming numeric-form coverage rows all preserved.
All 28 Excel tests pass, including 2186 native replay rows. Focused Rust suites (LibreOffice, bulk docs/parity, language parity) pass through mw-test --full; metadata generation, lint, formatting and add-in build pass.
Completed conflict resolution and LibreOffice compatibility fix. Focused tests, Clippy, language coverage, generation, lint, formatting and Excel build pass; full gate intentionally reserved for factory.
