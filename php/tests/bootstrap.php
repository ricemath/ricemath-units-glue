<?php

declare(strict_types=1);

// Loads the classes of the package with no Composer, and gives the test helpers.
require __DIR__ . '/../src/autoload.php';

/** Stop the program with exit code 1 when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, 'FAIL: ' . $message . "\n");
        exit(1);
    }
}

/** The names of the C functions in the header, in order. */
function headerFunctions(): array
{
    $header = file_get_contents(__DIR__ . '/../../capi/include/ricemath_unitsglue.h');
    check($header !== false, 'The C header cannot be read');
    preg_match_all('/^[^\/#]*?\brm_unitsglue_(\w+)\(/m', $header, $found);
    $names = array_values(array_filter($found[1], static fn (string $n): bool => !str_starts_with($n, 'RM_')));
    check(count($names) > 0, 'The C header holds no function');
    return $names;
}

/** The PHP name of a C function name: `convert_text` gives `convertText`; a `_f32` name gives its base name. */
function phpName(string $name): string
{
    $name = preg_replace('/_f32$/', '', $name);
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $name))));
}
