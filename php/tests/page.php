<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';
$page = file_get_contents(__DIR__ . '/../README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'page is ready');
check(preg_match('/```php\n(.*?)\n```/s', $page, $source) === 1, 'complete PHP example');
check(preg_match('/Output:\s*```text\n(.*?)\n```/s', $page, $expected) === 1, 'example output');
$root = dirname(__DIR__, 2);
file_put_contents($root . '/target/php/readme.php', $source[1] . "\n");
$pipes = [];
$process = proc_open([PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1',
    'target/php/readme.php'], [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, $root);
check(is_resource($process), 'start page example');
$output = stream_get_contents($pipes[1]);
$error = stream_get_contents($pipes[2]);
fclose($pipes[1]);
fclose($pipes[2]);
check(proc_close($process) === 0 && $error === '', 'example runs without messages: ' . $error);
check($output === $expected[1] . "\n", 'example output matches the page');
$header = file_get_contents($root . '/capi/include/ricemath_edl.h');
preg_match_all('/\b(?:int32_t|size_t)\s+rm_edl_(\w+)\s*\(/', $header, $symbols);
check($symbols[1] !== [], 'page coverage finds functions');
foreach ($symbols[1] as $method) {
    check(str_contains($page, '`' . $method . '(...)`'), 'page lacks ' . $method);
}
echo "page: PASS (example ran, exact output and all C functions listed)\n";
