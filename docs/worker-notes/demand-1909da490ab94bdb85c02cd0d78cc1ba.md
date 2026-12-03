I will clear the listed Python lint findings without changing generator output or the public API.
I will remove only the matching Ruff baseline pairs and update hashes for changed generator sources.
I will run focused Rust and lint checks, verify fixture integrity, and run tools/gate.sh.
The initial Ruff run reports exactly ten findings; I added a Rust regression test that runs the three tools without baseline exemptions.
