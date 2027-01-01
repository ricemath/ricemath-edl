# Settings

Ada: `Ricemath_Edl.Settings` has `Default`, `Get`, `Set`, `Validate` and `Describe` for the numeric settings (`Ballistic_Peak_Deceleration_G_With` uses `standard_gravity`), and the physical constants as `constants.<name>`. The module `heating` of the Ada library reads `constants.stefan_boltzmann_constant`. File and environment settings are open in Ada (see `ada/README.md`).

A function holds only the form of a formula. Each number that a paper measured, fitted or chose is a setting with a citation. You can set a number in three ways.

## 1. In code

```rust
use ricemath_edl::{Measured, Settings};
let mut s = Settings::DEFAULT;
s.constants.gravitational_constant = Measured::new(6.7e-11, 1e-14).unwrap();
s.set("constants.speed_of_light", Measured::exact(3.0e8)).unwrap();
s.set_named("constants", "codata2022_iau2015").unwrap(); // select a named set again
```

`Settings::get(key)` reads a number. The key `name_sd` reads or sets the standard deviation of `name`.

## 2. A `.yml` file

```yaml
edl:
  constants.gravitational_constant: 6.7e-11
  constants.gravitational_constant_sd: 1e-14   # without this line the value is exact
  constants:                                   # the same with a block
    set: codata2022_iau2015
    speed_of_light: 3e8
```

Call `Settings::apply_yaml(text)` or `Settings::from_yaml(text)`. The library reads no file: your program reads it (see `examples/read_config.rs`). Other sections of the file are ignored. A set name replaces the whole set; lines for single numbers are applied after it. A number without its `_sd` line becomes exact. Lists, `{}` forms, anchors and tags are not accepted.

## 3. A `.env` file or the environment

```sh
RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT=3e8
RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT_SD=0
```

The name is `RICEMATH_EDL_` and the key in capitals; each `.` is written as two underscores. Use `Settings::apply_env_text(text)` for a file and `Settings::apply_env_var(name, value)` for one variable (`false` when the name is not for this library).

Later calls replace earlier values. A call that returns an error changes nothing.

## JavaScript and TypeScript

The WebAssembly package (`wasm/js/`) exposes `Settings.infoCount()` and
`Settings.info(index)` for metadata in the settings table order. Each entry has
`key`, `unit`, `citation`, `locator`, `text` and a boolean `exact`.
Call `s.setFraction(key, numerator, denominator)` with `BigInt` integers to set an
exact fraction with zero standard deviation. The numerator has magnitude at most
2^53; the denominator is between 1 and 2^53. Call `s.validate()` to check every
setting. Both instance methods return `s` and throw `EdlError` on failure.
See [the JavaScript package](../../wasm/js/README.md) for the full API.

## Written text and fingerprint

`settings.yaml()` writes the full settings as text. `Settings::from_yaml` of that text gives equal settings. `settings.fingerprint()` is a 64-bit FNV-1a number of the text; use it to name a set of settings in a paper or a log. It is not a security hash.

## Errors

A `ConfigError` has `kind`, `line` (first line 1; 0 for `set`) and the byte range `start..end` of the wrong text.

| Kind | Meaning |
|---|---|
| `UnknownKey` | The key is not a setting. |
| `UnknownSet` | The set name does not exist for that field. |
| `BadNumber` | The value is not a finite number. |
| `OutOfRange` | The value is outside its range (constants must be above 0). |
| `NegativeStdDev` | A standard deviation is below 0. |
| `BadSyntax` | The text is not in the accepted form (for example a tab in the indentation). |
| `TooDeep` | A block is nested deeper than two levels below the section. |
| `DuplicateKey` | A key occurs two times. |
| `DuplicateSection` | The section `edl` occurs two times. |
| `NotSupported` | Correct YAML outside the accepted subset. |

## Fractions in config text and `set_fraction`

An exact number can be a fraction `p/q` (rule file `spec/exact.md`): an optional sign, digits, `/`, digits. No space, no decimal point, no exponent. `q` is 1 or more; `p` and `q` are at most 2^53. The value is the `f64` nearest to the fraction. The same text works for a value and for a `_sd` line, in the `.yml` form and in the `.env` form. Another text with a `/` is `BadNumber`. A value without its `_sd` line stays exact.

```yaml
edl:
  constants.gravitational_constant: 1/3
```

```sh
RICEMATH_EDL_CONSTANTS__GRAVITATIONAL_CONSTANT=1/3
```

```rust
let mut s = ricemath_edl::Settings::DEFAULT;
s.set_fraction("constants.gravitational_constant", 1, 3).unwrap();
```

