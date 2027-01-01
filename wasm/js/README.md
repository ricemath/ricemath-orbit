# @ricemath/orbit, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

`@ricemath/orbit` is the JavaScript and TypeScript package of this library. It runs the same calculations as the Rust crate. The calculations are in a WebAssembly module (a small program that Node and browsers can run). The JavaScript code only moves numbers in and out of the module. The module has no imports. The package has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/orbit
```

- Version: 0.1.1 is on npm today (released 2026-12-10).
- Node: use Node 22 or later.
- Browser: use a browser that runs WebAssembly. All current browsers do.
- Module type: the package is an ES module only. Use `import`, not `require`.
- Import line:

```js
import { load, OrbitError, STATUS } from '@ricemath/orbit';
```

## Quick start

### Node

`load()` with no argument reads the packaged `orbit.wasm` file. It returns an object with `f64` (double precision) and `f32` (single precision) members that have the same functions.

```js
import { load } from '@ricemath/orbit';

const { f64 } = await load();
console.log(f64.trueFromMean(1, 0.5));
console.log(JSON.stringify(f64.hohmann(1, 2, 1)));
console.log(f64.norm([3, 4, 0]));
```

```text
2.030806214849156
{"dv1":0.15470053837925152,"dv2":0.12975651199692176,"tof":5.7714742357283875}
5
```

### An error

An invalid input throws `OrbitError`. Its `code` names the kind of error. Its `input` names the argument that is wrong.

```js
import { load, OrbitError } from '@ricemath/orbit';

const { f64 } = await load();
try {
  f64.trueFromMean(1, -1);
} catch (error) {
  if (!(error instanceof OrbitError)) throw error;
  console.log(error.code, error.input);
}
```

```text
invalid_input e
```

### Browser

In a browser, `load()` fetches `orbit.wasm` from the same folder as `orbit.js`. A bundler can move the `.wasm` file. Then pass the file to `load` as an `ArrayBuffer`, a typed array or a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/orbit';

const bytes = await (await fetch('/assets/orbit.wasm')).arrayBuffer();
const { f64 } = await load(bytes);
console.log(f64.norm([3, 4, 0]));
```

The object that `load` returns also has `version` (the library version as text), `exports` (the raw module exports) and `functionNames` (the module function names). Each of `f64` and `f32` has `call(name, args)`. It calls a function by its module name (for example `'hohmann'`) with a flat list of numbers, and returns a flat list of numbers.

## Functions

Use one module instance for each thread. Use one length unit and one time unit in a call, for example kilometres and seconds. The library does no unit conversion. Angles are in radians.

Each example below follows this line, which is not repeated:

```js
const { f64, f32 } = await load();
```

The index below links to the section of each function.

**Convert positions on a path**

