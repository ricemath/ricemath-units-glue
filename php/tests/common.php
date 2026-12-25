<?php

declare(strict_types=1);

// Shared by the plain test programs: the autoloader (no Composer needed) and the check function.

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\UnitsGlue\\';
    if (str_starts_with($class, $prefix)) {
        require dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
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

/** The root folder of the repository. */
function repo_root(): string
{
    return dirname(__DIR__, 2);
}

/**
 * The names of the C functions in the header, without the prefix. Stops with exit code 1 when none is found.
 *
 * @return list<string>
 */
function header_functions(): array
{
    $text = (string) file_get_contents(repo_root() . '/capi/include/ricemath_unitsglue.h');
    preg_match_all('/\brm_unitsglue_([a-z0-9_]+)\(/', $text, $found);
    $names = array_values(array_unique($found[1]));
    sort($names);
    check($names !== [], 'No function found in the C header');
    return $names;
}

/** The PHP method name of a C function name: `convert_text_f32` gives `convertTextF32`. */
function php_name(string $snake): string
{
    $parts = explode('_', $snake);
    $single = end($parts) === 'f32';
    if ($single) {
        array_pop($parts);
    }
    $name = array_shift($parts) . implode('', array_map('ucfirst', $parts));
    return $single ? $name . 'F32' : $name;
}
