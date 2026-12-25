<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\UnitsGlue\UnitsGlue;
use RiceMath\UnitsGlue\UnitsGlueException;

printf("3 ft in m: %.4f\n", UnitsGlue::convertText(3.0, 'ft', 'm'));
printf("32 degF in degC: %.0f\n", UnitsGlue::convertText(32.0, 'degF', 'degC'));
try {
    UnitsGlue::convertText(1.0, 'm', 'kg');
} catch (UnitsGlueException $error) {
    echo 'Error: ', $error->kind->name, "\n";
}
