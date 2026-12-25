#!/usr/bin/env bash
# Gate step "Swift": check the tool, run the XCTest tests and the example, compare the page. Run from the repository root.
set -euo pipefail

command -v swift >/dev/null 2>&1 || { echo "ERROR: required tool swift is not installed"; exit 1; }

NATIVE_DIR="$PWD/target/release"
[ -f "$NATIVE_DIR/libricemath_units_glue_capi.so" ] || { echo "ERROR: the C library is not built in target/release"; exit 1; }
[ -f target/java/fixture_results.tsv ] || { echo "ERROR: target/java/fixture_results.tsv is absent (Java step first)"; exit 1; }
FLAGS=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$NATIVE_DIR" -Xlinker -rpath -Xlinker "$NATIVE_DIR")

mkdir -p target/swift
swift test "${FLAGS[@]}" 2>&1 | tee target/swift/test.out
# A skipped test or a run with no test is a failure.
if grep -Eqi 'skipped|XCTSkip' target/swift/test.out; then echo "ERROR: a Swift test was skipped"; exit 1; fi
EXECUTED=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\},.*/\1/p' target/swift/test.out | tail -n 1)
if [ -z "$EXECUTED" ] || [ "$EXECUTED" -eq 0 ]; then echo "ERROR: no Swift test was executed"; exit 1; fi
if grep -Eq 'with [1-9][0-9]* failures?' target/swift/test.out; then echo "ERROR: a Swift test failed"; exit 1; fi

swift run "${FLAGS[@]}" RiceMathUnitsGlueExample > target/swift/example.out
python3 -I tools/check_swift_page.py swift/README.md swift/Sources/RiceMathUnitsGlueExample/main.swift target/swift/example.out
