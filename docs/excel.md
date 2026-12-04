# Excel add-in

## Status

Nothing is published: the Office.js add-in and its JavaScript package are private;
there is no AppSource or npm release. The XLL chain follows as a separate native Excel
binding. This document describes the Office.js add-in over the WebAssembly wrapper.

## Functions

The namespace is `ORBIT`: enter `=ORBIT.<ID>(...)` in a worksheet. All 55 functions
use double precision only (Rust `f64`); there is no Excel `f32` variant.
Choose one length unit `L` and time unit `t` throughout a calculation. For example,
km and s give `mu` in km³/s², speeds in km/s and rates in rad/s. No unit conversion
is performed. All angles are radians; dimensionless quantities have no units.

Arguments below are positional. A range is flattened row by row. Vectors contain
exactly three numbers; records contain exactly six. A vector result spills down
three cells; a record result spills across one row in the listed field order.
Keep those destination cells free. Scalars return one cell. All orbital scalar
inputs must be finite; raw vector arithmetic performs no numerical range checks.

For classical elements, use `p, e, i, raan, argp, nu`. Modified equinoctial elements
use `p, f, g, h, k, l`; states use `rx, ry, rz, vx, vy, vz`. Delaunay coordinates
use `big_l, big_g, big_h, l, g, h`. Lengths `p` and radii, and `mu`, must be positive.
Open-conic true anomalies must be inside their asymptotes: absolute value below
pi for a parabola, below `acos(-1/e)` for a hyperbola. Element-to-state calls
require a positive conic radius. State-to-element calls reject radial motion;
modified equinoctial elements are singular at inclination pi. Classical circular
states use `argp = 0`; equatorial states use `raan = 0`.

The table gives the Excel name (also its metadata id), argument units and ranges,
result layout, and corresponding Rust function. Detailed domain and numerical
rules are in the [Rust modules](../src/) and [specifications](../spec/).

