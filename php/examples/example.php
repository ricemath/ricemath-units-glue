<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\UnitsGlue\UnitsGlue;
use RiceMath\UnitsGlue\UnitsGlueException;

echo sprintf('3 ft in m: %.4F', UnitsGlue::convertText(3.0, 'ft', 'm')), "\n";
echo sprintf('32 degF in degC: %.0F', UnitsGlue::convertText(32.0, 'degF', 'degC')), "\n";
try {
    UnitsGlue::convertText(1.0, 'm', 'kg');
} catch (UnitsGlueException $error) {
    echo 'Error: ', $error->kind->name, "\n";
}