`yaml()` writes an exact value as `p/q` when its decimal text has more than 15 significant digits and a fraction with `q` of at most 100000 gives the same `f64`; the text reads back with the same bits.

## The module `heating` and the settings

The module `heating` adds no field to `Settings`. `radiative_equilibrium_temperature` uses `constants.stefan_boltzmann_constant`. The coefficients of its relations are calibration sets, which a function takes as an argument (see `docs/pages/calibrations.md`).

## The setting `standard_gravity`

`standard_gravity` is 9.80665 m/s^2, exact by definition (CGPM 1901, standard acceleration of gravity) and above 0. Only a deceleration in g uses it (`ballistic_peak_deceleration_g`). Set it as `s.set("standard_gravity", Measured::exact(9.80665))`, `standard_gravity: 9.80665` in the section `edl:` or `RICEMATH_EDL_STANDARD_GRAVITY=9.80665`.

## The setting `vacuum_permittivity`

`vacuum_permittivity` is 8.8541878188e-12 F/m with standard deviation 0.0000000014e-12 (CODATA 2022, arXiv:2409.03787, the same document as `spec/constants.tsv`) and above 0. Only the module `plasma` uses it. Set it as `s.set("vacuum_permittivity", Measured::new(8.8541878188e-12, 1.4e-21).unwrap())`, `vacuum_permittivity: 8.8541878188e-12` in the section `edl:` of a `.yml` file, or the matching environment text. The other constants of the module (`elementary_charge`, `electron_mass`, `boltzmann_constant`, `planck_constant`, `speed_of_light`) are in `constants`.

## The setting `standard_gravity` in the module `parachute`

`opening_load_g` divides the opening load by `m` times `standard_gravity` (9.80665 m/s^2, exact, above 0). The other functions of the module `parachute` use no setting: `C_x`, `X_1` and the fill constant are arguments.

## 4. Go

The Go library (`go/`) has the same keys and the same text rules: `edl.DefaultSettings()`, `SettingsFromFile`, `ApplyEnviron`, `ApplyYAML`, `Set`, `YAML()` and `edl.Describe()`. `s.Fingerprint()` identifies the settings; `len(edl.SettingsInfo())` gives the number of metadata entries. Its tests replay `spec/config_cases.tsv`. The entry function `BallisticPeakDecelerationGWith` reads `standard_gravity` and the heating function `RadiativeEquilibriumTemperatureWith` reads `constants.stefan_boltzmann_constant` from the settings; a calibration set is an argument of its function and has no key.

## 4. Python

The package `pyrmathedl` has the same three ways. The package reads files and variables; the C library parses the text.

```python
import pyrmathedl as edl

s = edl.Settings.from_file("ricemath.yml")     # a .yml file (section edl:)
s.apply_env({"RICEMATH_EDL_STANDARD_GRAVITY": "9.8"})  # the environment, or s.apply_env() for os.environ
s.set("constants.speed_of_light", (3.0e8, 0.0))  # in code: a float, a (value, std_dev) pair or a Fraction
s.standard_gravity = 9.80665                      # a key is also an attribute (`.` is `_`)
print(s.describe())                               # value, std_dev, unit, citation and origin of each key
```

`describe(as_dict=True)` gives a dictionary. The origin is `default`, `file <path>:<line>`, `environment variable <name>` or `program`. At import the package reads the file that `RICEMATH_CONFIG` names, then the variables `RICEMATH_EDL_*`; `pyrmathedl.settings` is that object, and `settings=` of one call replaces it for that call. See python/README.md.

## 5. Java

The package `com.ricemath.edl` has the same three ways. Java opens the files and reads the variables; the C library parses the text.

```java
Settings s = Settings.fromFile(Path.of("ricemath.yml"));   // a .yml file (section edl:)
s.applyEnv(Map.of("RICEMATH_EDL_STANDARD_GRAVITY", "9.8")); // the variables RICEMATH_EDL_*
s.set("constants.speed_of_light", 3.0e8, 0.0);              // in code: value and standard deviation
System.out.println(s.describe());                           // value, std dev, unit, citation and origin
```

Pass the settings to a call with `Options.NONE.withSettings(s)`, or make them the default with `Settings.setDefault(s)`. The default of the process is the defaults, the file that `RICEMATH_CONFIG` names, then the variables `RICEMATH_EDL_*`.

## 6. MATLAB and GNU Octave

The package `ricemath.edl` has the same three ways. A settings value is a `uint8` column. The C library parses the text; MATLAB reads the file.

