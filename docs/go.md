# Go API

The pure Go package `orbit` ports every public Rust function in this repository.
It uses the Go standard library only, has no cgo requirement, and stores no shared
mutable error state. The module is not published.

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
| 9: cgo package | Planned |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-orbit-rust/go`; its package name is `orbit`.
Since it is not published, clone this repository and add a local replacement to
your application's `go.mod`, adjusting the path to the clone:

```go
require github.com/ricemath/ricemath-orbit-rust/go v0.0.0

replace github.com/ricemath/ricemath-orbit-rust/go => ../ricemath-orbit-rust/go
```

Import it with:

```go
import "github.com/ricemath/ricemath-orbit-rust/go"
```

Calls infer `float64` from arguments such as `0.0`; use `float32(0)` or an
explicit type argument such as `orbit.StumpffC2[float32](0)` for `float32`.
All scalar inputs to a generic call use the same type. Most orbital functions
return a value and an `error`; check the error before using the value.
Vector helpers return values directly. `LambertMinEnergy` returns a semi-major
axis, a time of flight, and an error.

## API

The type set `Float` is `~float32 | ~float64`, including user-defined types with
those underlying types. Rust `f32` maps to Go `float32`; `f64` maps to `float64`.
The following table names all 55 public Rust functions and their Go functions.
`New` avoids a collision with a Go result type.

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

Use one length unit `L` and one time unit `t` throughout. No units are converted.
`mu` uses `L^3/t^2`; positions, radii, semi-major axes and semi-latus recta use
`L`; velocities and burns use `L/t`; flight times and periods use `t`.
Angles use radians and rates use radians per `t`. Eccentricity and equinoctial
`F`, `G`, `H`, `K` are dimensionless. Elliptic mean and eccentric anomalies are
angles; hyperbolic anomaly and hyperbolic and parabolic mean anomalies are
dimensionless. Delaunay actions `BigL`, `BigG`, `BigH` use `L^2/t`; its
`L`, `G`, `H` fields are angles. `UniversalAnomaly` returns `sqrt(L)`, taking
`r0` in `L`, `rv0 = r dot v` in `L^2/t`, `alpha` in `1/L`, and `dt` in `t`.
Stumpff inputs and results are dimensionless. Vector sum and norm retain the
input unit; scale, dot and cross use the product of the input units.
For km and seconds, use `mu` in km³/s² to obtain km/s velocities.

Classical state conversions return inclination in `[0, pi]`, node and periapsis
angles in `[0, 2 pi)`, and true anomaly in `(-pi, pi]`. Circular states use
`Argp = 0`; equatorial states use `Raan = 0`. Modified equinoctial elements
are singular at inclination pi. The Go source comments describe each function's
input domain and errors; [the Rust guide](../README.md) describes the shared
orbital conventions.

## Errors

A successful call returns a nil error. Invalid inputs report the first failing
argument in Rust's check order. Match categories with `errors.Is`; use
`errors.As` to read a concrete error's fields, including through wrapping.
The Go types implement `Error()` and `Is(error)`.

| Rust error variant | Go sentinel | Go concrete type and fields |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `ErrInvalidInput` | `*InvalidInputError`: `Name`, `Reason` |
| `Error::NoValue { reason }` | `ErrNoValue` | `*NoValueError`: `Reason` |
| `Error::NoConvergence { reason }` | `ErrNoConvergence` | `*NoConvergenceError`: `Reason` |

`InvalidInputError` reports nonfinite or out-of-domain inputs. `NoValueError`
reports valid inputs without a finite answer, such as an asymptote or overflow.
`NoConvergenceError` reports an iteration reaching its step limit.
The text matches Rust `Display`, substituting the named fields:

```text
invalid input {name}: {reason}
no value: {reason}
no convergence: {reason}
```

The example below shows category matching and field extraction.

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental
functions use different algorithms from Rust's `libm`; Go also computes the
`float32` transcendental calls in `float64` before rounding to `float32`.
A Go result can therefore differ from a Rust result in the last bits: results
are not bit-identical to Rust. The Go tests hold every fixture result within
that row's tolerance, using the same bounds as the Rust tests. This is a
fixture-tested bound, not a global bound for every possible input.

Products that feed a sum are written `T(x*y) + z`, with an explicit conversion
that rounds the product before addition so no architecture fuses them into an
FMA. The vector operations also retain Rust's operation order.

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`. Supplemental
pairs under `tests/data/` are `delaunay`, `conic_point`, `equinoctial_longitude`,
`j2_secular`, `kepler_time`, `lambert_multi`, `lambert_bounds`, `maneuver_extra`,
and `j2_propagation`, each with `.tsv` and `_f32.tsv` variants. They check oracle
and available independent reference values against the fixture bounds, error
categories and field names, with additional round-trip and limit properties.

Run the entire repository gate from its root:

```sh
nice -n 10 tools/gate.sh
```

Its Go steps build and vet the package, check for standard-library-only
dependencies, require empty output from `gofumpt -l go` and `goimports -l go`,
and run these commands (from `go/` except the two formatting checks):

```sh
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

`golangci-lint` reads `go/.golangci.yml`. The race detector needs a C compiler;
the pure Go library itself does not. The gate reports unavailable tools as
skipped and falls back to tests without the race detector if `cc` is absent.
It cross builds with `CGO_ENABLED=0` and the following `GOOS/GOARCH` pairs:
`linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm`, and big-endian
`linux/s390x`. It also runs `go vet ./...` for `linux/s390x`.
For example, from `go/`:

```sh
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
go test -race -run 'Example|Docs' -v ./...
```

`go/example_test.go` has five executable examples. Their inputs are the first
good rows for their functions in `values.tsv`; the error example uses the first
`true_from_eccentric` error row. `TestDocsGoHoldsTheExample` checks the two marked
snippets and their combined output below, reporting the document line on an
output mismatch. `TestDocsGoNamesEveryFunction` checks the same 55-function
port map as `TestEveryRustFunctionHasAGoFunction`.

## Example

These snippets are bodies of examples in `go/example_test.go`. Import `fmt`,
`errors`, `math`, and `github.com/ricemath/ricemath-orbit-rust/go` as needed.
The first converts the zero eccentric anomaly of a circle to true anomaly:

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

The combined output is checked by the Go document test.

<!-- expected output of go/example_test.go -->
```text
true anomaly: 0 rad
invalid input: true
field: eccentric_anomaly; reason: must be finite
error: invalid input eccentric_anomaly: must be finite
```
