<?php

declare(strict_types=1);

// A rejected input gives a PHP error with kind and fields, and the process goes on.
require __DIR__ . '/bootstrap.php';

use RiceMath\UnitsGlue\ErrorKind;
use RiceMath\UnitsGlue\UnitsGlue;
use RiceMath\UnitsGlue\UnitsGlueException;

try {
    UnitsGlue::convertText(1.0, 'm', 'kg');
    check(false, 'No error for m to kg');
} catch (UnitsGlueException $error) {
    check($error->kind === ErrorKind::DIMENSION_MISMATCH, 'kind ' . $error->kind->name);
    check($error->errorCode !== 0 && ($error->errorCode & 255) === 6, 'code ' . $error->errorCode);
    check(str_contains($error->getMessage(), 'DIMENSION_MISMATCH'), 'message ' . $error->getMessage());
}
try {
    UnitsGlue::parseUnit('no_such_unit_zz');
    check(false, 'No error for an unknown unit');
} catch (UnitsGlueException $error) {
    check($error->kind === ErrorKind::UNKNOWN_UNIT || $error->kind === ErrorKind::SYNTAX, 'kind ' . $error->kind->name);
    check(UnitsGlue::errorKind($error->errorCode) === $error->kind, 'errorKind');
    check(UnitsGlue::errorKindName($error->errorCode) === strtolower($error->kind->name), 'errorKindName');
}
try {
    UnitsGlue::convert(1.0, UnitsGlue::parseUnit('degF'), UnitsGlue::parseUnit('degC'));
    check(false, 'No error for an affine unit');
} catch (UnitsGlueException $error) {
    check($error->kind === ErrorKind::INVALID_INPUT, 'affine kind ' . $error->kind->name);
    check($error->field === 'from' && $error->reason !== '', 'affine field ' . $error->field);
}
try {
    UnitsGlue::convertText(NAN, 'm', 'ft');
    check(false, 'No error for NaN');
} catch (UnitsGlueException $error) {
    check($error->kind === ErrorKind::INVALID_INPUT && $error->field === 'value', 'NaN field ' . $error->field);
}
check(UnitsGlue::convertText(3.0, 'ft', 'm') > 0.9143, 'call after an error');
echo "PHP errors: kinds and fields are set, the process goes on\n";
