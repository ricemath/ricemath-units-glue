Read the repository plan and provenance rules, then check the C header and Java toolchain.
Implement the Java FFM binding, replay and coverage tests, and user documentation within the authorized paths.
Run focused Java checks and the project gate; record any concrete blocker without changing the task plan.
The first Java test fails as expected because UnitsGlue does not exist; the installed javac supports release 22. The C ABI has no callback or slice exports.
