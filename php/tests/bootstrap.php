<?php

declare(strict_types=1);

// Loads the classes of the package with no Composer, and gives the test helpers.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\UnitsGlue\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Stop the program with exit code 1 when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, 'FAIL: ' . $message . "\n");
        exit(1);
    }
}
