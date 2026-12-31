# ricemath-edl

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Formulas for atmospheric entry, heating, radio blackout and parachute descent with settable constants and uncertainty.

Worked examples with their printed results: [Worked examples](docs/pages/examples.md).

This library holds the short formulas for the way from orbit to the ground: ballistic and lifting entry, peak deceleration, stagnation-point heating, heat shield estimates, plasma and radio blackout, parachute size and opening load, and wind drift.

## Why

Reports and student projects write these formulas again, with the constants typed by hand. Then two results from
"the same" relation can differ, and a reader cannot see why. This library does three things about that:

1. **You can see and change each constant.** A function holds only the form of a formula. Each number that a
   paper measured, fitted or chose is a setting with its citation. You change it as an attribute in your program,
   in a section `edl:` of a `.yml` file, or with a `RICEMATH_EDL_*` line of a `.env` file.
2. **Each result can have its uncertainty.** Each number is measured (a value and a standard deviation) or
   exact. The simple call uses plain numbers. One more call gives the standard deviation of the result, and for an
   estimate from a fitted relation you get the parts apart: from your inputs, from the coefficients of the
   relation, and the intrinsic scatter.
3. **It is small.** Rust, `no_std`, no memory allocation, one dependency (`libm`). Packages for Python, JavaScript (`wasm/js/`), Java (`java/`), Excel (`excel-xll/`), Go (`go/`,
   plasma, parachute and heating modules so far), MATLAB (`matlab/`), Perl (`perl/`, `Math::RiceMath::Edl`) and other languages use the same core, so each language gives the same numbers.
   COBOL: see [cobol/README.md](cobol/README.md).

**Ada:** the crate `ada/` (`ricemath_edl`, written in Ada, modules `entry`, `parachute`, `plasma` and `heating`); see `ada/README.md`.

**C#:** the assembly `Ricemath.Edl` in `csharp/` calls the C library; see `csharp/README.md`.

**C:** the crate `capi/` gives a C99 interface with batch calls (arrays in, an array out); see `docs/c-api.md`.

**MATLAB and GNU Octave:** the package folder `matlab/+ricemath/+edl/` calls the C library through one MEX file; see `matlab/README.md`.

The library also runs on small processors without an operating system (tested build: ARM Cortex-M4F and M7, Rust target `thumbv7em-none-eabihf`).

The library can write its full settings as text, with the citation of each value, and a short fingerprint of
them. You can print the fingerprint in a paper or attach the text, so that a reader can repeat the calculation.

## When not to use this library

These are first estimates. A heat shield, a parachute or a flight decision needs flow simulation (CFD), tests and
the rules of the responsible authority. Do not use these results as the only basis for the safety of people.

**Excel (Office.js):** the package `excel/` gives the same functions as custom functions in the namespace `RICEMATH.EDL`, with `_U` and `_PROPAGATE` forms and settings; see `excel/README.md`.

**Fortran:** the package `ricemath_edl` in `fortran/` (install with `fpm`; see `fortran/README.md`).

## Install

For a system with the standard library:

```toml
ricemath-edl = "0.1.0"
```

For a system without the standard library, turn off default features:

```toml
ricemath-edl = { version = "0.1.0", default-features = false }
```

The `std` feature adds `std::error::Error` implementations for the error types; the mathematics is the same without it. The opt-in `simd` feature enables SIMD kernels for batch calls, with the same result bits as the scalar functions.

The crate is on crates.io after the first release. Until then, use it from a checkout of the repository.

## Quick start

```rust
use ricemath_edl::parachute::descent_rate;

fn main() {
    // mass 100 kg, gravity 9.80665 m/s^2, air density 1.225 kg/m^3, drag area 40 m^2
    let v = descent_rate(100.0, 9.80665, 1.225, 40.0).unwrap();
    println!("descent rate: {v:.4} m/s");
}
```

It prints:

```text
descent rate: 6.3267 m/s
```

## Functions

Start with the [task guides](docs/guide/index.md) to choose a function for your calculation.

Each function, with its units, range and errors, is on [docs/pages/functions.md](docs/pages/functions.md). The guide for numbers with an uncertainty is [docs/guide/numbers-with-an-uncertainty.md](docs/guide/numbers-with-an-uncertainty.md).

## Release notes

- 0.1.0 (after the first release): the first version. Functions for entry, heating, plasma and parachute descent, settings with their citations, results with an uncertainty, and batch calls.
- Packages for Python, JavaScript, Java, C, C#, Go, R, Perl, Ada, Fortran, COBOL, MATLAB, Octave and Excel use the same core.
- The full list of changes is in [CHANGELOG.md](CHANGELOG.md).

## Licence
MIT OR Apache-2.0, at your option; see LICENSE-MIT and LICENSE-APACHE.
Copyright (c) 2026 Kevin J. Rice.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
