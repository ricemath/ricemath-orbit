# Go API

The pure Go package `orbit` ports every public Rust function, and uses only the standard library.

## Status

| Go part | Status |
|---|---|
| 1 | Done |
| 2 | Done |
| 3 | Done |
| 4 | Done |
| 5 | Done |
| 6 | Done |
| 7 | Done |
| 8: document and checked examples | Done |
| 9: cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/orbit`; its package name is `orbit`.
Install the released module (v0.1.2) with `go get ricemath.com/orbit@v0.1.2`. To build from a checkout instead:

```sh
git clone https://github.com/ricemath/ricemath-orbit
cd ricemath-orbit/go
go build ./...
go test ./...
```

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md) for more.

## API

The type set `Float` is `~float32 | ~float64`, including defined types. Rust `f32` and `f64` map to Go `float32` and `float64`.
The table maps all 55 public Rust functions. `New` avoids collisions with Go result types.

| Rust function | Go function |
|---|---|
| `true_from_eccentric` | `TrueFromEccentric` |
| `eccentric_from_true` | `EccentricFromTrue` |
| `mean_from_eccentric` | `MeanFromEccentric` |
| `true_from_hyperbolic` | `TrueFromHyperbolic` |
| `hyperbolic_from_true` | `HyperbolicFromTrue` |
| `mean_from_hyperbolic` | `MeanFromHyperbolic` |
| `classical_to_state` | `ClassicalToState` |
| `state_to_classical` | `StateToClassical` |
| `classical_to_delaunay` | `ClassicalToDelaunay` |
| `delaunay_to_classical` | `DelaunayToClassical` |
| `flight_path_angle` | `FlightPathAngle` |
| `radius_at_true` | `RadiusAtTrue` |
| `speed_at_true` | `SpeedAtTrue` |
| `true_at_radius` | `TrueAtRadius` |
| `equinoctial_to_state` | `EquinoctialToState` |
| `state_to_equinoctial` | `StateToEquinoctial` |
| `classical_to_equinoctial` | `ClassicalToEquinoctial` |
| `equinoctial_to_classical` | `EquinoctialToClassical` |
| `mean_longitude_from_true` | `MeanLongitudeFromTrue` |
| `eccentric_longitude_from_mean` | `EccentricLongitudeFromMean` |
| `true_longitude_from_mean` | `TrueLongitudeFromMean` |
| `j2_rates` | `NewJ2Rates` |
| `sun_synchronous_inclination` | `SunSynchronousInclination` |
| `nodal_period` | `NodalPeriod` |
| `apsidal_period` | `ApsidalPeriod` |
| `sun_synchronous_semi_major_axis` | `SunSynchronousSemiMajorAxis` |
| `cr3bp_mass_ratio` | `Cr3bpMassRatio` |
| `cr3bp_acceleration` | `Cr3bpAcceleration` |
| `jacobi_constant` | `JacobiConstant` |
| `lagrange_points` | `NewLagrangePoints` |
| `cr3bp_angular_rate` | `Cr3bpAngularRate` |
| `cr3bp_to_si` | `Cr3bpToSI` |
| `cr3bp_from_si` | `Cr3bpFromSI` |
| `cr3bp_time_to_si` | `Cr3bpTimeToSI` |
| `cr3bp_time_from_si` | `Cr3bpTimeFromSI` |
| `state_transition_matrix` | `StateTransitionMatrix` |
| `propagate_covariance` | `PropagateCovariance` |
| `propagate_covariance_with_noise` | `PropagateCovarianceWithNoise` |
| `eccentric_from_mean` | `EccentricFromMean` |
| `hyperbolic_from_mean` | `HyperbolicFromMean` |
| `true_from_parabolic_mean` | `TrueFromParabolicMean` |
| `parabolic_mean_from_true` | `ParabolicMeanFromTrue` |
| `true_from_mean` | `TrueFromMean` |
| `time_of_flight` | `TimeOfFlight` |
| `true_at_time` | `TrueAtTime` |
| `lambert` | `NewLambert` |
| `lambert_multi` | `LambertMulti` |
| `lambert_min_energy` | `LambertMinEnergy` |
| `lambert_parabolic_time` | `LambertParabolicTime` |
| `hohmann` | `NewHohmann` |
| `bielliptic` | `Bielliptic` |
| `plane_change` | `PlaneChange` |
| `combined_plane_change` | `CombinedPlaneChange` |
| `departure_delta_v` | `DepartureDeltaV` |
| `phasing` | `Phasing` |
| `rendezvous_phase_angle` | `RendezvousPhaseAngle` |
| `universal_anomaly` | `UniversalAnomaly` |
| `propagate` | `Propagate` |
| `propagate_j2_secular` | `PropagateJ2Secular` |
| `stumpff_c2` | `StumpffC2` |
| `stumpff_c3` | `StumpffC3` |
| `add` | `Add` |
| `sub` | `Sub` |
| `scale` | `Scale` |
| `dot` | `Dot` |
| `cross` | `Cross` |
| `norm` | `Norm` |

The functions of `src/relative.rs` and `src/low_thrust.rs` have the same Go names in PascalCase: `CwStateTransition`, `CwPropagate`, `CwTwoImpulse`, `HillDriftPerOrbit`, `HillDriftRate`, `EdelbaumDeltaV`, `EdelbaumStartYaw`, `ConstantAccelerationTime`, `OberthExcessSpeed`, `GroundTrackShift` and `RepeatGroundTrackSemiMajorAxis`. `CwStateTransition` returns `Matrix6[T]` (a `[6][6]T`), `CwPropagate` returns `State[T]` and `CwTwoImpulse` returns `TwoImpulse[T]` with `Dv1` and `Dv2`. The Go tests replay `tests/data/relative.tsv` with the tolerance of the Rust test.

| Rust type or constant | Go name and fields |
|---|---|
| `Float` | `Float` (type constraint) |
| `State<T>` | `State[T]`: `R`, `V` (`[3]T`) |
| `Classical<T>` | `Classical[T]`: `P`, `E`, `I`, `Raan`, `Argp`, `Nu` |
| `Equinoctial<T>` | `Equinoctial[T]`: `P`, `F`, `G`, `H`, `K`, `L` |
| `Delaunay<T>` | `Delaunay[T]`: `BigL`, `BigG`, `BigH`, `L`, `G`, `H` |
| `Lambert<T>` | `Lambert[T]`: `V1`, `V2` (`[3]T`) |
| `Hohmann<T>` | `Hohmann[T]`: `Dv1`, `Dv2`, `Tof` |
| `BiElliptic<T>` | `BiElliptic[T]`: `Dv1`, `Dv2`, `Dv3`, `Tof` |
| `J2Rates<T>` | `J2Rates[T]`: `RaanDot`, `ArgpDot`, `MeanAnomalyDot` |
| `Direction` | `Direction`; `String()` returns its name |
| `Direction::Prograde` | `DirectionPrograde` |
| `Direction::Retrograde` | `DirectionRetrograde` |
| Crate version | `Version` |

Use consistent length `L` and time `t` units; no conversion occurs. `mu` uses `L^3/t^2`; positions, radii, semi-major axes and semi-latus recta use `L`.
Velocities and burns use `L/t`; times and periods use `t`; angles use radians; rates use radians per `t`.
Eccentricity, equinoctial `F`, `G`, `H`, `K`, Stumpff inputs/results, hyperbolic anomaly and hyperbolic/parabolic mean anomalies are dimensionless.
Elliptic mean/eccentric anomalies and Delaunay `L`, `G`, `H` are angles; Delaunay `BigL`, `BigG`, `BigH` use `L^2/t`.
`UniversalAnomaly` returns `sqrt(L)`; its `r0`, `rv0 = r dot v`, `alpha`, `dt` use `L`, `L^2/t`, `1/L`, `t` respectively.
Vector sum and norm retain input units; scale, dot and cross use products of input units. With km and seconds, use `mu` in km³/s².

See the Go source comments for input domains and errors, and [the Rust guide](../README.md) for orbital conventions.

## Errors

Success returns a nil error. Invalid inputs report the first failing argument in Rust check order.
Use `errors.Is` for categories and `errors.As` for concrete fields, including wrapped errors. Types implement `Error()` and `Is(error)`.

| Rust error variant | Go sentinel | Go concrete type and fields |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `ErrInvalidInput` | `*InvalidInputError`: `Name`, `Reason` |
| `Error::NoValue { reason }` | `ErrNoValue` | `*NoValueError`: `Reason` |
| `Error::NoConvergence { reason }` | `ErrNoConvergence` | `*NoConvergenceError`: `Reason` |

`InvalidInputError` reports nonfinite or out-of-domain inputs; `NoValueError` reports valid inputs without a finite answer.
`NoConvergenceError` reports an iteration step limit. Text matches Rust `Display`, substituting fields:

```text
invalid input {name}: {reason}
no value: {reason}
no convergence: {reason}
```

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental functions use different algorithms from Rust's `libm`; Go also
computes the `float32` transcendental calls in `float64` before rounding to `float32`. A Go result can therefore differ from a Rust result
in the last bits: results are not bit-identical to Rust. The Go tests hold every fixture result within that row's tolerance, using the same
bounds as the Rust tests. This is a fixture-tested bound, not a global bound for every possible input.

Products that feed a sum are written `T(x*y) + z`, with an explicit conversion that rounds the product before addition so no architecture
fuses them into an FMA. The vector operations also retain Rust's operation order.

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`. Supplemental pairs under `tests/data/` are `delaunay`, `conic_point`,
`equinoctial_longitude`, `j2_periods`, `time_of_flight`, `lambert_multi`, `lambert_bounds`, `phasing`, and `j2_propagation`, each with
`.tsv` and `_f32.tsv` variants. They check oracle and available independent reference values against the fixture bounds, error categories
and field names, with additional round-trip and limit properties.

