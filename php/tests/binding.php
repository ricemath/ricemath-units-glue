<?php

declare(strict_types=1);

// Direct calls of each function that PHP offers, with results that the unit definitions give.
require __DIR__ . '/bootstrap.php';

use RiceMath\UnitsGlue\ErrorKind;
use RiceMath\UnitsGlue\Rational;
use RiceMath\UnitsGlue\UnitsGlue;

$metre = UnitsGlue::parseUnit('m');
$second = UnitsGlue::parseUnit('s');
$foot = UnitsGlue::findUnit('ft');
check(UnitsGlue::version() !== '', 'version');
check(UnitsGlue::errorKind(6 + 256) === ErrorKind::DIMENSION_MISMATCH, 'errorKind');
check(UnitsGlue::errorKindName(6) === 'dimension_mismatch', 'errorKindName');

$speed = UnitsGlue::quotient($metre, $second);
check($speed == UnitsGlue::parseUnit('m/s'), 'quotient');
$area = UnitsGlue::product($metre, $metre);
check($area == UnitsGlue::power($metre, 2), 'product and power');
check(UnitsGlue::root($area, 2) == $metre, 'root');
check(UnitsGlue::symbolOf($metre) === 'm', 'symbolOf');
check(UnitsGlue::factorValue($foot) === 0.3048, 'factorValue');
check(abs(UnitsGlue::convert(3.0, $foot, $metre) - 0.9144) < 1e-12, 'convert');
check(UnitsGlue::convertSlice([1.0, 2.0], $foot, $metre) === [UnitsGlue::convert(1.0, $foot, $metre), UnitsGlue::convert(2.0, $foot, $metre)], 'convertSlice');
check(UnitsGlue::convertText(32.0, 'degF', 'degC') === 0.0, 'convertText');
check((string) UnitsGlue::convertExact(Rational::of(1), $foot, $metre) === '381/1250', 'convertExact');
check((string) UnitsGlue::conversion($foot, $metre)->ratio === '381/1250', 'conversion');
check(UnitsGlue::findPrefix('k')->exponent === 3, 'findPrefix');
check(UnitsGlue::formatBase($metre->exponents, 64) === 'm', 'formatBase');

$rows = UnitsGlue::arguments('ricemath-psychro', 'degree_of_saturation', 'ip');
check(count($rows) === 4, 'arguments');
$row = UnitsGlue::findArgument('ricemath-psychro', 'degree_of_saturation', 'ip', $rows[0]->name);
check($row == $rows[0], 'findArgument');
check(UnitsGlue::checkArgument($rows[1], $rows[1]->unit)->ratio == Rational::of(1), 'checkArgument');

// The single precision forms.
$single = UnitsGlue::parseUnitF32('m');
check($single->single, 'parseUnitF32');
check(UnitsGlue::findUnitF32('m') == $single, 'findUnitF32');
check(UnitsGlue::product($single, $single) == UnitsGlue::power($single, 2), 'single product and power');
check(UnitsGlue::formatBaseF32($single->exponents, 64) === 'm', 'formatBaseF32');
check(UnitsGlue::findPrefixF32('k') == UnitsGlue::findPrefix('k'), 'findPrefixF32');
check(abs(UnitsGlue::convertTextF32(3.0, 'ft', 'm') - 0.9144) < 1e-6, 'convertTextF32');
check(count(UnitsGlue::argumentsF32('ricemath-psychro', 'degree_of_saturation', 'ip')) === 4, 'argumentsF32');
$one = UnitsGlue::findArgumentF32('ricemath-psychro', 'degree_of_saturation', 'ip', $rows[0]->name);
check($one->unit->single, 'findArgumentF32');
echo "PHP binding: calls agree with the unit definitions\n";
