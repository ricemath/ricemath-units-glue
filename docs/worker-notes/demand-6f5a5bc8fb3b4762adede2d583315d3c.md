I will reproduce the retained Python export failure and inspect the existing lint refactor.
I will preserve the public signatures and arithmetic order while correcting the smallest affected surface.
I will run the affected gate steps and Python binding tests; the full gate is excluded by the session budget rule.
The first reproduction needed the absent native library; building the C library and Rust replay outputs now. The export check omits **options from the stub while runtime introspection retains the original named keywords.
