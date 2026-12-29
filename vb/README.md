# Visual Basic package

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Formulas for atmospheric entry, heating, radio blackout and parachute descent, for VB.NET.
Visual Basic calls the assembly `Ricemath.Edl` over the C library. There is no second wrapper.
Use .NET 10 or newer. VBA in Office is not covered; see the [Excel page](../excel/README.md).
This package has no release yet. Build it from the source folder.

## Install

You need the .NET SDK 10 or newer and a Rust toolchain. From the repository root, build the C library:

```sh
cargo build --release --offline --locked -p ricemath-edl-capi
```

Add a project reference to your Visual Basic project. Set `Option Strict On` and `Option Explicit On`:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/Ricemath.Edl/Ricemath.Edl.csproj" />
</ItemGroup>
```

The program finds `libricemath_edl_capi` (`.so`, `.dylib` or `.dll`) in the program folder,
in the file named by `RMEDL_CSHARP_LIB`, or in `target/release` or `target/debug` above the program.
For a program outside the repository, copy the built C library to the program folder or set
`RMEDL_CSHARP_LIB` to its full file name. See [C# installation](../csharp/README.md#install).

## Example

This complete program computes the descent rate of a parachute. Mass is in kg, gravity in m/s^2,
air density in kg/m^3 and drag area in m^2. Save it as `Program.vb` in a console project with the reference above.

```vb
Imports System.Globalization
Imports Ricemath.Edl

Module Program
    Sub Main()
        CultureInfo.CurrentCulture = CultureInfo.InvariantCulture
        Dim rate = Edl.DescentRate(100.0, 9.80665, 1.225, 40.0)
        Console.WriteLine($"descent rate {rate:F4} m/s")
        Dim result = Edl.DescentRate(New Measured(100.0, 1), 9.80665, 1.225, 40.0)
        Console.WriteLine($"with uncertainty {result.Value:F4} +- {result.StdDev:F4} m/s")
        If result.Warning.HasValue Then
            Dim note = result.Warning.Value
            Console.WriteLine($"note {note.Kind}: {note.Input}")
        End If
        Try
            Edl.DescentRate(-100.0, 9.80665, 1.225, 40.0)
        Catch ex As EdlException
            Console.WriteLine($"error {ex.Kind}: {ex.Argument}")
        End Try
    End Sub
End Module
```

The output is:

```text
descent rate 6.3267 m/s
with uncertainty 6.3267 +- 0.0316 m/s
error OutOfRange: mass
```

The included project runs from the repository root with:

```sh
dotnet run --project vb/example/Example.vbproj -c Release
```

## Errors

A rejected input throws `EdlException`. Read `Kind` for the error kind, `Argument` for the field,
and `Reason` for the reason in words. The example catches `OutOfRange` for `mass`.
`Line` and `File` locate an error in config text. `Index` is the row of an array call, or -1 for a plain call.

## Results with a standard deviation

The plain call `Edl.DescentRate(mass, gravity, density, dragArea)` returns a `Double` in m/s.
Give `New Measured(value, stdDev)` for an input to get an `Uncertain` result.
Read `Value` for the value and `StdDev` for its standard deviation in the same unit.
A plain `Double` input is exact: its standard deviation is 0. The standard deviation must be 0 or more.
The example gives the mass a standard deviation of 1 kg.

Read `Warning.HasValue` before you read `Warning.Value`. This optional note has `Kind` and `Input`.
`NearLimit` means that the value plus or minus two standard deviations leaves the input range.
`OutsideCalibration` means that an input is outside the range of the fitted set. The result still has a value.
Use `correlation:=` with a square `Double(,)` array to describe correlated inputs.

## Functions

Use the [C# function table](../csharp/README.md#functions): it lists each method, its inputs, units and formula.
All those methods exist in the same assembly for Visual Basic. Their names are the same, for example
`Edl.CanopyDiameter(dragArea, dragCoefficient)`. Use `Double`, `Double()` and `Double(,)` for C#
`double`, `double[]` and `double[,]`. There is no `Single` overload.
Methods with the suffix `Batch` take arrays of equal length and return an array.
`Edl.PlasmaRefractiveIndex(electronDensity, frequency, collisionFrequency)` returns a
`System.Numerics.Complex` with `Real` and `Imaginary` for plain inputs.

The [function page](../docs/pages/functions.md) gives the ranges and errors.
Units are SI; another unit is in the argument name. A flight path angle is negative below the horizon.
The optional `settings:=` argument takes a `Settings` object; use a `Using` block to free it after use.
The optional `calibration:=` argument selects a named set. See the
[C# settings page](../csharp/README.md#settings) for keys, config text and the order of settings.

## Release notes

- 0.1.0 (not released): Visual Basic example, oracle replay tests and a user page over `Ricemath.Edl`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
