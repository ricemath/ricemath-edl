<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';
use RiceMath\Edl\Edl;
use RiceMath\Edl\Measured;
use RiceMath\Edl\Result;

$aliases = [
    'convective_mars' => ['convective_heat_flux', 'sutton_graves_mars', -1],
    'convective_air' => ['convective_heat_flux', 'tr_r376_air', -1],
    'convective_enthalpy_air' => ['convective_heat_flux_enthalpy', 'tr_r376_air', -1],
    'plasma_refractive_index_re' => ['plasma_refractive_index', null, 0],
    'plasma_refractive_index_im' => ['plasma_refractive_index', null, 1],
];
$settings = Edl::settings_default();
$seen = [];
$rows = 0;
foreach (glob(__DIR__ . '/../../tests/data/*.tsv') as $file) {
    foreach (file($file, FILE_IGNORE_NEW_LINES) as $line) {
        $cols = explode("\t", $line);
        if (str_starts_with($line, '#') || count($cols) < 3
            || str_starts_with($cols[0], 'setting_') || str_starts_with($cols[0], 'check_')
            || $cols[0] === 'drift_cov') {
            continue;
        }
        [$name, $key, $part] = $aliases[$cols[0]] ?? [$cols[0], null, -1];
        $method = null;
        foreach (['entry', 'heating', 'plasma', 'parachute'] as $module) {
            if (method_exists(Edl::class, $module . '_' . $name . '_u')) {
                $method = $module . '_' . $name;
            }
        }
        if ($method === null) {
            echo "NO REPLAY ROW: {$cols[0]}: no matching Java scalar specification\n";
            continue;
        }
        $x = array_map('floatval', explode(',', $cols[1]));
        $want = (float) $cols[2];
        $reflect = new ReflectionMethod(Edl::class, $method);
        $args = [];
        $i = 0;
        foreach ($reflect->getParameters() as $param) {
            $args[] = $param->getName() === 'set_key' ? $key : $x[$i++];
        }
        $got = Edl::$method(...$args);
        $value = $got instanceof Result ? array_values($got->values)[$part] : $got;
        check(is_finite($value) && abs($value - $want) <= abs($want) * 1e-12 + 1e-300,
            "$method: $value vs $want");
        $uMethod = $method . '_u';
        $uArgs = [];
        foreach ((new ReflectionMethod(Edl::class, $uMethod))->getParameters() as $param) {
            $uArgs[] = match ($param->getName()) {
                'settings' => $settings,
                'set_key' => $key ?? match ($name) {
                    'fay_riddell_heat_flux' => 'fay_riddell_1958',
                    'radiative_heat_flux_venus' => 'venus_radiative',
                },
                'inputs' => array_map(static fn(float $v): Measured => new Measured($v, 0.0), $x),
            };
        }
        $u = Edl::$uMethod(...$uArgs);
        $u = is_array($u) ? $u[max(0, $part)] : $u;
        check(pack('d', $u->value) === pack('d', $value), "$method exact uncertain value bits");
        $pMethod = $method . '_propagate';
        $pArgs = [];
        $n = count($x);
        $identity = array_fill(0, $n * $n, 0.0);
        for ($j = 0; $j < $n; $j++) { $identity[$j * $n + $j] = 1.0; }
        foreach ((new ReflectionMethod(Edl::class, $pMethod))->getParameters() as $param) {
            $pArgs[] = match ($param->getName()) {
                'settings' => $settings,
                'set_key' => $key ?? ($name === 'fay_riddell_heat_flux'
                    ? 'fay_riddell_1958' : 'venus_radiative'),
                'values' => $x,
                'std_devs' => array_fill(0, $n, 0.0),
                'correlation' => $identity,
            };
        }
        $propagated = Edl::$pMethod(...$pArgs);
        $pOut = $propagated->values['out'];
        $pOut = is_array($pOut) ? $pOut[max(0, $part)] : $pOut;
        check(pack('d', $pOut->value) === pack('d', $value), "$method propagated value bits");
        check(count($propagated->values['gradient']) === $n * ($part < 0 ? 1 : 2),
            "$method gradient extent");
        $seen[$method] = $seen[$uMethod] = $seen[$pMethod] = true;
        $rows++;
    }
}
check($rows > 30, "too few replay rows: $rows");
foreach (get_class_methods(Edl::class) as $method) {
    if (!isset($seen[$method])) {
        echo "NO REPLAY DATA: $method: Java TSV scalar replay has no row for this form\n";
    }
}
echo "replay: PASS ($rows rows; double, Java tolerance 1e-12 + 1e-300; no float C forms)\n";
