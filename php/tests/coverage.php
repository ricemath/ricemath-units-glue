<?php

declare(strict_types=1);

// Each C function has a PHP call in php/tests/binding.php or a reason in docs/language-coverage.md.
require __DIR__ . '/bootstrap.php';

$source = file_get_contents(__DIR__ . '/binding.php');
check($source !== false, 'binding.php cannot be read');
$table = file(__DIR__ . '/../../docs/language-coverage.md', FILE_IGNORE_NEW_LINES);
$table = $table === false ? [] : $table;
$names = headerFunctions();
$calls = 0;
foreach ($names as $name) {
    $php = phpName($name);
    $called = str_contains($source, 'UnitsGlue::' . $php . '(');
    $called = $called || str_contains($source, 'UnitsGlue::' . $php . 'F32(');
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
