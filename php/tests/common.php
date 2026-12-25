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

use RiceMath\UnitsGlue\Argument;
use RiceMath\UnitsGlue\Conversion;
use RiceMath\UnitsGlue\I128;
use RiceMath\UnitsGlue\Prefix;
use RiceMath\UnitsGlue\Rational;
use RiceMath\UnitsGlue\Unit;

/** The path of the replay data: the first argument, or the file that the gate writes for the Java tests. */
function results_path(): string
{
    global $argv;
    $path = ($argv[1] ?? '') !== '' && is_file($argv[1]) ? $argv[1] : repo_root() . '/target/java/fixture_results.tsv';
    check(is_file($path), 'Replay data not found: ' . $path);
    return $path;
}

/** Decoder of one hexadecimal column of the replay data: each word is the bits of a double. */
final class Decoder
{
    /** @var list<float> */
    private array $data = [];
    private int $position = 0;

    public function __construct(string $hex)
    {
        if ($hex !== '-') {
            foreach (explode(',', $hex) as $word) {
                $this->data[] = unpack('E', pack('H*', str_pad($word, 16, '0', STR_PAD_LEFT)))[1];
            }
        }
    }

    public function next(): float
    {
        return $this->data[$this->position++];
    }

    public function int(): int
    {
        return (int) $this->next();
    }

    private function big(): I128
    {
        $l = [$this->int(), $this->int(), $this->int(), $this->int()];
        return new I128($l[0] | ($l[1] << 32), $l[2] | ($l[3] << 32));
    }

    public function rational(): Rational
    {
        return new Rational($this->big(), $this->big());
    }

    public function unit(): Unit
    {
        $exponents = [];
        for ($i = 0; $i < 7; $i++) {
            $exponents[] = $this->int();
        }
        return new Unit($exponents, $this->int(), $this->rational(), $this->rational(), $this->next());
    }

    public function text(bool $prefixed): string
    {
        $count = $prefixed ? $this->int() : count($this->data) - $this->position;
        $bytes = '';
        for ($i = 0; $i < $count; $i++) {
            $bytes .= chr($this->int());
        }
        return $bytes;
    }

    public function argument(): Argument
    {
        $role = $this->int();
        $unit = $this->unit();
        return new Argument(
            $this->text(true),
            $this->text(true),
            $this->text(true),
            $this->text(true),
            $this->text(true),
            $this->text(true),
            $role,
            $unit,
        );
    }

    public function read(string $codec): mixed
    {
        switch ($codec) {
            case 'n':
                return $this->int();
            case 'v':
                return $this->next();
            case 'u':
                return $this->unit();
            case 'r':
                return $this->rational();
            case 'c':
                return new Conversion($this->rational(), $this->int(), $this->rational());
            case 't':
                return $this->text(false);
            case 'l':
                return $this->text(true);
            case 'p':
                $exponent = $this->int();
                $symbol = $this->text(true);
                return new Prefix($symbol, $this->text(false), $exponent);
            case 'a':
                return $this->argument();
            case 'A':
                $rows = [];
                for ($i = $this->int(); $i > 0; $i--) {
                    $rows[] = $this->argument();
                }
                return $rows;
        }
        check(false, 'Unknown codec ' . $codec);
        return null;
    }

    public function finished(): void
    {
        check($this->position === count($this->data), 'Unconsumed replay data');
    }
}

/** Equal values: floats by their bits, objects and lists member by member. */
function same(mixed $a, mixed $b): bool
{
    if (is_float($a) && is_float($b)) {
        return pack('E', $a) === pack('E', $b);
    }
    if (is_object($a) && is_object($b)) {
        return $a::class === $b::class && same(get_object_vars($a), get_object_vars($b));
    }
    if (is_array($a) && is_array($b)) {
        if (array_keys($a) !== array_keys($b)) {
            return false;
        }
        foreach ($a as $key => $value) {
            if (!same($value, $b[$key])) {
                return false;
            }
        }
        return true;
    }
    return $a === $b;
}

/**
 * The replay rows: each is the list of columns of a line that starts with R.
 *
 * @return array{rows: list<list<string>>, end: int}
 */
function replay_rows(): array
{
    $rows = [];
    $end = -1;
    foreach (file(results_path(), FILE_IGNORE_NEW_LINES) as $line) {
        if (str_starts_with($line, 'END ')) {
            $end = (int) substr($line, 4);
        }
        if (str_starts_with($line, "R\t")) {
            $rows[] = explode("\t", $line);
        }
    }
    return ['rows' => $rows, 'end' => $end];
}

/**
 * The crate, function and variant of the first row of the replay data that lists the arguments of a function.
 *
 * @return array{string, string, string}
 */
function signature_row(): array
{
    foreach (replay_rows()['rows'] as $c) {
        if ($c[1] === 'f64' && $c[2] === '14' && $c[6] === '0') {
            $d = new Decoder($c[4]);
            return [$d->text(true), $d->text(true), $d->text(false)];
        }
    }
    check(false, 'No successful arguments row in the replay data');
    return ['', '', ''];
}
