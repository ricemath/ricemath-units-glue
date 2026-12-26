<?php

declare(strict_types=1);

// Replay the rows that the Java tests replay, with the same tolerance: exact results and equal float bits.
// Usage: php replay.php target/java/fixture_results.tsv
require __DIR__ . '/bootstrap.php';

use RiceMath\UnitsGlue\Argument;
use RiceMath\UnitsGlue\Conversion;
use RiceMath\UnitsGlue\I128;
use RiceMath\UnitsGlue\Prefix;
use RiceMath\UnitsGlue\Rational;
use RiceMath\UnitsGlue\Unit;
use RiceMath\UnitsGlue\UnitsGlue;
use RiceMath\UnitsGlue\UnitsGlueException;

const NAMES = ['product', 'quotient', 'power', 'root', 'factorValue', 'conversion', 'convert', 'convertExact',
    'formatBase', 'symbolOf', 'findUnit', 'findPrefix', 'parseUnit', 'convertText', 'arguments', 'findArgument', 'checkArgument'];
const INPUTS = ['uu', 'uu', 'un', 'un', 'u', 'uu', 'vuu', 'ruu', 'nnnnnnnn', 'u', 't', 't', 't', 'vlt', 'llt', 'lllt', 'uu'];
const OUTPUTS = 'uuuuvcvrttupuvAac';
const TEXT_FUNCTIONS = [8, 10, 11, 12, 13, 14, 15];

/** A float rounded to single precision. */
function single(float $value): float
{
    $back = unpack('g', pack('g', $value));
    return $back === false ? NAN : (float) $back[1];
}

/** Decodes the words of one column: hexadecimal doubles that hold numbers, bytes and counts. */
final class Decoder
{
    /** @var list<float> */
    private array $data = [];
    private int $position = 0;

    public function __construct(string $hex, private readonly bool $f32)
    {
        foreach ($hex === '-' ? [] : explode(',', $hex) as $word) {
            $value = unpack('E', (string) hex2bin($word));
            $this->data[] = $value === false ? NAN : (float) $value[1];
        }
    }

    public function next(): float
    {
        check($this->position < count($this->data), 'Replay data ended early');
        return $this->data[$this->position++];
    }

    public function int(): int
    {
        return (int) $this->next();
    }

    public function big(): I128
    {
        $words = [$this->int(), $this->int(), $this->int(), $this->int()];
        return new I128($words[0] | ($words[1] << 32), $words[2] | ($words[3] << 32));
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
        $pi = $this->int();
        $factor = $this->rational();
        $offset = $this->rational();
        $value = $this->next();
        return new Unit($exponents, $pi, $factor, $offset, $this->f32 ? single($value) : $value, $this->f32);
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
        return new Argument($this->text(true), $this->text(true), $this->text(true), $this->text(true), $this->text(true), $this->text(true), $role, $unit);
    }

    public function read(string $codec): mixed
    {
        switch ($codec) {
            case 'n':
                return $this->int();
            case 'v':
                return $this->f32 ? single($this->next()) : $this->next();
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
                return new Prefix($this->text(true), $this->text(false), $exponent);
            case 'a':
                return $this->argument();
            case 'A':
                $rows = [];
                for ($i = $this->int(); $i > 0; $i--) {
                    $rows[] = $this->argument();
                }
                return $rows;
        }
        throw new LogicException('Unknown codec ' . $codec);
    }

    public function finished(): void
    {
        check($this->position === count($this->data), 'Unconsumed replay data');
    }
}

/** A text that is equal for equal results: floats by their bits, NaN as one value. */
function canon(mixed $value): string
{
    if (is_float($value)) {
        return is_nan($value) ? 'nan' : bin2hex(pack('E', $value));
    }
    if (is_array($value)) {
        return '[' . implode(',', array_map('canon', $value)) . ']';
    }
    if (is_object($value)) {
        return '{' . implode(',', array_map('canon', get_object_vars($value))) . '}';
    }
    return var_export($value, true);
}

/** Replay one row; return nothing, or stop with a failure. */
function replay(array $columns): void
{
    $f32 = $columns[1] === 'f32';
    $function = (int) $columns[2];
    $input = new Decoder($columns[4], $f32);
    $arguments = [];
    foreach (str_split(INPUTS[$function]) as $codec) {
        $arguments[] = $input->read($codec);
    }
    $input->finished();
    if ($function === 8) {
        $arguments = [array_slice($arguments, 0, 7), $arguments[7]];
    }
    if ($function === 16) {
        $unit = $arguments[0];
        $arguments[0] = new Argument('', '', '', '', '', '', 0, $unit);
    }
    $name = NAMES[$function] . ($f32 && in_array($function, TEXT_FUNCTIONS, true) ? 'F32' : '');
    $code = (int) $columns[6];
    try {
        $actual = UnitsGlue::$name(...$arguments);
        check($code === 0, 'Expected C error ' . $code . ' in ' . $name);
        $output = new Decoder($columns[5], $f32);
        $expected = $output->read(OUTPUTS[$function]);
        $output->finished();
        if (is_float($actual) && $f32) {
            $actual = single($actual);
        }
        check(canon($expected) === canon($actual), $name . ': ' . canon($actual) . ' != ' . canon($expected));
    } catch (UnitsGlueException $error) {
        check($code !== 0 && $error->errorCode === $code, 'Unexpected C error ' . $error->getMessage() . ' in ' . $name);
        check($error->field === ($columns[7] === '-' ? '' : $columns[7]), 'C error field ' . $error->field . ' in ' . $name);
        check($error->kind === UnitsGlue::errorKind($code), 'C error kind in ' . $name);
    }
}

$start = microtime(true);
$lines = file($argv[1] ?? '', FILE_IGNORE_NEW_LINES);
check($lines !== false, 'The reference results file cannot be read: ' . ($argv[1] ?? '(no argument)'));
$count = 0;
$end = -1;
$seen = [];
foreach ($lines as $line) {
    if (str_starts_with($line, 'END ')) {
        $end = (int) substr($line, 4);
    }
    if (!str_starts_with($line, "R\t")) {
        continue;
    }
    $columns = explode("\t", $line);
    replay($columns);
    $seen[$columns[1] . ':' . $columns[2]] = true;
    $count++;
}
check($count > 0 && $count === $end, 'Replay count ' . $count . ' and END ' . $end . ' differ');
foreach (array_keys(NAMES) as $i) {
    check(isset($seen['f32:' . $i]) || isset($seen['exact:' . $i]), 'Missing single precision operation ' . $i);
    check(isset($seen['f64:' . $i]) || isset($seen['exact:' . $i]), 'Missing double precision operation ' . $i);
}
check(microtime(true) - $start < 60.0, 'Replay exceeded one minute');
echo 'PHP replay: ', $count, " rows compared, exact results and equal float bits\n";
