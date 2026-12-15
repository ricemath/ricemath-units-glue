I will port conversion, formatting, and lookup into the existing Ada library.
I will read the Rust definitions and current Ada interfaces before adding tests.
I will keep changes in ada/ apart from this required progress record.
I will replay the applicable fixtures and run tools/gate.sh.
The algebra dependency exists; unit/prefix tables and all three public packages are absent. Added AUnit registration first to demonstrate the missing-package failure.
