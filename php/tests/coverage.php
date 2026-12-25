<?php

declare(strict_types=1);

// Each C function of the header needs a PHP call in this file or a reason in docs/language-coverage.md.
require __DIR__ . '/common.php';

use RiceMath\UnitsGlue\Rational;
use RiceMath\UnitsGlue\UnitsGlue;
use RiceMath\UnitsGlue\UnitsGlueException;

/** The same text and the same number to 6 digits. */
function near(float $a, float $b): bool
{
    return abs($a - $b) <= 1e-6 * max(1.0, abs($b));
}

// One call of each function, with a result that is true by the definition of the units.
$m = UnitsGlue::findUnit('m');
$ft = UnitsGlue::findUnit('ft');
$s = UnitsGlue::findUnit('s');
$mF = UnitsGlue::findUnitF32('m');
$ftF = UnitsGlue::findUnitF32('ft');
$sF = UnitsGlue::findUnitF32('s');
$speed = UnitsGlue::quotient($m, $s);
check($speed->exponents === [0, 1, -1, 0, 0, 0, 0], 'quotient');
check(UnitsGlue::quotientF32($mF, $sF)->exponents === [0, 1, -1, 0, 0, 0, 0], 'quotientF32');
check(UnitsGlue::product($speed, $s)->exponents === $m->exponents, 'product');
check(UnitsGlue::productF32($mF, $sF)->exponents === [0, 1, 1, 0, 0, 0, 0], 'productF32');
check(UnitsGlue::power($m, 2)->exponents[1] === 2, 'power');
check(UnitsGlue::powerF32($mF, 3)->exponents[1] === 3, 'powerF32');
check(UnitsGlue::root(UnitsGlue::power($m, 2), 2)->exponents === $m->exponents, 'root');
check(UnitsGlue::rootF32(UnitsGlue::powerF32($mF, 2), 2)->exponents === $mF->exponents, 'rootF32');
check(near(UnitsGlue::factorValue($ft) / UnitsGlue::factorValue($m), 0.3048), 'factorValue');
check(near(UnitsGlue::factorValueF32($ftF), UnitsGlue::factorValue($ft)), 'factorValueF32');
check(UnitsGlue::conversion($ft, $m)->pi === 0, 'conversion');
check(UnitsGlue::conversionF32($ftF, $mF)->pi === 0, 'conversionF32');
check(near(UnitsGlue::convert(3.0, $ft, $m), 3.0 * 0.3048), 'convert');
check(near(UnitsGlue::convertF32(3.0, $ftF, $mF), 3.0 * 0.3048), 'convertF32');
$exact = UnitsGlue::convertExact(Rational::of(1), $ft, $m);
check($exact->toString() === '381/1250', 'convertExact ' . $exact->toString());
check(UnitsGlue::convertExactF32(Rational::of(1), $ftF, $mF)->toString() === '381/1250', 'convertExactF32');
check(UnitsGlue::formatBase([1, -1, -2, 0, 0, 0, 0]) === 'kg*m^-1*s^-2', 'formatBase');
check(UnitsGlue::formatBaseF32([0, 0, 0, 0, 0, 0, 0]) === '1', 'formatBaseF32');
check(UnitsGlue::symbolOf($m) === 'm', 'symbolOf');
check(UnitsGlue::symbolOfF32($mF) === 'm', 'symbolOfF32');
check(UnitsGlue::findPrefix('k')->exponent === 3, 'findPrefix');
check(UnitsGlue::findPrefixF32('m')->exponent === -3, 'findPrefixF32');
check(UnitsGlue::parseUnit('m/s')->exponents === $speed->exponents, 'parseUnit');
check(UnitsGlue::parseUnitF32('m/s')->exponents === $speed->exponents, 'parseUnitF32');
check(near(UnitsGlue::convertText(1000.0, 'm', 'km'), 1.0), 'convertText');
check(near(UnitsGlue::convertTextF32(1000.0, 'm', 'km'), 1.0), 'convertTextF32');
check(UnitsGlue::errorKind(6)->name === 'DIMENSION_MISMATCH', 'errorKind');
check(UnitsGlue::errorKindName(6) === 'dimension_mismatch', 'errorKindName');
check(UnitsGlue::version() !== '', 'version');
// The functions that need a function of another library: take the first one that the replay data lists.
[$krate, $function, $variant] = signature_row();
$rows = UnitsGlue::arguments($krate, $function, $variant);
check(count($rows) > 0, 'arguments');
check(count(UnitsGlue::argumentsF32($krate, $function, $variant)) === count($rows), 'argumentsF32');
$one = UnitsGlue::findArgument($krate, $function, $variant, $rows[0]->name);
check($one->name === $rows[0]->name, 'findArgument');
check(UnitsGlue::findArgumentF32($krate, $function, $variant, $rows[0]->name)->name === $one->name, 'findArgumentF32');
// An affine unit is not allowed as an input here: use the first row that takes its own unit.
$checked = 0;
foreach ($rows as $row) {
    try {
        UnitsGlue::checkArgument($row, $row->unit);
        $rowF = UnitsGlue::findArgumentF32($krate, $function, $variant, $row->name);
        UnitsGlue::checkArgumentF32($rowF, $rowF->unit);
        $checked++;
    } catch (UnitsGlueException) {
        continue;
    }
}
check($checked > 0, 'checkArgument and checkArgumentF32 found no row that works');

// Each C function of the header: a call in this file, or a line of the table with a reason.
$table = file_exists(repo_root() . '/docs/language-coverage.md')
    ? file(repo_root() . '/docs/language-coverage.md', FILE_IGNORE_NEW_LINES) : [];
$source = (string) file_get_contents(__FILE__);
$names = header_functions();
$calls = 0;
foreach ($names as $name) {
    $method = php_name($name);
    // The pattern is built from the name, so this line is not a call of its own.
    $called = preg_match('/UnitsGlue::' . preg_quote($method, '/') . '\(/', $source) === 1;
    $reason = false;
    foreach ($table as $line) {
        $cells = array_map(static fn (string $c): string => trim($c, " \t`"), explode('|', $line));
        if (count($cells) >= 4 && $cells[1] === 'PHP' && $cells[2] === 'rm_unitsglue_' . $name && $cells[3] !== '') {
            $reason = true;
        }
    }
    check($called || $reason, 'No PHP call and no reason for rm_unitsglue_' . $name);
    $calls += $called ? 1 : 0;
}
echo 'PHP coverage: ', count($names), ' functions, ', $calls, " with a PHP call\n";