| Excel name | Arguments, in order (units and ranges) | Result | Rust function |
|---|---|---|---|
| `ORBIT.TRUE_FROM_ECCENTRIC` | `eccentric_anomaly`: Eccentric anomaly in radians; any finite angle; `e`: Dimensionless eccentricity, finite in [0, 1). | True anomaly in radians, preserving the input's turns. | `true_from_eccentric` |
| `ORBIT.ECCENTRIC_FROM_TRUE` | `true_anomaly`: True anomaly in radians; any finite angle; `e`: Dimensionless eccentricity, finite in [0, 1). | Eccentric anomaly in radians, preserving the input's turns. | `eccentric_from_true` |
| `ORBIT.MEAN_FROM_ECCENTRIC` | `eccentric_anomaly`: Eccentric anomaly in radians; any finite angle; `e`: Dimensionless eccentricity, finite in [0, 1). | Mean anomaly in radians, without turn reduction. | `mean_from_eccentric` |
| `ORBIT.TRUE_FROM_HYPERBOLIC` | `hyperbolic_anomaly`: Dimensionless hyperbolic anomaly; any finite value; `e`: Dimensionless eccentricity, finite and greater than 1. | True anomaly in radians between the asymptotes, subject to endpoint rounding. | `true_from_hyperbolic` |
| `ORBIT.HYPERBOLIC_FROM_TRUE` | `true_anomaly`: Finite radians strictly between -acos(-1/e) and acos(-1/e); `e`: Finite dimensionless eccentricity greater than 1. | Dimensionless hyperbolic anomaly. | `hyperbolic_from_true` |
| `ORBIT.MEAN_FROM_HYPERBOLIC` | `hyperbolic_anomaly`: Any finite dimensionless hyperbolic anomaly; `e`: Finite dimensionless eccentricity greater than 1. | Dimensionless mean anomaly. | `mean_from_hyperbolic` |
| `ORBIT.J2_RATES` | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | One row: raan_dot, argp_dot, mean_anomaly_dot, all radians/t. | `j2_rates` |
| `ORBIT.SUN_SYNCHRONOUS_INCLINATION` | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `raan_dot`: Finite nodal rate in radians/t; either sign; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Inclination in [0, pi] radians. | `sun_synchronous_inclination` |
| `ORBIT.NODAL_PERIOD` | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Period in t. | `nodal_period` |
| `ORBIT.APSIDAL_PERIOD` | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Period in t. | `apsidal_period` |
| `ORBIT.SUN_SYNCHRONOUS_SEMI_MAJOR_AXIS` | `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `raan_dot`: Finite nodal rate in radians/t; either sign; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Semi-major axis in L. | `sun_synchronous_semi_major_axis` |
| `ORBIT.ECCENTRIC_FROM_MEAN` | `mean_anomaly`: Any finite mean anomaly in radians; `e`: Finite dimensionless eccentricity in [0, 1). | Eccentric anomaly in radians, preserving turns. | `eccentric_from_mean` |
| `ORBIT.HYPERBOLIC_FROM_MEAN` | `mean_anomaly`: Any finite dimensionless hyperbolic mean anomaly; `e`: Finite dimensionless eccentricity greater than 1. | Dimensionless hyperbolic anomaly. | `hyperbolic_from_mean` |
| `ORBIT.TRUE_FROM_PARABOLIC_MEAN` | `mean_anomaly`: Any finite dimensionless Barker mean anomaly. | True anomaly in radians. | `true_from_parabolic_mean` |
| `ORBIT.PARABOLIC_MEAN_FROM_TRUE` | `true_anomaly`: Finite radians with absolute value below mathematical pi. | Dimensionless Barker mean anomaly. | `parabolic_mean_from_true` |
| `ORBIT.TRUE_FROM_MEAN` | `mean_anomaly`: Finite; radians for an ellipse, dimensionless for hyperbola or Barker parabola; `e`: Finite nonnegative dimensionless eccentricity. | True anomaly in radians; ellipse preserves turns. | `true_from_mean` |
| `ORBIT.TIME_OF_FLIGHT` | `p`: Finite positive semi-latus rectum in L; `e`: Finite nonnegative dimensionless eccentricity; `nu1`: Finite radians; strictly between asymptotes for an open conic; `nu2`: Finite radians; strictly between asymptotes for an open conic; `mu`: Finite and positive, in L^3/t^2. | Flight time in t; ellipse in [0, period). | `time_of_flight` |
| `ORBIT.TRUE_AT_TIME` | `p`: Finite positive semi-latus rectum in L; `e`: Finite nonnegative dimensionless eccentricity; `nu0`: Finite radians; strictly between asymptotes for an open conic; `dt`: Any finite time step in t, including negative; `mu`: Finite and positive, in L^3/t^2. | True anomaly in (-pi, pi] radians. | `true_at_time` |
| `ORBIT.HOHMANN` | `r1`: Finite and positive, in L; `r2`: Finite and positive, in L; `mu`: Finite and positive, in L^3/t^2. | One row: dv1, dv2 in L/t (signed), tof in t. | `hohmann` |
| `ORBIT.BIELLIPTIC` | `r1`: Finite and positive, in L; `rb`: Finite positive radius in L, at least max(r1, r2); `r2`: Finite and positive, in L; `mu`: Finite and positive, in L^3/t^2. | One row: dv1, dv2, dv3 in L/t (signed), tof in t. | `bielliptic` |
| `ORBIT.PLANE_CHANGE` | `v`: Finite nonnegative speed in L/t; `angle`: Finite angle in [0, f64 pi] radians. | Burn magnitude in L/t. | `plane_change` |
| `ORBIT.COMBINED_PLANE_CHANGE` | `v1`: Finite nonnegative speed in L/t; `v2`: Finite nonnegative speed in L/t; `angle`: Finite angle in [0, f64 pi] radians. | Burn magnitude in L/t. | `combined_plane_change` |
| `ORBIT.DEPARTURE_DELTA_V` | `r`: Finite and positive, in L; `v_inf`: Finite nonnegative speed in L/t; `mu`: Finite and positive, in L^3/t^2. | Burn magnitude in L/t. | `departure_delta_v` |
| `ORBIT.PHASING` | `r`: Finite and positive, in L; `phase`: Finite target lead in radians, absolute value below 2 pi; `revs`: Dimensionless whole revolution count in [1, 4294967295]; `mu`: Finite and positive, in L^3/t^2. | One row: dv1, dv2 burn magnitudes in L/t, tof in t. | `phasing` |
| `ORBIT.RENDEZVOUS_PHASE_ANGLE` | `r1`: Finite and positive, in L; `r2`: Finite and positive, in L; `mu`: Finite and positive, in L^3/t^2. | Target lead in radians, without wrapping. | `rendezvous_phase_angle` |
| `ORBIT.STUMPFF_C2` | `psi`: Any finite dimensionless value, including zero. | Dimensionless coefficient. | `stumpff_c2` |
| `ORBIT.STUMPFF_C3` | `psi`: Any finite dimensionless value, including zero. | Dimensionless coefficient. | `stumpff_c3` |
| `ORBIT.ADD` | `a`: Range of three numbers, row by row; same units and frame as b; no range check; `b`: Range of three numbers, row by row; same units and frame as a; no range check. | Column of x, y, z, in the input units. | `add` |
| `ORBIT.SUB` | `a`: Range of three numbers, row by row; same units and frame as b; no range check; `b`: Range of three numbers, row by row; same units and frame as a; no range check. | Column of x, y, z, in the input units. | `sub` |
| `ORBIT.SCALE` | `s`: Scalar in any units; no range check; `a`: Range of three numbers, row by row; any units; no range check. | Column of x, y, z, in the product of the scalar and vector units. | `scale` |
| `ORBIT.DOT` | `a`: Three numbers, row by row; shared frame; no numerical range check; `b`: Three numbers, row by row; shared frame; no numerical range check. | Product of the input units. | `dot` |
| `ORBIT.CROSS` | `a`: Three numbers, row by row; shared frame; no numerical range check; `b`: Three numbers, row by row; shared frame; no numerical range check. | Column x, y, z in the product of input units. | `cross` |
| `ORBIT.NORM` | `a`: Three numbers, row by row; shared frame; no numerical range check. | Length in the input units. | `norm` |
| `ORBIT.CLASSICAL_TO_STATE` | `elements`: Six numbers, row by row: p positive in L, e nonnegative dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: rx, ry, rz in L, vx, vy, vz in L/t. | `classical_to_state` |
| `ORBIT.STATE_TO_CLASSICAL` | `state`: Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: p in L, e dimensionless, i in [0, pi], raan and argp in [0, 2 pi), nu in (-pi, pi], radians. | `state_to_classical` |
| `ORBIT.CLASSICAL_TO_DELAUNAY` | `elements`: Six numbers, row by row: p positive in L, e in [0, 1) dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: big_l, big_g, big_h in L^2/t, l, g, h in radians. | `classical_to_delaunay` |
| `ORBIT.DELAUNAY_TO_CLASSICAL` | `d`: Six finite numbers, row by row: big_l > 0, 0 < big_g <= big_l, abs(big_h) <= big_g in L^2/t; l, g, h in radians; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: p in L, e dimensionless, i, raan, argp, nu in radians. | `delaunay_to_classical` |
| `ORBIT.FLIGHT_PATH_ANGLE` | `e`: Finite nonnegative dimensionless eccentricity; `nu`: Finite true anomaly in radians; inside asymptotes. | Flight-path angle in radians. | `flight_path_angle` |
| `ORBIT.RADIUS_AT_TRUE` | `p`: Finite positive length in L; `e`: Finite nonnegative dimensionless eccentricity; `nu`: Finite true anomaly in radians; inside asymptotes. | Radius in L. | `radius_at_true` |
| `ORBIT.SPEED_AT_TRUE` | `p`: Finite positive length in L; `e`: Finite nonnegative dimensionless eccentricity; `nu`: Finite true anomaly in radians; inside asymptotes; `mu`: Finite positive gravitational parameter in L^3/t^2. | Speed in L/t. | `speed_at_true` |
| `ORBIT.TRUE_AT_RADIUS` | `p`: Finite positive length in L; `e`: Finite nonnegative dimensionless eccentricity; `r`: Finite positive length in L. | True anomaly in [0, pi] radians; circle or unreachable radius gives an error. | `true_at_radius` |
| `ORBIT.EQUINOCTIAL_TO_STATE` | `elements`: Six finite numbers, row by row: p positive in L, f, g, h, k dimensionless, l in radians; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: rx, ry, rz in L, vx, vy, vz in L/t. | `equinoctial_to_state` |
| `ORBIT.STATE_TO_EQUINOCTIAL` | `state`: Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: p in L, f, g, h, k dimensionless, l in [0, 2 pi) radians. | `state_to_equinoctial` |
| `ORBIT.CLASSICAL_TO_EQUINOCTIAL` | `elements`: Six numbers, row by row: p positive in L, e nonnegative dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite. | One row: p in L, f, g, h, k dimensionless, l in radians without reduction. | `classical_to_equinoctial` |
| `ORBIT.EQUINOCTIAL_TO_CLASSICAL` | `elements`: Six finite numbers, row by row: p positive in L, f, g, h, k dimensionless, l in radians. | One row: p in L, e dimensionless, i in [0, pi], raan and argp in [0, 2 pi), nu in (-pi, pi], radians. | `equinoctial_to_classical` |
| `ORBIT.MEAN_LONGITUDE_FROM_TRUE` | `f`: Finite dimensionless e cos(argp + raan); hypot(f, g) < 1; `g`: Finite dimensionless e sin(argp + raan); hypot(f, g) < 1; `true_longitude`: Finite true longitude in radians. | Mean longitude in [0, 2 pi) radians. | `mean_longitude_from_true` |
| `ORBIT.ECCENTRIC_LONGITUDE_FROM_MEAN` | `f`: Finite dimensionless component; hypot(f, g) < 1; `g`: Finite dimensionless component; hypot(f, g) < 1; `mean_longitude`: Finite mean longitude in radians. | Eccentric longitude in [0, 2 pi) radians. | `eccentric_longitude_from_mean` |
| `ORBIT.TRUE_LONGITUDE_FROM_MEAN` | `f`: Finite dimensionless component; hypot(f, g) < 1; `g`: Finite dimensionless component; hypot(f, g) < 1; `mean_longitude`: Finite mean longitude in radians. | True longitude in [0, 2 pi) radians. | `true_longitude_from_mean` |
| `ORBIT.LAMBERT` | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `tof`: Finite positive flight time in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. | `lambert` |
| `ORBIT.LAMBERT_MULTI` | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `tof`: Finite positive flight time in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde; `revs`: Dimensionless whole revolution count in [0, 4294967295]; `right_branch`: Dimensionless selector: 0 smaller root, 1 larger root; either for zero revolutions. | One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. | `lambert_multi` |
| `ORBIT.LAMBERT_MIN_ENERGY` | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | One row: semi_major_axis in L, tof in t. | `lambert_min_energy` |
| `ORBIT.LAMBERT_PARABOLIC_TIME` | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | Flight time in t. | `lambert_parabolic_time` |
| `ORBIT.UNIVERSAL_ANOMALY` | `r0`: Finite positive length in L; `rv0`: Finite position dot velocity in L^2/t; `alpha`: Finite reciprocal semi-major axis in 1/L; `dt`: Finite signed time step in t; `mu`: Finite positive gravitational parameter in L^3/t^2. | Universal anomaly in sqrt(L). | `universal_anomaly` |
| `ORBIT.PROPAGATE` | `state`: Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t; `dt`: Finite signed time step in t; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: rx, ry, rz in L, vx, vy, vz in L/t. | `propagate` |
| `ORBIT.PROPAGATE_J2_SECULAR` | `elements`: Six numbers, row by row: p positive in L, e in [0, 1) dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite; `dt`: Finite signed time step in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `j2`: Finite dimensionless J2 of either sign; `r_eq`: Finite positive length in L. | One row: p in L, e dimensionless, i, raan, argp, nu in radians; node/periapsis in [0, 2 pi), nu in (-pi, pi]. | `propagate_j2_secular` |

## Errors

| Cause | Cell | Hover message |
|---|---|---|
| Core `InvalidInput` | `#NUM!` | Identifies the input field and reason. |
| Core `NoValue` | `#NUM!` | Describes why valid inputs have no finite result. |
| Core `NoConvergence` | `#VALUE!` | Gives the solver failure reason. |
| Wrapper `bad_call`, malformed range or invalid integer selector | `#VALUE!` | Describes the expected shape or integer range. |
| Other `OrbitError` status | `#VALUE!` | Preserves the wrapper error message. |

