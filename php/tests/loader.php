<?php

declare(strict_types=1);

// The loader order is RICEMATH_UNITS_GLUE_LIB, then php/lib/, then the system search; the error names what was tried.
require __DIR__ . '/bootstrap.php';

use RiceMath\UnitsGlue\ErrorKind;
use RiceMath\UnitsGlue\Library;
use RiceMath\UnitsGlue\UnitsGlueException;

$name = Library::fileName();
check(Library::candidates('/x/env.so', '/y/lib') === ['/x/env.so', '/y/lib' . DIRECTORY_SEPARATOR . $name, $name], 'order with the variable');
check(Library::candidates(null, '/y/lib') === ['/y/lib' . DIRECTORY_SEPARATOR . $name, $name], 'order without the variable');
check(Library::candidates('', '/y/lib/') === ['/y/lib' . DIRECTORY_SEPARATOR . $name, $name], 'empty variable');

try {
    Library::open(['/no/such/folder/' . $name, 'no_such_library_zz.so']);
    check(false, 'No error for a missing library');
} catch (UnitsGlueException $error) {
    check($error->kind === ErrorKind::LOAD_FAILED, 'kind ' . $error->kind->name);
    check(str_contains($error->reason, '/no/such/folder/' . $name), 'the error names the first name: ' . $error->reason);
    check(str_contains($error->reason, 'no_such_library_zz.so'), 'the error names the second name: ' . $error->reason);
}

// A child process shows that the variable comes first and that a bad value is named in the error.
$library = getenv('RICEMATH_UNITS_GLUE_LIB');
check($library !== false && is_file($library), 'RICEMATH_UNITS_GLUE_LIB must name the C library for this test');
$code = 'require ' . var_export(__DIR__ . '/bootstrap.php', true) . '; '
    . 'try { echo RiceMath\UnitsGlue\UnitsGlue::version(); } catch (RiceMath\UnitsGlue\UnitsGlueException $e) { echo $e->reason; }';
$run = static function (string $value) use ($code): string {
    $command = [PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, ['RICEMATH_UNITS_GLUE_LIB' => $value]);
    check(is_resource($process), 'The child process did not start');
    $output = (string) stream_get_contents($pipes[1]);
    proc_close($process);
    return $output;
};
check($run($library) !== '' && !str_contains($run($library), 'tried'), 'the variable loads the library');
check(str_contains($run('/no/such/dir/' . $name), '/no/such/dir/' . $name), 'a bad variable is named in the error');

// A preloaded scope is used first.
$scope = dirname($library, 2) . '/php-scope.h';
file_put_contents($scope, "#define FFI_SCOPE \"ricemath_units_glue\"\n#define FFI_LIB \"" . $library . "\"\n" . Library::declarations());
FFI::load($scope);
check(Library::ffi()->rm_unitsglue_version() !== '', 'the preloaded scope loads');
echo "PHP loader: order, error text and scope are correct\n";
