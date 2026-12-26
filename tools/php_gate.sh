#!/usr/bin/env bash
# Gate step "PHP": check the generated declarations, lint each file and run the PHP tests. Run from the repository root.
set -euo pipefail

command -v php >/dev/null 2>&1 || { echo "ERROR: required tool php is not installed"; exit 1; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "ERROR: PHP 8.2 or later is required, found $(php -r 'echo PHP_VERSION;')"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "ERROR: the PHP extension ffi is not loaded"; exit 1; }

python3 -I tools/gen_php.py --check
while IFS= read -r file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' | sort)

NATIVE="$PWD/target/release/libricemath_units_glue_capi.so"
[ -f "$NATIVE" ] || { echo "ERROR: the C library is absent: $NATIVE"; exit 1; }
[ -f target/java/fixture_results.tsv ] || { echo "ERROR: target/java/fixture_results.tsv is absent (Java step first)"; exit 1; }
export RICEMATH_UNITS_GLUE_LIB="$NATIVE"
run() { php -d ffi.enable=1 "$@"; }

mkdir -p target/php
run php/tests/coverage.php
run php/tests/binding.php
run php/tests/replay.php target/java/fixture_results.tsv
run php/tests/errors.php
run php/tests/loader.php
run php/examples/example.php > target/php/example.out
run php/tests/page.php php/examples/example.php target/php/example.out
