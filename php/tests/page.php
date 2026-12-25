<?php

declare(strict_types=1);

// The example program and its output equal the code blocks of php/README.md: page.php <example.php> <output.txt>.
require __DIR__ . '/common.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');

/** The text of the first block of a language after a heading. */
function block(string $page, string $language, string $after): string
{
    $start = strpos($page, $after);
    check($start !== false, 'Page has no ' . $after);
    $open = strpos($page, '```' . $language . "\n", $start);
    check($open !== false, 'Page has no ' . $language . ' block after ' . $after);
    $body = $open + strlen($language) + 4;
    return substr($page, $body, strpos($page, "\n```", $body) + 1 - $body);
}

check(block($page, 'php', '## Example') === file_get_contents($argv[1]), 'Page program differs from ' . $argv[1]);
check(block($page, 'text', '## Example') === file_get_contents($argv[2]), 'Page output differs from the program output');
foreach (['ffi.enable', 'preload', '## Release notes', 'composer', 'ext-ffi'] as $word) {
    check(str_contains($page, $word), 'Page lacks ' . $word);
}
foreach (['PHP (under construction)', 'Maven Central', 'Packagist', 'NuGet', 'Swift package index'] as $word) {
    check(!str_contains($page, $word), 'Page says ' . $word);
}
preg_match_all('/^\| `(\w+)` \|/m', $page, $found);
foreach (header_functions() as $name) {
    if (in_array($name, ['error_kind', 'error_kind_name', 'version'], true) || str_ends_with($name, '_f32')) {
        continue;
    }
    check(in_array(php_name($name), $found[1], true), 'Page table has no line for ' . php_name($name));
}
echo 'PHP page: program and output equal the page; ', count($found[1]), " table lines\n";
