Review failed on rustfmt diffs in wasm/src/lib.rs and wasm/examples/measured_results.rs.
Fixed both by hand to match rustfmt (edition 2024); rustfmt --check is clean now.
Full gate not run (too long); only rustfmt check run on the two files.
