<?php

declare(strict_types=1);

// A loader for programs that do not use Composer: require this file, then use the classes.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\UnitsGlue\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
    }
});