Run `nice -n 10 tools/gate.sh` from the repository root.

Its Go steps build and vet the package, check for standard-library-only dependencies, require empty output from `gofumpt -l go` and
`goimports -l go`, and run these commands (from `go/` except the two formatting checks):

```sh
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

`golangci-lint` reads `go/.golangci.yml`. The race detector needs a C compiler; the library itself does not.
The gate skips unavailable tools and falls back to tests without the race detector if `cc` is absent.
With `CGO_ENABLED=0`, it cross builds for `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm`, and big-endian `linux/s390x`.
It also runs `go vet ./...` for `linux/s390x`. Run the examples and document checks from `go/` with:

```sh
go test -race -run 'Example|Docs' -v ./...
```

The five examples use their functions' first good rows in `values.tsv`; the error example uses the first `true_from_eccentric` error row.
`TestDocsGoHoldsTheExample` checks the marked snippets and output below and reports the document line on mismatch.
`TestDocsGoNamesEveryFunction` checks the 55-function port map from `TestEveryRustFunctionHasAGoFunction`.

## Example

These are example bodies from `go/example_test.go`; import `fmt`, `errors`, `math`, and `ricemath.com/orbit`.

```go
nu, err := orbit.TrueFromEccentric(0.0, 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("true anomaly: %.10g rad\n", nu)
```

```go
_, err := orbit.TrueFromEccentric(math.NaN(), 0.5)
fmt.Printf("invalid input: %t\n", errors.Is(err, orbit.ErrInvalidInput))
var detail *orbit.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
true anomaly: 0 rad
invalid input: true
field: eccentric_anomaly; reason: must be finite
error: invalid input eccentric_anomaly: must be finite
```

## Uncertainty

Plain calls do not change. Each function that has an uncertain form has two more calls, named `<Function>U` and `<Function>Propagate`. Use the plain call when you have only values. Use these when the inputs carry a standard deviation.

```go
// Plain call: one value.
nu, err := orbit.MeanFromEccentric(0.5, 0.3)

// U call: one Measured per plain input, in the same order.
mu, err := orbit.MeanFromEccentricU(
	orbit.Measured[float64]{Value: 0.5, StdDev: 0.01},
	orbit.Measured[float64]{Value: 0.3},
)
// mu.Value equals nu bit for bit; mu.StdDev is the propagated deviation.

// Propagate call: slices and an optional correlation matrix (nil is independent).
p, err := orbit.MeanFromEccentricPropagate([]float64{0.5, 0.3}, []float64{0.01, 0}, nil)
// p.Output is the same Uncertain value; p.Gradient has one entry per input.
```

The nominal result of a `U` or `Propagate` call has the same bits as the plain result. A warning is in `Output.Warning` and `Warning.String` gives `near_limit: <input>`. A bad deviation gives `*BadStdDevError`, a bad matrix `*BadCorrelationError`, and a result with no correct deviation gives `*UnavailableError` (use `errors.As`). The forms with several outputs (`NewHohmannU`, `BiellipticU`, `PhasingU`, `NewJ2RatesU`) carry the error of an unavailable output in that output only.

The Go forms follow `docs/uncertainty-scope.md` for every function that has a `_u` or `_propagate` form in `capi/include/ricemath_orbit_uncertain.h`. The test `TestUncertainFormCoverage` reads that header and fails when a function has no `U` and `Propagate` form in `go/`. The functions with several outputs (`ClassicalToStateU`, `EquinoctialToStateU`, `ClassicalToDelaunayU`, `DelaunayToClassicalU`, `PropagateJ2SecularU`) carry the error of an unavailable output in that output only. A longitude is unavailable within 2 standard deviations of its wrap at 0 and 2 pi; an element of `PropagateJ2SecularU` is unavailable within 2 standard deviations of its wrap.

```go
// Plain call: the state of classical elements.
s, err := orbit.ClassicalToState(orbit.Classical[float64]{P: 1, E: 0.1, I: 0.5, Raan: 0.3, Argp: 0.2, Nu: 0.4}, 1)

// U call: the same inputs with a deviation on p.
m := func(v, sd float64) orbit.Measured[float64] { return orbit.Measured[float64]{Value: v, StdDev: sd} }
u, err := orbit.ClassicalToStateU(m(1, 0.01), m(0.1, 0), m(0.5, 0), m(0.3, 0), m(0.2, 0), m(0.4, 0), m(1, 0))
// u.R[0].Value equals s.R[0] bit for bit; u.R[0].StdDev is the propagated deviation.
```

## cgo package

The optional package `orbitcgo` has import path `ricemath.com/orbit/cgo`.
Build the Rust static library first, from the repository root:

```sh
cargo build --release -p ricemath-orbit-capi
```

With cgo enabled and a C compiler available, it returns the Rust results through the C library.
It covers the header's 28 mathematical functions in `float64`, with an `F32` variant for each.
It uses the `orbit` value types and typed errors, with a separate error detail record per call.
The package comment lists functions available only in pure Go. With `CGO_ENABLED=0`, only its package documentation is built.

One run of `cd go && go test -run '^$' -bench . ./cgo/`, on an Intel Xeon CPU @ 2.80GHz:

| Benchmark | ns/op |
|---|---:|
| UniversalAnomalyGo | 10891 |
| UniversalAnomalyCgo | 7275 |
| TrueFromEccentricGo | 36.89 |
| TrueFromEccentricCgo | 306.9 |

These benchmarks use each function's first successful row in `values.tsv`, with fixture loading outside the timed loop.
All four also run with `-benchtime 1x` in the gate; those cold single-call timings vary more.
The agreement tests also check each numeric input position with a nonfinite value in both precisions,
using `errors.As` to compare the invalid-input type and field name.
Choose pure Go by default for portability and cheap small calls. Choose cgo for Rust's exact results;
its call overhead can be offset by longer calculations such as the universal anomaly solve.


## Two-line element text

[TleChecksum](#tlechecksum) | [ParseTle](#parsetle) | [Sgp4Init](#sgp4init) | [Sgp4Propagate](#sgp4propagate)

The first two functions read mean elements. The last two propagate a near-Earth satellite with SGP4 to a TEME position and velocity. Orbits with a period of 225 minutes or more are refused.

### TleChecksum

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

**Call:** `orbit.TleChecksum("1 -5-")`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line` | text | none | Text without the stored check digit | Normally 68 characters |

**Result:** A check digit from 0 to 9.

**Errors:** None for text input.

**Example:**

```go
package main

import (
	"fmt"
	orbit "ricemath.com/orbit"
)

func main() {
	fmt.Println(orbit.TleChecksum("1 -5-"))
}
```

```text
8
```

**Method:** Adds decimal digits and minus signs modulo ten.

### ParseTle

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

**Call:** `orbit.ParseTle(line1, line2)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line1`, `line2` | text | none | The two TLE lines | 69 ASCII characters each, with valid check digits and matching satellite numbers |

**Result:** A Tle record with satellite number, classification, eight-character designator (blanks kept), epoch year and day, ndot, nddot, bstar, ephemeris type, element number, inclination, node, eccentricity, argument of perigee, mean anomaly, mean motion and revolution number. Angles use degrees, mean motion uses rev/day, and bstar uses inverse Earth radii. Ndot and nddot retain the file divisions by two and six. The two-digit year cutoff is 57.

**Errors:** Invalid input for bad text. The first bad field is named. Trailing CR and LF are removed; other characters are checked as in Rust.

**Example:**

```go
package main

import (
	"fmt"
	orbit "ricemath.com/orbit"
)

func main() {
	a := "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473"
	b := "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130"
	t, err := orbit.ParseTle(fmt.Sprintf("%s%d", a, orbit.TleChecksum(a)), fmt.Sprintf("%s%d", b, orbit.TleChecksum(b)))
	if err != nil {
		panic(err)
	}
	fmt.Println(t.Satnum, t.EpochYear)
}
```

```text
5 2000
```

**Method:** A native translation of the Rust fixed-column parser.

### Sgp4Init

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

**Call:** `orbit.Sgp4Init(tle, orbit.Wgs72)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tle` | `Tle` | file units | The parsed element set | Eccentricity 0 up to but not 1, mean motion above 0, inclination 0 to 180 degrees, all other numbers finite |
| `constants` | `GravityConstants` | none | `orbit.Wgs72` (the usual choice) or `orbit.Wgs84` | None |

**Units:** Angles in degrees, mean motion in rev/day, bstar in inverse Earth radii.

**Result:** A pointer to an immutable `Sgp4` model.

**Errors:** An `*Sgp4Error` with `Kind` `Sgp4EccentricityOutOfRange`, `Sgp4NegativeMeanMotion`, `Sgp4InvalidInput` or `Sgp4DeepSpaceNotSupported` (period of 225 minutes or more). It matches `ErrInvalidInput` with `errors.Is`.

**Example:**

```go
package main

import (
	"fmt"
	orbit "ricemath.com/orbit"
)

func main() {
	a := "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473"
	b := "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130"
	t, _ := orbit.ParseTle(fmt.Sprintf("%s%d", a, orbit.TleChecksum(a)), fmt.Sprintf("%s%d", b, orbit.TleChecksum(b)))
	t.MeanMotion = 1
	_, err := orbit.Sgp4Init(t, orbit.Wgs72)
	fmt.Println(err)
}
```

```text
SGP4 deep-space orbits (period >= 225 minutes) are not supported
```

**Method:** Spacetrack Report No. 3 section 6 with the safeguards of AIAA 2006-6753 Rev 3. A native port of the Rust function.

### Sgp4Propagate

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

**Call:** `orbit.Sgp4Propagate(model, minutes)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*Sgp4` | none | The result of `Sgp4Init` | None |
| `minutes` | `float64` | minutes | Time from the epoch | Finite |

**Units:** Position in km, velocity in km/s, TEME frame of date.

**Result:** A `State[float64]` with `R` in km and `V` in km/s.

**Errors:** An `*Sgp4Error` with `Kind` `Sgp4InvalidInput` (time not finite), `Sgp4DecayedSatellite` (matches `ErrNoValue`), `Sgp4EccentricityOutOfRange` or `Sgp4NoConvergence` (matches `ErrNoConvergence`).

**Example:**

For satellite 5 and `Sgp4Propagate(model, 360)`, `R` is `-7154.031202, -3783.176825, -3536.194123` km and `V` is `4.741887, -4.151818, -2.093935` km/s. This agrees with the published vector to 1e-8 km.

**Method:** Secular and drag terms, a Kepler solve, then short-period terms. A native port of the Rust function.

## Numerical precision and provenance

The pure Go API evaluates float32 transcendental functions through the Go standard library in float64, then rounds to float32. The cgo API calls the Rust implementation through the C ABI.

The numerical domains, units, singularities and error rules are those of the corresponding core function and its spec under `spec/`. Each method and its citation status are indexed under `docs/methods/` and `docs/bibliography/`. A binding transport test establishes agreement with the core, not an independent mathematical reference. Fresh oracle tests are identified separately in `docs/sverif/report.md`.

For the original two-body relations, source-text provenance is `read: none`, `locator: missing`. Later methods can have a different recorded read status; consult the method entry rather than assuming a source was read. No citation locator is supplied by this shared binding convention.
