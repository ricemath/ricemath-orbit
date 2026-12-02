# Go API

The pure Go package `orbit` ports every public Rust function, uses only the standard library, and is not published.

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

Use Go 1.24 or newer. The module path is `github.com/ricemath/ricemath-orbit-rust/go`; its package name is `orbit`. Since it is not
published, clone this repository and add a local replacement to your application's `go.mod`, adjusting the path to the clone:

```go
require github.com/ricemath/ricemath-orbit-rust/go v0.0.0

replace github.com/ricemath/ricemath-orbit-rust/go => ../ricemath-orbit-rust/go
```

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

These are example bodies from `go/example_test.go`; import `fmt`, `errors`, `math`, and `github.com/ricemath/ricemath-orbit-rust/go`.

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

## cgo package

The optional package `orbitcgo` has import path `github.com/ricemath/ricemath-orbit-rust/go/cgo`.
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
