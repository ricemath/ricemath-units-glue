<?php

declare(strict_types=1);

// The example program and its output equal the code blocks of php/README.md.
// Usage: php page.php php/examples/example.php target/php/example.out
require __DIR__ . '/bootstrap.php';

$page = file_get_contents(__DIR__ . '/../README.md');
check($page !== false, 'php/README.md cannot be read');
$program = file_get_contents($argv[1] ?? '');
$output = file_get_contents($argv[2] ?? '');
check($program !== false && $output !== false, 'The example program and its output must be given');

/** The text of the first code block of a language after a marker line. */
function block(string $page, string $after, string $language): string
{
    $start = strpos($page, $after);
    check($start !== false, 'Page lacks ' . $after);
    $open = strpos($page, '```' . $language . "\n", $start);
    check($open !== false, 'Page lacks a ' . $language . ' block after ' . $after);
    $body = $open + strlen('```' . $language . "\n");
    $close = strpos($page, "\n```", $body);
    check($close !== false, 'The ' . $language . ' block is not closed');
    return substr($page, $body, $close + 1 - $body);
}

check(block($page, '## Example', 'php') === $program, 'The program on the page differs from the example file');
check(block($page, 'It prints:', 'text') === $output, 'The output on the page differs from the program output');
foreach (['ffi.enable', 'preload', 'opcache.preload', 'path repository', '## Release notes', '/tree/main/php)'] as $word) {
    check(str_contains($page, $word), 'Page lacks ' . $word);
}
foreach (['PHP (under construction)', 'Maven Central', 'Packagist', 'NuGet', 'Swift package index'] as $word) {
    check(!str_contains($page, $word), 'Page says ' . $word);
}
preg_match_all('/^\| `(\w+)` \|/m', $page, $found);
$rows = array_unique($found[1]);
$count = 0;
foreach (headerFunctions() as $name) {
    $php = phpName($name);
    $unavailable = str_contains($page, 'Unavailable: `rm_unitsglue_' . $name . '` — ');
    $fixed = in_array($php, ['errorKind', 'errorKindName', 'version'], true) && str_contains($page, '`' . $php . '`');
    check(in_array($php, $rows, true) || $unavailable || $fixed, 'Page has no table line and no Unavailable line for ' . $name);
    $count++;
}
echo 'PHP page: program and output equal the page; ', count($rows), ' table lines, ', $count, " C functions\n";
