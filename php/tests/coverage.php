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
echo "coverage: PASS (headers, methods, calls and missing-function detection)\n";
