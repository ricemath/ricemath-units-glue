<?php

declare(strict_types=1);

// A rejected input gives a PHP error with the kind and the fields, and the process goes on.
require __DIR__ . '/common.php';

use RiceMath\UnitsGlue\ErrorKind;
use RiceMath\UnitsGlue\UnitsGlue;
use RiceMath\UnitsGlue\UnitsGlueException;

try {
    UnitsGlue::convertText(1.0, 'm', 'kg');
    check(false, 'No error for m to kg');
} catch (UnitsGlueException $error) {
    check($error->kind === ErrorKind::DIMENSION_MISMATCH, 'kind ' . $error->kind->name);
    check($error->detailCode !== 0 && ErrorKind::ofCode($error->detailCode) === $error->kind, 'code');
    check(str_contains($error->getMessage(), 'DIMENSION_MISMATCH'), 'message ' . $error->getMessage());
    check(UnitsGlue::errorKind($error->detailCode) === $error->kind, 'errorKind');
}

try {
    UnitsGlue::parseUnit('no_such_unit_zz');
    check(false, 'No error for an unknown unit');
} catch (UnitsGlueException $error) {
    check($error->kind === ErrorKind::UNKNOWN_UNIT || $error->kind === ErrorKind::SYNTAX, 'kind ' . $error->kind->name);
}

try {
    UnitsGlue::arguments('no-such-crate', 'no_such_function', 'si');
    check(false, 'No error for an unknown crate');
} catch (UnitsGlueException $error) {
    check($error->kind === ErrorKind::INVALID_INPUT, 'kind ' . $error->kind->name);
    check($error->field === 'krate' && $error->reason !== '', 'field ' . $error->field . ' reason ' . $error->reason);
}

try {
    UnitsGlue::power(UnitsGlue::findUnit('degC'), 2);
    check(false, 'No error for an affine unit');
} catch (UnitsGlueException $error) {
    check($error->kind !== ErrorKind::OK, 'kind');
}

check(abs(UnitsGlue::convertText(3.0, 'ft', 'm') - 0.9144) < 1e-9, 'a call after the errors works');
check(UnitsGlue::version() !== '', 'version');
echo "PHP errors: kinds and fields are in the exception; the process goes on\n";
