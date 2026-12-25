#!/usr/bin/env bash
# Gate step "PHP": check the tool, the generated declarations, the syntax, and run the PHP tests. Run from the repository root.
set -euo pipefail

command -v php >/dev/null 2>&1 || { echo "ERROR: required tool php is not installed"; exit 1; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "ERROR: PHP 8.2 or later is required"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "ERROR: the PHP extension ffi is not loaded"; exit 1; }

python3 -I tools/gen_php.py --check
for file in php/src/*.php php/tests/*.php php/examples/*.php; do
  php -l "$file" >/dev/null
done

NATIVE="$PWD/target/release/libricemath_units_glue_capi.so"
RESULTS="$PWD/target/java/fixture_results.tsv"
[ -f "$RESULTS" ] || { echo "ERROR: target/java/fixture_results.tsv is absent (Java step first)"; exit 1; }
run() { RICEMATH_UNITS_GLUE_LIB="$NATIVE" php -d ffi.enable=1 "$@"; }

run php/tests/coverage.php "$RESULTS"
run php/tests/replay.php "$RESULTS"
run php/tests/errors.php
run php/tests/loader.php

# The example runs from a copy that has a vendor/autoload.php with the autoloader of the package.
mkdir -p target/php/run/vendor
cp php/examples/example.php target/php/run/example.php
cat > target/php/run/vendor/autoload.php <<AUTOLOAD
<?php
spl_autoload_register(static function (string \$class): void {
    \$prefix = 'RiceMath\\\\UnitsGlue\\\\';
    if (str_starts_with(\$class, \$prefix)) {
        require '$PWD/php/src/' . substr(\$class, strlen(\$prefix)) . '.php';
    }
});
AUTOLOAD
run target/php/run/example.php > target/php/example.out
run php/tests/page.php php/examples/example.php target/php/example.out
