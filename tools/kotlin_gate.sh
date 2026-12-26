#!/usr/bin/env bash
# Gate step "Kotlin": compile the Kotlin package and run its tests. Run from the repository root.
set -euo pipefail

command -v kotlinc >/dev/null 2>&1 || { echo "ERROR: required tool kotlinc is not installed"; exit 1; }
for tool in javac java; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required tool $tool is not installed"; exit 1; }
done

KOTLINC_REAL=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "ERROR: kotlin-stdlib.jar is absent: $STDLIB"; exit 1; }

mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -Xlint:all -Werror -d target/kotlin/java java/src/main/java/com/ricemath/unitsglue/*.java
kotlinc -Werror -jvm-target 22 -cp "target/kotlin/java:$STDLIB" -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/unitsglue/kotlin/*.kt kotlin/src/test/kotlin/*.kt kotlin/examples/Example.kt

NATIVE="$PWD/target/release/libricemath_units_glue_capi.so"
CP="target/kotlin/classes:target/kotlin/java:$STDLIB"
run() { java --enable-native-access=ALL-UNNAMED -Dricemath.units-glue.lib="$NATIVE" -cp "$CP" "$@"; }

[ -f target/java/fixture_results.tsv ] || { echo "ERROR: target/java/fixture_results.tsv is absent (Java step first)"; exit 1; }
run TestMainKt coverage
run TestMainKt replay target/java/fixture_results.tsv
run TestMainKt errors
run ExampleKt > target/kotlin/example.out
run TestMainKt page kotlin/examples/Example.kt target/kotlin/example.out
