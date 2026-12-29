<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';
use RiceMath\Edl\Native;

function process(array $command, array $environment): array
{
    $pipes = [];
    $child = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes,
        dirname(__DIR__, 2), $environment);
    check(is_resource($child), 'start child');
    $out = stream_get_contents($pipes[1]);
    $err = stream_get_contents($pipes[2]);
    fclose($pipes[1]);
    fclose($pipes[2]);
    return [proc_close($child), $out, $err];
}

$root = dirname(__DIR__, 2);
$library = getenv('RICEMATH_EDL_LIB');
check(is_string($library) && is_file($library), 'test requires a built library');
$paths = Native::candidates();
check($paths[0] === $library && str_contains($paths[1], '/php/lib/')
    && !str_contains(end($paths), '/'), 'loader order');
$folder = $root . '/target/php/loader';
foreach (['src', 'lib', 'empty-path'] as $part) {
    if (!is_dir($folder . '/' . $part)) { mkdir($folder . '/' . $part, 0777, true); }
}
foreach (glob(__DIR__ . '/../src/*') as $source) {
    copy($source, $folder . '/src/' . basename($source));
}
$code = <<<'CODE'
require $argv[1] . '/src/autoload.php';
try {
    RiceMath\Edl\Edl::settings_info_count();
    echo "loaded\n";
} catch (RiceMath\Edl\EdlException $e) {
    echo $e->getMessage();
    exit(1);
}
CODE;
$localLibrary = $folder . '/lib/' . basename($library);
if (is_file($localLibrary)) { unlink($localLibrary); }
$env = getenv();
$env['RICEMATH_EDL_LIB'] = $folder . '/missing-library.so';
[$status, $out, $err] = process([PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code, $folder], $env);
// If a system installation exists, it is a valid last fallback.
if ($status !== 0) {
    check(str_contains($out, 'Tried:') && str_contains($out, $env['RICEMATH_EDL_LIB'])
        && str_contains($out, $folder . '/lib/') && $err === '', 'loader failure lists attempts');
}
copy($library, $folder . '/lib/' . basename($library));
[$status, $out, $err] = process([PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code, $folder], $env);
check($status === 0 && $out === "loaded\n" && $err === '', 'package library fallback');
$env['RICEMATH_EDL_LIB'] = $library;
[$status, $out, $err] = process([PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code, $folder], $env);
check($status === 0 && $out === "loaded\n" && $err === '', 'environment library');
$env['PATH'] = $folder . '/empty-path';
[$status, $out, $err] = process(['/bin/bash', 'php/gate.sh'], $env);
check($status === 0 && $out === "SKIPPED: PHP: php is not installed, nothing was tested\n"
    && $err === '', 'missing PHP is the sole skip');
// A found but unusable PHP executable must fail, rather than claim a skip.
$fake = $folder . '/empty-path/php';
file_put_contents($fake, "#!/bin/sh\necho 'PHP 8.2 or FFI requirement failed' >&2\nexit 1\n");
chmod($fake, 0755);
[$status, $out, $err] = process(['/bin/bash', 'php/gate.sh'], $env);
check($status === 1 && !str_contains($out . $err, 'SKIPPED'), 'unusable PHP is an error');
// Remove only the test executable, so a second gate run starts with the same empty PATH.
unlink($fake);
[$status, $out, $err] = process([PHP_BINARY, '-n', '-r',
    'exit(extension_loaded("ffi") ? 0 : 1);'], getenv());
check($status === 1 && $out === '' && $err === '', 'FFI absence is observable');
echo "loader: PASS (order, failure detail, fallback and gate skip/error paths)\n";
