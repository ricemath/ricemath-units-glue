I will inspect the existing Ada conversion, formatting, and lookup implementation and its tests.
The requested correction is to reduce the reported 725 lines to the 400-line budget.
I will reuse existing Ada helpers and preserve the public API, fixture coverage, and error order.
I will run the focused Ada checks and the project gate after the reduction.
Baseline AUnit run passes all 12 tests; the reduction will retain every fixture and property assertion.
The library builds with warnings as errors after replacing repeated SI exponent arrays with named dimensions and reducing wrapped declarations.
The replay now uses one generic procedure instead of a package with a one-method dispatcher; all 12 tests pass after reduction.
The first full gate stopped at staticcheck because its default cache is read-only; rerunning with a writable cache under target/.
The eight task files total 381 lines; every original assertion call remains, and the final Ada build and 12 AUnit tests pass.
With a writable cache, Go lint and race tests pass; the gate next fails at the unchanged standalone Go tar-copy step. I am checking that environment failure.
Finished: 381 lines in the eight task Ada files, all 12 AUnit tests pass; full gate is blocked by invalid archive input at the unchanged Go standalone-copy step.
