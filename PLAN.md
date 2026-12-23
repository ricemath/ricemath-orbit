# PLAN: ricemath-orbit

Status 2026-12-01: all rows of release 0.1 are done. Release 0.1.0 is ready for the owner;
the owner publishes. Nothing is published. Plan source: the owner's `ricemathplan` directory
(domains/astro-astronomy-astrodynamics.md row ASTRO-2; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Scope of release 0.1

Two-body (Kepler) motion, for `f32` and `f64`:

- Anomalies: true, eccentric and mean anomaly of the ellipse; true, hyperbolic and mean anomaly of the
  hyperbola (the seed); the Stumpff functions `c2` and `c3` (the seed).
- Kepler solvers: the eccentric anomaly from the mean anomaly (ellipse), the hyperbolic anomaly from the
  mean anomaly, the parabola (Barker's equation, both ways) and the true anomaly from the mean anomaly for
  every conic.
- Universal variables: the universal anomaly from the time, and the propagation of a state by a time step
  (f and g functions), for every conic.
- Element sets: state to and from the classical elements (with the semi-latus rectum `p`, so the parabola
  is included) and the modified equinoctial elements (`p f g h k l`, no singularity at `e = 0` or `i = 0`),
  and the conversions between the two sets.
- Lambert: the transfer without a full revolution, universal-variable method, both directions.
- Maneuvers: Hohmann and bi-elliptic transfers between circular orbits, simple and combined plane changes.
- `J2`: the first-order secular rates of the node, the periapsis and the mean anomaly, and the
  sun-synchronous inclination.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate; dependency `libm` only, no dev-dependency; lint
standard v1 (`tools/lint/`, section "Lint standard" of `AGENTS.md`).

Adjustments to the plan row ASTRO-2 (2026-12-01, the seed's recommendation; the owner may change them):

1. Lambert: one method in 0.1, the universal-variable method (bisection on `psi`, no full revolution). The
   plan names Izzo and Gooding; neither paper was read in the seed session, and the universal-variable
   method needs only the relations already in the crate (`stumpff`). Izzo's method and the multi-revolution
   cases are a later release.
2. "All element sets" is the classical and the modified equinoctial set in 0.1. Other sets (Delaunay,
   flight-path angles) are later. The two-line element parser (`tle`) and near-Earth SGP4 propagator (`sgp4`) are built.
   SGP4 supports only recovered periods below 225 minutes and returns TEME km and km/s;
   deep-space SDP4 is unsupported (see `docs/expansion/x09-further-element-sets-two-lin.md`).
3. No Cowell propagation with pluggable perturbations and no porkchop grid in 0.1: Cowell needs an ODE
   integrator (the `ricemath-ode` crate is seeded at the same time; this crate may not depend on it), and a
   porkchop grid needs a caller buffer or an allocation. Both are a later release on top of 0.1.
4. The parabola is in the Kepler solvers (Barker) and in the universal-variable functions; the classical
   elements use `p`, so `e = 1` is a valid input of `classical_to_state`.
5. No independent astrodynamics package is a validation route: poliastro is not installed where the
   fixtures were made, and Vallado was not read. Route S (an independent mpmath calculation, for the
   propagation the numerical integration of the two-body equations with `mpmath.odefun`) takes its place.

Later, not in 0.1: Izzo and Gooding Lambert with multiple revolutions, Cowell propagation with
perturbations, porkchop grids, more element sets, mean/osculating conversions, the Python package (its own
repository), other languages, a comparison with poliastro or published test cases, the platform
matrix of the owner decision of 2026-11-28.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float` (`src/float.rs`), implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `TAU`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`), `From<u16>` for small integers, `to_f64`, and the operations the functions need. All transcendental operations go through `libm`. |
| C2 | Units: the crate is unit-neutral. All lengths in one unit `L`, all times in one unit `t`; `mu` in `L^3 / t^2`, speeds in `L / t`, rates in `1 / t`, angles in radians. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`, `NoConvergence { reason }`. Inputs are checked first, in the order of the arguments (each stub doc lists its rules); the name is the argument or field name (`"r"`, `"v"`, `"r1"`, `"r2"` for a vector). `NoValue`: the inputs are valid but no value exists (beyond an asymptote, `h = 0`, collinear Lambert positions, a result above the largest value of the type). `NoConvergence`: the step limit of a solver. Helpers: `crate::error::{invalid, no_value, check_finite, check_elliptic_e, check_hyperbolic_e, value}`. |
| C4 | Free functions in one public module per row (`anomaly`, `stumpff`, `vector` in the seed; `kepler`, `propagate`, `classical`, `equinoctial`, `lambert`, `maneuver`, `j2`). Every function name is unique in the crate, so the crate root can re-export all of them. The seed re-exports its own functions; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| C5 | Types (`src/types.rs`, plain `Copy` structs with public fields): `State { r, v }`, `Classical { p, e, i, raan, argp, nu }`, `Equinoctial { p, f, g, h, k, l }`, `Lambert { v1, v2 }`, `Hohmann { dv1, dv2, tof }`, `BiElliptic { dv1, dv2, dv3, tof }`, `J2Rates { raan_dot, argp_dot, mean_anomaly_dot }`, and `#[non_exhaustive] enum Direction { Prograde, Retrograde }`. A burn is a signed speed change along the motion (negative = braking). |
| C6 | Element conventions: `i` in `[0, pi]` by `atan2(hypot(hx, hy), hz)`; `raan = 0` when the node vector is zero (equatorial), `argp = 0` when `e = 0` (circular); `raan`, `argp` and `l` in `[0, 2 pi)`, `nu` in `(-pi, pi]`. Equinoctial: `h = tan(i/2) cos(raan)`, `k = tan(i/2) sin(raan)`, `l = raan + argp + nu` (undefined at `i = pi`: `NoValue`). |
| C7 | `vector` (`add`, `sub`, `scale`, `dot`, `cross`, `norm`): the operation order is fixed (no fused multiply-add), `norm` scales by the largest part (no overflow). |
| C8 | Stable forms of the anomaly functions and the Kepler solvers (seed and row `KEPLER-EQUATION`): `beta = e / (1 + sqrt((1 - e)(1 + e)))` and `nu = E + 2 atan2(beta sin E, (1 - beta) + 2 beta sin^2(E/2))` (the turns are kept); `M = (1 - e) E + e (E - sin E)` with the series of `E - sin E` for `|E| <= 1` (no cancellation at `e` near 1); the half-angle forms of the Stumpff functions with their series for `|psi| <= 1`; Kepler solvers: range reduction, then safeguarded Newton steps from the side where the function is convex (no overshoot), residuals in the stable form. |
| C9 | Universal propagation (row `UNIVERSAL-PROPAGATION`): the universal Kepler equation in `chi` with a doubling bracket and safeguarded Newton steps; the stable `g = chi (r0 (1 - psi c3) + (rv0 / sqrt(mu)) chi c2) / sqrt(mu)`. |
| C10 | Lambert (row `LAMBERT-UNIVERSAL`): `A = tm sqrt(2 n1 n2) cos(theta / 2)` with `theta = atan2(|r1 x r2|, r1 . r2)`; `psi` by an Illinois bisection of the time equation on `(-inf, 4 pi^2)`. |
| C11 | Maneuvers (row `TRANSFERS-AND-PLANE-CHANGES`): each difference of two square roots as a quotient; the combined plane change as `hypot(v1 - v2, 2 sqrt(v1 v2) sin(angle / 2))`. |
| C12 | `J2` (row `J2-SECULAR-RATES`): first-order secular rates, `K = 3 n J2 (r_eq / p)^2 / 2`; the sun-synchronous inclination is `acos(-raan_dot / K)`. |
| C13 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`), `scale = |o| + sum_i |a_i do/da_i|` (the condition of the result for a relative rounding of each input; central differences of route O at 60 digits). `k` is 32 for closed forms (anomaly conversions, Stumpff, Barker, plane changes, Hohmann, bi-elliptic, `J2`), 64 for solvers and compound element functions (Kepler solvers, `true_from_mean`, `universal_anomaly`, classical to and from equinoctial), 128 for the state functions and Lambert. A scale-0 row must give `o` exactly. The factors are not measured by a float mirror of the methods (see "Not measured"). Some textbook forms fail the bounds (the list under "Sources and validation routes"; `tests/replay_guard.rs` holds the Stumpff cases). |
| C14 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 28 functions, columns `function variant a1 .. a8 error o scale k x`. The variant is `-` for a scalar result, the field name for a struct result, and `prograde/<field>` or `retrograde/<field>` for Lambert. The f32 file has its own rounded inputs (a value that rounds to an invalid input becomes an error row). Input error rows for every argument. A case whose angle result is within `1e-6` of a wrap edge is left out (it could round to either side). |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the relations of the two-body problem. Each spec cites the sources that the plan names (Vallado; Izzo for
Lambert; poliastro) with `read: none` and no locator. No code of another astrodynamics library was read or
copied (`PROVENANCE.md`). mpmath, numpy and scipy were called for values only; their source was not read.

| Route | What | Where |
|---|---|---|
| O | The defining relations in mpmath at 60 digits; each equation solved by an mpmath bisection to full precision (Kepler, universal Kepler, Lambert time equation) | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: `mpmath.quad` of `dM/dE` and of the integral forms of the Stumpff functions; the forward map of the solved root; the numerical integration of the two-body equations with `mpmath.odefun` at 35 digits for arcs up to 2 radians of mean motion and `|dt| <= 2` (the element route, Kepler's equation of the conic, for longer arcs); the classical elements through the equinoctial set and back; the propagation residual of the Lambert solution; vis-viva with `mpmath.quad` of the half periods; the Lagrange planetary equations with the orbit average of the `J2` disturbing function (`mpmath.quad`, `mpmath.diff`). The generator stops when O and S differ by more than `1e-30` of the scale (`1e-25` for the integration) | the generator only |
| X | numpy float64 of the textbook forms, `scipy.optimize.brentq` for the equations, `scipy.integrate.solve_ivp` (DOP853) for the propagation: a coarse check (an `x` farther than `1e-6` scale from `o` is dropped) | the `x` column |
| P | Properties: round trips, oddness and turns of the anomaly maps, conservation of energy and angular momentum, `f gdot - fdot g = 1`, the equatorial and circular rules, swap and limit relations of the maneuvers, the sign change of the node rate at `i = pi/2` | `tests/common/`, the test files |

Hard cases in the fixtures: `e = 1 - 2^-30` and `1 - 2^-52` with anomalies `1e-9` and `1e-12`; `e = 1 + 2^-30` (hyperbola near the parabola); `psi = 1 + 2^-20` (the
Stumpff series edge) and `psi = -5.2e5` (near the overflow); the near-parabolic and the radial states;
`dt` from `1e-9` periods to 600 periods and negative; a Lambert transfer with `r2 = [-1, 1e-6, 0]` (near
180 degrees); inclination `1e-9`; Hohmann between `1` and `1 + 2^-30`; a combined plane change at `1e-9`.

Where the bound rejects a textbook form (measured on the f64 file with the route X values, which are the
textbook forms): the Stumpff functions at `|psi| = 1e-6` (up to 1e6 units of the bound), Barker's
equation solved as a cubic by a root finder, the universal anomaly by a root finder, the inclination by
`acos` of a nearly equatorial state, and the law of cosines of the combined plane change at speeds
`1` and `1 + 2^-30` with angle 0. Where the condition scale is as large as the cancellation, the textbook
form passes the bound: `E - e sin E` at `e` near 1 (the scale holds the condition with respect to
`e`), the Kepler solvers on the textbook residual, the difference forms of the Hohmann burns. The stable
forms are still the method of the stub docs (they keep the relative accuracy of the result).

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tools/` or `tests/common/`. The tolerances are
set from the condition of the problem, not from the code of the row. If a row cannot meet a tolerance with
a correct method, the author does not change the fixture and writes in the commit message: the function,
the fixture rows (variant, arguments), the largest measured error in units of the fixture bound, and the
method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `anomaly`, `stumpff`, `vector`, oracle, fixtures, stubs, specs, gate, lint standard v1 | - |
| KEPLER-EQUATION | `kepler`: 5 functions | - |
| UNIVERSAL-PROPAGATION | `propagate`: 2 functions | - |
| CLASSICAL-ELEMENTS | `classical`: 2 functions | - |
| EQUINOCTIAL-ELEMENTS | `equinoctial`: 4 functions | - |
| LAMBERT-UNIVERSAL | `lambert`: 1 function | - |
| TRANSFERS-AND-PLANE-CHANGES | `maneuver`: 4 functions | - |
| J2-SECULAR-RATES | `j2`: 2 functions | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all seven rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 28 functions in f64 and f32, error details, generated header, no_std static library, fixture replay through C, input checks, C test, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WEBASSEMBLY-1 to -5 | WebAssembly module, private JavaScript wrapper, types check, native-bit fixture replay and gate-checked Node example in docs/wasm.md | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python package `python/` (ctypes over the C library): bindings, errors, fixture replay with equal bits, thread test, docs/python.md with a checked example | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file (disjoint
files), so the seven function rows run in parallel without conflicts. A row may call the seed modules; no
function row calls the module of another function row.

## Not measured or not done in the seed

- The tolerance factors `k` are set by the kind of function (C13), not measured by a float mirror of the
  stated methods. The scale holds the condition of each row; the rows report a bound they cannot meet.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed functions
  meet theirs, and `tests/replay_guard.rs` proves that broken values fail. The textbook forms pass the
  bound in some hard cases (list under "Sources and validation routes").
- Route S by numerical integration covers the propagation cases with an arc up to 2 radians of mean
  motion and `|dt| <= 2` (7 cases, 42 rows); longer arcs use the element route (time).
- No comparison with poliastro, Vallado's examples or another package (not installed, not read, nothing
  downloaded).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.

## Near-Earth SGP4 scope

`sgp4_init` and `sgp4_propagate` provide f64 near-Earth SGP4 for recovered
periods below 225 minutes. Output is TEME of date, in km and km/s; input time
is minutes from the TLE epoch. WGS-72 is the default, with WGS-84 selectable.
Periods of 225 minutes or more return `Sgp4Error::DeepSpaceNotSupported`.

Open work: deep-space SDP4 (period of 225 minutes or more), including lunar-solar
perturbations and resonance terms, needs the equations in Hoots, Schumacher
and Glover (2004). That source is not verified or available here. Deep-space
propagation is not implemented or validated by this row. State-to-TLE fitting
and language bindings for SGP4 remain separate work.