The shared runtime creates `CustomFunctions.Error` with the mapped code and the
original `OrbitError.message`. Hover over an error cell to read that message,
including the input field when present. Input checks report the first failure.
`#N/A` is supported by the registration error factory but is not emitted by the
current dispatch mapping. Unexpected JavaScript exceptions and WebAssembly traps
pass through; they are not converted to orbital errors by the add-in.

## How it works

The manifest uses the shared runtime page `excel/src/functions.html`, which loads
Office.js and the compiled `register.js` ES module. On `Office.onReady`, registration
fetches the adjacent `ricemath_orbit_wasm.wasm`, calls `load` and `setEngine`, sets
the Office error factory, and associates every uppercase id with its function.
The page uses a long-lived shared runtime; a workbook host must support both
`CustomFunctionsRuntime` and `SharedRuntime` 1.1 as declared by the manifest.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the `@customfunction`, `@param` and return types in `excel/src/functions.ts`.
Do not edit generated metadata by hand. The `functions-json --check` command
compares it with those comments. The manifest uses the metadata for Excel names,
argument descriptions and scalar/matrix shapes.

Every calculation calls the f64 member of [the private wasm wrapper](wasm.md).
Ranges are reshaped at the Excel boundary; the wrapper copies Rust results without
changing their bits. The core uses `libm` for transcendental math and performs no
allocation. The JavaScript and WebAssembly boundaries use their own storage.
The Node replay verifies equal bits against native fixture replay for all 55 f64
functions, including error mapping and spill shapes. The add-in adds no runtime
dependency beyond Office.js and the local wrapper/module assets.

