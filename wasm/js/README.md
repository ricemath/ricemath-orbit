# @ricemath/orbit

This package calculates orbital mechanics: anomalies, element conversions, propagation, J2 rates, maneuvers and Lambert solutions. Every number comes from the packaged `.wasm` file, which is built from the Rust crate ricemath-orbit. The JavaScript wrapper only moves numbers in and out of the module. The module has no imports.

## Install

```sh
npm install @ricemath/orbit
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, OrbitError } from '@ricemath/orbit';

const { f64 } = await load(); // no argument: loads the packaged orbit.wasm
console.log(f64.trueFromMean(1, 0.5)); // prints: 2.030806214849156
console.log(JSON.stringify(f64.hohmann(1, 2, 1))); // prints: {"dv1":0.15470053837925152,"dv2":0.12975651199692176,"tof":5.7714742357283875}
console.log(f64.norm([3, 4, 0])); // prints: 5
try {
  f64.trueFromMean(1, -1);
} catch (error) {
  if (error instanceof OrbitError) console.log(error.code, error.input); // prints: invalid_input e
}
```

## Example (browser)

Call `load()` with no argument. In a browser, it fetches `orbit.wasm` from the same folder as `orbit.js`.
In Node, it reads that file with `node:fs`.

A bundler can move the `.wasm` file. Then you must give the module to `load`. Pass the bytes as an `ArrayBuffer` or a typed array. Or pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/orbit';

const bytes = await (await fetch('/assets/orbit.wasm')).arrayBuffer();
const { f64 } = await load(bytes);
```

## Functions

The object that `load` returns has `f64` and `f32` members with the same functions. It also has `version`, `exports` and `functionNames`.

| Function or group | Use |
|-------------------|-----|
| `trueFromMean`, `eccentricFromMean`, `hyperbolicFromMean`, `trueFromEccentric`, `eccentricFromTrue`, `meanFromEccentric`, `trueFromHyperbolic`, `hyperbolicFromTrue`, `meanFromHyperbolic`, `trueFromParabolicMean`, `parabolicMeanFromTrue` | Convert between anomalies. |
| `stumpffC2`, `stumpffC3` | Stumpff functions. |
| `classicalToState`, `stateToClassical`, `equinoctialToState`, `stateToEquinoctial`, `classicalToEquinoctial`, `equinoctialToClassical`, `classicalToDelaunay`, `delaunayToClassical` | Convert between element sets and state vectors. |
| `propagate`, `universalAnomaly`, `timeOfFlight`, `trueAtTime` | Propagate an orbit or find a time of flight. |
| `j2Rates`, `nodalPeriod`, `apsidalPeriod`, `sunSynchronousInclination`, `sunSynchronousSemiMajorAxis`, `propagateJ2Secular` | J2 effects. |
| `hohmann`, `bielliptic`, `planeChange`, `combinedPlaneChange`, `departureDeltaV`, `phasing`, `rendezvousPhaseAngle` | Maneuvers. |
| `lambert`, `lambertMulti`, `lambertMinEnergy`, `lambertParabolicTime` | Lambert problem. |
| `flightPathAngle`, `radiusAtTrue`, `speedAtTrue`, `trueAtRadius` | Values at a true anomaly or radius. |
| `meanLongitudeFromTrue`, `eccentricLongitudeFromMean`, `trueLongitudeFromMean` | Equinoctial longitudes. |
| `add`, `sub`, `scale`, `dot`, `cross`, `norm` | Three-number vector helpers. |
| `call(name, args)` | Call a function by its module name with a list of numbers. |

## Errors

A failed call throws `OrbitError`. It has `status`, `code`, `input` and `reason`. The `STATUS` object holds the status numbers.

| Status | Code |
|--------|------|
| 0 | `ok` |
| 1 | `invalid_input` |
| 2 | `no_value` |
| 3 | `no_convergence` |
| 4 | `null_pointer` |
| 5 | `panic` |
| 6 | `unknown_error` |
| 100 | `bad_call` (wrong argument count, unknown function, or a list above 16777216 values) |

A module panic traps as `WebAssembly.RuntimeError`. It is not an `OrbitError`.

## Numbers and accuracy

All numbers are JavaScript numbers (`f64`). The `f32` members round each float input to `f32` inside the module and widen the result to a JavaScript number. Vectors are arrays of three numbers. Records use the Rust field names. Returned values are frozen copies.

Use consistent length and time units. Angles are in radians. Use one module instance for each thread.

The validation report of the Rust crate uses mpmath at 60 digits as a reference. The largest error, divided by `eps * scale`, is 49.92 for `f64` and 4.562 for `f32`. The bound of each row is `k * eps * scale`. It is not a global accuracy guarantee.

## Documentation

The full API, the ABI and the function list are in https://github.com/ricemath/ricemath-orbit/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
