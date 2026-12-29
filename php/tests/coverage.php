<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';

function coverage(string $header, array $excluded = []): array
{
    preg_match_all('/\b(?:int32_t|size_t)\s+(rm_edl_\w+)\s*\(/', $header, $matches);
    check($matches[1] !== [], 'no C functions found');
    $missing = [];
    $source = file_get_contents(__DIR__ . '/../src/Edl.php');
    foreach ($matches[1] as $symbol) {
        $method = substr($symbol, strlen('rm_edl_'));
        if ((!method_exists(RiceMath\Edl\Edl::class, $method)
            || !str_contains($source, "Native::call('$symbol'")) && !isset($excluded[$symbol])) {
            $missing[] = $symbol;
        }
    }
    return $missing;
}

$header = '';
foreach (glob(__DIR__ . '/../../capi/include/*.h') as $file) {
    $header .= file_get_contents($file);
}
if (isset($argv[1])) { $header = file_get_contents($argv[1]); }
$excluded = [];
foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    if ($line === '' || str_starts_with($line, '#')) {
        continue;
    }
    [$name, $reason] = explode("\t", $line, 2);
    check(trim($reason) !== '', "no exclusion reason: $name");
    $excluded[$name] = $reason;
}
$missing = coverage($header, $excluded);
check($missing === [], 'missing wrappers: ' . implode(', ', $missing));
check(coverage($header . "\nint32_t rm_edl_future_whole_column_bulk(void);")
    === ['rm_edl_future_whole_column_bulk'], 'coverage must name a new function');
check(coverage($header . "\nint32_t rm_edl_future_whole_column_bulk(void);",
    ['rm_edl_future_whole_column_bulk' => 'test exclusion']) === [], 'reason permits exclusion');
$root = dirname(__DIR__, 2);
$negative = $root . '/target/php/coverage-negative.h';
file_put_contents($negative, $header . "\nint32_t rm_edl_future_whole_column_bulk(void);\n");
$pipes = [];
$process = proc_open([PHP_BINARY, '-d', 'ffi.enable=1', __FILE__, $negative],
    [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, $root);
check(is_resource($process), 'start negative coverage process');
$output = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
fclose($pipes[1]);
fclose($pipes[2]);
check(proc_close($process) === 1 && str_contains($output, 'rm_edl_future_whole_column_bulk'),
    'coverage process must exit 1 and name the missing bulk function');
echo "coverage: PASS (headers, methods, calls and missing-function detection)\n";