## Build and sideload

Owner steps (not run by the gate): use an Excel host that supports the manifest's
requirements, a trusted local HTTPS certificate, and the host tools listed below.
These steps load a local development add-in; they do not publish it.

1. If needed, install the Rust target with `rustup target add wasm32-unknown-unknown`.
   Build the module and copy it to the path expected by the add-in builder:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-orbit-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm target/wasm/ricemath_orbit_wasm.wasm
   ```

2. From the repository root, with `tsc` on `PATH`, build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build checks the manifest and metadata, compiles TypeScript, preserves
   wrapper import paths, and copies the runtime page, metadata, manifest and wasm.
   If it prints `SKIPPED: wasm module is not built`, complete step 1 and rebuild.

3. Serve `target/excel/dist` as the HTTPS web root on `localhost:3000`, using an
   owner-provided HTTPS server and a certificate trusted by the Excel host.
   The URLs in `excel/manifest.xml` are sideload placeholders. They refer to
   `/excel/src/functions.html`, `/excel/src/register.js` and
   `/excel/generated/functions.json` under that root. The wasm file must be
   available at `/excel/src/ricemath_orbit_wasm.wasm`; keep the directory layout.

4. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Allow the runtime page to load, then
   enter `=ORBIT.STUMPFF_C2(0)`; the cell should show `0.5`.
   The gate does not launch Excel or check HTTPS trust or host availability.

5. `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an
   optional online owner check with that tool installed separately. The gate's
   offline manifest check verifies XML structure, namespace, resource ids and
   local placeholder resources; it does not replace the online validation.

