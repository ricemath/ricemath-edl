# @ricemath/edl

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Formulas for atmospheric entry, heating, radio blackout and parachute descent, for JavaScript and TypeScript.
The code is the WebAssembly build of the Rust crate `ricemath-edl`; it gives plain numbers, not memory addresses.
This package is not published yet. The same library is also available for Python (`python/README.md`), Ada (`ada/README.md`), Go (`go/README.md`) and MATLAB (`matlab/README.md`).

## Install

When the package is published, run `npm install @ricemath/edl`. Until then, install it from the folder of the
package (`npm pack` in `wasm/js`, then `npm install ./ricemath-edl-0.1.0.tgz` in your project).

## Start

The package reads no file and no environment. You give it the bytes of `edl.wasm`, and you read your config files yourself.
The short block below continues the example in the section Example: it uses the imports and the `init` call of that example.

```js
const s = Settings.fromYaml(readFileSync('edl.yml', 'utf8')); // a config file; use fromEnvText for a .env file
```

In a browser use `await init(fetch('edl.wasm'))`.

## Calls

- Each function has a camelCase name in the module object `entry`, `heating`, `plasma` or `parachute`.
- Give an object with the Rust argument names, or plain arguments in the same order.
- Give `{ value, stdDev }` for an argument and the result is `{ value, stdDev, warning }`.
- Add `set: 'key'` (a set key) or `settings: s` to the object, or as the last plain argument, to choose a set or the settings.
- `Settings` has `get`, `set`, `setNamed`, `fromYaml`, `fromEnvText`, `yaml` and `fingerprint` (a `BigInt`). Call `dispose()` when you are done.
- An error is an `EdlError` with `kind`, `argument` and `reason`. The memory goes back after each call, also after an error.
- Not in this version: the batch calls, the propagate calls with a correlation and the budget calls (they are in `functions.js` as open).

## Example

This code gives the output below. It reads `edl.wasm` from the installed package, so it runs in a new folder with `npm install`
and needs no path argument.

```js
import { readFileSync } from 'node:fs';
import { init, Settings, parachute } from '@ricemath/edl';

await init(readFileSync(new URL(import.meta.resolve('@ricemath/edl/edl.wasm'))));
const rate = parachute.descentRate({ mass: 100, gravity: 9.80665, density: 1.225, dragArea: 40 });
console.log(`descent rate ${rate.toFixed(4)} m/s`);
const u = parachute.descentRate({ mass: { value: 100, stdDev: 1 }, gravity: 9.80665, density: 1.225, dragArea: 40 });
console.log(`with uncertainty ${u.value.toFixed(4)} +- ${u.stdDev.toFixed(4)} m/s`);
const s = new Settings().set('standard_gravity', 9.81, 0.01);
console.log(`standard_gravity ${JSON.stringify(s.get('standard_gravity'))}`);
try {
  parachute.descentRate(-1, 9.80665, 1.225, 40);
} catch (e) {
  console.log(`error ${e.kind}: ${e.argument}`);
}
s.dispose();
```

Output:

```
descent rate 6.3267 m/s
with uncertainty 6.3267 +- 0.0316 m/s
standard_gravity {"value":9.81,"stdDev":0.01}
error outOfRange: mass
```

COBOL programs use the same library: see `cobol/README.md`.
## Other languages

The same functions, settings and errors are in the Excel (Office.js) package `excel/` and in the Java package `com.ricemath.edl` (`java/README.md`) and
in the JavaScript package `@ricemath/edl` (`wasm/js/README.md`).
The same library is also in Perl: see `perl/README.md` (`Math::RiceMath::Edl`).

## Licence

MIT OR Apache-2.0.

The same functions are also in Python (`python/`) and in Excel (`excel-xll/`).

The same library for C# is in `csharp/README.md`.

The same library for Fortran is in `fortran/` (see `fortran/README.md`).

## Release notes

- 0.1.0 (not released): the first version. Calls with named or plain arguments, `{value, stdDev}` for uncertain results, the class `Settings` and the class `EdlError`. Batch, propagate and budget calls are not in this version.

## Technical notes

The gate runs the first complete code block of this page (the example, `example.mjs`) from an empty folder with the packed package (`wasm/tests/readme_example.mjs`, no network) and compares the output with `example.expected`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
