Trace the failing C and Go public-example coverage check.
Repair the example or coverage mapping at its source, preserving generated-file rules.
Run focused Rust tests and the affected example checks; leave the full gate to the factory.
Found four stale C map gaps for ratio/i64 forms; Go map is complete. Adding checked C example calls and updating their map entries.
Reproduced the exact failure before edits. Added four executable number-form calls and replaced stale map gaps. mw-test default selection passed an unsupported --collect-only to Cargo; retrying its --full mode for the named test file.
Focused SVERIF via mw-test --full: 51 passed, 0 failed, 0 ignored (11.64 seconds). C99 static and shared examples compile with warnings as errors and match the documented output.
Complete: C number-form tests passed (6/6); all SVERIF tests passed (51/51); static/shared C99 example checks passed with unchanged documented output. Full gate deferred to factory as instructed. Only the C example, its four report mappings, and this required note were edited in this attempt.