```matlab
s = ricemath.edl.settings_from_file('ricemath.yml');          % a .yml file (section edl:)
s = ricemath.edl.settings_from_env();                         % the variables RICEMATH_EDL_*
s = ricemath.edl.settings_set(s, 'constants.speed_of_light', 3.0e8, 0);
ricemath.edl.settings_set_default(s);                         % use s when a call has no 'Settings'
disp(ricemath.edl.settings_yaml(s))                           % write as YAML
t = ricemath.edl.settings_describe(s);                        % key, unit, citation, value, std_dev
```

An error has the identifier `ricemath:edl:<kind>` with the kinds of the section Errors, and the message gives the line.


## 7. Perl

The package `Math::RiceMath::Edl` (`perl/`) has the same three ways. Perl reads the files and the variables; the C library parses the text.

```perl
use Math::RiceMath::Edl qw(default_settings set_default);
my $s = Math::RiceMath::Edl::Settings->from_file('ricemath.yml');   # a config file
$s->set('standard_gravity', 9.80665);                               # a key, a value and an optional std_dev
set_default($s);                                                    # the default for each call
print $s->describe;                                                 # value, unit, citation and origin
```

`describe(1)` gives a hash reference. The default settings object reads the file that `RICEMATH_CONFIG` names, then the variables `RICEMATH_EDL_*`, on the first call that needs it.

## 8. Fortran

Fortran: `settings_t` has `init`, `validate`, `set`, `get`, `apply_yaml`, `apply_file`, `apply_env`, `yaml` and `describe`, and `set_default` sets the default (`fortran/README.md`).

## 9. Excel (Office.js)

The package `excel/` has the same three ways. `SETTINGS_FROM_YAML(text)` and `SETTINGS_FROM_ENV(text)` apply the text of a `.yml` file or of lines `RICEMATH_EDL_*`, `SETTINGS_SET(key, value, std_dev)` sets one number, `SETTINGS_DEFAULTS()` goes back to the defaults, `SETTINGS_YAML()` writes the settings and `SETTINGS_DESCRIBE()` gives a table with the origin of each key. A function takes an optional last argument `settings`: a set key or the text of settings. The C library parses the text.

`SETTINGS_SET_FRACTION(key, numerator, denominator)` sets an exact fraction and clears its standard deviation. Integers have magnitude at most 2^53, and the denominator is positive. `SETTINGS_VALIDATE()` validates a copy of the current settings through the core YAML parser and returns true. Both report invalid input as an Excel error without changing the current settings. The exported `Settings` class also provides `get`, `setNamed`, `applyYaml` and `fingerprint`; see [the Excel package](../../excel/README.md).

## 10. COBOL

A COBOL program calls `rm_edl_settings_default`, `rm_edl_settings_apply_yaml`, `rm_edl_settings_apply_env_var`, `rm_edl_settings_set`, `rm_edl_settings_get`, `rm_edl_settings_yaml` and `rm_edl_settings_info` of the C library. The same cases of `spec/config_cases.tsv` pass. See `cobol/README.md`.

## 11. R

The package `ricemathedl` (folder `r/`) has the same three ways. A settings object is never changed in place: each change gives a new object.

```r
library(ricemathedl)

s <- settings_from_file("ricemath.yml")                 # a .yml file (section edl:)
s <- settings_from_env(list(RICEMATH_EDL_STANDARD_GRAVITY = "9.8"), base = s)  # or Sys.getenv()
s <- settings_set(s, "constants.speed_of_light", c(3.0e8, 0))  # a number, c(value, std_dev) or a set name
describe_settings(s)                                    # key, value, std_dev, unit, citation, origin
```

At load the package reads the file that `RICEMATH_CONFIG` names, then the variables `RICEMATH_EDL_*`; `settings()` gives that object, `set_default_settings()` replaces it, and `settings =` of one call replaces it for that call. See r/README.md.

## 6. Excel

A function of the add-in with a setting has an optional last argument `settings`, a text in the YAML form of section 2. `RM_EDL_SETTINGS_FROM_FILE(path)`, `RM_EDL_SETTINGS_FROM_ENV()` (the variables of section 3), `RM_EDL_SETTINGS_SET_DEFAULT(text)`, `RM_EDL_SETTINGS_YAML(settings)`, `RM_EDL_SETTINGS_DEFAULTS()` and `RM_EDL_SETTINGS_DESCRIBE(key)` read, set and write settings. The parser is the one of the C library. See `excel-xll/README.md`.

## 6. C#

The class `Settings` of `Ricemath.Edl` has the same three ways: `Settings.FromFile`, `Settings.FromEnv` and `Settings.LoadEnvFile`, then `Set`, `Get`, `SetNamed`, `Yaml` and `Describe`. The C library parses the text; the C# code does not. `Settings.Default` reads `RICEMATH_CONFIG` and `RICEMATH_EDL_*`. See `csharp/README.md`.
