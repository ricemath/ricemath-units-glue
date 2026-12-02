Port the Go float helpers and checked Dimension operations from the Rust definitions.
Write Go tests first, including the matching fixture replay and error boundaries.
Keep implementation changes to the three assigned Go files; this required note records progress.
Run the focused race tests and the declared project gate; leave git writes to the launcher.
Read Rust definitions and gate; CodeGraph index is empty. Next: write failing tests and port checked arithmetic.
Wrote Dimension and helper tests first; focused base run pending. No direct dimension/float fixture rows exist, so replay float fixture inputs through helpers.
Base test failed on missing NewDimension as expected. Implemented checked Dimension operations and IEEE helpers; copied pi bits mechanically from oracle output.
