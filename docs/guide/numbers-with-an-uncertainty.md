# Use numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

Use this page when your inputs are measurements and you want to know how sure the result is.
If you only need a number, you do not need this page: the plain calls in the
[other guides](index.md) work as they are.

## When to use it

Give each input as a measured number: a value and a standard deviation `std_dev`.
The result then has a value and a `std_dev` too. The value is the same number that the plain call gives,
bit for bit.

`std_dev` is one standard deviation of the input, in the unit of the input. For a temperature it is a
difference. A `std_dev` of 0 means the input is exact. If all inputs are exact, the result `std_dev` is 0.
A `std_dev` that is negative, infinite or not a number gives an error that names `std_dev`.

## Without uncertainty nothing changes

The plain call keeps its name, its signature, its result type, its error messages and its speed.
It has no new argument. You install nothing more. Code that you wrote before keeps working.

## One example, plain and uncertain

The example finds the true anomaly (in radians) from the mean anomaly and the eccentricity.
For an uncertain call, give one measured number for each input, in the order of the plain call.

| Plain | Uncertain |
|---|---|
| `true_from_mean(1.0, 0.1)` | `true_from_mean_u(Measured::new(1.0, 0.01), Measured::new(0.1, 0.005))` |

Rust, plain:

```rust
use ricemath_orbit::kepler::true_from_mean;

let nu = true_from_mean(1.0_f64, 0.1)?;
println!("{nu:.6}");
```

<!-- output: rust plain -->
```text
1.179469
```

The `Measured` type is shared by the ricemath libraries: it is the type `ricemath_core::measured::Measured`, and `ricemath_orbit::uncertain::Measured` is the same type, so a value goes from one library to another with no conversion.

Rust, uncertain:

```rust
use ricemath_orbit::kepler::true_from_mean_u;
use ricemath_orbit::uncertain::Measured;

let mean = Measured::new(1.0_f64, 0.01)?;
let e = Measured::new(0.1_f64, 0.005)?;
let r = true_from_mean_u(mean, e)?;
println!("{:.6} +/- {:.6}", r.value, r.std_dev);
```

<!-- output: rust uncertain -->
```text
1.179469 +/- 0.014500
```

The same call in the other languages. The value printed is the same as the plain value.

| Language | Plain | Uncertain |
|---|---|---|
| Python | `orbit.true_from_mean(1.0, 0.1)` | `orbit.true_from_mean(m, e)`, where `m` and `e` have `nominal` and `std_dev` (for example numbers of the `uncertainties` package) |
| Go | `orbit.TrueFromMean(1.0, 0.1)` | `orbit.TrueFromMeanU(Measured[float64]{Value: 1.0, StdDev: 0.01}, Measured[float64]{Value: 0.1, StdDev: 0.005})` |
| JavaScript | `f64.trueFromMean(1, 0.1)` | `f64.trueFromMean({ value: 1, stdDev: 0.01 }, { value: 0.1, stdDev: 0.005 })` |
| Java | `Orbit.trueFromMean(1.0, 0.1)` | `Orbit.trueFromMean(new Measured(1.0, 0.01), new Measured(0.1, 0.005))` |
| C# | `Orbit.TrueFromMean(1.0, 0.1)` | `Orbit.TrueFromMean(new Measured(1.0, 0.01), new Measured(0.1, 0.005))` |

In JavaScript, Perl and MATLAB the inputs count as independent. To link inputs, use Rust, Go, C or the `Propagate` methods of C#.

## A warning

If a nominal value plus or minus 2 `std_dev` leaves the range of an input, you get the full result and a
warning that names the input. The warning is not a failure. A nominal value outside the range is an error,
as in the plain call. In Rust the warning is in `r.warning` and prints as `near_limit: e`. Here the eccentricity is 0.99 +/- 0.01:

<!-- output: rust warning -->
```text
3.043218 +/- 0.050091 (warning: near_limit: e)
```

Near a place where the formula changes (a corner), the larger `+/-` is given with the same warning.

## An output that is unavailable

At a jump, where the output changes by more than its `std_dev` can describe, that output is unavailable and
the result gives the reason. The other outputs are normal. A function with one output gives an error.
When this happens, move the nominal value away from the jump, or make the input more exact.

## Correlated inputs

Inputs may be linked. Give a correlation matrix (identity when you give none) to the `_propagate`
form in Rust, or to the linked number types of your language. The output variance is the sum over i and j
of g[i] g[j] u[i] u[j] r[i][j], where g are the partial derivatives and u the standard deviations.

## The method is first order

The `std_dev` comes from the first derivatives at the nominal point. For a large `std_dev`, or near a
sharp bend of the formula, the real spread can differ. The warnings above mark the usual cases.

Functions that take arrays or lists of numbers take plain numbers only. The
[function reference](../pages/functions.md) says which functions have an uncertain form.

## Release notes

This page is part of the uncertainty feature of the library. See the [changelog](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
