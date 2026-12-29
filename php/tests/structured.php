<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';
use RiceMath\Edl\Edl;
use RiceMath\Edl\DeploymentLimits;
use RiceMath\Edl\LimitCheck;
use RiceMath\Edl\WindDrift;
use RiceMath\Edl\LandingEllipse;
use RiceMath\Edl\Measured;

// All physical input values come from the shared oracle fixtures.
$cases = [];
foreach (glob(__DIR__ . '/../../tests/data/*.tsv') as $file) {
    foreach (file($file, FILE_IGNORE_NEW_LINES) as $line) {
        $cols = explode("\t", $line);
        if (count($cols) >= 3 && !isset($cases[$cols[0]])) { $cases[$cols[0]] = $cols; }
    }
}
$x = array_map('floatval', explode(',', $cases['descent_rate'][1]));
$limits = new DeploymentLimits(0.0, $x[0], 0.0, $x[0]);
$check = Edl::parachute_within_deployment_limits($x[1], $x[2], $limits);
check($check instanceof LimitCheck && $check->all === 1, 'deployment record');
$drift = explode('|', $cases['drift_cov'][1]);
$layers = array_map(static fn(string $column): array =>
    array_map('floatval', explode(';', $column)), array_slice($drift, 0, 4));
$want = array_map('floatval', explode(',', $cases['drift_cov'][2]));
$got = Edl::parachute_wind_drift(...$layers);
check($got instanceof WindDrift, 'wind drift record');
foreach ([$got->east_m, $got->north_m, $got->time_s] as $i => $value) {
    check(abs($value - $want[$i]) <= abs($want[$i]) * 1e-12 + 1e-300, 'wind drift replay');
}
$covariance = [$x[0], 0.0, 0.0, $x[0]];
$ellipse = Edl::parachute_landing_ellipse($covariance, 1.0);
check($ellipse instanceof LandingEllipse && $ellipse->major_m === $ellipse->minor_m,
    'symmetric ellipse record');
$share = (float) $cases['check_share_k1'][2];
check(abs($ellipse->share_inside - $share) <= abs($share) * 1e-12, 'ellipse share replay');
$mixture = Edl::heating_mixture_coefficient(['tr_r376_air'], [1.0]);
check($mixture instanceof Measured && $mixture->value > 0.0, 'mixture pointer array');
$s = Edl::settings_default();
check(Edl::settings_apply_env_var($s, 'UNRELATED', '1') === 0, 'unrelated environment name');
check(Edl::settings_apply_env_text($s, 'RICEMATH_EDL_STANDARD_GRAVITY=1') === 1,
    'environment text application');
check(Edl::settings_get(new RiceMath\Edl\Settings(), 'standard_gravity')->value > 0.0,
    'direct Settings construction initializes its storage');
// Verify all array calls against their scalar kernels with oracle inputs.
foreach (get_class_methods(Edl::class) as $batch) {
    if (!str_ends_with($batch, '_batch')) { continue; }
    $base = substr($batch, 0, -6);
    $name = preg_replace('/^(entry|heating|plasma|parachute)_/', '', $base);
    $row = $cases[$name] ?? ($name === 'convective_heat_flux' ? $cases['convective_air'] : null);
    check($row !== null, 'batch test data for ' . $base);
    $numbers = array_map('floatval', explode(',', $row[1]));
    $args = [];
    $plain = [];
    $i = 0;
    foreach ((new ReflectionMethod(Edl::class, $batch))->getParameters() as $param) {
        if ($param->getName() === 'settings') { $args[] = Edl::settings_default(); }
        elseif ($param->getName() === 'set_key') { $args[] = 'tr_r376_air'; }
        else { $args[] = [$numbers[$i], $numbers[$i]]; $plain[] = $numbers[$i++]; }
    }
    if ($name === 'convective_heat_flux') { $plain[] = 'tr_r376_air'; }
    $value = Edl::$base(...$plain);
    check(Edl::$batch(...$args) === [$value, $value], 'batch scalar bits: ' . $batch);
}
echo "structured: PASS (records, settings text and every batch kernel)\n";
