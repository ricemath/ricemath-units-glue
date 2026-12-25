<?php

declare(strict_types=1);

// Replay the rows that the Java tests replay: exact results, float results equal in all bits, and the error fields.
require __DIR__ . '/common.php';

use RiceMath\UnitsGlue\Argument;
use RiceMath\UnitsGlue\ErrorKind;
use RiceMath\UnitsGlue\UnitsGlue;
use RiceMath\UnitsGlue\UnitsGlueException;

const NAMES = ['product', 'quotient', 'power', 'root', 'factorValue', 'conversion', 'convert', 'convertExact',
    'formatBase', 'symbolOf', 'findUnit', 'findPrefix', 'parseUnit', 'convertText', 'arguments', 'findArgument',
    'checkArgument'];
const INPUTS = ['uu', 'uu', 'un', 'un', 'u', 'uu', 'vuu', 'ruu', 'nnnnnnnn', 'u', 't', 't', 't', 'vlt', 'llt', 'lllt', 'uu'];
const OUTPUTS = 'uuuuvcvrttupuvAac';

/** Run one row. */
function replay_row(array $columns): void
{
    $single = $columns[1] === 'f32';
    $function = (int) $columns[2];
    $input = new Decoder($columns[4]);
    $args = [];
    foreach (str_split(INPUTS[$function]) as $codec) {
        $args[] = $input->read($codec);
    }
    $input->finished();
    if ($function === 8) {
        $args = [array_slice($args, 0, 7), $args[7]];
    }
    if ($function === 16) {
        $args[0] = new Argument('', '', '', '', '', '', 0, $args[0]);
    }
    $name = NAMES[$function] . ($single ? 'F32' : '');
    $code = (int) $columns[6];
    try {
        $actual = UnitsGlue::$name(...$args);
        check($code === 0, 'Expected C error ' . $code);
        $output = new Decoder($columns[5]);
        $expected = $output->read(OUTPUTS[$function]);
        $output->finished();
        check(same($expected, $actual), $name . ': result differs from the replay data');
    } catch (UnitsGlueException $error) {
        check($code !== 0 && $error->detailCode === $code, 'Unexpected C error ' . $error->getMessage());
        check($error->field === ($columns[7] === '-' ? '' : $columns[7]), 'C error field ' . $error->getMessage());
        check($error->kind === ErrorKind::ofCode($code), 'C error kind');
    }
}

$start = microtime(true);
$data = replay_rows();
$seen = [];
$count = 0;
foreach ($data['rows'] as $columns) {
    replay_row($columns);
    $seen[$columns[1] . ':' . $columns[2]] = true;
    $count++;
}
check($count > 0 && $count === $data['end'], 'Replay count and END differ');
foreach (array_keys(NAMES) as $i) {
    check(isset($seen['f32:' . $i]) || isset($seen['exact:' . $i]), 'Missing single precision operation ' . $i);
    check(isset($seen['f64:' . $i]) || isset($seen['exact:' . $i]), 'Missing double precision operation ' . $i);
}
check(microtime(true) - $start < 60.0, 'Replay exceeded one minute');
echo 'PHP replay: ', $count, " rows compared, exact results and equal float bits\n";