## Lint and tests

The owner installs host tools outside the repository (never in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can override that host tool prefix. Node 22 or later with
`--experimental-strip-types` runs the erasable TypeScript directly. No npm install
or Excel session is part of the gate. Run the project check from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The gate's Excel steps are:

- `functions-json --check`: generated metadata matches the JSDoc.
- `tsc --strict --noEmit`: checks the runtime and, with `@types/node`, test types.
- ESLint with typescript-eslint strict rules, and `prettier --check excel`.
  Exceptions use only `// eslint-disable-next-line <rule> -- <reason>`.
- `node excel/tools/addin.mjs check-manifest`: offline manifest checks.
- `node --experimental-strip-types --test excel/tests/*.test.ts`: Node tests with
  `RICEMATH_ORBIT_WASM` pointing to the built module and `RICEMATH_ORBIT_RESULTS`
  to native fixture replay. Tests cover every binding, f64 bits, shapes, invalid
  selectors, error mapping, metadata drift, runtime registration and build assets.
  The documentation test runs the example, compares each output line with the
  block below, checks the embedded source, and requires every metadata id.
- `node excel/tools/addin.mjs build target/excel/dist`: verifies the add-in build.

Missing optional host tools are reported as `SKIPPED:`; the Node tests require
Node and the wasm target. A successful complete gate ends with `GATE GREEN`.
After building the module, run just the documentation checks with:

```sh
RICEMATH_ORBIT_WASM="$PWD/target/wasm/ricemath_orbit_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

The [checked Node example](../excel/examples/example.ts) loads the module from its
first argument and calls the Excel bindings after `setEngine`. Five valid formulas
cover Kepler, Stumpff, classical, maneuver and J2 modules. Inputs use normalized
length and time units. The last formula assumes A1 contains 3 and A2 contains 4;
its two-cell range deliberately fails the three-number vector requirement.
Numbers are printed with 12 significant digits. Each spilled row is shown on one
line with spaces between cells; Excel displays those cells separately and uses the
worksheet's number format. Error text after the cell code represents its hover
message. Run from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_orbit_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (12 significant digits; spilled cells separated by spaces)
=ORBIT.TRUE_FROM_MEAN(1,0.5) | 2.03080621485
=ORBIT.STUMPFF_C2(0) | 0.500000000000
=ORBIT.RADIUS_AT_TRUE(2,0.5,0) | 1.33333333333
=ORBIT.HOHMANN(1,2,1) | 0.154700538379  0.129756511997  5.77147423573
=ORBIT.J2_RATES(1,0,0,1,0.001,1) | -0.00150000000000  0.00300000000000  1.00150000000
=ORBIT.TRUE_FROM_MEAN(0,-1) | #NUM!: invalid_input (e): must be finite and at least 0
=ORBIT.NORM(A1:A2) | #VALUE!: bad_call: expected a range of three numbers
```

The complete source, kept equal to the file by `excel/tests/docs.test.ts`:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/orbit.js";
import { setEngine } from "../src/engine.ts";
import * as orbit from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: example.ts <ricemath_orbit_wasm.wasm>");
setEngine(await load(readFileSync(modulePath)));

type Cell = number | number[][];
function display(value: Cell): string {
  if (typeof value === "number") return value.toPrecision(12);
  return value.map((row: number[]): string => row.map(display).join("  ")).join("; ");
}
function print(formula: string, calculate: () => Cell): void {
  try {
    console.log(`${formula} | ${display(calculate())}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/u.test(error.message)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Result (12 significant digits; spilled cells separated by spaces)");
print("=ORBIT.TRUE_FROM_MEAN(1,0.5)", (): Cell => orbit.true_from_mean(1, 0.5));
print("=ORBIT.STUMPFF_C2(0)", (): Cell => orbit.stumpff_c2(0));
print("=ORBIT.RADIUS_AT_TRUE(2,0.5,0)", (): Cell => orbit.radius_at_true(2, 0.5, 0));
print("=ORBIT.HOHMANN(1,2,1)", (): Cell => orbit.hohmann(1, 2, 1));
print("=ORBIT.J2_RATES(1,0,0,1,0.001,1)", (): Cell => orbit.j2_rates(1, 0, 0, 1, 0.001, 1));
print("=ORBIT.TRUE_FROM_MEAN(0,-1)", (): Cell => orbit.true_from_mean(0, -1));
print("=ORBIT.NORM(A1:A2)", (): Cell => orbit.norm([[3], [4]]));
```
