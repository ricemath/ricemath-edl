# Math::RiceMath::Edl

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Formulas for atmospheric entry, heating, radio blackout and parachute descent, for Perl.
The package calls the C library of `ricemath-edl` with FFI::Platypus. Each number that a paper
measured is a setting with a citation. A call can carry an uncertainty. All units are SI; another
unit is in the name of the argument.

## Install

Install Perl 5.20 or newer and the shared C library, then install the Perl module:

```sh
cpanm Math::RiceMath::Edl
```

Get the C library from the [C release archives](https://github.com/ricemath/ricemath-edl/releases),
or build it from the [source](https://github.com/ricemath/ricemath-edl) with a Rust toolchain:

```sh
cargo build --release --locked -p ricemath-edl-capi
```

Set `MATH_RICEMATH_EDL_LIB` to the full path of `libricemath_edl_capi.so` (Linux),
`libricemath_edl_capi.dylib` (macOS), or `ricemath_edl_capi.dll` (Windows).
Alternatively install the library in a system library folder. The optional module
`Alien::RiceMath`, when installed, can supply its shared library through `dynamic_libs`.
It is never a prerequisite of this distribution.

Discovery checks `MATH_RICEMATH_EDL_LIB`, optional `Alien::RiceMath`, system folders
through FFI::CheckLib, then `target/release` and `target/debug` in a source checkout.
FFI::Platypus and FFI::CheckLib are installed by `cpanm` as dependencies.

To build and test from a checkout:

```sh
cd perl
perl Makefile.PL
make
make test
```

The archive runs its standalone tests outside the checkout. Tests of repository fixture
files skip there with a reason; they run against those files in the repository gate.

## First call

The code is in `example/example.pl`. Its output is in `example/example.expected`.

```perl
use strict;
use warnings;
use Math::RiceMath::Edl qw(descent_rate canopy_diameter);

printf "descent rate %.4f m/s\n", descent_rate(100, 9.80665, 1.225, 40);
my $u = descent_rate(100, 9.80665, 1.225, 40, {std_dev => [1, 0, 0, 0]});
printf "with uncertainty %.4f +- %.4f m/s\n", $u->value, $u->std_dev;
my $s = Math::RiceMath::Edl::Settings->new;
$s->set('standard_gravity', 9.81, 0.01);
my ($g, $sd) = $s->get('standard_gravity');
print "standard_gravity $g +- $sd\n";
eval { canopy_diameter(-1, 1.5); 1 } or printf "error %s: %s\n", $@->kind, $@->argument;
```

Output:

```text
descent rate 6.3267 m/s
with uncertainty 6.3267 +- 0.0316 m/s
standard_gravity 9.81 +- 0.01
error OutOfRange: drag_area
```

## Read an error

An error is an exception object of the class `Math::RiceMath::Edl::Error`. It has the methods
`kind`, `argument`, `reason`, `line` and `file`. Its text has all of them. A failed call changes
nothing. A wrong call of Perl (the wrong number of arguments, an unknown option) is a normal `croak`.

```perl
eval { $settings->apply_yaml("edl:\n  standard_gravity: nope\n", 'bad.yml'); 1 }
    or print join(' ', $@->kind, $@->file, $@->line, $@->argument), "\n";
```

```text
BadNumber bad.yml 2 nope
```

## Give an uncertainty

Give the options as a hash reference after the numbers.

- `std_dev => [s1, s2, ...]`: one standard deviation for each input, in the order of the inputs. Use 0 for an exact input.
- `correlation => [[1, r], [r, 1]]`: the correlation matrix of the inputs. Without it, the inputs are independent.
- An argument can also be a `Math::RiceMath::Edl::Uncertain` object (`Math::RiceMath::Edl::Uncertain->new($value, $std_dev)`).

The result is then a `Math::RiceMath::Edl::Uncertain` object with `value`, `std_dev` and `warning`.
The warning is `undef`, or a hash with `kind` (`NearLimit` or `OutsideCalibration`) and `input`.
A function with two results (`plasma_refractive_index`) returns two numbers: the real and the imaginary part.
In scalar context a call gives the first result.

## Settings

Each function that uses a constant of a paper takes the option `settings => $settings`, and, for the
heating coefficients, `calibration => 'key'`. The parser of the config text is the one of the C library.

- `Math::RiceMath::Edl::Settings->new`: the default settings.
- `->from_file($path)`, `->from_env(\%env)`, `->apply_yaml($text, $file)`, `->apply_env_text($text, $file)`.
- `->get($key)`: the value and its standard deviation (in scalar context: the value). `->std_dev($key)`.
- `->set($key, $value, $std_dev)`, `->set_fraction($key, $num, $den)`, `->set_named($key, $set_name)`.
- `->yaml`: the settings as config text. `->fingerprint`, `->copy`, `->validate`.
- `->describe`: each key with value, unit, citation and origin (`default`, `file <path>`, `environment variable`, `program`). With a true argument it gives a hash reference.
- `default_settings()`, `set_default($settings)`, `load_env_file($path)`: the default settings object is made from the defaults, then the file that `RICEMATH_CONFIG` names, then the variables `RICEMATH_EDL_*`. It is made on the first call that needs it.

## Functions and units

Import a name (`use Math::RiceMath::Edl qw(canopy_diameter)`) or the tag `:all`.

| Function | Units |
| --- | --- |
| `ablated_mass_per_area(heat_load, effective_heat_of_ablation)` | J/m^2, J/kg; result kg/m^2 |
| `ballistic_coefficient(mass, drag_coefficient, area)` | mass kg, drag_coefficient 1, area m^2; result kg/m^2 |
| `ballistic_entry_speed(entry_speed, entry_angle, density, scale_height, ballistic_coefficient)` | m/s, rad, kg/m^3, m, kg/m^2 |
| `ballistic_peak_deceleration(entry_speed, entry_angle, scale_height)` | m/s, rad, m; result m/s^2 |
| `ballistic_peak_deceleration_g(entry_speed, entry_angle, scale_height)` | m/s, rad, m; result g |
| `ballistic_peak_density(ballistic_coefficient, entry_angle, scale_height)` | kg/m^2, rad, m; result kg/m^3 |
| `ballistic_peak_speed(entry_speed)` | m/s |
| `canopy_diameter(drag_area, drag_coefficient)` | m^2, none; result m |
| `convective_heat_flux(density, speed, nose_radius)` | kg/m^3, m/s, m; result W/m^2 |
| `convective_heat_flux_enthalpy(stagnation_pressure, nose_radius, stagnation_enthalpy, wall_enthalpy)` | Pa, m, J/kg, J/kg; result W/m^2 |
| `critical_electron_density(frequency)` | Hz; result 1/m^3 |
| `debye_length(temperature, electron_density)` | K, 1/m^3; result m |
| `descent_rate(mass, gravity, density, drag_area)` | kg, m/s^2, kg/m^3, m^2; result m/s |
| `drag_area_for_rate(mass, gravity, density, rate)` | kg, m/s^2, kg/m^3, m/s; result m^2 |
| `electron_density(temperature, pressure, ionization_energy_ev, partition_ratio)` | K, Pa, eV, no unit; result 1/m^3 |
| `fay_riddell_heat_flux(rho_e, mu_e, rho_w, mu_w, h_e, h_w, h_dissociation, prandtl, lewis, velocity_gradient)` | kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2 |
| `filling_time(fill_constant, nominal_diameter, speed)` | none, m, m/s; result s |
| `glide_range(radius, gravity, speed, ld)` | m, m/s^2, m/s, 1; result m |
| `glide_speed(radius, gravity, density, ballistic_coefficient, ld, bank)` | m, m/s^2, kg/m^3, kg/m^2, 1, rad; result m/s |
| `ionization_fraction(temperature, pressure, ionization_energy_ev, partition_ratio)` | K, Pa, eV, no unit; result no unit |
| `layer_attenuation_db(electron_density, frequency, collision_frequency, thickness)` | 1/m^3, Hz, 1/s, m; result dB |
| `newtonian_velocity_gradient(nose_radius, p_e, p_inf, rho_e)` | m, Pa, Pa, kg/m^3; result 1/s |
| `opening_load(dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor)` | Pa, m^2, none, none; result N |
| `opening_load_g(dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor, mass)` | Pa, m^2, none, none, kg; result g |
| `plasma_attenuation_db_per_m(electron_density, frequency, collision_frequency)` | 1/m^3, Hz, 1/s; result dB/m |
| `plasma_frequency(electron_density)` | 1/m^3; result Hz |
| `plasma_refractive_index(electron_density, frequency, collision_frequency)` | 1/m^3, Hz, 1/s; result no unit |
| `radiative_equilibrium_temperature(heat_flux, emissivity)` | W/m^2, 1; result K |
| `radiative_heat_flux_venus(density, speed, nose_radius)` | kg/m^3, m/s, m; result W/m^2 |
| `recession_depth(heat_load, effective_heat_of_ablation, density)` | J/m^2, J/kg, kg/m^3; result m |
| `shock_standoff_ratio(mach, a, b)` | 1, 1, 1; result 1 |

## Arrays and records

The batch calls take one array reference for each scalar input, in the same order.
They return a new array reference. All input arrays must have equal lengths; empty
arrays return an empty result. Inputs are unchanged on success or failure. A C batch
error has a zero based `bad_index` method as well as `kind`, `argument` and `reason`.

| Function | Inputs and result |
| --- | --- |
| `ballistic_entry_speed_batch(entry_speed, entry_angle, density, scale_height, ballistic_coefficient)` | Arrays in m/s, rad, kg/m^3, m, kg/m^2; result m/s |
| `convective_heat_flux_batch(density, speed, nose_radius, {calibration => 'key'})` | Arrays in kg/m^3, m/s, m; result W/m^2; calibration is required |
| `canopy_diameter_batch(drag_area, drag_coefficient)` | Arrays in m^2, 1; result m |
| `descent_rate_batch(mass, gravity, density, drag_area)` | Arrays in kg, m/s^2, kg/m^3, m^2; result m/s |
| `drag_area_for_rate_batch(mass, gravity, density, rate)` | Arrays in kg, m/s^2, kg/m^3, m/s; result m^2 |
| `filling_time_batch(fill_constant, nominal_diameter, speed)` | Arrays in 1, m, m/s; result s |
| `plasma_attenuation_db_per_m_batch(electron_density, frequency, collision_frequency)` | Arrays in 1/m^3, Hz, 1/s; result dB/m; optional `{settings => $settings}` |
| `plasma_frequency_batch(electron_density)` | Array in 1/m^3; result Hz; optional `{settings => $settings}` |
| `mixture_coefficient(keys, mass_fractions)` | Array of calibration key strings and array of mass fractions; returns an `Uncertain` coefficient with `value` and `std_dev` |
| `within_deployment_limits(mach, dynamic_pressure_pa, limits)` | Limits hash: `mach_min`, `mach_max`, `dynamic_pressure_min_pa`, `dynamic_pressure_max_pa`; returns a hash with `mach_min`, `mach_max`, `dynamic_pressure_min`, `dynamic_pressure_max`, `all` flags |
| `wind_drift(layer_heights_m, descent_rates_m_per_s, wind_east_m_per_s, wind_north_m_per_s)` | Four equal length arrays; returns a hash with `east_m`, `north_m`, `time_s` |
| `landing_ellipse(covariance_m2, k)` | Two by two covariance matrix (array of two array references), scale k; returns a hash with `major_m`, `minor_m`, `angle_rad`, `share_inside` |
| `is_blacked_out(electron_density, frequency)` | 1/m^3, Hz; returns 0 or 1 with the package defaults; `{settings => $settings}` supplies explicit settings |

These calls use the same exception type as scalar calls. They have no input uncertainty
options; `mixture_coefficient` returns the uncertainty of its calibration coefficients.

## Release notes

- 0.1.0: first version. The functions of the table, the settings calls, the uncertain form and the correlation form. Array (batch) calls, mixture coefficients, deployment limits, wind drift, landing ellipses and blackout flags are available. Budget calls are not in this version. The package is not in a registry; install it from the source folder.

## Licence

MIT OR Apache-2.0.

## Technical notes

The gate runs this code (`example/example.pl`) and compares its output with `example/example.expected`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