- [`trueFromEccentric`](#truefromeccentric)
- [`eccentricFromTrue`](#eccentricfromtrue)
- [`meanFromEccentric`](#meanfromeccentric)
- [`trueFromHyperbolic`](#truefromhyperbolic)
- [`hyperbolicFromTrue`](#hyperbolicfromtrue)
- [`meanFromHyperbolic`](#meanfromhyperbolic)

**Find a position from time**

- [`eccentricFromMean`](#eccentricfrommean)
- [`hyperbolicFromMean`](#hyperbolicfrommean)
- [`trueFromParabolicMean`](#truefromparabolicmean)
- [`parabolicMeanFromTrue`](#parabolicmeanfromtrue)
- [`trueFromMean`](#truefrommean)

**Universal-motion helper functions**

- [`stumpffC2`](#stumpffc2)
- [`stumpffC3`](#stumpffc3)

**Describe the same path in other coordinates**

- [`classicalToState`](#classicaltostate)
- [`stateToClassical`](#statetoclassical)
- [`equinoctialToState`](#equinoctialtostate)
- [`stateToEquinoctial`](#statetoequinoctial)
- [`classicalToEquinoctial`](#classicaltoequinoctial)
- [`equinoctialToClassical`](#equinoctialtoclassical)

**Move a state through time**

- [`propagate`](#propagate)

**Estimate the effect of a central body bulge**

- [`j2Rates`](#j2rates)

**Plan burns**

- [`hohmann`](#hohmann)
- [`bielliptic`](#bielliptic)
- [`planeChange`](#planechange)
- [`combinedPlaneChange`](#combinedplanechange)

**Move a state through time**

- [`universalAnomaly`](#universalanomaly)

**Estimate the effect of a central body bulge**

- [`sunSynchronousInclination`](#sunsynchronousinclination)

**Plan travel between two positions**

- [`lambert`](#lambert)

**Describe the same path in other coordinates**

- [`classicalToDelaunay`](#classicaltodelaunay)
- [`delaunayToClassical`](#delaunaytoclassical)

**Find local distance, speed, and direction**

- [`flightPathAngle`](#flightpathangle)
- [`radiusAtTrue`](#radiusattrue)
- [`speedAtTrue`](#speedattrue)
- [`trueAtRadius`](#trueatradius)

**Convert equinoctial longitudes**

- [`meanLongitudeFromTrue`](#meanlongitudefromtrue)
- [`eccentricLongitudeFromMean`](#eccentriclongitudefrommean)
- [`trueLongitudeFromMean`](#truelongitudefrommean)

**Estimate the effect of a central body bulge**

- [`nodalPeriod`](#nodalperiod)
- [`apsidalPeriod`](#apsidalperiod)
- [`sunSynchronousSemiMajorAxis`](#sunsynchronoussemimajoraxis)
- [`cr3bpMassRatio`](#cr3bpmassratio)
- [`cr3bpAcceleration`](#cr3bpacceleration)
- [`jacobiConstant`](#jacobiconstant)
- [`lagrangePoints`](#lagrangepoints)
- [`cr3bpAngularRate`](#cr3bpangularrate)
- [`cr3bpToSi`](#cr3bptosi)
- [`cr3bpFromSi`](#cr3bpfromsi)
- [`cr3bpTimeToSi`](#cr3bptimetosi)
- [`cr3bpTimeFromSi`](#cr3bptimefromsi)
- [`stateTransitionMatrix`](#statetransitionmatrix)
- [`propagateCovariance`](#propagatecovariance)
- [`propagateCovarianceWithNoise`](#propagatecovariancewithnoise)

**Find a position from time**

- [`timeOfFlight`](#timeofflight)
- [`trueAtTime`](#trueattime)

**Plan travel between two positions**

- [`lambertMulti`](#lambertmulti)
- [`lambertMinEnergy`](#lambertminenergy)
- [`lambertParabolicTime`](#lambertparabolictime)

**Plan burns**

- [`departureDeltaV`](#departuredeltav)
- [`phasing`](#phasing)
- [`rendezvousPhaseAngle`](#rendezvousphaseangle)

**Move a state through time**

- [`propagateJ2Secular`](#propagatej2secular)

**Vector helpers**

- [`add`](#add)
- [`sub`](#sub)
- [`scale`](#scale)
- [`dot`](#dot)
- [`cross`](#cross)
- [`norm`](#norm)
- [`lambertIzzo`](#lambertizzo)
- [`lambertIzzoMulti`](#lambertizzomulti)
- [`cwStateTransition`](#cwstatetransition)
- [`cwPropagate`](#cwpropagate)
- [`cwTwoImpulse`](#cwtwoimpulse)
- [`hillDriftPerOrbit`](#hilldriftperorbit)
- [`hillDriftRate`](#hilldriftrate)
- [`edelbaumDeltaV`](#edelbaumdeltav)
- [`edelbaumStartYaw`](#edelbaumstartyaw)
- [`constantAccelerationTime`](#constantaccelerationtime)
- [`oberthExcessSpeed`](#oberthexcessspeed)
- [`groundTrackShift`](#groundtrackshift)
- [`repeatGroundTrackSemiMajorAxis`](#repeatgroundtracksemimajoraxis)

The Rust float methods have no counterpart in this package. JavaScript has the `Math` object for them.

Not in this language: to_f64, abs, min, max, copysign, round, sqrt, cbrt, hypot, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, atanh, is_nan, is_finite

**SGP4:** `sgp4Init(line1, line2, gravity = 0)` returns a model handle. `sgp4Propagate(model, minutes)` returns `r` (km) and `v` (km/s) in TEME. `sgp4Free(model)` frees it. See `docs/wasm.md`.

**Convert positions on a path**

### `trueFromEccentric`

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

**Call:** `f64.trueFromEccentric(eccentric_anomaly, e)`, or `f32.trueFromEccentric(eccentric_anomaly, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `eccentric_anomaly` | number | rad | eccentric anomaly in rad | any finite value |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |

**Result:** number. True anomaly in rad, with full turns retained.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.trueFromEccentric(1, 0.5)));
```

```text
1.515548152879973
```

**Method:** Uses a half-angle correction that stays accurate near a parabola.

**Single precision:** `f32.trueFromEccentric` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `1.5155481100082397`.

### `eccentricFromTrue`

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

**Call:** `f64.eccentricFromTrue(true_anomaly, e)`, or `f32.eccentricFromTrue(true_anomaly, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `true_anomaly` | number | rad | true anomaly in rad | any finite value |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |

**Result:** number. Eccentric anomaly in rad, with full turns retained.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.eccentricFromTrue(1, 0.5)));
```

```text
0.6110637027332448
```

**Method:** Uses the inverse half-angle correction.

**Single precision:** `f32.eccentricFromTrue` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.6110637187957764`.

### `meanFromEccentric`

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

**Call:** `f64.meanFromEccentric(eccentric_anomaly, e)`, or `f32.meanFromEccentric(eccentric_anomaly, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `eccentric_anomaly` | number | rad | eccentric anomaly in rad | any finite value |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |

**Result:** number. Elliptic mean anomaly in rad, with full turns retained.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.meanFromEccentric(1, 0.5)));
```

```text
0.5792645075960517
```

**Method:** Evaluates Kepler's equation with a series near zero.

**Single precision:** `f32.meanFromEccentric` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.5792645215988159`.

### `trueFromHyperbolic`

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

**Call:** `f64.trueFromHyperbolic(hyperbolic_anomaly, e)`, or `f32.trueFromHyperbolic(hyperbolic_anomaly, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `hyperbolic_anomaly` | number | none | dimensionless hyperbolic anomaly | any finite value |
| `e` | number | none | dimensionless eccentricity | finite and greater than one |

**Result:** number. True anomaly in rad.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.trueFromHyperbolic(1, 1.5)));
```

```text
1.6035725800359886
```

**Method:** Uses hyperbolic half-angle functions.

**Single precision:** `f32.trueFromHyperbolic` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `1.6035724878311157`.

### `hyperbolicFromTrue`

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

**Call:** `f64.hyperbolicFromTrue(true_anomaly, e)`, or `f32.hyperbolicFromTrue(true_anomaly, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `true_anomaly` | number | same as the other vectors | true anomaly | it must lie strictly between the hyperbola's asymptotes in rad; any finite value |
| `e` | number | none | dimensionless eccentricity | finite and greater than one |

**Result:** number. Dimensionless hyperbolic anomaly.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.hyperbolicFromTrue(1, 1.5)));
```

```text
0.49871349586141556
```

**Method:** Uses the inverse hyperbolic half-angle relation.

**Single precision:** `f32.hyperbolicFromTrue` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.49871349334716797`.

### `meanFromHyperbolic`

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

**Call:** `f64.meanFromHyperbolic(hyperbolic_anomaly, e)`, or `f32.meanFromHyperbolic(hyperbolic_anomaly, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `hyperbolic_anomaly` | number | none | dimensionless hyperbolic anomaly | any finite value |
| `e` | number | none | dimensionless eccentricity | finite and greater than one |

**Result:** number. Dimensionless hyperbolic mean anomaly.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.meanFromHyperbolic(1, 1.5)));
```

```text
0.7628017904657022
```

**Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

**Single precision:** `f32.meanFromHyperbolic` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.7628018260002136`.

**Find a position from time**

### `eccentricFromMean`

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

**Call:** `f64.eccentricFromMean(mean_anomaly, e)`, or `f32.eccentricFromMean(mean_anomaly, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `mean_anomaly` | number | rad | elliptic mean anomaly in rad | any finite value |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |

**Result:** number. Eccentric anomaly in rad, with full turns retained.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.eccentricFromMean(1, 0.5)));
```

```text
1.4987011335178484
```

**Method:** Solves Kepler's equation with bounded Newton steps.

**Single precision:** `f32.eccentricFromMean` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `1.4987010955810547`.

### `hyperbolicFromMean`

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

**Call:** `f64.hyperbolicFromMean(mean_anomaly, e)`, or `f32.hyperbolicFromMean(mean_anomaly, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `mean_anomaly` | number | none | dimensionless hyperbolic mean anomaly | any finite value |
| `e` | number | none | dimensionless eccentricity | finite and greater than one |

**Result:** number. Dimensionless hyperbolic anomaly.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.hyperbolicFromMean(1, 1.5)));
```

```text
1.1616354445046073
```

**Method:** Solves the hyperbolic Kepler equation with bounded Newton steps.

**Single precision:** `f32.hyperbolicFromMean` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `1.1616356372833252`.

### `trueFromParabolicMean`

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

**Call:** `f64.trueFromParabolicMean(mean_anomaly)`, or `f32.trueFromParabolicMean(mean_anomaly)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `mean_anomaly` | number | none | dimensionless parabolic mean anomaly from Barker's equation | any finite value |

**Result:** number. True anomaly in rad.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.trueFromParabolicMean(1)));
```

```text
1.3709196210464487
```

**Method:** Solves Barker's cubic relation with inverse hyperbolic functions.

**Single precision:** `f32.trueFromParabolicMean` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `1.3709195852279663`.

### `parabolicMeanFromTrue`

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

**Call:** `f64.parabolicMeanFromTrue(true_anomaly)`, or `f32.parabolicMeanFromTrue(true_anomaly)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `true_anomaly` | number | rad | true anomaly, with magnitude less than mathematical pi in rad | any finite value |

**Result:** number. Dimensionless parabolic mean anomaly.

**Errors:** It throws `OrbitError` when this happens: the angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside. The `code` is `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.parabolicMeanFromTrue(1)));
```

```text
0.6006498288743455
```

**Method:** Evaluates Barker's equation from the tangent of half the angle.

**Single precision:** `f32.parabolicMeanFromTrue` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.6006498336791992`.

### `trueFromMean`

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

**Call:** `f64.trueFromMean(mean_anomaly, e)`, or `f32.trueFromMean(mean_anomaly, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `mean_anomaly` | number | same as the other vectors | finite mean anomaly | rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |

**Result:** number. True anomaly in rad; full turns are retained for an ellipse.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.trueFromMean(1, 0.5)));
```

```text
2.030806214849156
```

**Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

**Single precision:** `f32.trueFromMean` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `2.030806064605713`.

**Universal-motion helper functions**

### `stumpffC2`

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Call:** `f64.stumpffC2(psi)`, or `f32.stumpffC2(psi)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `psi` | number | none | dimensionless universal-variable argument `alpha * chi^2` | any finite value |

**Result:** number. Dimensionless helper value; at zero the value is one half.

**Errors:** It throws `OrbitError` when this happens: the input is not finite or the result overflows the selected float type. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.stumpffC2(1)));
```

```text
0.4596976941318603
```

**Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

**Single precision:** `f32.stumpffC2` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.4596976935863495`.

### `stumpffC3`

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Call:** `f64.stumpffC3(psi)`, or `f32.stumpffC3(psi)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `psi` | number | none | dimensionless universal-variable argument `alpha * chi^2` | any finite value |

**Result:** number. Dimensionless helper value; at zero the value is one sixth.

**Errors:** It throws `OrbitError` when this happens: the input is not finite or the result overflows the selected float type. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.stumpffC3(1)));
```

```text
0.1585290151921035
```

**Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

**Single precision:** `f32.stumpffC3` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.15852901339530945`.

**Describe the same path in other coordinates**

### `classicalToState`

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

**Call:** `f64.classicalToState(elements, mu)`, or `f32.classicalToState(elements, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `elements` | `Classical` object | see fields | Classical record | fields and limits in [Number types](#number-types) |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** object `State` with fields `r`, `v`. A state with position in `L` and velocity in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const elements = { p: 7000, e: 0.01, i: 0.9, raan: 1, argp: 0.5, nu: 0.3 };
console.log(JSON.stringify(f64.classicalToState(elements, 398600.4418)));
```

```text
{"r":[8.369886143306813,5735.520797650796,3896.2480293759613],"v":[-5.72891804615987,-2.797526484657252,4.170126032576705]}
```

**Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

**Single precision:** `f32.classicalToState` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"r":[8.369832992553711,5735.521484375,3896.248291015625],"v":[-5.728917598724365,-2.7975261211395264,4.170125961303711]}`.

### `stateToClassical`

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

**Call:** `f64.stateToClassical(state, mu)`, or `f32.stateToClassical(state, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `state` | `State` object | see fields | State record | fields and limits in [Number types](#number-types) |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** object `Classical` with fields `p`, `e`, `i`, `raan`, `argp`, `nu`. Classical elements with the units and principal angle ranges above.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const state = { r: [7000, 0, 0], v: [0, 7.5, 1] };
console.log(JSON.stringify(f64.stateToClassical(state, 398600.4418)));
```

```text
{"p":7037.7493495291965,"e":0.0053927642184565805,"i":0.13255153229667402,"raan":0,"argp":0,"nu":0}
```

**Method:** Uses angular momentum and the eccentricity vector.

**Single precision:** `f32.stateToClassical` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"p":7037.75,"e":0.005392789840698242,"i":0.13255153596401215,"raan":0,"argp":0,"nu":0}`.

### `equinoctialToState`

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

**Call:** `f64.equinoctialToState(elements, mu)`, or `f32.equinoctialToState(elements, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `elements` | `Equinoctial` object | see fields | Equinoctial record | fields and limits in [Number types](#number-types) |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** object `State` with fields `r`, `v`. A state with position in `L` and velocity in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const elements = { p: 7000, f: 0.01, g: 0.02, h: 0.1, k: 0.05, l: 1 };
console.log(JSON.stringify(f64.equinoctialToState(elements, 398600.4418)));
```

```text
{"r":[3738.4988347866783,5684.910144221214,772.7920459398227],"v":[-6.427590270299877,4.006379147866172,1.462313778838706]}
```

**Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

**Single precision:** `f32.equinoctialToState` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"r":[3738.49853515625,5684.91015625,772.7919921875],"v":[-6.4275898933410645,4.006378650665283,1.4623136520385742]}`.

### `stateToEquinoctial`

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

**Call:** `f64.stateToEquinoctial(state, mu)`, or `f32.stateToEquinoctial(state, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `state` | `State` object | see fields | State record | fields and limits in [Number types](#number-types) |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** object `Equinoctial` with fields `p`, `f`, `g`, `h`, `k`, `l`. Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const state = { r: [7000, 0, 0], v: [0, 7.5, 1] };
console.log(JSON.stringify(f64.stateToEquinoctial(state, 398600.4418)));
```

```text
{"p":7037.7493495291965,"f":0.0053927642184565805,"g":0,"h":0.06637297521077797,"k":0,"l":0}
```

**Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

**Single precision:** `f32.stateToEquinoctial` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"p":7037.75,"f":0.005392789840698242,"g":0,"h":0.06637297570705414,"k":0,"l":0}`.

### `classicalToEquinoctial`

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

**Call:** `f64.classicalToEquinoctial(elements)`, or `f32.classicalToEquinoctial(elements)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `elements` | `Classical` object | see fields | Classical record | fields and limits in [Number types](#number-types) |

**Result:** object `Equinoctial` with fields `p`, `f`, `g`, `h`, `k`, `l`. Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const elements = { p: 7000, e: 0.01, i: 0.9, raan: 1, argp: 0.5, nu: 0.3 };
console.log(JSON.stringify(f64.classicalToEquinoctial(elements)));
```

```text
{"p":7000,"f":0.0007073720166770291,"g":0.009974949866040545,"h":0.26099576581392286,"k":0.4064768217808253,"l":1.8}
```

**Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

**Single precision:** `f32.classicalToEquinoctial` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"p":7000,"f":0.0007073719752952456,"g":0.00997494999319315,"h":0.2609957456588745,"k":0.40647679567337036,"l":1.7999999523162842}`.

### `equinoctialToClassical`

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

**Call:** `f64.equinoctialToClassical(elements)`, or `f32.equinoctialToClassical(elements)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `elements` | `Equinoctial` object | see fields | Equinoctial record | fields and limits in [Number types](#number-types) |

**Result:** object `Classical` with fields `p`, `e`, `i`, `raan`, `argp`, `nu`. Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const elements = { p: 7000, f: 0.01, g: 0.02, h: 0.1, k: 0.05, l: 1 };
console.log(JSON.stringify(f64.equinoctialToClassical(elements)));
```

```text
{"p":7000,"e":0.022360679774997897,"i":0.22268202868192777,"raan":0.4636476090008061,"argp":0.6435011087932843,"nu":-0.10714871779409041}
```

**Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

**Single precision:** `f32.equinoctialToClassical` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"p":7000,"e":0.022360678762197495,"i":0.22268202900886536,"raan":0.46364760398864746,"argp":0.6435011625289917,"nu":-0.10714876651763916}`.

**Move a state through time**

### `propagate`

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

**Call:** `f64.propagate(state, dt, mu)`, or `f32.propagate(state, dt, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `state` | `State` object | see fields | State record | fields and limits in [Number types](#number-types) |
| `dt` | number | t | time step in `t` | finite, with either sign or zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** object `State` with fields `r`, `v`. A state with position in `L` and velocity in `L/t`, in the input frame.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const state = { r: [7000, 0, 0], v: [0, 7.5, 1] };
console.log(JSON.stringify(f64.propagate(state, 600, 398600.4418)));
```

```text
{"r":[5586.831196684403,4193.030828648108,559.070777153081],"v":[-4.542928791198423,5.9875371831538775,0.7983382910871837]}
```

**Method:** Uses the universal anomaly and Lagrange position and velocity coefficients.

**Single precision:** `f32.propagate` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"r":[5586.83154296875,4193.03076171875,559.0707397460938],"v":[-4.5429277420043945,5.987537860870361,0.7983383536338806]}`.

**Estimate the effect of a central body bulge**

### `j2Rates`

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

**Call:** `f64.j2Rates(a, e, i, mu, j2, r_eq)`, or `f32.j2Rates(a, e, i, mu, j2, r_eq)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `a` | number | L | semi-major axis in `L` | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | L | equatorial radius of the central body in `L` | finite and greater than zero |

**Result:** object `J2Rates` with fields `raan_dot`, `argp_dot`, `mean_anomaly_dot`. `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.j2Rates(7000, 0.01, 0.9, 398600.4418, 0.0010826, 6378.137)));
```

```text
{"raan_dot":-9.03602762821856e-7,"argp_dot":6.773966683374706e-7,"mean_anomaly_dot":0.0010781233152705625}
```

**Method:** Evaluates the first-order secular J2 relations.

**Single precision:** `f32.j2Rates` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"raan_dot":-9.036029382514243e-7,"argp_dot":6.773968834750121e-7,"mean_anomaly_dot":0.0010781233431771398}`.

**Plan burns**

### `hohmann`

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

**Call:** `f64.hohmann(r1, r2, mu)`, or `f32.hohmann(r1, r2, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r1` | number | L | starting circular radius in `L` | finite and greater than zero |
| `r2` | number | L | ending circular radius in `L` | finite and greater than zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** object `Hohmann` with fields `dv1`, `dv2`, `tof`. `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.hohmann(7000, 42164, 398600.4418)));
```

```text
{"dv1":2.3367957823862033,"dv2":1.4339314509179268,"tof":19178.154205709034}
```

**Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

**Single precision:** `f32.hohmann` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"dv1":2.3367955684661865,"dv2":1.4339313507080078,"tof":19178.154296875}`.

### `bielliptic`

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

**Call:** `f64.bielliptic(r1, rb, r2, mu)`, or `f32.bielliptic(r1, rb, r2, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r1` | number | L | starting circular radius in `L` | finite and greater than zero |
| `rb` | number | L | intermediate apoapsis radius in `L` | finite and greater than zero. It must be at least both `r1` and `r2` |
| `r2` | number | L | ending circular radius in `L` | finite and greater than zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** object `BiElliptic` with fields `dv1`, `dv2`, `dv3`, `tof`. `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.bielliptic(7000, 100000, 42164, 398600.4418)));
```

```text
{"dv1":2.7706983772838063,"dv2":0.8154861575466441,"dv3":-0.5721859458885347,"tof":155877.92614865105}
```

**Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

**Single precision:** `f32.bielliptic` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"dv1":2.7706985473632812,"dv2":0.8154862523078918,"dv3":-0.5721859335899353,"tof":155877.921875}`.

### `planeChange`

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

**Call:** `f64.planeChange(v, angle)`, or `f32.planeChange(v, angle)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `v` | number | L/t | speed before and after the turn in `L/t` | finite and at least zero |
| `angle` | number | rad | angle between the old and new velocity directions in rad | finite in `[0, pi]` |

**Result:** number. Nonnegative delta-v magnitude in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.planeChange(7.5, 0.1)));
```

```text
0.7496875390601749
```

**Method:** Uses the sine of half the turn angle.

**Single precision:** `f32.planeChange` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.7496875524520874`.

### `combinedPlaneChange`

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

**Call:** `f64.combinedPlaneChange(v1, v2, angle)`, or `f32.combinedPlaneChange(v1, v2, angle)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `v1` | number | L/t | speed before the burn in `L/t` | finite and at least zero |
| `v2` | number | L/t | speed after the burn in `L/t` | finite and at least zero |
| `angle` | number | rad | angle between the old and new velocity directions in rad | finite in `[0, pi]` |

**Result:** number. Nonnegative delta-v magnitude in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.combinedPlaneChange(7.5, 3.07, 0.5)));
```

```text
5.026153899847112
```

**Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

**Single precision:** `f32.combinedPlaneChange` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `5.026154041290283`.

**Move a state through time**

### `universalAnomaly`

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

**Call:** `f64.universalAnomaly(r0, rv0, alpha, dt, mu)`, or `f32.universalAnomaly(r0, rv0, alpha, dt, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r0` | number | L | starting radius in `L` | finite and greater than zero |
| `rv0` | number | L^2/t | starting position dot velocity in `L^2/t` | any finite value |
| `alpha` | number | 1/L | reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu` | any finite value |
| `dt` | number | t | time step in `t` | finite, with either sign or zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** number. Universal anomaly `chi` in `sqrt(L)`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.universalAnomaly(7000, 0, 1 / 7000, 600, 398600.4418)));
```

```text
54.115552679390774
```

**Method:** Solves the universal Kepler equation with a widening interval and bounded Newton steps.

**Single precision:** `f32.universalAnomaly` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `54.11555099487305`.

**Estimate the effect of a central body bulge**

### `sunSynchronousInclination`

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

**Call:** `f64.sunSynchronousInclination(a, e, raan_dot, mu, j2, r_eq)`, or `f32.sunSynchronousInclination(a, e, raan_dot, mu, j2, r_eq)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `a` | number | L | semi-major axis in `L` | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |
| `raan_dot` | number | rad/t | desired node longitude rate in `rad/t` | any finite value |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | L | equatorial radius of the central body in `L` | finite and greater than zero |

**Result:** number. Inclination in `[0, pi]` rad.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.sunSynchronousInclination(7000, 0.001, 0.0000001991, 398600.4418, 0.0010826, 6378.137)));
```

```text
1.7082212561979813
```

**Method:** Inverts the first-order J2 node rate with inverse cosine.

**Single precision:** `f32.sunSynchronousInclination` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `1.708221197128296`.

**Plan travel between two positions**

### `lambert`

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

**Call:** `f64.lambert(r1, r2, tof, mu, direction)`, or `f32.lambert(r1, r2, tof, mu, direction)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r1` | array of 3 numbers | L | starting position vector in `L` | three finite parts and a nonzero vector |
| `r2` | array of 3 numbers | L | ending position vector in `L` | three finite parts and a nonzero vector |
| `tof` | number | t | travel time in `t` | finite and greater than zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `direction` | number | none | travel direction | 0 for prograde, 1 for retrograde |

**Result:** object `Lambert` with fields `v1`, `v2`. `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const r1 = [7000, 0, 0];
const r2 = [0, 8000, 0];
console.log(JSON.stringify(f64.lambert(r1, r2, 1800, 398600.4418, 0)));
```

```text
{"v1":[1.1988644485956528,7.411040933614452,0],"v2":[-6.484660816912646,-0.2724843318938453,0]}
```

**Method:** Solves the universal-variable time equation in an interval below the first full revolution.

**Single precision:** `f32.lambert` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"v1":[1.1988641023635864,7.411041259765625,0],"v2":[-6.484661102294922,-0.2724844515323639,0]}`.

**Describe the same path in other coordinates**

### `classicalToDelaunay`

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

**Call:** `f64.classicalToDelaunay(elements, mu)`, or `f32.classicalToDelaunay(elements, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `elements` | `Classical` object | see fields | Classical record | fields and limits in [Number types](#number-types) |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** object `Delaunay` with fields `big_l`, `big_g`, `big_h`, `l`, `g`, `h`. Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const elements = { p: 7000, e: 0.01, i: 0.9, raan: 1, argp: 0.5, nu: 0.3 };
console.log(JSON.stringify(f64.classicalToDelaunay(elements, 398600.4418)));
```

```text
{"big_l":52825.01434750473,"big_g":52822.37303075279,"big_h":32834.913623627435,"l":0.29413168508829746,"g":0.5,"h":1}
```

**Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

**Single precision:** `f32.classicalToDelaunay` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"big_l":52825.0078125,"big_g":52822.3671875,"big_h":32834.91015625,"l":0.29413172602653503,"g":0.5,"h":1}`.

### `delaunayToClassical`

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

**Call:** `f64.delaunayToClassical(d, mu)`, or `f32.delaunayToClassical(d, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `d` | `Delaunay` object | see fields | Delaunay record | fields and limits in [Number types](#number-types) |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** object `Classical` with fields `p`, `e`, `i`, `raan`, `argp`, `nu`. Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const elements = { p: 7000, e: 0.01, i: 0.9, raan: 1, argp: 0.5, nu: 0.3 };
const d = f64.classicalToDelaunay(elements, 398600.4418);
console.log(JSON.stringify(f64.delaunayToClassical(d, 398600.4418)));
```

```text
{"p":7000.000000000001,"e":0.009999999999994836,"i":0.9000000000000001,"raan":1,"argp":0.5,"nu":0.299999999999997}
```

**Method:** Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.

**Single precision:** `f32.delaunayToClassical` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"p":6999.99951171875,"e":0.009998691268265247,"i":0.8999999761581421,"raan":1,"argp":0.5,"nu":0.29999926686286926}`.

**Find local distance, speed, and direction**

### `flightPathAngle`

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

**Call:** `f64.flightPathAngle(e, nu)`, or `f32.flightPathAngle(e, nu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `nu` | number | rad | true anomaly in rad | any finite value |

**Result:** number. Flight-path angle in rad; positive for motion away from the centre.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.flightPathAngle(0.1, 1)));
```

```text
0.07966470833162534
```

**Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

**Single precision:** `f32.flightPathAngle` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.07966471463441849`.

### `radiusAtTrue`

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

**Call:** `f64.radiusAtTrue(p, e, nu)`, or `f32.radiusAtTrue(p, e, nu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `p` | number | L | semi-latus rectum in `L` | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `nu` | number | rad | true anomaly in rad | any finite value |

**Result:** number. Radius in `L`, measured from the centre rather than the surface.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.radiusAtTrue(7000, 0.1, 1)));
```

```text
6641.175743225947
```

**Method:** Evaluates the conic radius relation.

**Single precision:** `f32.radiusAtTrue` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `6641.17626953125`.

### `speedAtTrue`

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

**Call:** `f64.speedAtTrue(p, e, nu, mu)`, or `f32.speedAtTrue(p, e, nu, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `p` | number | L | semi-latus rectum in `L` | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `nu` | number | rad | true anomaly in rad | any finite value |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** number. Speed in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.speedAtTrue(7000, 0.1, 1, 398600.4418)));
```

```text
7.979074362560751
```

**Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

**Single precision:** `f32.speedAtTrue` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `7.979074478149414`.

### `trueAtRadius`

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

**Call:** `f64.trueAtRadius(p, e, r)`, or `f32.trueAtRadius(p, e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `p` | number | L | semi-latus rectum in `L` | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `r` | number | L | required radius in `L` | finite and greater than zero |

**Result:** number. Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.trueAtRadius(7000, 0.1, 7100)));
```

```text
1.7121112689879192
```

**Method:** Inverts the conic radius relation with inverse cosine.

**Single precision:** `f32.trueAtRadius` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `1.7121113538742065`.

**Convert equinoctial longitudes**

### `meanLongitudeFromTrue`

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

**Call:** `f64.meanLongitudeFromTrue(f, g, true_longitude)`, or `f32.meanLongitudeFromTrue(f, g, true_longitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `f` | number | none | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `g` | number | none | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `true_longitude` | number | rad | true longitude in rad | any finite value |

**Result:** number. Mean longitude in `[0, 2 pi)` rad.

**Errors:** It throws `OrbitError` when this happens: a shape coordinate or longitude is not finite, or the shape is not elliptic. The `code` is `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.meanLongitudeFromTrue(0.01, 0.02, 1)));
```

```text
1.0047040796498798
```

**Method:** Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.

**Single precision:** `f32.meanLongitudeFromTrue` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `1.0047041177749634`.

### `eccentricLongitudeFromMean`

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

**Call:** `f64.eccentricLongitudeFromMean(f, g, mean_longitude)`, or `f32.eccentricLongitudeFromMean(f, g, mean_longitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `f` | number | none | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `g` | number | none | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `mean_longitude` | number | rad | mean longitude in rad | any finite value |

**Result:** number. Eccentric longitude in `[0, 2 pi)` rad.

**Errors:** It throws `OrbitError` when this happens: a shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. The `code` is `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.eccentricLongitudeFromMean(0.01, 0.02, 1)));
```

```text
0.9975542969844756
```

**Method:** Solves the longitude form of Kepler's equation with bounded Newton steps.

**Single precision:** `f32.eccentricLongitudeFromMean` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.9975543022155762`.

### `trueLongitudeFromMean`

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

**Call:** `f64.trueLongitudeFromMean(f, g, mean_longitude)`, or `f32.trueLongitudeFromMean(f, g, mean_longitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `f` | number | none | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `g` | number | none | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `mean_longitude` | number | rad | mean longitude in rad | any finite value |

**Result:** number. True longitude in `[0, 2 pi)` rad.

**Errors:** It throws `OrbitError` when this happens: a shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. The `code` is `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.trueLongitudeFromMean(0.01, 0.02, 1)));
```

```text
0.9950807973354585
```

**Method:** Solves for eccentric longitude and applies a half-angle correction.

**Single precision:** `f32.trueLongitudeFromMean` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.995080828666687`.

**Estimate the effect of a central body bulge**

### `nodalPeriod`

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

**Call:** `f64.nodalPeriod(a, e, i, mu, j2, r_eq)`, or `f32.nodalPeriod(a, e, i, mu, j2, r_eq)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `a` | number | L | semi-major axis in `L` | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | L | equatorial radius of the central body in `L` | finite and greater than zero |

**Result:** number. Node-to-node period in `t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the summed rate is not positive, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.nodalPeriod(7000, 0.01, 0.9, 398600.4418, 0.0010826, 6378.137)));
```

```text
5824.231702523614
```

**Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.

**Single precision:** `f32.nodalPeriod` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `5824.2314453125`.

### `apsidalPeriod`

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

**Call:** `f64.apsidalPeriod(a, e, i, mu, j2, r_eq)`, or `f32.apsidalPeriod(a, e, i, mu, j2, r_eq)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `a` | number | L | semi-major axis in `L` | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | L | equatorial radius of the central body in `L` | finite and greater than zero |

**Result:** number. Periapsis rotation period in `t`, using the magnitude of its rate.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.apsidalPeriod(7000, 0.01, 0.9, 398600.4418, 0.0010826, 6378.137)));
```

```text
9275488.94298574
```

**Method:** Divides a full turn by the magnitude of the periapsis argument rate.

**Single precision:** `f32.apsidalPeriod` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `9275486`.

### `sunSynchronousSemiMajorAxis`

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

**Call:** `f64.sunSynchronousSemiMajorAxis(e, i, raan_dot, mu, j2, r_eq)`, or `f32.sunSynchronousSemiMajorAxis(e, i, raan_dot, mu, j2, r_eq)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `raan_dot` | number | rad/t | desired node longitude rate in `rad/t` | any finite value |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | L | equatorial radius of the central body in `L` | finite and greater than zero |

**Result:** number. Semi-major axis in `L`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.sunSynchronousSemiMajorAxis(0.001, 1.7, 0.0000001991, 398600.4418, 0.0010826, 6378.137)));
```

```text
6878.4241340860735
```

**Method:** Inverts the first-order J2 node rate with a logarithm and exponential.

**Single precision:** `f32.sunSynchronousSemiMajorAxis` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `6878.427734375`.

**Find a position from time**

### `cr3bpMassRatio`

**In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

**Call:** `f64.cr3bpMassRatio(m1, m2)`, or `f32.cr3bpMassRatio(m1, m2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `m1` | number | see meaning | mass of the larger body in any one unit | finite and greater than zero. |
| `m2` | number | see meaning | mass of the smaller body in the same unit | finite, greater than zero and at most `m1`. |

**Result:** The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`.

**Errors:** It throws `OrbitError` when this happens: `m1` or `m2` breaks the limits above. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.cr3bpMassRatio(5.972e24, 7.342e22)));
```

```text
0.012144731052598496
```

**Method:** Divides the smaller mass by the total mass.

**Single precision:** `f32.cr3bpMassRatio` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `cr3bpAcceleration`

**In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

**Call:** `f64.cr3bpAcceleration(r, v, m)`, or `f32.cr3bpAcceleration(r, v, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r` | array | see meaning | position in distance units | three finite numbers, not at a body. |
| `v` | array | see meaning | velocity in the rotating frame | three finite numbers. |
| `m` | number | see meaning | mass ratio | finite, greater than zero and at most 1/2. |

**Result:** The acceleration `[ax, ay, az]` in the same units.

**Errors:** It throws `OrbitError` when this happens: An input breaks the limits above, or a value is not finite. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.cr3bpAcceleration([0.8, 0.1, 0.05], [0, 0.2, 0], 0.01215058560962404)));
```

```text
[-0.03759503136511938,-0.19560058200989788,-0.14780029100494893]
```

**Method:** Adds the two gravity terms, the centrifugal term and the Coriolis term.

**Single precision:** `f32.cr3bpAcceleration` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `jacobiConstant`

**In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

**Call:** `f64.jacobiConstant(r, v, m)`, or `f32.jacobiConstant(r, v, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r` | array | see meaning | position in distance units | three finite numbers, not at a body. |
| `v` | array | see meaning | velocity in the rotating frame | three finite numbers. |
| `m` | number | see meaning | mass ratio | finite, greater than zero and at most 1/2. |

**Result:** The Jacobi constant, a number without unit.

**Errors:** It throws `OrbitError` when this happens: An input breaks the limits above, or a value is not finite. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.jacobiConstant([0.8, 0.1, 0.05], [0, 0.2, 0], 0.01215058560962404)));
```

```text
3.131112590881125
```

**Method:** Evaluates the closed form of the constant.

**Single precision:** `f32.jacobiConstant` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `lagrangePoints`

**In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

**Call:** `f64.lagrangePoints(m)`, or `f32.lagrangePoints(m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `m` | number | see meaning | mass ratio | finite, greater than zero and at most 1/2. |

**Result:** The five points `l1` to `l5`, each as `[x, y, z]` in distance units.

**Errors:** It throws `OrbitError` when this happens: `m` breaks the limits above, or the search does not converge in 200 steps. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.lagrangePoints(0.01215058560962404)));
```

```text
{"l1":[0.8369151257723573,0,0],"l2":[1.1556821654448841,0,0],"l3":[-1.0050626458102783,0,0],"l4":[0.48784941439037594,0.8660254037844386,0],"l5":[0.48784941439037594,-0.8660254037844386,0]}
```

**Method:** Solves the x-axis acceleration for the three line points with Newton steps kept in a bracket.

**Single precision:** `f32.lagrangePoints` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `cr3bpAngularRate`

**In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

**Call:** `f64.cr3bpAngularRate(mu_total, a)`, or `f32.cr3bpAngularRate(mu_total, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `mu_total` | number | see meaning | summed gravity strength in `m^3/s^2` | finite and greater than zero. |
| `a` | number | see meaning | distance between the bodies in m | finite and greater than zero. |

**Result:** The angular rate in rad/s.

**Errors:** It throws `OrbitError` when this happens: An input breaks the limits above, or the result is not finite. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.cr3bpAngularRate(4.035032e14, 3.844e8)));
```

```text
0.0000026653142616375758
```

**Method:** Takes the square root of `mu_total / a^3`.

**Single precision:** `f32.cr3bpAngularRate` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `cr3bpToSi`

**In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

**Call:** `f64.cr3bpToSi(state, a, n)`, or `f32.cr3bpToSi(state, a, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `state` | record | see meaning | position and velocity in three-body units | finite numbers. |
| `a` | number | see meaning | distance between the bodies in m | finite and greater than zero. |
| `n` | number | see meaning | angular rate in rad/s | finite and greater than zero. |

**Result:** The state in m and m/s.

**Errors:** It throws `OrbitError` when this happens: An input breaks the limits above, or a value is not finite. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.cr3bpToSi({ r: [0.8, 0.1, 0.05], v: [0, 0.2, 0] }, 3.844e8, 2.665e-6)));
```

```text
{"r":[307520000,38440000,19220000],"v":[0,204.8852,0]}
```

**Method:** Multiplies each part by its unit factor.

**Single precision:** `f32.cr3bpToSi` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `cr3bpFromSi`

**In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

**Call:** `f64.cr3bpFromSi(state, a, n)`, or `f32.cr3bpFromSi(state, a, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `state` | record | see meaning | position in m and velocity in m/s | finite numbers. |
| `a` | number | see meaning | distance between the bodies in m | finite and greater than zero. |
| `n` | number | see meaning | angular rate in rad/s | finite and greater than zero. |

**Result:** The state in three-body units.

**Errors:** It throws `OrbitError` when this happens: An input breaks the limits above, or a value is not finite. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.cr3bpFromSi({ r: [3.0752e8, 3.844e7, 1.922e7], v: [0, 204.9, 0] }, 3.844e8, 2.665e-6)));
```

```text
{"r":[0.8,0.1,0.05],"v":[0,0.20001444711477454,0]}
```

**Method:** Divides each part by its unit factor.

**Single precision:** `f32.cr3bpFromSi` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `cr3bpTimeToSi`

**In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

**Call:** `f64.cr3bpTimeToSi(t, n)`, or `f32.cr3bpTimeToSi(t, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `t` | number | see meaning | time in three-body units | finite. |
| `n` | number | see meaning | angular rate in rad/s | finite and greater than zero. |

**Result:** The time in s.

**Errors:** It throws `OrbitError` when this happens: An input breaks the limits above, or the result is not finite. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.cr3bpTimeToSi(6.283185307179586, 2.665e-6)));
```

```text
2357668.0327127906
```

**Method:** Divides the time by the angular rate.

**Single precision:** `f32.cr3bpTimeToSi` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `cr3bpTimeFromSi`

**In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

**Call:** `f64.cr3bpTimeFromSi(t, n)`, or `f32.cr3bpTimeFromSi(t, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `t` | number | see meaning | time in s | finite. |
| `n` | number | see meaning | angular rate in rad/s | finite and greater than zero. |

**Result:** The time in three-body units.

**Errors:** It throws `OrbitError` when this happens: An input breaks the limits above, or the result is not finite. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.cr3bpTimeFromSi(2.358e6, 2.665e-6)));
```

```text
6.28407
```

**Method:** Multiplies the time by the angular rate.

**Single precision:** `f32.cr3bpTimeFromSi` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `stateTransitionMatrix`

**In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

**Call:** `f64.stateTransitionMatrix(state, dt, mu)`, or `f32.stateTransitionMatrix(state, dt, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `state` | record | see meaning | position in `L` and velocity in `L/t` | finite, position not zero. |
| `dt` | number | see meaning | time step in `t` | finite, may be negative. |
| `mu` | number | see meaning | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** A 6 by 6 matrix of numbers, row by row.

**Errors:** It throws `OrbitError` when this happens: An input breaks the limits above, or the propagation or an entry is not finite. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.stateTransitionMatrix({ r: [7000, 0, 0], v: [0, 7.5, 1] }, 600, 398600.4418)[3][4]));
```

```text
0.22536762311923522
```

**Method:** Takes forward derivatives of the universal-variable step with the implicit derivative of the Kepler equation.

**Single precision:** `f32.stateTransitionMatrix` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `propagateCovariance`

**In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

**Call:** `f64.propagateCovariance(state, cov, dt, mu)`, or `f32.propagateCovariance(state, cov, dt, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `state` | record | see meaning | position in `L` and velocity in `L/t` | finite, position not zero. |
| `cov` | array | see meaning | 6 by 6 covariance of the state | finite, symmetric, no negative diagonal. |
| `dt` | number | see meaning | time step in `t` | finite, may be negative. |
| `mu` | number | see meaning | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit.

**Errors:** It throws `OrbitError` when this happens: An input breaks the limits above, or an entry is not finite. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.propagateCovariance({ r: [7000, 0, 0], v: [0, 7.5, 1] }, Array.from({ length: 6 }, (_, i) => Array.from({ length: 6 }, (_, j) => (i === j ? 1e-6 : 0))), 600, 398600.4418)[0][0]));
```

```text
0.45264961426809897
```

**Method:** Multiplies the matrix, the covariance and the transposed matrix.

**Single precision:** `f32.propagateCovariance` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `propagateCovarianceWithNoise`

**In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

**Call:** `f64.propagateCovarianceWithNoise(state, cov, noise, dt, mu)`, or `f32.propagateCovarianceWithNoise(state, cov, noise, dt, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `state` | record | see meaning | position in `L` and velocity in `L/t` | finite, position not zero. |
| `cov` | array | see meaning | 6 by 6 covariance of the state | finite, symmetric, no negative diagonal. |
| `noise` | array | see meaning | 6 by 6 process noise to add | finite, symmetric, no negative diagonal. |
| `dt` | number | see meaning | time step in `t` | finite, may be negative. |
| `mu` | number | see meaning | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit.

**Errors:** It throws `OrbitError` when this happens: An input breaks the limits above, or an entry is not finite. The `code` is `invalid_input` when an input is outside its limits and `no_value` for a result that is not finite.

**Example:**

```js
console.log(JSON.stringify(f64.propagateCovarianceWithNoise({ r: [7000, 0, 0], v: [0, 7.5, 1] }, Array.from({ length: 6 }, (_, i) => Array.from({ length: 6 }, (_, j) => (i === j ? 1e-6 : 0))), Array.from({ length: 6 }, (_, i) => Array.from({ length: 6 }, (_, j) => (i === j ? 1e-6 : 0))), 600, 398600.4418)[0][0]));
```

```text
0.45265061426809894
```

**Method:** Adds the noise matrix to `M P M^T`.

**Single precision:** `f32.propagateCovarianceWithNoise` takes the same arguments. The module rounds each input to `f32` and calculates in `f32`.

### `timeOfFlight`

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

**Call:** `f64.timeOfFlight(p, e, nu1, nu2, mu)`, or `f32.timeOfFlight(p, e, nu1, nu2, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `p` | number | L | semi-latus rectum in `L` | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `nu1` | number | rad | starting true anomaly in rad | any finite value |
| `nu2` | number | rad | ending true anomaly in rad | any finite value |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** number. Time in `t`; in `[0, period)` for an ellipse, and signed for an open path.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.timeOfFlight(7000, 0.1, 0, 1, 398600.4418)));
```

```text
789.6185338986204
```

**Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

**Single precision:** `f32.timeOfFlight` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `789.6184692382812`.

### `trueAtTime`

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

**Call:** `f64.trueAtTime(p, e, nu0, dt, mu)`, or `f32.trueAtTime(p, e, nu0, dt, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `p` | number | L | semi-latus rectum in `L` | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `nu0` | number | rad | starting true anomaly in rad | any finite value |
| `dt` | number | t | time step in `t` | finite, with either sign or zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** number. True anomaly in `(-pi, pi]` rad.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails. The `code` is `invalid_input` when an input is outside its limits, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.trueAtTime(7000, 0.1, 0, 600, 398600.4418)));
```

```text
0.7689395113352656
```

**Method:** Advances mean anomaly with time and solves for true anomaly.

**Single precision:** `f32.trueAtTime` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `0.7689395546913147`.

**Plan travel between two positions**

### `lambertMulti`

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

**Call:** `f64.lambertMulti(r1, r2, tof, mu, direction, revs, right_branch)`, or `f32.lambertMulti(r1, r2, tof, mu, direction, revs, right_branch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r1` | array of 3 numbers | L | starting position vector in `L` | three finite parts and a nonzero vector |
| `r2` | array of 3 numbers | L | ending position vector in `L` | three finite parts and a nonzero vector |
| `tof` | number | t | travel time in `t` | finite and greater than zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `direction` | number | none | travel direction | 0 for prograde, 1 for retrograde |
| `revs` | number | same as the other vectors | number of full revolutions | whole number in 0 to 4294967295 |
| `right_branch` | number | none | solution side when `revs` is above 0 (`1` is the higher universal-variable solution, `0` the lower) | 0 or 1; ignored when `revs` is 0 |

**Result:** object `Lambert` with fields `v1`, `v2`. `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const r1 = [7000, 0, 0];
const r2 = [0, 8000, 0];
console.log(JSON.stringify(f64.lambertMulti(r1, r2, 20000, 398600.4418, 0, 1, 0)));
```

```text
{"v1":[-1.8422587772848542,9.18818739345385,0],"v2":[-8.03966396927212,2.9907822014665855,0]}
```

**Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `lambert`.

**Single precision:** `f32.lambertMulti` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"v1":[-1.842246651649475,9.188179969787598,0],"v2":[-8.039656639099121,2.990769624710083,0]}`.

### `lambertMinEnergy`

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

**Call:** `f64.lambertMinEnergy(r1, r2, mu, direction)`, or `f32.lambertMinEnergy(r1, r2, mu, direction)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r1` | array of 3 numbers | L | starting position vector in `L` | three finite parts and a nonzero vector |
| `r2` | array of 3 numbers | L | ending position vector in `L` | three finite parts and a nonzero vector |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `direction` | number | none | travel direction | 0 for prograde, 1 for retrograde |

**Result:** object `MinEnergy` with fields `semi_major_axis`, `tof`. A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const r1 = [7000, 0, 0];
const r2 = [0, 8000, 0];
console.log(JSON.stringify(f64.lambertMinEnergy(r1, r2, 398600.4418, 0)));
```

```text
{"semi_major_axis":6407.536453183662,"tof":2471.658365112909}
```

**Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

**Single precision:** `f32.lambertMinEnergy` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"semi_major_axis":6407.53662109375,"tof":2471.658447265625}`.

### `lambertParabolicTime`

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

**Call:** `f64.lambertParabolicTime(r1, r2, mu, direction)`, or `f32.lambertParabolicTime(r1, r2, mu, direction)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r1` | array of 3 numbers | L | starting position vector in `L` | three finite parts and a nonzero vector |
| `r2` | array of 3 numbers | L | ending position vector in `L` | three finite parts and a nonzero vector |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `direction` | number | none | travel direction | 0 for prograde, 1 for retrograde |

**Result:** number. Parabolic transfer time in `t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const r1 = [7000, 0, 0];
const r2 = [0, 8000, 0];
console.log(JSON.stringify(f64.lambertParabolicTime(r1, r2, 398600.4418, 0)));
```

```text
1006.9374781471275
```

**Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

**Single precision:** `f32.lambertParabolicTime` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `1006.9375610351562`.

**Plan burns**

### `departureDeltaV`

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

**Call:** `f64.departureDeltaV(r, v_inf, mu)`, or `f32.departureDeltaV(r, v_inf, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r` | number | L | starting circular radius in `L` | finite and greater than zero |
| `v_inf` | number | L/t | speed remaining far from the central body in `L/t` | finite and at least zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** number. Departure delta-v magnitude in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.departureDeltaV(7000, 3, 398600.4418)));
```

```text
3.539335314460442
```

**Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

**Single precision:** `f32.departureDeltaV` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `3.5393354892730713`.

### `phasing`

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

**Call:** `f64.phasing(r, phase, revs, mu)`, or `f32.phasing(r, phase, revs, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r` | number | L | circular radius in `L` | finite and greater than zero |
| `phase` | number | rad | target angular lead in rad | finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period |
| `revs` | number | same as the other vectors | temporary-orbit revolution count | whole number in 0 to 4294967295 |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** object `Hohmann` with fields `dv1`, `dv2`, `tof`. `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.phasing(7000, 0.5, 2, 398600.4418)));
```

```text
{"dv1":0.10424293909598426,"dv2":0.10424293909598426,"tof":11193.21465848149}
```

**Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

**Single precision:** `f32.phasing` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"dv1":0.10424293577671051,"dv2":0.10424293577671051,"tof":11193.21484375}`.

### `rendezvousPhaseAngle`

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

**Call:** `f64.rendezvousPhaseAngle(r1, r2, mu)`, or `f32.rendezvousPhaseAngle(r1, r2, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r1` | number | L | starting circular radius in `L` | finite and greater than zero |
| `r2` | number | L | target circular radius in `L` | finite and greater than zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** number. Target lead angle in rad, without wrapping; a negative value means the target is behind.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.rendezvousPhaseAngle(7000, 42164, 398600.4418)));
```

```text
1.7430909903677287
```

**Method:** Compares the target's circular motion during a Hohmann transfer with half a turn.

**Single precision:** `f32.rendezvousPhaseAngle` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `1.7430909872055054`.

**Move a state through time**

### `propagateJ2Secular`

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

**Call:** `f64.propagateJ2Secular(elements, dt, mu, j2, r_eq)`, or `f32.propagateJ2Secular(elements, dt, mu, j2, r_eq)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `elements` | `Classical` object | see fields | Classical record | fields and limits in [Number types](#number-types) |
| `dt` | number | t | time step in `t` | finite, with either sign or zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value |
| `r_eq` | number | L | central body equatorial radius in `L` | finite and greater than zero |

**Result:** object `Classical` with fields `p`, `e`, `i`, `raan`, `argp`, `nu`. Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists, or `no_convergence` when a search reaches its step limit. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const elements = { p: 7000, e: 0.01, i: 0.9, raan: 1, argp: 0.5, nu: 0.3 };
console.log(JSON.stringify(f64.propagateJ2Secular(elements, 600, 398600.4418, 0.0010826, 6378.137)));
```

```text
{"p":7000,"e":0.01,"i":0.9,"raan":0.9994580280751687,"argp":0.5004062957654829,"nu":0.9571896345862383}
```

**Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.

**Single precision:** `f32.propagateJ2Secular` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"p":7000,"e":0.009999999776482582,"i":0.8999999761581421,"raan":0.9994580149650574,"argp":0.5004063248634338,"nu":0.9571896195411682}`.

**Vector helpers**

### `add`

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

**Call:** `f64.add(a, b)`, or `f32.add(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `a` | array of 3 numbers | same as the other vectors | three-part vectors in the same frame and unit | no range checks |
| `b` | array of 3 numbers | same as the other vectors | three-part vectors in the same frame and unit | no range checks |

**Result:** array of 3 numbers. Three-part sum in the input unit.

**Errors:** This function throws no `OrbitError` for a valid call. Invalid numbers and overflow follow float arithmetic and can give infinity or NaN.

**Example:**

```js
console.log(JSON.stringify(f64.add([1, 2, 3], [4, 5, 6])));
```

```text
[5,7,9]
```

**Method:** Adds matching parts.

**Single precision:** `f32.add` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `[5,7,9]`.

### `sub`

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

**Call:** `f64.sub(a, b)`, or `f32.sub(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `a` | array of 3 numbers | same as the other vectors | three-part vectors in the same frame and unit | no range checks |
| `b` | array of 3 numbers | same as the other vectors | three-part vectors in the same frame and unit | no range checks |

**Result:** array of 3 numbers. Three-part difference in the input unit.

**Errors:** This function throws no `OrbitError` for a valid call. Invalid numbers and overflow follow float arithmetic and can give infinity or NaN.

**Example:**

```js
console.log(JSON.stringify(f64.sub([4, 5, 6], [1, 2, 3])));
```

```text
[3,3,3]
```

**Method:** Subtracts matching parts.

**Single precision:** `f32.sub` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `[3,3,3]`.

### `scale`

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

**Call:** `f64.scale(s, a)`, or `f32.scale(s, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `s` | number | same as the other vectors | multiplier | any float value, with the unit needed for the calculation |
| `a` | array of 3 numbers | same as the other vectors | three-part vector | any float parts in a common unit |

**Result:** array of 3 numbers. A vector whose unit is the product of the input units.

**Errors:** This function throws no `OrbitError` for a valid call. Invalid numbers and overflow follow float arithmetic and can give infinity or NaN.

**Example:**

```js
console.log(JSON.stringify(f64.scale(2, [1, 2, 3])));
```

```text
[2,4,6]
```

**Method:** Multiplies each vector part by the scalar.

**Single precision:** `f32.scale` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `[2,4,6]`.

### `dot`

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

**Call:** `f64.dot(a, b)`, or `f32.dot(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `a` | array of 3 numbers | same as the other vectors | three-part vectors in the same frame | no range checks |
| `b` | array of 3 numbers | same as the other vectors | three-part vectors in the same frame | no range checks |

**Result:** number. One number with the product of the input units.

**Errors:** This function throws no `OrbitError` for a valid call. Invalid numbers and overflow follow float arithmetic and can give infinity or NaN.

**Example:**

```js
console.log(JSON.stringify(f64.dot([1, 2, 3], [4, 5, 6])));
```

```text
32
```

**Method:** Sums the three matching-part products in a fixed order.

**Single precision:** `f32.dot` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `32`.

### `cross`

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

**Call:** `f64.cross(a, b)`, or `f32.cross(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `a` | array of 3 numbers | same as the other vectors | three-part vectors in the same frame | no range checks |
| `b` | array of 3 numbers | same as the other vectors | three-part vectors in the same frame | no range checks |

**Result:** array of 3 numbers. A perpendicular vector with the product of the input units.

**Errors:** This function throws no `OrbitError` for a valid call. Invalid numbers and overflow follow float arithmetic and can give infinity or NaN.

**Example:**

```js
console.log(JSON.stringify(f64.cross([1, 0, 0], [0, 1, 0])));
```

```text
[0,0,1]
```

**Method:** Uses the three cross-product differences in a fixed order.

**Single precision:** `f32.cross` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `[0,0,1]`.

### `norm`

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

**Call:** `f64.norm(a)`, or `f32.norm(a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `a` | array of 3 numbers | same as the other vectors | three-part vector with a common unit | no range checks |

**Result:** number. Nonnegative vector length in the input unit for finite inputs.

**Errors:** This function throws no `OrbitError` for a valid call. Invalid numbers and overflow follow float arithmetic and can give infinity or NaN.

**Example:**

```js
console.log(JSON.stringify(f64.norm([3, 4, 0])));
```

```text
5
```

**Method:** Scales by the largest part before calculating the square root.

**Single precision:** `f32.norm` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `5`.

**Plan travel with the Izzo method**

### `lambertIzzo`

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

**Call:** `f64.lambertIzzo(r1, r2, tof, mu, direction)`, or `f32.lambertIzzo(r1, r2, tof, mu, direction)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r1` | array of 3 numbers | L | starting position vector in `L` | three finite parts and a nonzero vector |
| `r2` | array of 3 numbers | L | ending position vector in `L` | three finite parts and a nonzero vector |
| `tof` | number | t | travel time in `t` | finite and greater than zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `direction` | number | none | travel direction | 0 for prograde, 1 for retrograde |

**Result:** object `Lambert` with fields `v1`, `v2`. `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the travel time is below the minimum. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const r1 = [7000, 0, 0];
const r2 = [0, 8000, 0];
console.log(JSON.stringify(f64.lambertIzzo(r1, r2, 3000, 398600.4418, 0)));
```

```text
{"v1":[3.8695123514564136,6.153466459716375,0],"v2":[-5.384283152251828,-3.1003290439918665,0]}
```

**Method:** Izzo 2015 formulation, with the root found by bisection. Accuracy falls near the parabolic transfer.

**Single precision:** `f32.lambertIzzo` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"v1":[3.8695125579833984,6.153466701507568,0],"v2":[-5.384283065795898,-3.1003291606903076,0]}`.

### `lambertIzzoMulti`

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

**Call:** `f64.lambertIzzoMulti(r1, r2, tof, mu, direction, revs, right_branch)`, or `f32.lambertIzzoMulti(r1, r2, tof, mu, direction, revs, right_branch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r1` | array of 3 numbers | L | starting position vector in `L` | three finite parts and a nonzero vector |
| `r2` | array of 3 numbers | L | ending position vector in `L` | three finite parts and a nonzero vector |
| `tof` | number | t | travel time in `t` | finite and greater than zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |
| `direction` | number | none | travel direction | 0 for prograde, 1 for retrograde |
| `revs` | number | none | number of full revolutions | whole number in 0 to 65535 |
| `right_branch` | number | none | solution side when `revs` is above 0 (`1` is the larger `x`, which is the opposite flag of `lambertMulti`) | 0 or 1 |

**Result:** object `Lambert` with fields `v1`, `v2`. `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the travel time is below the minimum. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
const r1 = [7000, 0, 0];
const r2 = [0, 8000, 0];
console.log(JSON.stringify(f64.lambertIzzoMulti(r1, r2, 20000, 398600.4418, 0, 1, 1)));
```

```text
{"v1":[-1.8422587772848469,9.188187393453846,0],"v2":[-8.039663969272116,2.9907822014665775,0]}
```

**Method:** Izzo 2015 formulation, with the root found by bisection on the selected side of the minimum travel time.

**Single precision:** `f32.lambertIzzoMulti` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns a JavaScript number. The same example with `f32` gives `{"v1":[-1.8422590494155884,9.188187599182129,0],"v2":[-8.039664268493652,2.9907824993133545,0]}`.

### `cwStateTransition`

**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

**Call:** `f64.cwStateTransition(n, t)`, or `f32.cwStateTransition(n, t)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `n` | number | rad/s | mean motion of the target in rad/s | finite and greater than zero |
| `t` | number | s | elapsed time in s | finite, may be negative |

**Result:** array of 6 arrays of 6 numbers. The matrix with the state order `x, y, z, vx, vy, vz`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.cwStateTransition(0.00113, 1700)[0][0]));
```

```text
5.029267376179494
```

**Method:** Evaluates the closed-form Clohessy-Wiltshire solution.

**Single precision:** `f32.cwStateTransition` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

### `cwPropagate`

**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

**Call:** `f64.cwPropagate(r0, v0, n, t)`, or `f32.cwPropagate(r0, v0, n, t)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r0` | array of 3 numbers | L | start position in `L` | three finite numbers |
| `v0` | array of 3 numbers | L/t | start velocity in `L/t` | three finite numbers |
| `n` | number | rad/s | mean motion of the target in rad/s | finite and greater than zero |
| `t` | number | s | elapsed time in s | finite, may be negative |

**Result:** object `State` with fields `r`, `v`. The position in `L` and the velocity in `L/t` at time `t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.cwPropagate([100, -250, 40], [0.2, -0.1, 0.05], 0.00113, 1700).r[0]));
```

```text
431.4601409587169
```

**Method:** Multiplies the transition matrix with the start state.

**Single precision:** `f32.cwPropagate` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

### `cwTwoImpulse`

**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

**Call:** `f64.cwTwoImpulse(r0, v0, n, tof)`, or `f32.cwTwoImpulse(r0, v0, n, tof)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `r0` | array of 3 numbers | L | start position in `L` | three finite numbers |
| `v0` | array of 3 numbers | L/t | start velocity in `L/t` | three finite numbers |
| `n` | number | rad/s | mean motion of the target in rad/s | finite and greater than zero |
| `tof` | number | s | flight time in s | finite and greater than zero |

**Result:** object `TwoImpulse` with fields `dv1`, `dv2`, each a vector in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.cwTwoImpulse([100, 0, 0], [0, 0, 0], 0.0011, 2000).dv1[0]));
```

```text
-0.10621234126207106
```

**Method:** Solves the position block of the transition matrix for the start velocity. A singular block gives `no_value`.

**Single precision:** `f32.cwTwoImpulse` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

### `hillDriftPerOrbit`

**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

**Call:** `f64.hillDriftPerOrbit(da)`, or `f32.hillDriftPerOrbit(da)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `da` | number | L | semi-major axis of the chaser minus that of the target in `L` | finite |

**Result:** number. Along-track drift per orbit in `L`; negative when `da` is positive.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.hillDriftPerOrbit(1)));
```

```text
-9.42477796076938
```

**Method:** Returns minus three pi times `da`.

**Single precision:** `f32.hillDriftPerOrbit` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

### `hillDriftRate`

**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

**Call:** `f64.hillDriftRate(n, da)`, or `f32.hillDriftRate(n, da)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `n` | number | rad/s | mean motion of the target in rad/s | finite and greater than zero |
| `da` | number | L | semi-major axis of the chaser minus that of the target in `L` | finite |

**Result:** number. Along-track drift rate in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.hillDriftRate(0.001, 10)));
```

```text
-0.015
```

**Method:** Returns minus one and a half times `n` times `da`.

**Single precision:** `f32.hillDriftRate` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

### `edelbaumDeltaV`

**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

**Call:** `f64.edelbaumDeltaV(v0, vf, di)`, or `f32.edelbaumDeltaV(v0, vf, di)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `v0` | number | L/t | circular speed of the start orbit in `L/t` | finite and greater than zero |
| `vf` | number | L/t | circular speed of the final orbit in `L/t` | finite and greater than zero |
| `di` | number | rad | inclination change in rad | finite in `[0, 2]` |

**Result:** number. Delta-v of the whole transfer in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.edelbaumDeltaV(7.726, 3.0747, 0.4974188368183839)));
```

```text
5.950974108260178
```

**Method:** Uses the Edelbaum formula written with `hypot`.

**Single precision:** `f32.edelbaumDeltaV` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

### `edelbaumStartYaw`

**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

**Call:** `f64.edelbaumStartYaw(v0, vf, di)`, or `f32.edelbaumStartYaw(v0, vf, di)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `v0` | number | L/t | circular speed of the start orbit in `L/t` | finite and greater than zero |
| `vf` | number | L/t | circular speed of the final orbit in `L/t` | finite and greater than zero |
| `di` | number | rad | inclination change in rad | finite in `[0, 2]` |

**Result:** number. Start yaw angle of the thrust in rad, in `[0, pi]`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.edelbaumStartYaw(7, 7, 0.5)));
```

```text
1.1780972450961724
```

**Method:** Uses `atan2` of the sine of the plane-change angle and the speed ratio term.

**Single precision:** `f32.edelbaumStartYaw` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

### `constantAccelerationTime`

**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

**Call:** `f64.constantAccelerationTime(dv, a)`, or `f32.constantAccelerationTime(dv, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `dv` | number | L/t | speed change in `L/t` | finite and at least zero |
| `a` | number | L/t^2 | acceleration in `L/t^2` | finite and greater than zero |

**Result:** number. Burn time in s when `dv` is in `L/s`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.constantAccelerationTime(3, 0.001)));
```

```text
3000
```

**Method:** Divides the speed change by the acceleration.

**Single precision:** `f32.constantAccelerationTime` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

### `oberthExcessSpeed`

**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

**Call:** `f64.oberthExcessSpeed(v_inf, dv, rp, mu)`, or `f32.oberthExcessSpeed(v_inf, dv, rp, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `v_inf` | number | L/t | excess speed before the burn in `L/t` | finite and at least zero |
| `dv` | number | L/t | burn along the velocity at periapsis in `L/t` | finite, may be negative |
| `rp` | number | L | periapsis radius in `L` | finite and greater than zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** number. Excess speed after the burn in `L/t`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.oberthExcessSpeed(0, 1, 7000, 398600.4418)));
```

```text
4.72688711632935
```

**Method:** Uses the energy equation at periapsis, written to avoid cancellation. A burn that leaves the orbit bound gives `no_value`.

**Single precision:** `f32.oberthExcessSpeed` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

### `groundTrackShift`

**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

**Call:** `f64.groundTrackShift(period, omega)`, or `f32.groundTrackShift(period, omega)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `period` | number | s | orbit period in s | finite and greater than zero |
| `omega` | number | rad/s | rotation rate of the body in rad/s | finite |

**Result:** number. Shift of the ground track per orbit in rad; west is negative.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.groundTrackShift(5400, 7.2921159e-5)));
```

```text
-0.39377425860000004
```

**Method:** Returns minus `omega` times the period.

**Single precision:** `f32.groundTrackShift` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

### `repeatGroundTrackSemiMajorAxis`

**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

**Call:** `f64.repeatGroundTrackSemiMajorAxis(revs, days, omega, mu)`, or `f32.repeatGroundTrackSemiMajorAxis(revs, days, omega, mu)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `revs` | number | none | orbits in one repeat cycle | whole number above 0 |
| `days` | number | none | body rotations in one repeat cycle | whole number above 0 |
| `omega` | number | rad/s | rotation rate of the body in rad/s | finite and greater than zero |
| `mu` | number | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

**Result:** number. Semi-major axis of the circular repeat orbit in `L`.

**Errors:** It throws `OrbitError` when this happens: an input breaks the limits above, or a calculated value is not finite. The `code` is `invalid_input` when an input is outside its limits, or `no_value` when no finite answer exists. `error.input` names the argument that is wrong. Fix that argument.

**Example:**

```js
console.log(JSON.stringify(f64.repeatGroundTrackSemiMajorAxis(15, 1, 7.2921159e-5, 398600.4418)));
```

```text
6932.385588730652
```

**Method:** Finds the period from the cycle and applies Kepler's third law.

**Single precision:** `f32.repeatGroundTrackSemiMajorAxis` takes the same arguments. The module rounds each input to `f32`, calculates in `f32`, and returns the result as JavaScript numbers.

[tleChecksum](#tlechecksum) | [parseTle](#parsetle)

These functions read mean elements. SGP4 propagation to a TEME position and velocity is unavailable because the Rust core does not provide it.

### sgp4Init

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

**Call:** `orbit.f64.sgp4Init(line1, line2, 0)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line1` | text | none | First line of the element set | 69 ASCII characters, valid check digit |
| `line2` | text | none | Second line of the element set | 69 ASCII characters, valid check digit |
| `gravity` | number | none | 0 for WGS-72, 1 for WGS-84 | 0 or 1 |

**Result:** A whole-number model handle for `sgp4Propagate`. The same lines and gravity give the same handle.

**It fails when:** A line is not valid, the recovered period is 225 minutes or more, or gravity is not 0 or 1.

**Example:**

With the satellite 5 lines of `tests/data/sgp4.tsv`, `orbit.f64.sgp4Init(line1, line2, 0)` returns a model object that holds a whole-number handle. Free it with `orbit.f64.sgp4Free(model)`. Test: `wasm/tests/sgp4.mjs`.

**Method:** Calls the Rust SGP4 initializer and keeps the model for the handle.

### sgp4Propagate

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

**Call:** `orbit.f64.sgp4Propagate(model, 0)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | number | none | Handle from `sgp4Init` | A handle that exists |
| `minutes` | number | min | Time from the element set epoch | Finite, either sign |

**Result:** x, y, z in km, then vx, vy, vz in km/s, in the TEME frame.

**It fails when:** The handle is unknown or minutes is not finite.

**Example:**

`orbit.f64.sgp4Propagate(model, 0)` returns `r` and `v`: x 7022.46529266, y -1400.08296755, z 0.03995155 km; vx 1.893841015, vy 6.405893759, vz 4.534807250 km/s (reference row of tests/data/sgp4.tsv, satellite 5, minute 0).

**Method:** Calls the Rust SGP4 propagator with the stored model.

### tleChecksum

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

**Call:** `orbit.f64.tleChecksum("1 -5-")`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line` | text | none | Text without the stored check digit | Normally 68 characters |

**Result:** A check digit from 0 to 9.

**Errors:** None for text input.

**Example:**

`orbit.f64.tleChecksum("1 -5-")` returns `8`.

**Method:** Adds decimal digits and minus signs modulo ten.

### parseTle

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

**Call:** `orbit.f64.parseTle(line1, line2)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line1`, `line2` | text | none | The two TLE lines | 69 ASCII characters each, with valid check digits and matching satellite numbers |

**Result:** A Tle record with satellite number, classification, eight-character designator (blanks kept), epoch year and day, ndot, nddot, bstar, ephemeris type, element number, inclination, node, eccentricity, argument of perigee, mean anomaly, mean motion and revolution number. Angles use degrees, mean motion uses rev/day, and bstar uses inverse Earth radii. Ndot and nddot retain the file divisions by two and six. The two-digit year cutoff is 57.

**Errors:** Invalid input for bad text. The first bad field is named. Trailing CR and LF are removed; other characters are checked as in Rust.

**Example:**

Use these line bodies and append the digit from `tleChecksum` to each:

```text
1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473
2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130
```

`orbit.f64.parseTle(line1, line2)` returns satellite number `5` and epoch year `2000`. Read them as `result.satnum` and `result.epoch_year`. Both the f64 and f32 interfaces return the same f64 parsed fields; there is no f32 parser in Rust.

**Method:** Calls the Rust fixed-column parser through WebAssembly.


## Measured numbers

Every call in the Functions section above is unchanged: plain numbers in, plain results out. Plain calls do not change. This section is only for a call where some inputs come from measurements.

For the functions that have it (the ones that take plain numbers or records of numbers, not vectors), pass `{ value, stdDev }` in place of a number, under the same function name. You can mix measured records and plain numbers in the original argument order. A plain number counts as exact (a deviation of 0). The result is a record with `value` (the same number as the plain call), `stdDev`, `gradient` and `warnings`. A function with more than one result returns one such record for each field.

```js
import { load } from '@ricemath/orbit';
const { f64 } = await load();

// Plain call, then the same call with measured inputs.
const plain = f64.trueFromMean(1.0, 0.1);
const r = f64.trueFromMean({ value: 1.0, stdDev: 0.01 }, { value: 0.1, stdDev: 0.002 });
console.log(plain.toFixed(6));
console.log(r.value.toFixed(6), r.stdDev.toFixed(6));
console.log(r.gradient.map(g => g.toFixed(6)).join(' '));
```

```text
1.179469
1.179469 0.011584
1.094108 1.903097
```

The inputs of this call are independent: no error in one input is tied to an error in another. `gradient` holds the partial derivative of the output for each real input, in argument order. For inputs that are correlated, keep the whole gradient and add the terms yourself: the variance of the output is the sum of `g[i] * g[j] * u[i] * u[j] * r[i][j]` over all input pairs, where `u` holds the deviations (in the units of the inputs) and `r` is the correlation matrix. With `r` equal to the identity matrix you get `stdDev`.

```js
const u = [0.01, 0.002], corr = [[1, 0.5], [0.5, 1]];
let variance = 0;
r.gradient.forEach((gi, i) => r.gradient.forEach((gj, j) => { variance += gi * gj * u[i] * u[j] * corr[i][j]; }));
console.log(Math.sqrt(variance).toFixed(6)); // 0.013260
```

- A result of an earlier measured call is not accepted as an input: its correlation with the other inputs would be lost. The call fails with an `OrbitError` that says so. Pass `{ value, stdDev }` and use the gradient instead.
- A deviation that is negative, infinite or NaN fails with an `OrbitError` whose `input` is `std_dev`. An input outside its range fails with the same reason as the plain call.
- When the nominal value plus or minus two deviations leaves the range of an input, the result is complete and `warnings` holds `{ kind: "near_limit", input }`. The wrapper also prints `near_limit: <input>` with `console.warn`.
- Near a seam of the function (a corner or a jump) the module checks every combination of sides. A small corner gives a `near_limit` warning and a larger deviation. A jump gives `value`, `stdDev` and `gradient` of `null` and an `unavailable` text for that output; the other outputs stay. If no output is left, the call fails with an `OrbitError`.

The guide [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side, warnings, unavailable outputs and correlated inputs. Without uncertainty nothing changes: the plain calls above stay as they are.

### Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u

## Errors

A failed call throws `OrbitError`. It extends `Error` and has four fields:

- `status`: the full numeric status. Use `status % 256` to get the kind.
- `code`: the name of the kind, as in the table.
- `input`: the argument that is wrong, or an empty string.
- `reason`: a sentence that says what is wrong.

The `STATUS` object holds the status numbers.

| Status | Code | When it is thrown |
|--------|------|-------------------|
| 0 | `ok` | Never thrown. |
| 1 | `invalid_input` | An input is outside its limits. `input` names it. |
| 2 | `no_value` | No finite answer exists for these inputs. |
| 3 | `no_convergence` | A search reached its step limit. |
| 4 | `null_pointer` | The module got an empty pointer. Report this as a fault. |
| 5 | `panic` | The module reported an internal fault. |
| 6 | `unknown_error` | An error kind that this version does not know. |
| 100 | `bad_call` | The call has the wrong argument count, an unknown function name, or a list of more than 16777216 values. |

For example, a bad second argument `e` gives status 513 (kind 1, argument 2), code `invalid_input` and input `e`. A `bad_call` has an empty `input`.

A module panic (a fault inside the module) traps as `WebAssembly.RuntimeError`. It is not an `OrbitError`.

## Number types

Plain calls take JavaScript numbers. The `F32` ending rounds each real input with
`Math.fround`, calculates in single precision, and returns single-precision numbers.
It also works on the real fields of vectors, records and matrices. Counts and
selectors stay ordinary numbers. Both precision namespaces offer these endings;
`F32` always uses single precision and `Ratio` always uses the double-precision
core for rounded results.

```js
f64.constantAccelerationTime(3, 2);       // 1.5
f64.constantAccelerationTimeF32(3, 2);    // 1.5
f64.constantAccelerationTimeRatio(3n, 2n); // { num: 3n, den: 2n }
f64.constantAccelerationTimeRatio({ num: 3n, den: 2n }, 3n); // { num: 1n, den: 2n }
f64.stumpffC2Ratio(0n);                  // 0.5
```

`Ratio` takes a `bigint` or `{ num, den }` with `bigint` parts for each real input.
You can mix them, including inside records and arrays. Each part must fit a signed
64-bit integer. A zero denominator is an error. Exact formulas return a reduced
`{ num, den }` with a positive denominator; their arithmetic uses `bigint`.
Other formulas return numbers or the ordinary result records. They reject an
integer that cannot be represented exactly as a JavaScript number, including
`2n ** 53n + 1n`. There is no separate `I64` ending: the `Ratio` ending accepts
integers directly. Host-side conversions use the existing library input layout.

Forms follow `docs/number-forms.tsv`. `add`, `sub`, `dot`, `cross` and `norm` have
no `Ratio` form: the inventory excludes exact inputs for those vector operations.
`sgp4Propagate` has neither ending because its model handle uses the existing
double-precision ABI. `sgp4Init`, `sgp4Free`, `parseTle` and `tleChecksum` manage
handles or text, so they have no real-number forms. All other numeric bindings
have every form that the inventory permits.

TypeScript names these types in `orbit.d.ts`. Every vector and record that a function returns is a frozen copy: you cannot change it.

- `Vector`: an array of three numbers, `[x, y, z]`. Its unit is the length unit of the call, or the speed unit for a velocity.
- `State`: `{ r, v }`. `r` is a position `Vector` (nonzero, in `L`). `v` is a velocity `Vector` (in `L/t`). All parts are finite.
- `Classical`: `{ p, e, i, raan, argp, nu }`. `p` is the semi-latus rectum in `L` (finite, above 0). `e` is the eccentricity (finite, 0 or more). `i` is the inclination in rad (finite, 0 to pi). `raan`, `argp` and `nu` are finite angles in rad.
- `Equinoctial`: `{ p, f, g, h, k, l }`. `p` is in `L` (finite, above 0). `f` and `g` describe the eccentricity and the direction of the periapsis. `h` and `k` describe the tilt of the plane and the direction of the node. `f`, `g`, `h` and `k` are finite and have no unit. `l` is a finite angle in rad.
- `Delaunay`: `{ big_l, big_g, big_h, l, g, h }`. `big_l` is finite and above 0, in `L^2/t`. `big_g` is in `(0, big_l]`, in `L^2/t`. `big_h` is in `[-big_g, big_g]`, in `L^2/t`. `l`, `g` and `h` are finite angles in rad.
- `Lambert`: `{ v1, v2 }`, two velocity vectors in `L/t`.
- `Hohmann`: `{ dv1, dv2, tof }`. Two speed changes in `L/t` and a time in `t`.
- `BiElliptic`: `{ dv1, dv2, dv3, tof }`. Three speed changes in `L/t` and a time in `t`.
- `J2Rates`: `{ raan_dot, argp_dot, mean_anomaly_dot }`, in `rad/t`.
- `MinEnergy`: `{ semi_major_axis, tof }`, in `L` and `t`.

`L` is your length unit and `t` is your time unit. `mu` (gravity strength) has the unit `L^3/t^2`. An inclination limit uses mathematical pi. The `f32` value of pi is above that limit, and the module rejects it.

Classical results from a state use `i` in `[0, pi]`, `raan` and `argp` in `[0, 2 pi)`, and `nu` in `(-pi, pi]`. An equatorial state gives `raan = 0`. A circular state gives `argp = 0`. Equinoctial results from a state use `l` in `[0, 2 pi)`.

A selector such as `direction` is a number: `0` is prograde and `1` is retrograde. `right_branch` is `0` or `1`. `revs` is a whole number.

## Accuracy

The test of the Rust crate compares each result with a reference value that has 60 decimal digits. The largest error, divided by `eps * scale`, is 49.92 for `f64` and 4.562 for `f32`. `eps` is the size of the smallest step of the float type. `scale` is the size of the values in that calculation. The bound of each case is `k * eps * scale`. This is not a global accuracy guarantee.

The tests of this package check that the module gives the same bits as the native build for every test case, in both precisions.

Not in this language: eccentric_from_mean_batch, true_from_mean_batch, stumpff_c2_batch, cr3bp_angular_rate_batch


## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md).

- Unreleased: this page has a section for each function, with its inputs, result, errors and an example.
- 0.1.1, 2026-12-10: first npm release of `@ricemath/orbit`. Install it to calculate two-body orbits from JavaScript or TypeScript. It uses the WebAssembly calculations with `f64` or `f32` values, in Node or in a browser.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-orbit/issues).

## Technical notes

This part is for maintainers.

- The workspace member `wasm/` (crate `ricemath-orbit-wasm`) builds the core as a WebAssembly module with a plain C ABI. It has no `wasm-bindgen`. It uses the error codes and the detail record of the C library.
- `wasm/js/orbit.js` is the wrapper. It exports `load`, `OrbitError` and `STATUS`. `orbit.d.ts` declares every member.
- Calls in one instance share mutable argument, result and error storage. Complete each call before the next. The wrapper recreates its memory views after each export call, so memory growth is safe.
- Build the module with `bash wasm/build-npm.sh`. It copies the module and the licence files into `wasm/js/`.
- Checks in `tools/gate.sh`: `wasm/tests/check-types.mjs` compares the declarations with both precision objects. `wasm/tests/replay.mjs` replays every test case through the module and compares each result bit with the native build. `wasm/tests/readme.mjs` runs each example of this page and compares its output with the block after it.
- The full ABI, the function numbers and the build steps are in [docs/wasm.md](https://github.com/ricemath/ricemath-orbit/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
