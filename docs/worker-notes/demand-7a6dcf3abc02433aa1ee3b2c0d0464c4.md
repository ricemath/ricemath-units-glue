Trace the failing C and Go public-example coverage check.
Repair the example or coverage mapping at its source, preserving generated-file rules.
Run focused Rust tests and the affected example checks; leave the full gate to the factory.
Found four stale C map gaps for ratio/i64 forms; Go map is complete. Adding checked C example calls and updating their map entries.
Reproduced the exact failure before edits. Added four executable number-form calls and replaced stale map gaps. mw-test default selection passed an unsupported --collect-only to Cargo; retrying its --full mode for the named test file.
