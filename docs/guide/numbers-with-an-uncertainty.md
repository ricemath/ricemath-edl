# Numbers with an uncertainty

## A plain call

Each function takes plain numbers in SI units and gives a plain number. This is the canopy diameter
for a drag area of 10 m^2 and a drag coefficient of 1.5:

```rust
use ricemath_edl::parachute::canopy_diameter;
let plain = canopy_diameter(10.0, 1.5).unwrap();
println!("plain: {plain}");
```

```text
plain: 2.9134624815788777
```

The plain call does not change when you read the rest of this page.

## Without uncertainty nothing changes

Each function has a second form with the ending `_u`. It takes one `Measured` number for each
input, in the order of the plain call, and gives an `Uncertain` result. A `Measured` number is a value and a
standard deviation (`std_dev`). Here `std_dev` is one standard deviation: the size of the error that you
expect on the value. A small `std_dev` means that you know the number well.

`std_dev` 0 means an exact number: `Measured::exact(x)` is the same as `Measured::new(x, 0.0)`. When each
input is exact, the value of the result is the value of the plain call, and its `std_dev` is 0.

```rust
use ricemath_edl::Measured;
use ricemath_edl::parachute::canopy_diameter_u;
let exact = canopy_diameter_u(Measured::exact(10.0), Measured::exact(1.5)).unwrap();
println!("exact inputs: {exact}");
```

```text
exact inputs: 2.9134624815788777 +/- 0
```

## The form of this library

This library has the first form: a call with one standard deviation for each input (the `_u` call). Use
it when you know how well you measured each input and want the standard deviation of the result. A
negative, infinite or NaN `std_dev` is refused with `UncertainError::BadStdDev`.

The same example, plain and uncertain side by side. The drag area has a standard deviation of 0.5 m^2:

```rust
use ricemath_edl::Measured;
use ricemath_edl::parachute::{canopy_diameter, canopy_diameter_u};
let plain = canopy_diameter(10.0, 1.5).unwrap();
let with = canopy_diameter_u(Measured::new(10.0, 0.5).unwrap(), Measured::new(1.5, 0.0).unwrap()).unwrap();
println!("plain: {plain}");
println!("uncertain: {with}");
```

```text
plain: 2.9134624815788777
uncertain: 2.9134624815788777 +/- 0.07283656203947195
```

The value is the same. The result adds the standard deviation.

In Python (`python/`) the call is `edl.canopy_diameter(edl.Measured(10.0, 0.5), 1.5)`; it gives an
`Uncertain` number with `value`, `std_dev` and `warning`. The example is in `python/README.md`, and the gate
runs it. Go, R and the other language folders have the uncertain call too; see their README.md files.

## Warnings and unavailable results

- A warning is a field of the result: `near_limit` (an input plus or minus 2 standard deviations leaves its
  range) or `outside_calibration` (an input is outside the range of the calibration set). Its text is
  `near_limit: drag_area`, and a result with a warning prints as `value +/- std_dev (warning: near_limit: drag_area)`.
- An output that cannot be given with a correct standard deviation is `Unavailable`, with a reason. Its
  text is `unavailable: <reason>`. The library never gives a wrong standard deviation.

## Inputs that depend on each other

The `_u` form treats the inputs as independent. The `_propagate` form takes a correlation matrix and
gives the gradient too; a matrix that is not valid is refused with `UncertainError::BadCorrelation`.

## The method is first order

The standard deviation of the result comes from the partial derivatives of the function (first order).
It is exact for a linear function and an approximation for a strongly curved one, when the standard
deviations are large.

## Settings: exact and measured

Each setting is a `Measured` number too. A setting that a paper gives with a standard deviation is
measured; a setting with the mark exact has `std_dev` 0. When you replace a measured setting with your own
number, it is exact until you give its standard deviation. See [settings](../pages/settings.md).
