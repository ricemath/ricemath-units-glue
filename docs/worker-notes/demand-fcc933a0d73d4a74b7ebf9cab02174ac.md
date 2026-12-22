Read the repository plan and provenance rules, then check the C header and Java toolchain.
Implement the Java FFM binding, replay and coverage tests, and user documentation within the authorized paths.
Run focused Java checks and the project gate; record any concrete blocker without changing the task plan.
The first Java test fails as expected because UnitsGlue does not exist; the installed javac supports release 22. The C ABI has no callback or slice exports.
- 2026-12-22T17:27:11Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-fcc933a0d73d4a74b7ebf9cab02174ac.md, java/src/main/java/com/ricemath/unitsglue/Native.java, java/src/main/java/com/ricemath/unitsglue/NativeExport.java, java/src/main/java/com/ricemath/unitsglue/UnitsGlueException.java, java/src/test/java/com/ricemath/unitsglue/BindingTest.java.
Implemented confined-call FFM plumbing, all 39 C exports, typed f64/f32 records, copied error detail and loader precedence. The initial implementation is compiling; next is complete replay and coverage validation.
Strict compilation exposed the required FFM restricted-call annotation and serializable error detail; both are fixed. The first native zero-point test passes. Added a full bitwise replay decoder matching the established binding reference format.
