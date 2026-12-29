<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';
use RiceMath\Edl\Edl;
use RiceMath\Edl\EdlException;
use RiceMath\Edl\ErrorKind;
use RiceMath\Edl\Measured;

function fails(callable $call, ErrorKind $kind): EdlException
{
    try {
        $call();
    } catch (EdlException $error) {
        check($error->kind === $kind, $error->getMessage());
        return $error;
    }
    check(false, 'expected ' . $kind->name);
    exit(1);
}

// Derive valid inputs from the oracle-generated replay file.
$row = explode("\t", file(__DIR__ . '/../../tests/data/parachute.tsv')[0]);
$x = array_map('floatval', explode(',', $row[1]));
$bad = $x;
$bad[0] = -abs($bad[0]);
$error = fails(static fn() => Edl::parachute_descent_rate(...$bad), ErrorKind::OUT_OF_RANGE);
check($error->argument !== '' && $error->reason !== '', 'C error fields');
$bad[0] = NAN;
fails(static fn() => Edl::parachute_descent_rate(...$bad), ErrorKind::OUT_OF_RANGE);
$measured = array_map(static fn(float $v): Measured => new Measured($v, 0.0), $x);
$measured[0] = new Measured($x[0], -1.0);
fails(static fn() => Edl::parachute_descent_rate_u($measured), ErrorKind::BAD_STD_DEV);
fails(static fn() => Edl::parachute_descent_rate_u([]), ErrorKind::LENGTH_MISMATCH);
fails(static fn() => Edl::parachute_descent_rate_propagate($x, [], []), ErrorKind::LENGTH_MISMATCH);
$s = Edl::settings_default();
$other = Edl::settings_default();
$gravity = Edl::settings_get($s, 'standard_gravity');
Edl::settings_set_fraction($s, 'standard_gravity', 1, 1);
check(Edl::settings_get($s, 'standard_gravity')->value === 1.0, 'fraction setting');
check(Edl::settings_get($other, 'standard_gravity')->value === $gravity->value, 'independent settings');
Edl::settings_validate($s);
$text = Edl::settings_yaml($s);
check(str_contains($text, 'edl:'), 'settings text round trip');
Edl::settings_apply_yaml($other, $text);
check(Edl::settings_yaml($other) === $text, 'settings YAML replay');
check(preg_match('/^[0-9a-f]{16}$/', Edl::settings_fingerprint($s)) === 1, 'fingerprint format');
check(Edl::settings_fingerprint($s) === Edl::settings_fingerprint($other), 'fingerprint round trip');
$error = fails(static fn() => Edl::settings_apply_yaml($s, "edl:\n  unknown_key: 1\n"),
    ErrorKind::CONFIG_UNKNOWN_KEY);
check($error->line === $error->configLine && $error->line > 0 && $error->end >= $error->start,
    'config byte range and line');
for ($i = 0; $i < Edl::settings_info_count(); $i++) {
    check(Edl::settings_info($i)->key !== '', 'settings information');
}
$columns = array_map(static fn(float $v): array => [$v, $v], $x);
$batch = Edl::parachute_descent_rate_batch(...$columns);
check($batch === [Edl::parachute_descent_rate(...$x), Edl::parachute_descent_rate(...$x)], 'batch replay');
check(Edl::parachute_descent_rate_batch(...array_fill(0, count($x), [])) === [], 'empty batch');
check(count(Edl::parachute_descent_rate_batch(...array_map(static fn($v) => [$v], $x))) === 1,
    'one-element batch remains an array');
$columns[0][1] = -1.0;
$error = fails(static fn() => Edl::parachute_descent_rate_batch(...$columns), ErrorKind::OUT_OF_RANGE);
check($error->badIndex === 1, 'batch error index');
$columns[0] = [];
fails(static fn() => Edl::parachute_descent_rate_batch(...$columns), ErrorKind::LENGTH_MISMATCH);
echo "errors: PASS (C details, uncertainty, settings, arrays and lengths)\n";
