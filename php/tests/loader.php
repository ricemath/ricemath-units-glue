<?php

declare(strict_types=1);

// The loader tries RICEMATH_UNITS_GLUE_LIB, then php/lib/, then the system search, and names what it tried.
require __DIR__ . '/common.php';

use RiceMath\UnitsGlue\ErrorKind;
use RiceMath\UnitsGlue\Native;
use RiceMath\UnitsGlue\UnitsGlueException;

$file = Native::fileName();
$list = Native::candidates('/some/where/' . $file, '/lib/folder');
check($list[0] === '/some/where/' . $file, 'the environment value is first');
check(str_starts_with($list[1], '/lib/folder'), 'the folder php/lib is second');
check($list[2] === $file, 'the system search is last');
check(count(Native::candidates(null, '/lib/folder')) === 2, 'no environment value gives two places');
check(count(Native::candidates('', '/lib/folder')) === 2, 'an empty environment value gives two places');

try {
    Native::load(['/no/such/folder/' . $file, '/also/missing/' . $file]);
    check(false, 'The loader did not fail');
} catch (UnitsGlueException $error) {
    check($error->kind === ErrorKind::LOAD_FAILED, 'kind ' . $error->kind->name);
    check(str_contains($error->getMessage(), '/no/such/folder/') && str_contains($error->getMessage(), '/also/missing/'), 'the message names each place: ' . $error->getMessage());
    check(str_contains($error->getMessage(), 'RICEMATH_UNITS_GLUE_LIB'), 'the message names the variable');
}

// A bad first place falls through to a good one.
$env = getenv('RICEMATH_UNITS_GLUE_LIB');
if ($env !== false && $env !== '') {
    $ffi = Native::load(['/no/such/folder/' . $file, $env]);
    check($ffi->rm_unitsglue_version() !== '', 'the second place loads');
}
echo "PHP loader: order and error text are correct\n";
