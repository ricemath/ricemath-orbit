# orbit

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/orbit.svg)](https://pkg.go.dev/ricemath.com/orbit)

Package `orbit` calculates two-body orbital mechanics for `float32` and `float64`. It is a port of the Rust crate of the ricemath-orbit repository.

## Install

```sh
go get ricemath.com/orbit@latest
```

Use Go 1.24 or newer. The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	orbit "ricemath.com/orbit"
)

func main() {
	nu, err := orbit.TrueFromEccentric(0.0, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("true anomaly: %.10g rad\n", nu)
}
```

```text
true anomaly: 0 rad
```

## Functions

| Function or type | Use |
|---|---|
| `TrueFromEccentric`, `EccentricFromTrue`, `MeanFromEccentric` | Convert elliptic anomalies. |
| `TrueFromHyperbolic`, `HyperbolicFromTrue`, `MeanFromHyperbolic` | Convert hyperbolic anomalies. |
| `EccentricFromMean`, `HyperbolicFromMean`, `TrueFromMean` | Solve Kepler's equation. |
| `TrueFromParabolicMean`, `ParabolicMeanFromTrue` | Convert parabolic anomalies. |
| `ClassicalToState`, `StateToClassical` | Convert between classical elements and a state. |
| `ClassicalToDelaunay`, `DelaunayToClassical` | Convert between classical and Delaunay elements. |
| `EquinoctialToState`, `StateToEquinoctial`, `ClassicalToEquinoctial`, `EquinoctialToClassical` | Convert equinoctial elements. |
| `MeanLongitudeFromTrue`, `EccentricLongitudeFromMean`, `TrueLongitudeFromMean` | Convert longitudes. |
| `FlightPathAngle`, `RadiusAtTrue`, `SpeedAtTrue`, `TrueAtRadius` | Find a point on a conic. |
| `NewJ2Rates`, `SunSynchronousInclination`, `SunSynchronousSemiMajorAxis`, `NodalPeriod`, `ApsidalPeriod` | Calculate J2 effects. |
| `TimeOfFlight`, `TrueAtTime`, `UniversalAnomaly`, `Propagate`, `PropagateJ2Secular` | Propagate an orbit. |
| `NewLambert`, `LambertMulti`, `LambertMinEnergy`, `LambertParabolicTime` | Solve Lambert's problem. |
| `NewHohmann`, `Bielliptic`, `PlaneChange`, `CombinedPlaneChange`, `DepartureDeltaV`, `Phasing`, `RendezvousPhaseAngle` | Plan maneuvers. |
| `StumpffC2`, `StumpffC3` | Calculate Stumpff functions. |
| `Add`, `Sub`, `Scale`, `Dot`, `Cross`, `Norm` | Do vector operations. |
| `Float`, `State`, `Classical`, `Equinoctial`, `Delaunay`, `Lambert`, `Hohmann`, `BiElliptic`, `J2Rates`, `Direction`, `Version` | Types and constants. |

## Errors

Success returns a nil error. Use `errors.Is` with `ErrInvalidInput`, `ErrNoValue` or `ErrNoConvergence`. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the fields.

## Accuracy

The Go functions take the steps of the Rust code. The `math` functions of Go use different algorithms from the Rust `libm`. A Go result can differ from a Rust result in the last bits. The Go tests hold every fixture result within the tolerance of its row. This is a bound for the fixtures, not for every input.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/orbit
- https://github.com/ricemath/ricemath-orbit/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
