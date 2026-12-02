I will read the plan and existing guide pages to preserve their structure and scope.
I will add up to six remaining task guides and an index that maps common questions to pages.
I will mirror every new Rust example in tests/doc_examples.rs and check repository links.
I will run the focused documentation tests and the declared project gate before finishing.
Read the six README groups and four existing guides; only formatting and signature checking remain. Existing example coverage skips edition-tagged README blocks, so I will cover those too.
The new tests failed as expected on missing pages/index and uncovered README examples. Added both remaining guides, all six index entries, question synonyms, and mirrored examples; next run checks compilation and formatting.
Compilation caught an incorrect dimensionless constant in the new example; corrected the guide and test to Dimension::DIMENSIONLESS. The tests also exercise empty buffers, missing symbols/arguments and mismatched dimensions.
All 15 focused tests pass in 0.01 seconds: six task guides, repository links, index coverage and every Rust block. Rustfmt removes an optional trailing call comma in one README example; the coverage check now normalizes that formatting. The full gate is running.
The gate caught two std_instead_of_core lint errors in test iteration; changed both to core::iter. Rerunning the declared gate with all source and fixture files untouched.
