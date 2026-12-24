# orbit, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#vb)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.


[![Go Reference](https://pkg.go.dev/badge/ricemath.com/orbit.svg)](https://pkg.go.dev/ricemath.com/orbit)

## Install

Go has no release as of 2026-12-13. `go get` does not work yet.
Build from a checkout with Go 1.24 or newer:

```sh
git clone https://github.com/ricemath/ricemath-orbit
cd ricemath-orbit/go
go build ./...
go test ./...
```

The module path is `ricemath.com/orbit`. Import it with `import "ricemath.com/orbit"`.
Run the programs below from the `go/` directory of the checkout.
Save a complete program in a separate directory, then use `go run /path/to/main.go` from `go/`.
The pure Go package needs no C compiler and no other module.
It builds for Linux, macOS, Windows, and JavaScript/WebAssembly.
The build checks include linux/amd64, linux/arm64, darwin/arm64,
windows/amd64, js/wasm, and big-endian linux/s390x.

## Quick start

Get a true anomaly, which is the direction from the nearest point of the path:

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


Handle a bad input with `errors.Is` and `errors.As`:

```go
package main

import (
    "errors"
    "fmt"
    "math"

    orbit "ricemath.com/orbit"
)

func main() {
    _, err := orbit.TrueFromEccentric(math.NaN(), 0.5)
    fmt.Printf("invalid input: %t\n", errors.Is(err, orbit.ErrInvalidInput))
    var detail *orbit.InvalidInputError
    if errors.As(err, &detail) {
        fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
    }
    fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
field: eccentric_anomaly; reason: must be finite
error: invalid input eccentric_anomaly: must be finite
```

## Functions

- [TrueFromEccentric](#truefromeccentric)
- [EccentricFromTrue](#eccentricfromtrue)
- [MeanFromEccentric](#meanfromeccentric)
- [TrueFromHyperbolic](#truefromhyperbolic)
- [HyperbolicFromTrue](#hyperbolicfromtrue)
- [MeanFromHyperbolic](#meanfromhyperbolic)
- [EccentricFromMean](#eccentricfrommean)
- [HyperbolicFromMean](#hyperbolicfrommean)
- [TrueFromParabolicMean](#truefromparabolicmean)
- [ParabolicMeanFromTrue](#parabolicmeanfromtrue)
- [TrueFromMean](#truefrommean)
- [TimeOfFlight](#timeofflight)
- [TrueAtTime](#trueattime)
- [UniversalAnomaly](#universalanomaly)
- [Propagate](#propagate)
- [PropagateJ2Secular](#propagatej2secular)
- [ClassicalToState](#classicaltostate)
- [StateToClassical](#statetoclassical)
- [EquinoctialToState](#equinoctialtostate)
- [StateToEquinoctial](#statetoequinoctial)
- [ClassicalToEquinoctial](#classicaltoequinoctial)
- [EquinoctialToClassical](#equinoctialtoclassical)
- [ClassicalToDelaunay](#classicaltodelaunay)
- [DelaunayToClassical](#delaunaytoclassical)
- [FlightPathAngle](#flightpathangle)
- [RadiusAtTrue](#radiusattrue)
- [SpeedAtTrue](#speedattrue)
- [TrueAtRadius](#trueatradius)
- [MeanLongitudeFromTrue](#meanlongitudefromtrue)
- [EccentricLongitudeFromMean](#eccentriclongitudefrommean)
- [TrueLongitudeFromMean](#truelongitudefrommean)
- [NewLambert](#newlambert)
- [LambertMulti](#lambertmulti)
- [NewLambertIzzo](#newlambertizzo)
- [LambertIzzoMulti](#lambertizzomulti)
- [LambertMinEnergy](#lambertminenergy)
- [LambertParabolicTime](#lambertparabolictime)
- [NewHohmann](#newhohmann)
- [Bielliptic](#bielliptic)
- [PlaneChange](#planechange)
- [CombinedPlaneChange](#combinedplanechange)
- [DepartureDeltaV](#departuredeltav)
- [Phasing](#phasing)
- [RendezvousPhaseAngle](#rendezvousphaseangle)
- [NewJ2Rates](#newj2rates)
- [SunSynchronousInclination](#sunsynchronousinclination)
- [NodalPeriod](#nodalperiod)
- [ApsidalPeriod](#apsidalperiod)
- [SunSynchronousSemiMajorAxis](#sunsynchronoussemimajoraxis)
- [StumpffC2](#stumpffc2)
- [StumpffC3](#stumpffc3)
- [Add](#add)
- [Sub](#sub)
- [Scale](#scale)
- [Dot](#dot)
- [Cross](#cross)
- [Norm](#norm)
- [TrueFromEccentricU](#truefromeccentricu)
- [TrueFromEccentricPropagate](#truefromeccentricpropagate)
- [EccentricFromTrueU](#eccentricfromtrueu)
- [EccentricFromTruePropagate](#eccentricfromtruepropagate)
- [TrueFromHyperbolicU](#truefromhyperbolicu)
- [TrueFromHyperbolicPropagate](#truefromhyperbolicpropagate)
- [TrueFromParabolicMeanU](#truefromparabolicmeanu)
- [TrueFromParabolicMeanPropagate](#truefromparabolicmeanpropagate)
- [FlightPathAngleU](#flightpathangleu)
- [FlightPathAnglePropagate](#flightpathanglepropagate)
- [RadiusAtTrueU](#radiusattrueu)
- [RadiusAtTruePropagate](#radiusattruepropagate)
- [SpeedAtTrueU](#speedattrueu)
- [SpeedAtTruePropagate](#speedattruepropagate)
- [PlaneChangeU](#planechangeu)
- [PlaneChangePropagate](#planechangepropagate)
- [DepartureDeltaVU](#departuredeltavu)
- [DepartureDeltaVPropagate](#departuredeltavpropagate)
- [RendezvousPhaseAngleU](#rendezvousphaseangleu)
- [RendezvousPhaseAnglePropagate](#rendezvousphaseanglepropagate)
- [NewHohmannU](#newhohmannu)
- [NewHohmannPropagate](#newhohmannpropagate)
- [StumpffC2U](#stumpffc2u)
- [StumpffC2Propagate](#stumpffc2propagate)
- [StumpffC3U](#stumpffc3u)
- [StumpffC3Propagate](#stumpffc3propagate)
- [MeanFromEccentricU](#meanfromeccentricu)
- [MeanFromEccentricPropagate](#meanfromeccentricpropagate)
- [MeanFromHyperbolicU](#meanfromhyperbolicu)
- [MeanFromHyperbolicPropagate](#meanfromhyperbolicpropagate)
- [HyperbolicFromTrueU](#hyperbolicfromtrueu)
- [HyperbolicFromTruePropagate](#hyperbolicfromtruepropagate)
- [CombinedPlaneChangeU](#combinedplanechangeu)
- [CombinedPlaneChangePropagate](#combinedplanechangepropagate)
- [BiellipticU](#biellipticu)
- [BiellipticPropagate](#biellipticpropagate)
- [PhasingU](#phasingu)
- [PhasingPropagate](#phasingpropagate)
- [NewJ2RatesU](#newj2ratesu)
- [NewJ2RatesPropagate](#newj2ratespropagate)
- [NodalPeriodU](#nodalperiodu)
- [NodalPeriodPropagate](#nodalperiodpropagate)
- [ApsidalPeriodU](#apsidalperiodu)
- [ApsidalPeriodPropagate](#apsidalperiodpropagate)
- [SunSynchronousInclinationU](#sunsynchronousinclinationu)
- [SunSynchronousInclinationPropagate](#sunsynchronousinclinationpropagate)
- [SunSynchronousSemiMajorAxisU](#sunsynchronoussemimajoraxisu)
- [SunSynchronousSemiMajorAxisPropagate](#sunsynchronoussemimajoraxispropagate)
- [EccentricFromMeanU](#eccentricfrommeanu)
- [EccentricFromMeanPropagate](#eccentricfrommeanpropagate)
- [HyperbolicFromMeanU](#hyperbolicfrommeanu)
- [HyperbolicFromMeanPropagate](#hyperbolicfrommeanpropagate)
- [ParabolicMeanFromTrueU](#parabolicmeanfromtrueu)
- [ParabolicMeanFromTruePropagate](#parabolicmeanfromtruepropagate)
- [TrueFromMeanU](#truefrommeanu)
- [TrueFromMeanPropagate](#truefrommeanpropagate)
- [TimeOfFlightU](#timeofflightu)
- [TimeOfFlightPropagate](#timeofflightpropagate)
- [TrueAtTimeU](#trueattimeu)
- [TrueAtTimePropagate](#trueattimepropagate)

All calls below use `T` for one number type: `float32`, `float64`, or a defined type with either underlying type.
Use `float32` inputs or an explicit type argument such as `TrueFromMean[float32]` for single precision.
The signatures, units, limits, errors, and result fields apply to both precisions.
Examples use `float64`, kilometres, and seconds unless they have no physical unit.
Each short example needs `fmt` and `orbit "ricemath.com/orbit"` imports inside a program like the quick start.

The following words and field rules apply to all function sections.

- **Orbit:** the path of one body under the pull of another body.
- **Two-body model:** a calculation that includes the gravity between two bodies only.
- **Central body:** the planet, star, or other body that supplies the gravity in the calculation.
- **Frame:** the coordinate axes from which you measure position and motion.
- **Inertial frame:** a frame whose axes do not turn with the central body.
- **Vector:** three numbers that give an amount and a direction along the frame's axes.
- **Position:** the vector from the centre of the central body to the moving body.
- **Velocity:** the vector that gives speed and direction of motion.
- **State:** a position vector `r` and a velocity vector `v` in the same inertial frame.
- **Radius:** the distance from the centre of the central body.
- **Radian (rad):** an angle unit in which one full turn is `2 pi`.
- **Pi:** the circle constant, about 3.14159.
- **Dimensionless:** a number with no physical unit.
- **Finite:** a number that is neither infinite nor the special value `NaN` (not a number).
- **Float:** a computer number with limited precision, here Go `float32` or `float64`.
- **Overflow:** a calculation whose size exceeds what the selected number type can hold.
- **Conic:** a circle, ellipse, parabola, or hyperbola that can describe a two-body path.
- **Ellipse:** a closed, oval path, which includes a circle as a special case.
- **Parabola:** the open path at the boundary between a bound orbit and escape.
- **Hyperbola:** an open escape or approach path with more energy than a parabola.
- **Eccentricity (`e`):** the shape number, with `0` for a circle, less than `1` for an ellipse, `1` for a parabola, and greater than `1` for a hyperbola.
- **Periapsis:** the point on a path nearest the central body.
- **Apoapsis:** the point on a closed path farthest from the central body.
- **Asymptote:** a limiting direction that an open path approaches but does not reach at a finite distance.
- **True anomaly (`nu`):** the angle from periapsis to the body's position in the orbit plane.
- **Eccentric anomaly (`E`):** an angle on a helper circle used to locate a point on an ellipse.
- **Hyperbolic anomaly (`H`):** a dimensionless coordinate used to locate a point on a hyperbola.
- **Mean anomaly (`M`):** a coordinate that advances at a constant rate with time in two-body motion.
- **Parabolic mean anomaly:** Barker's dimensionless time coordinate for a parabola.
- **Kepler's equation:** the relation between mean anomaly and eccentric or hyperbolic anomaly.
- **Barker's equation:** the relation between parabolic mean anomaly and true anomaly.
- **Mean motion:** the constant rate of the mean anomaly in two-body motion.
- **Semi-major axis (`a`):** half the longest width of an ellipse.
- **Semi-latus rectum (`p`):** an orbit size measured as the radius at a right angle from periapsis.
- **Inclination (`i`):** the tilt of the orbit plane from the reference plane.
- **Ascending node:** the point where the body crosses the reference plane toward positive `z`.
- **Node longitude (`raan`):** the angle in the reference plane from positive `x` to the ascending node.
- **Periapsis argument (`argp`):** the angle in the orbit plane from the ascending node to periapsis.
- **Classical elements:** the six orbit coordinates `p`, `e`, `i`, `raan`, `argp`, and `nu`.
- **Modified equinoctial elements:** the six orbit coordinates `p`, `f`, `g`, `h`, `k`, and `l`, which work smoothly for circular or untilted orbits.
- **True longitude (`l`):** the sum of node longitude, periapsis argument, and true anomaly.
- **Mean longitude:** the sum of node longitude, periapsis argument, and mean anomaly.
- **Eccentric longitude:** the sum of node longitude, periapsis argument, and eccentric anomaly.
- **Delaunay coordinates:** three orbit size and tilt coordinates called actions, plus three angles, for an ellipse.
- **Gravitational parameter (`mu`):** the gravity strength used for the central body in the two-body model.
- **Angular momentum:** the vector that describes the size and direction of orbital motion about the centre.
- **Universal anomaly (`chi`):** a helper coordinate that lets one time calculation handle every conic.
- **Stumpff functions:** two helper functions, `c2` and `c3`, used in universal-anomaly calculations.
- **Propagation:** calculation of a later or earlier state from a known state.
- **Lambert transfer:** a path between two positions with a specified travel time.
- **Prograde / retrograde:** Lambert motion with respectively nonnegative / nonpositive `z` angular momentum.
- **Revolution:** one full trip around the central body.
- **Burn:** a short engine action treated as an instant change in velocity.
- **Delta-v:** the change in velocity needed for a burn.
- **Hohmann transfer:** a two-burn path between two circular orbits in the same plane.
- **Bi-elliptic transfer:** a three-burn path through two ellipses and an intermediate high point.
- **Phasing:** a temporary change of orbit period to change where a body meets another body.
- **J2:** a dimensionless gravity coefficient that describes the main effect of the central body's bulge.
- **Secular rate:** an average change per unit time, without the changes within each orbit.
- **Sun-synchronous orbit:** an orbit whose plane turns at a rate chosen to follow the Sun's apparent motion.
- **Singularity:** a case where a chosen set of coordinates cannot describe a unique orientation.
- **Newton steps:** repeated corrections used to solve an equation, with bounds here to keep the search safe.
- **Bisection:** a search that repeatedly divides an interval to keep the part that contains the answer.
- **Series:** a sum of terms used to calculate a function near a point.
- **Dot product:** multiplication of matching vector parts followed by their sum.
- **Cross product:** a vector product that is perpendicular to both input vectors.
- **Hyperbolic sine, cosine, and tangent:** mathematical functions used for open paths, with inverse functions that recover their arguments.
- **Natural logarithm:** the inverse of the exponential function with base about 2.71828.

- **Coordinate:** a number that describes a location, direction, or path property.
- **Reference plane:** the plane from which orbit tilt and crossing angles are measured.
- **Equatorial:** in the central body's equator plane, here the reference plane.
- **Mean elements:** orbit coordinates that describe average motion rather than changes within an orbit.
- **Energy:** a measure of motion and gravity that helps distinguish a bound path from escape.
- **Lagrange coefficients:** helper numbers that combine the initial position and velocity into a later state.
- **Trigonometric functions:** functions such as sine and cosine that connect angles to direction components.
- **Hypotenuse:** the longest side of a right triangle, calculated here from its two perpendicular sides.
- **Quadrant:** one of four parts of a plane separated by its two axes.
- **Scalar:** a single number rather than a vector.
- **Boolean:** a value that is either `true` or `false`.
- **Denominator:** the number below the division line in a fraction.
- **Reciprocal:** one divided by a number.
- **Pole:** an input location where a mathematical function grows without bound.


Choose one length unit `L` and one time unit `t` for each call.
The package does no unit conversion. `1` in a unit column means dimensionless.
All scalar fields use the same `T`. All angles use radians.
Classical results from a state use `I` in `[0, pi]`, `Raan` and `Argp` in `[0, 2 pi)`, and `Nu` in `(-pi, pi]`.
Equatorial states use `Raan = 0`. Circular states use `Argp = 0`.
Equinoctial results from a state use `L` in `[0, 2 pi)`.
The upper inclination bound is mathematical pi; `float32(math.Pi)` is above it and is rejected.

**State[T] input fields:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| R | [3]T | L | Position from the central body | Finite parts; nonzero vector |
| V | [3]T | L/t | Velocity in the same inertial frame | Finite parts |

**Classical[T] input fields:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| P | T | L | Semi-latus rectum | Finite; greater than zero |
| E | T | 1 | Eccentricity | Finite; at least zero |
| I | T | rad | Inclination | Finite; [0, pi] |
| Raan | T | rad | Node longitude | Finite |
| Argp | T | rad | Periapsis argument | Finite |
| Nu | T | rad | True anomaly | Finite; must describe a point on the path |

**Equinoctial[T] input fields:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| P | T | L | Semi-latus rectum | Finite; greater than zero |
| F | T | 1 | e cos(Argp + Raan) | Finite |
| G | T | 1 | e sin(Argp + Raan) | Finite |
| H | T | 1 | tan(I/2) cos(Raan) | Finite |
| K | T | 1 | tan(I/2) sin(Raan) | Finite |
| L | T | rad | True longitude: Raan + Argp + Nu | Finite |

**Delaunay[T] input fields:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| BigL | T | L^2/t | Orbit size action | Finite; positive |
| BigG | T | L^2/t | Angular momentum action | Finite; (0, BigL] |
| BigH | T | L^2/t | Action along z | Finite; [-BigG, BigG] |
| L | T | rad | Mean anomaly | Finite |
| G | T | rad | Periapsis argument | Finite |
| H | T | rad | Node longitude | Finite |

An elliptic classical input also requires `0 <= E < 1`.

### TrueFromEccentric

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

**Call:** `func TrueFromEccentric[T Float](eccentricAnomaly, e T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentricAnomaly` | `T` | rad | eccentric anomaly in rad | any finite value. |
| `e` | `T` | 1 | dimensionless eccentricity | finite in `[0, 1)`. |

**Result:** `T`. True anomaly in rad, with full turns retained.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.TrueFromEccentric(0.8, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.8744837863
```

**Method:** Uses a half-angle correction that stays accurate near a parabola.

### EccentricFromTrue

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

**Call:** `func EccentricFromTrue[T Float](trueAnomaly, e T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueAnomaly` | `T` | rad | true anomaly in rad | any finite value. |
| `e` | `T` | 1 | dimensionless eccentricity | finite in `[0, 1)`. |

**Result:** `T`. Eccentric anomaly in rad, with full turns retained.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.EccentricFromTrue(0.8, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.7305388493
```

**Method:** Uses the inverse half-angle correction.

### MeanFromEccentric

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

**Call:** `func MeanFromEccentric[T Float](eccentricAnomaly, e T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentricAnomaly` | `T` | rad | eccentric anomaly in rad | any finite value. |
| `e` | `T` | 1 | dimensionless eccentricity | finite in `[0, 1)`. |

**Result:** `T`. Elliptic mean anomaly in rad, with full turns retained.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.MeanFromEccentric(0.8, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.7282643909
```

**Method:** Evaluates Kepler's equation with a series near zero.

### TrueFromHyperbolic

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

**Call:** `func TrueFromHyperbolic[T Float](hyperbolicAnomaly, e T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolicAnomaly` | `T` | 1 | dimensionless hyperbolic anomaly | any finite value. |
| `e` | `T` | 1 | dimensionless eccentricity | finite and greater than one. |

**Result:** `T`. True anomaly in rad.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.TrueFromHyperbolic(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+1.002081748
```

**Method:** Uses hyperbolic half-angle functions.

### HyperbolicFromTrue

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

**Call:** `func HyperbolicFromTrue[T Float](trueAnomaly, e T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueAnomaly` | `T` | rad | true anomaly | it must lie strictly between the hyperbola's asymptotes in rad; any finite value. |
| `e` | `T` | 1 | dimensionless eccentricity | finite and greater than one. |

**Result:** `T`. Dimensionless hyperbolic anomaly.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The direction is at or beyond an asymptote, or a calculation is not finite. Choose a direction strictly inside the open path and use a representable scale.

Causes for this call: An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted.

**Example:**

```go
value, err := orbit.HyperbolicFromTrue(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.229385302
```

**Method:** Uses the inverse hyperbolic half-angle relation.

### MeanFromHyperbolic

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

**Call:** `func MeanFromHyperbolic[T Float](hyperbolicAnomaly, e T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolicAnomaly` | `T` | 1 | dimensionless hyperbolic anomaly | any finite value. |
| `e` | `T` | 1 | dimensionless eccentricity | finite and greater than one. |

**Result:** `T`. Dimensionless hyperbolic mean anomaly.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.MeanFromHyperbolic(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.2816429582
```

**Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

### EccentricFromMean

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

**Call:** `func EccentricFromMean[T Float](meanAnomaly, e T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly` | `T` | rad | elliptic mean anomaly in rad | any finite value. |
| `e` | `T` | 1 | dimensionless eccentricity | finite in `[0, 1)`. |

**Result:** `T`. Eccentric anomaly in rad, with full turns retained.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Example:**

```go
value, err := orbit.EccentricFromMean(0.8, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.8768743613
```

**Method:** Solves Kepler's equation with bounded Newton steps.

### HyperbolicFromMean

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

**Call:** `func HyperbolicFromMean[T Float](meanAnomaly, e T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly` | `T` | 1 | dimensionless hyperbolic mean anomaly | any finite value. |
| `e` | `T` | 1 | dimensionless eccentricity | finite and greater than one. |

**Result:** `T`. Dimensionless hyperbolic anomaly.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Example:**

```go
value, err := orbit.HyperbolicFromMean(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.767343175
```

**Method:** Solves the hyperbolic Kepler equation with bounded Newton steps.

### TrueFromParabolicMean

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

**Call:** `func TrueFromParabolicMean[T Float](meanAnomaly T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly` | `T` | 1 | dimensionless parabolic mean anomaly from Barker's equation | any finite value. |

**Result:** `T`. True anomaly in rad.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.TrueFromParabolicMean(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.8725214782
```

**Method:** Solves Barker's cubic relation with inverse hyperbolic functions.

### ParabolicMeanFromTrue

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

**Call:** `func ParabolicMeanFromTrue[T Float](trueAnomaly T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueAnomaly` | `T` | rad | True anomaly | Finite; magnitude less than mathematical pi. |

**Result:** `T`. Dimensionless parabolic mean anomaly.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `float32(math.Pi)` lies outside.

**Example:**

```go
value, err := orbit.ParabolicMeanFromTrue(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.2608913095
```

**Method:** Evaluates Barker's equation from the tangent of half the angle.

### TrueFromMean

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

**Call:** `func TrueFromMean[T Float](meanAnomaly, e T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly` | `T` | rad (ellipse); 1 (open path) | Mean anomaly | rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola; finite. |
| `e` | `T` | 1 | dimensionless eccentricity | finite and at least zero. |

**Result:** `T`. True anomaly in rad; full turns are retained for an ellipse.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Example:**

```go
value, err := orbit.TrueFromMean(0.8, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.9564523274
```

**Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

### TimeOfFlight

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

**Call:** `func TimeOfFlight[T Float](p, e, nu1, nu2, mu T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | L | semi-latus rectum in `L` | finite and greater than zero. |
| `e` | `T` | 1 | dimensionless eccentricity | finite and at least zero. |
| `nu1` | `T` | rad | starting true anomaly in rad | any finite value. |
| `nu2` | `T` | rad | ending true anomaly in rad | any finite value. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `T`. Time in `t`; in `[0, period)` for an ellipse, and signed for an open path.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): A direction has no point on the path, an open-path endpoint is outside its principal angle range, or a calculation is not finite. Choose endpoints inside the path and use a representable scale.

Causes for this call: An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.TimeOfFlight(7000.0, 0.1, 0, 1, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+789.6185339
```

**Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

### TrueAtTime

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

**Call:** `func TrueAtTime[T Float](p, e, nu0, dt, mu T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | L | semi-latus rectum in `L` | finite and greater than zero. |
| `e` | `T` | 1 | dimensionless eccentricity | finite and at least zero. |
| `nu0` | `T` | rad | starting true anomaly in rad | any finite value. |
| `dt` | `T` | t | time step in `t` | finite, with either sign or zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `T`. True anomaly in `(-pi, pi]` rad.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails.

**Example:**

```go
value, err := orbit.TrueAtTime(7000.0, 0.1, 0, 600, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.7689395113
```

**Method:** Advances mean anomaly with time and solves for true anomaly.

### UniversalAnomaly

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

**Call:** `func UniversalAnomaly[T Float](r0, rv0, alpha, dt, mu T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r0` | `T` | L | starting radius in `L` | finite and greater than zero. |
| `rv0` | `T` | L^2/t | starting position dot velocity in `L^2/t` | any finite value. |
| `alpha` | `T` | 1/L | reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu` | any finite value. |
| `dt` | `T` | t | time step in `t` | finite, with either sign or zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `T`. Universal anomaly `chi` in `sqrt(L)`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Example:**

```go
value, err := orbit.UniversalAnomaly(7000.0, 0, 1.0/7000, 600, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+54.11555268
```

**Method:** Solves the universal Kepler equation with a widening interval and bounded Newton steps.

### Propagate

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

**Call:** `func Propagate[T Float](state State[T], dt, mu T) (State[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | `State[T]` | By field | Orbit fields; see State[T] input fields above | See the field rules above |
| `dt` | `T` | t | time step in `t` | finite, with either sign or zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `State[T]`. A state with position in `L` and velocity in `L/t`, in the input frame.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `R` | `[3]T` | L | Position from the central body |
| `V` | `[3]T` | L/t | Velocity in the same inertial frame |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The new radius is zero or a calculation is not finite. Choose a time step that avoids the central point and use a representable scale.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails.

**Example:**

```go
value, err := orbit.Propagate(orbit.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 1}}, 600.0, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{[+5586.831197 +4193.030829 +559.0707772] [-4.542928791 +5.987537183 +0.7983382911]}
```

**Method:** Uses the universal anomaly and Lagrange position and velocity coefficients.

### PropagateJ2Secular

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

**Call:** `func PropagateJ2Secular[T Float](elements Classical[T], dt, mu, j2, rEq T) (Classical[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Classical[T]` | By field | Orbit fields; see Classical[T] input fields above | Field rules above; 0 <= E < 1 |
| `dt` | `T` | t | time step in `t` | finite, with either sign or zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | `T` | 1 | dimensionless bulge coefficient | any finite value. |
| `rEq` | `T` | L | central body equatorial radius in `L` | finite and greater than zero. |

**Result:** `Classical[T]`. Classical mean elements; `P`, `E`, and `I` stay fixed; `Raan` and `Argp` are in `[0, 2 pi)`, and `Nu` is in `(-pi, pi]` rad.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `P` | `T` | L | Semi-latus rectum |
| `E` | `T` | 1 | Eccentricity |
| `I` | `T` | rad | Inclination |
| `Raan` | `T` | rad | Node longitude |
| `Argp` | `T` | rad | Periapsis argument |
| `Nu` | `T` | rad | True anomaly |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Example:**

```go
value, err := orbit.PropagateJ2Secular(orbit.Classical[float64]{P: 7000, E: 0.1, I: 0.4, Raan: 0.2, Argp: 0.3, Nu: 0.5}, 86400.0, 398600.4418, 0.00108263, 6378.137)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{+7000 +0.1 +0.4 +0.08606958579 +0.5004947738 -2.168683846}
```

**Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.

### ClassicalToState

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

**Call:** `func ClassicalToState[T Float](c Classical[T], mu T) (State[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Classical[T]` | By field | Orbit fields; see Classical[T] input fields above | See the field rules above |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `State[T]`. A state with position in `L` and velocity in `L/t`.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `R` | `[3]T` | L | Position from the central body |
| `V` | `[3]T` | L/t | Velocity in the same inertial frame |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The direction has no point on the conic, or a calculation is not finite. Choose a direction with positive radius denominator and use a representable scale.

Causes for this call: An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.ClassicalToState(orbit.Classical[float64]{P: 7000, E: 0.1, I: 0.4, Raan: 0.2, Argp: 0.3, Nu: 0.5}, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{[+3549.379635 +5057.931454 +1797.698457] [-6.617805907 +4.276865344 +2.328054988]}
```

**Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

### StateToClassical

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

**Call:** `func StateToClassical[T Float](s State[T], mu T) (Classical[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `State[T]` | By field | Orbit fields; see State[T] input fields above | See the field rules above |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `Classical[T]`. Classical elements with the units and principal angle ranges above.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `P` | `T` | L | Semi-latus rectum |
| `E` | `T` | 1 | Eccentricity |
| `I` | `T` | rad | Inclination |
| `Raan` | `T` | rad | Node longitude |
| `Argp` | `T` | rad | Periapsis argument |
| `Nu` | `T` | rad | True anomaly |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): Motion is purely radial or a calculation is not finite. Use a state with an orbit plane and a representable scale.

Causes for this call: An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.StateToClassical(orbit.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 1}}, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{+7037.74935 +0.005392764218 +0.1325515323 +0 +0 +0}
```

**Method:** Uses angular momentum and the eccentricity vector.

### EquinoctialToState

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

**Call:** `func EquinoctialToState[T Float](elements Equinoctial[T], mu T) (State[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Equinoctial[T]` | By field | Orbit fields; see Equinoctial[T] input fields above | See the field rules above |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `State[T]`. A state with position in `L` and velocity in `L/t`.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `R` | `[3]T` | L | Position from the central body |
| `V` | `[3]T` | L/t | Velocity in the same inertial frame |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The radius denominator is nonpositive, or a calculation is not finite. Choose a longitude on the path and use a representable scale.

Causes for this call: An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.EquinoctialToState(orbit.Equinoctial[float64]{P: 7000, F: 0.1, G: 0.05, H: 0.1, K: 0.05, L: 0.5}, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{[+5528.221597 +3013.646851 +50.53894724] [-3.902486396 +7.191716245 +1.851738621]}
```

**Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

### StateToEquinoctial

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

**Call:** `func StateToEquinoctial[T Float](state State[T], mu T) (Equinoctial[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | `State[T]` | By field | Orbit fields; see State[T] input fields above | See the field rules above |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `Equinoctial[T]`. Modified equinoctial elements, with `P` in `L`, `F`, `G`, `H`, `K` dimensionless, and `L` in `[0, 2 pi)` rad.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `P` | `T` | L | Semi-latus rectum |
| `F` | `T` | 1 | e cos(Argp + Raan) |
| `G` | `T` | 1 | e sin(Argp + Raan) |
| `H` | `T` | 1 | tan(I/2) cos(Raan) |
| `K` | `T` | 1 | tan(I/2) sin(Raan) |
| `L` | `T` | rad | True longitude: Raan + Argp + Nu |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): Motion is radial, the inclination is pi, or a calculation is not finite. Use nonradial motion with inclination below pi, or use classical coordinates for a retrograde equatorial orbit.

Causes for this call: An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.StateToEquinoctial(orbit.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 1}}, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{+7037.74935 +0.005392764218 +0 +0.06637297521 +0 +0}
```

**Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

### ClassicalToEquinoctial

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

**Call:** `func ClassicalToEquinoctial[T Float](elements Classical[T]) (Equinoctial[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Classical[T]` | By field | Orbit fields; see Classical[T] input fields above | See the field rules above |

**Result:** `Equinoctial[T]`. Modified equinoctial elements; `P` in `L`, `F`, `G`, `H`, `K` dimensionless, and `L` in rad with turns retained.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `P` | `T` | L | Semi-latus rectum |
| `F` | `T` | 1 | e cos(Argp + Raan) |
| `G` | `T` | 1 | e sin(Argp + Raan) |
| `H` | `T` | 1 | tan(I/2) cos(Raan) |
| `K` | `T` | 1 | tan(I/2) sin(Raan) |
| `L` | `T` | rad | True longitude: Raan + Argp + Nu |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.ClassicalToEquinoctial(orbit.Classical[float64]{P: 7000, E: 0.1, I: 0.4, Raan: 0.2, Argp: 0.3, Nu: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{+7000 +0.08775825619 +0.04794255386 +0.1986693308 +0.0402722671 +1}
```

**Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

### EquinoctialToClassical

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

**Call:** `func EquinoctialToClassical[T Float](elements Equinoctial[T]) (Classical[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Equinoctial[T]` | By field | Orbit fields; see Equinoctial[T] input fields above | See the field rules above |

**Result:** `Classical[T]`. Classical elements; `Raan` and `Argp` in `[0, 2 pi)`, `Nu` in `(-pi, pi]`, `I` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `P` | `T` | L | Semi-latus rectum |
| `E` | `T` | 1 | Eccentricity |
| `I` | `T` | rad | Inclination |
| `Raan` | `T` | rad | Node longitude |
| `Argp` | `T` | rad | Periapsis argument |
| `Nu` | `T` | rad | True anomaly |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.EquinoctialToClassical(orbit.Equinoctial[float64]{P: 7000, F: 0.1, G: 0.05, H: 0.1, K: 0.05, L: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{+7000 +0.1118033989 +0.2226820287 +0.463647609 +0 +0.036352391}
```

**Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

### ClassicalToDelaunay

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

**Call:** `func ClassicalToDelaunay[T Float](c Classical[T], mu T) (Delaunay[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Classical[T]` | By field | Orbit fields; see Classical[T] input fields above | Field rules above; 0 <= E < 1 |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `Delaunay[T]`. Delaunay actions `BigL`, `BigG`, `BigH` in `L^2/t`, and angles `L` (mean anomaly), `G` (periapsis argument), `H` (node longitude) in rad; supplied angle turns are retained.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `BigL` | `T` | L^2/t | Orbit size action |
| `BigG` | `T` | L^2/t | Angular momentum action |
| `BigH` | `T` | L^2/t | Action along z |
| `L` | `T` | rad | Mean anomaly |
| `G` | `T` | rad | Periapsis argument |
| `H` | `T` | rad | Node longitude |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.ClassicalToDelaunay(orbit.Classical[float64]{P: 7000, E: 0.1, I: 0.4, Raan: 0.2, Argp: 0.3, Nu: 0.5}, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{+53088.48239 +52822.37303 +48652.62741 +0.4101165779 +0.3 +0.2}
```

**Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

### DelaunayToClassical

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

**Call:** `func DelaunayToClassical[T Float](d Delaunay[T], mu T) (Classical[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d.BigL` | `T` | L^2/t | first action in `L^2/t` | finite and positive. |
| `d.BigG` | `T` | L^2/t | angular momentum action in `L^2/t` | finite in `(0, d.BigL]`. |
| `d.BigH` | `T` | L^2/t | action along `z` in `L^2/t` | finite in `[-d.BigG, d.BigG]`. |
| `d.L` | `T` | rad | Mean anomaly in rad | any finite values. |
| `d.G` | `T` | rad | Periapsis argument in rad | any finite values. |
| `d.H` | `T` | rad | Node longitude in rad | any finite values. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `Classical[T]`. Elliptic classical elements; `P` in `L`, `E` dimensionless, angles in rad, with supplied angle turns retained.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `P` | `T` | L | Semi-latus rectum |
| `E` | `T` | 1 | Eccentricity |
| `I` | `T` | rad | Inclination |
| `Raan` | `T` | rad | Node longitude |
| `Argp` | `T` | rad | Periapsis argument |
| `Nu` | `T` | rad | True anomaly |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The ellipse or a calculated value is not representable. Use actions that describe a finite ellipse at the selected precision.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails.

**Example:**

```go
value, err := orbit.DelaunayToClassical(orbit.Delaunay[float64]{BigL: 53000, BigG: 52000, BigH: 48000, L: 0.4, G: 0.3, H: 0.2}, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{+6783.735582 +0.1933386937 +0.3947911197 +0.2 +0.3 +0.5918390624}
```

**Method:** Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.

### FlightPathAngle

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

**Call:** `func FlightPathAngle[T Float](e, nu T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | 1 | dimensionless eccentricity | finite and at least zero. |
| `nu` | `T` | rad | true anomaly in rad | any finite value. |

**Result:** `T`. Flight-path angle in rad; positive for motion away from the centre.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The radius denominator is nonpositive or a calculation is not finite. Choose a direction on the conic and use a representable scale.

Causes for this call: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.FlightPathAngle(0.1, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.06696299816
```

**Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

### RadiusAtTrue

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

**Call:** `func RadiusAtTrue[T Float](p, e, nu T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | L | semi-latus rectum in `L` | finite and greater than zero. |
| `e` | `T` | 1 | dimensionless eccentricity | finite and at least zero. |
| `nu` | `T` | rad | true anomaly in rad | any finite value. |

**Result:** `T`. Radius in `L`, measured from the centre rather than the surface.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The radius denominator is nonpositive or a calculation is not finite. Choose a direction on the conic and use a representable scale.

Causes for this call: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.RadiusAtTrue(7000.0, 0.1, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+6544.070236
```

**Method:** Evaluates the conic radius relation.

### SpeedAtTrue

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

**Call:** `func SpeedAtTrue[T Float](p, e, nu, mu T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | L | semi-latus rectum in `L` | finite and greater than zero. |
| `e` | `T` | 1 | dimensionless eccentricity | finite and at least zero. |
| `nu` | `T` | rad | true anomaly in rad | any finite value. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `T`. Speed in `L/t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The radius denominator is nonpositive or a calculation is not finite. Choose a direction on the conic and use a representable scale.

Causes for this call: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.SpeedAtTrue(7000.0, 0.1, 0.8, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+8.089922891
```

**Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

### TrueAtRadius

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

**Call:** `func TrueAtRadius[T Float](p, e, r T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | L | semi-latus rectum in `L` | finite and greater than zero. |
| `e` | `T` | 1 | dimensionless eccentricity | finite and at least zero. |
| `r` | `T` | L | required radius in `L` | finite and greater than zero. |

**Result:** `T`. Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The path is a circle, the radius is unreachable, or a calculation is not finite. Use a noncircular path and a reachable radius.

Causes for this call: An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.TrueAtRadius(7000.0, 0.1, 7000)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+1.570796327
```

**Method:** Inverts the conic radius relation with inverse cosine.

### MeanLongitudeFromTrue

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

**Call:** `func MeanLongitudeFromTrue[T Float](f, g, trueLongitude T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `T` | 1 | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `g` | `T` | 1 | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `trueLongitude` | `T` | rad | true longitude in rad | any finite value. |

**Result:** `T`. Mean longitude in `[0, 2 pi)` rad.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.

Causes for this call: A shape coordinate or longitude is not finite, or the shape is not elliptic.

**Example:**

```go
value, err := orbit.MeanLongitudeFromTrue(0.1, 0.05, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.7316798806
```

**Method:** Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.

### EccentricLongitudeFromMean

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

**Call:** `func EccentricLongitudeFromMean[T Float](f, g, meanLongitude T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `T` | 1 | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `g` | `T` | 1 | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `meanLongitude` | `T` | rad | mean longitude in rad | any finite value. |

**Result:** `T`. Eccentric longitude in `[0, 2 pi)` rad.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

**Example:**

```go
value, err := orbit.EccentricLongitudeFromMean(0.1, 0.05, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.8412177611
```

**Method:** Solves the longitude form of Kepler's equation with bounded Newton steps.

### TrueLongitudeFromMean

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

**Call:** `func TrueLongitudeFromMean[T Float](f, g, meanLongitude T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `T` | 1 | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `g` | `T` | 1 | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `meanLongitude` | `T` | rad | mean longitude in rad | any finite value. |

**Result:** `T`. True longitude in `[0, 2 pi)` rad.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

**Example:**

```go
value, err := orbit.TrueLongitudeFromMean(0.1, 0.05, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.8848320939
```

**Method:** Solves for eccentric longitude and applies a half-angle correction.

### NewLambert

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

**Call:** `func NewLambert[T Float](r1, r2 [3]T, tof, mu T, direction Direction) (Lambert[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[3]T` | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | `[3]T` | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `tof` | `T` | t | travel time in `t` | finite and greater than zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | `Direction` | 1 | `DirectionPrograde` or `DirectionRetrograde` | no physical unit. |

**Result:** `Lambert[T]`. `Lambert.V1` and `Lambert.V2`, each a velocity vector in `L/t`.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `V1` | `[3]T` | L/t | Departure velocity |
| `V2` | `[3]T` | L/t | Arrival velocity |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The positions are collinear or a calculation is not finite. Use noncollinear endpoints and a representable travel time and scale.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish.

**Example:**

```go
value, err := orbit.NewLambert([3]float64{7000, 0, 0}, [3]float64{0, 8000, 0}, 1800.0, 398600.4418, orbit.DirectionPrograde)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{[+1.198864449 +7.411040934 +0] [-6.484660817 -0.2724843319 -0]}
```

**Method:** Solves the universal-variable time equation in an interval below the first full revolution.

### LambertMulti

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

**Call:** `func LambertMulti[T Float](r1, r2 [3]T, tof, mu T, direction Direction, revs uint32, rightBranch bool) (Lambert[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[3]T` | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | `[3]T` | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `tof` | `T` | t | travel time in `t` | finite and greater than zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | `Direction` | 1 | `DirectionPrograde` or `DirectionRetrograde` | no physical unit. |
| `revs` | `uint32` | 1 | number of full revolutions | integer in `[0, 4294967295]`, dimensionless. |
| `rightBranch` | `bool` | 1 | Boolean | `true` selects the higher universal-variable solution, `false` the lower; ignored when `revs = 0`. |

**Result:** `Lambert[T]`. `Lambert.V1` and `Lambert.V2`, each a velocity vector in `L/t`.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `V1` | `[3]T` | L/t | Departure velocity |
| `V2` | `[3]T` | L/t | Arrival velocity |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The positions are collinear, the travel time is below the minimum, the revolution interval is not representable, or a calculation is not finite. Use noncollinear endpoints, a longer travel time, fewer revolutions, or a representable scale.
- `*NoConvergenceError` (`ErrNoConvergence`): the equation search reaches its step limit. Check the requested path and time; try a less extreme case.

Causes for this call: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable.

**Example:**

```go
value, err := orbit.LambertMulti([3]float64{7000, 0, 0}, [3]float64{0, 8000, 0}, 12000.0, 398600.4418, orbit.DirectionPrograde, 1, false)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{[-0.9917145663 +8.653644346 +0] [-7.571938803 +2.073420109 +0]}
```

**Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `NewLambert`.

### NewLambertIzzo

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

**Call:** `func NewLambertIzzo[T Float](r1, r2 [3]T, tof, mu T, direction Direction) (Lambert[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[3]T` | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | `[3]T` | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `tof` | `T` | t | travel time in `t` | finite and greater than zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | `Direction` | 1 | `DirectionPrograde` or `DirectionRetrograde` | no physical unit. |

**Result:** `Lambert[T]`. `Lambert.V1` and `Lambert.V2`, each a velocity vector in `L/t`.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `V1` | `[3]T` | L/t | Departure velocity |
| `V2` | `[3]T` | L/t | Arrival velocity |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The positions are collinear or a calculation is not finite. Use noncollinear endpoints.

Causes for this call: An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite.

**Example:**

```go
value, err := orbit.NewLambertIzzo([3]float64{7000, 0, 0}, [3]float64{0, 8000, 0}, 3000.0, 398600.4418, orbit.DirectionPrograde)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{[+3.869512351 +6.15346646 +0] [-5.384283152 -3.100329044 +0]}
```

**Method:** Solves Izzo's time equation for its free variable by bisection, then forms the radial and transverse velocities.

### LambertIzzoMulti

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

**Call:** `func LambertIzzoMulti[T Float](r1, r2 [3]T, tof, mu T, direction Direction, revs uint32, rightBranch bool) (Lambert[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[3]T` | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | `[3]T` | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `tof` | `T` | t | travel time in `t` | finite and greater than zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | `Direction` | 1 | `DirectionPrograde` or `DirectionRetrograde` | no physical unit. |
| `revs` | `uint32` | 1 | number of full revolutions | integer in `[0, 65535]`, dimensionless. |
| `rightBranch` | `bool` | 1 | Boolean | `true` selects the larger free variable, which is the low universal-variable solution, so the flag is the opposite of `LambertMulti`; ignored when `revs = 0`. |

**Result:** `Lambert[T]`. `Lambert.V1` and `Lambert.V2`, each a velocity vector in `L/t`.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `V1` | `[3]T` | L/t | Departure velocity |
| `V2` | `[3]T` | L/t | Arrival velocity |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits, or `revs` is above 65535. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The positions are collinear, the travel time is below the minimum, or a calculation is not finite. Use noncollinear endpoints or a longer travel time.

Causes for this call: An input breaks the limits above, the positions are collinear and do not fix a plane, the travel time is below the minimum for `revs`, or a calculation is not finite.

**Example:**

```go
value, err := orbit.LambertIzzoMulti([3]float64{7000, 0, 0}, [3]float64{0, 8000, 0}, 12000.0, 398600.4418, orbit.DirectionPrograde, 1, false)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{[+5.790535949 +5.410428175 +0] [-4.734124653 -5.114232427 +0]}
```

**Method:** Finds the minimum travel time by golden-section search, then bisects the selected side; zero revolutions uses `NewLambertIzzo`.

### LambertMinEnergy

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

**Call:** `func LambertMinEnergy[T Float](r1, r2 [3]T, mu T, direction Direction) (semiMajorAxis, timeOfFlight T, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[3]T` | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | `[3]T` | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | `Direction` | 1 | `DirectionPrograde` or `DirectionRetrograde` | no physical unit. |

**Result:** `semiMajorAxis T, timeOfFlight T`. A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The positions are collinear or a calculation is not finite. Use noncollinear endpoints and a representable scale.

Causes for this call: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

**Example:**

```go
axis, time, err := orbit.LambertMinEnergy([3]float64{7000, 0, 0}, [3]float64{0, 8000, 0}, 398600.4418, orbit.DirectionPrograde)
if err != nil {
	panic(err)
}
fmt.Printf("axis: %.10g km; time: %.10g s\n", axis, time)
```

```text
axis: 6407.536453 km; time: 2471.658365 s
```

**Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

### LambertParabolicTime

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

**Call:** `func LambertParabolicTime[T Float](r1, r2 [3]T, mu T, direction Direction) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[3]T` | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | `[3]T` | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | `Direction` | 1 | `DirectionPrograde` or `DirectionRetrograde` | no physical unit. |

**Result:** `T`. Parabolic transfer time in `t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The positions are collinear or a calculation is not finite. Use noncollinear endpoints and a representable scale.

Causes for this call: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

**Example:**

```go
value, err := orbit.LambertParabolicTime([3]float64{7000, 0, 0}, [3]float64{0, 8000, 0}, 398600.4418, orbit.DirectionPrograde)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+1006.937478
```

**Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

### NewHohmann

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

**Call:** `func NewHohmann[T Float](r1, r2, mu T) (Hohmann[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `T` | L | starting circular radius in `L` | finite and greater than zero. |
| `r2` | `T` | L | ending circular radius in `L` | finite and greater than zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `Hohmann[T]`. `Hohmann.Dv1`, `Dv2` in `L/t` and `Tof` in `t`; inward-transfer changes are negative.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `Dv1` | `T` | L/t | First velocity change |
| `Dv2` | `T` | L/t | Second velocity change |
| `Tof` | `T` | t | Travel time |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.NewHohmann(7000.0, 14000, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{+1.167378507 +0.9791495543 +5353.834395}
```

**Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

### Bielliptic

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

**Call:** `func Bielliptic[T Float](r1, rb, r2, mu T) (BiElliptic[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `T` | L | starting circular radius in `L` | finite and greater than zero. |
| `rb` | `T` | L | intermediate apoapsis radius in `L` | finite and greater than zero. It must be at least both `r1` and `r2`. |
| `r2` | `T` | L | ending circular radius in `L` | finite and greater than zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `BiElliptic[T]`. `BiElliptic.Dv1`, `Dv2`, `Dv3` in `L/t` and `Tof` in `t`; `Dv1` is outward, `Dv2` follows the radius change, and `Dv3` is braking.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `Dv1` | `T` | L/t | First velocity change |
| `Dv2` | `T` | L/t | Second velocity change |
| `Dv3` | `T` | L/t | Third velocity change |
| `Tof` | `T` | t | Travel time |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.Bielliptic(7000.0, 42000, 14000, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{+2.334049681 +0.5316741206 -1.199208395 +42396.33984}
```

**Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

### PlaneChange

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

**Call:** `func PlaneChange[T Float](v, angle T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `T` | L/t | speed before and after the turn in `L/t` | finite and at least zero. |
| `angle` | `T` | rad | angle between the old and new velocity directions in rad | finite in `[0, pi]`. |

**Result:** `T`. Nonnegative delta-v magnitude in `L/t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.PlaneChange(7.5, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.7496875391
```

**Method:** Uses the sine of half the turn angle.

### CombinedPlaneChange

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

**Call:** `func CombinedPlaneChange[T Float](v1, v2, angle T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v1` | `T` | L/t | speed before the burn in `L/t` | finite and at least zero. |
| `v2` | `T` | L/t | speed after the burn in `L/t` | finite and at least zero. |
| `angle` | `T` | rad | angle between the old and new velocity directions in rad | finite in `[0, pi]`. |

**Result:** `T`. Nonnegative delta-v magnitude in `L/t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.CombinedPlaneChange(7.5, 7.8, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.8212871985
```

**Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

### DepartureDeltaV

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

**Call:** `func DepartureDeltaV[T Float](r, vInf, mu T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `T` | L | starting circular radius in `L` | finite and greater than zero. |
| `vInf` | `T` | L/t | speed remaining far from the central body in `L/t` | finite and at least zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `T`. Departure delta-v magnitude in `L/t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.DepartureDeltaV(7000.0, 3, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+3.539335314
```

**Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

### Phasing

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

**Call:** `func Phasing[T Float](r, phase T, revs uint32, mu T) (Hohmann[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `T` | L | circular radius in `L` | finite and greater than zero. |
| `phase` | `T` | rad | target angular lead in rad | finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period. |
| `revs` | `uint32` | 1 | temporary-orbit revolution count | integer in `[1, 4294967295]`, dimensionless. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `Hohmann[T]`. `Hohmann.Dv1` and `Dv2` are equal burn magnitudes in `L/t`; `Tof` is total time in `t`.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `Dv1` | `T` | L/t | First velocity change |
| `Dv2` | `T` | L/t | Second velocity change |
| `Tof` | `T` | t | Travel time |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.Phasing(7000.0, 0.2, 2, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{+0.04068129149 +0.04068129149 +11471.50583}
```

**Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

### RendezvousPhaseAngle

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

**Call:** `func RendezvousPhaseAngle[T Float](r1, r2, mu T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `T` | L | starting circular radius in `L` | finite and greater than zero. |
| `r2` | `T` | L | target circular radius in `L` | finite and greater than zero. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** `T`. Target lead angle in rad, without wrapping; a negative value means the target is behind.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.RendezvousPhaseAngle(7000.0, 14000, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+1.101068369
```

**Method:** Compares the target's circular motion during a Hohmann transfer with half a turn.

### NewJ2Rates

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

**Call:** `func NewJ2Rates[T Float](a, e, i, mu, j2, rEq T) (J2Rates[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | L | semi-major axis in `L` | finite and greater than zero. |
| `e` | `T` | 1 | dimensionless eccentricity | finite in `[0, 1)`. |
| `i` | `T` | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | `T` | 1 | dimensionless bulge coefficient | any finite value, including zero and either sign. |
| `rEq` | `T` | L | equatorial radius of the central body in `L` | finite and greater than zero. |

**Result:** `J2Rates[T]`. `J2Rates.RaanDot`, `ArgpDot`, and `MeanAnomalyDot` in `rad/t`; the last includes ordinary mean motion.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `RaanDot` | `T` | rad/t | Average node longitude rate |
| `ArgpDot` | `T` | rad/t | Average periapsis argument rate |
| `MeanAnomalyDot` | `T` | rad/t | Mean anomaly rate, including two-body motion |

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.NewJ2Rates(7000.0, 0.01, 0.5, 398600.4418, 0.00108263, 6378.137)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
{-1.275732441e-06 +2.072056675e-06 +0.001078960061}
```

**Method:** Evaluates the first-order secular J2 relations.

### SunSynchronousInclination

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

**Call:** `func SunSynchronousInclination[T Float](a, e, raanDot, mu, j2, rEq T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | L | semi-major axis in `L` | finite and greater than zero. |
| `e` | `T` | 1 | dimensionless eccentricity | finite in `[0, 1)`. |
| `raanDot` | `T` | rad/t | desired node longitude rate in `rad/t` | any finite value. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | `T` | 1 | dimensionless bulge coefficient | any finite value, including zero and either sign. |
| `rEq` | `T` | L | equatorial radius of the central body in `L` | finite and greater than zero. |

**Result:** `T`. Inclination in `[0, pi]` rad.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The J2 rate factor is zero, the requested rate is unattainable, or a calculation is not finite. Use a nonzero bulge effect and an attainable node rate.

Causes for this call: An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.SunSynchronousInclination(7000.0, 0.01, 1.991e-7, 398600.4418, 0.00108263, 6378.137)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+1.708190043
```

**Method:** Inverts the first-order J2 node rate with inverse cosine.

### NodalPeriod

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

**Call:** `func NodalPeriod[T Float](a, e, i, mu, j2, rEq T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | L | semi-major axis in `L` | finite and greater than zero. |
| `e` | `T` | 1 | dimensionless eccentricity | finite in `[0, 1)`. |
| `i` | `T` | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | `T` | 1 | dimensionless bulge coefficient | any finite value, including zero and either sign. |
| `rEq` | `T` | L | equatorial radius of the central body in `L` | finite and greater than zero. |

**Result:** `T`. Node-to-node period in `t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The combined mean-anomaly and periapsis rate is nonpositive or a calculation is not finite. Choose inputs with a positive combined rate and a representable scale.

Causes for this call: An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.NodalPeriod(7000.0, 0.01, 0.5, 398600.4418, 0.00108263, 6378.137)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+5812.209649
```

**Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.

### ApsidalPeriod

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

**Call:** `func ApsidalPeriod[T Float](a, e, i, mu, j2, rEq T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | L | semi-major axis in `L` | finite and greater than zero. |
| `e` | `T` | 1 | dimensionless eccentricity | finite in `[0, 1)`. |
| `i` | `T` | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | `T` | 1 | dimensionless bulge coefficient | any finite value, including zero and either sign. |
| `rEq` | `T` | L | equatorial radius of the central body in `L` | finite and greater than zero. |

**Result:** `T`. Periapsis rotation period in `t`, using the magnitude of its rate.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The periapsis rate is zero or a calculation is not finite. Choose an orbit with a nonzero periapsis rate and a representable scale.

Causes for this call: An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.ApsidalPeriod(7000.0, 0.01, 0.5, 398600.4418, 0.00108263, 6378.137)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+3032342.399
```

**Method:** Divides a full turn by the magnitude of the periapsis argument rate.

### SunSynchronousSemiMajorAxis

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

**Call:** `func SunSynchronousSemiMajorAxis[T Float](e, i, raanDot, mu, j2, rEq T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | 1 | dimensionless eccentricity | finite in `[0, 1)`. |
| `i` | `T` | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound. |
| `raanDot` | `T` | rad/t | desired node longitude rate in `rad/t` | any finite value. |
| `mu` | `T` | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | `T` | 1 | dimensionless bulge coefficient | any finite value, including zero and either sign. |
| `rEq` | `T` | L | equatorial radius of the central body in `L` | finite and greater than zero. |

**Result:** `T`. Semi-major axis in `L`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): The requested node rate is zero, no positive axis has that rate, or a calculation is not finite. Choose a nonzero rate with a sign compatible with the tilt and bulge.

Causes for this call: An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite.

**Example:**

```go
value, err := orbit.SunSynchronousSemiMajorAxis(0.01, 1.71, 1.991e-7, 398600.4418, 0.00108263, 6378.137)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+7026.056261
```

**Method:** Inverts the first-order J2 node rate with a logarithm and exponential.

### StumpffC2

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Call:** `func StumpffC2[T Float](psi T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `T` | 1 | dimensionless universal-variable argument `alpha * chi^2` | any finite value. |

**Result:** `T`. Dimensionless helper value; at zero the value is one half.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: The input is not finite or the result overflows the selected float type.

**Example:**

```go
value, err := orbit.StumpffC2(0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.4958471974
```

**Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### StumpffC3

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Call:** `func StumpffC3[T Float](psi T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `T` | 1 | dimensionless universal-variable argument `alpha * chi^2` | any finite value. |

**Result:** `T`. Dimensionless helper value; at zero the value is one sixth.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: The input is not finite or the result overflows the selected float type.

**Example:**

```go
value, err := orbit.StumpffC3(0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", value)
```

```text
+0.1658353147
```

**Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### Add

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

**Call:** `func Add[T Float](a, b [3]T) [3]T`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[3]T` | Any common unit | three-part vectors in the same frame and unit | no range checks. |
| `b` | `[3]T` | Any common unit | three-part vectors in the same frame and unit | no range checks. |

**Result:** `[3]T`. Three-part sum in the input unit.

**Errors:**

Returns no error. No input check is made. NaN or infinity can pass through the calculation.

**Example:**

```go
value := orbit.Add([3]float64{7000, 0, 0}, [3]float64{0, 100, 0})
fmt.Printf("%+.10g\n", value)
```

```text
[+7000 +100 +0]
```

**Method:** Adds matching parts.

### Sub

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

**Call:** `func Sub[T Float](a, b [3]T) [3]T`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[3]T` | Any common unit | three-part vectors in the same frame and unit | no range checks. |
| `b` | `[3]T` | Any common unit | three-part vectors in the same frame and unit | no range checks. |

**Result:** `[3]T`. Three-part difference in the input unit.

**Errors:**

Returns no error. No input check is made. NaN or infinity can pass through the calculation.

**Example:**

```go
value := orbit.Sub([3]float64{7000, 100, 0}, [3]float64{7000, 0, 0})
fmt.Printf("%+.10g\n", value)
```

```text
[+0 +100 +0]
```

**Method:** Subtracts matching parts.

### Scale

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

**Call:** `func Scale[T Float](s T, a [3]T) [3]T`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` | Any unit | multiplier | any float value, with the unit needed for the calculation. |
| `a` | `[3]T` | Any common unit | three-part vector | any float parts in a common unit. |

**Result:** `[3]T`. A vector whose unit is the product of the input units.

**Errors:**

Returns no error. No input check is made. NaN or infinity can pass through the calculation.

**Example:**

```go
value := orbit.Scale(2.0, [3]float64{1, 2, 3})
fmt.Printf("%+.10g\n", value)
```

```text
[+2 +4 +6]
```

**Method:** Multiplies each vector part by the scalar.

### Dot

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

**Call:** `func Dot[T Float](a, b [3]T) T`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[3]T` | Any unit for each vector | three-part vectors in the same frame | no range checks. |
| `b` | `[3]T` | Any unit for each vector | three-part vectors in the same frame | no range checks. |

**Result:** `T`. One number with the product of the input units.

**Errors:**

Returns no error. No input check is made. NaN or infinity can pass through the calculation.

**Example:**

```go
value := orbit.Dot([3]float64{1, 2, 3}, [3]float64{4, 5, 6})
fmt.Printf("%+.10g\n", value)
```

```text
+32
```

**Method:** Sums the three matching-part products in a fixed order.

### Cross

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

**Call:** `func Cross[T Float](a, b [3]T) [3]T`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[3]T` | Any unit for each vector | three-part vectors in the same frame | no range checks. |
| `b` | `[3]T` | Any unit for each vector | three-part vectors in the same frame | no range checks. |

**Result:** `[3]T`. A perpendicular vector with the product of the input units.

**Errors:**

Returns no error. No input check is made. NaN or infinity can pass through the calculation.

**Example:**

```go
value := orbit.Cross([3]float64{1, 0, 0}, [3]float64{0, 1, 0})
fmt.Printf("%+.10g\n", value)
```

```text
[+0 +0 +1]
```

**Method:** Uses the three cross-product differences in a fixed order.

### Norm

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

**Call:** `func Norm[T Float](a [3]T) T`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[3]T` | Any common unit | three-part vector with a common unit | no range checks. |

**Result:** `T`. Nonnegative vector length in the input unit for finite inputs.

**Errors:**

Returns no error. No input check is made. NaN or infinity can pass through the calculation.

**Example:**

```go
value := orbit.Norm([3]float64{7000, 100, 0})
fmt.Printf("%+.10g\n", value)
```

```text
+7000.714249
```

**Method:** Scales by the largest part before calculating the square root.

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


### TrueFromEccentricU

**In plain words:** Gives the result of `TrueFromEccentric` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func TrueFromEccentricU[T Float](eccentricAnomaly, e Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentricAnomaly` | `Measured[T]` | rad | eccentric anomaly, value and standard deviation | finite. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | 1 | eccentricity, value and standard deviation | finite, at least 0 and below 1. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TrueFromEccentricU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.3, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.6697346774459925 +/- 0.0012948371532784193
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call.

### TrueFromEccentricPropagate

**In plain words:** Gives the result of `TrueFromEccentric`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func TrueFromEccentricPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TrueFromEccentricPropagate([]float64{0.5, 0.3}, []float64{0.001, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v\n", r.Output, r.Gradient)
```

```text
0.6697346774459925 +/- 0.001463545048658578 [1.2948371532784193 0.6821736259508122]
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call.

### EccentricFromTrueU

**In plain words:** Gives the result of `EccentricFromTrue` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func EccentricFromTrueU[T Float](trueAnomaly, e Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueAnomaly` | `Measured[T]` | rad | true anomaly, value and standard deviation | finite. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | 1 | eccentricity, value and standard deviation | finite, at least 0 and below 1. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.EccentricFromTrueU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.3, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.3704442314423711 +/- 0.0007551319991128814
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call.

### EccentricFromTruePropagate

**In plain words:** Gives the result of `EccentricFromTrue`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func EccentricFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.EccentricFromTruePropagate([]float64{0.5, 0.3}, []float64{0.001, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v\n", r.Output, r.Gradient)
```

```text
0.3704442314423711 +/- 0.0008535202249851374 [0.7551319991128814 -0.3978346872439139]
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call.

### TrueFromHyperbolicU

**In plain words:** Gives the result of `TrueFromHyperbolic` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func TrueFromHyperbolicU[T Float](hyperbolicAnomaly, e Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolicAnomaly` | `Measured[T]` | rad | hyperbolic anomaly, value and standard deviation | finite. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | 1 | eccentricity, value and standard deviation | finite and above 1. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TrueFromHyperbolicU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.001}, orbit.Measured[float64]{Value: 1.6, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.9429753491211194 +/- 0.001553092764476008
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call.

### TrueFromHyperbolicPropagate

**In plain words:** Gives the result of `TrueFromHyperbolic`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func TrueFromHyperbolicPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TrueFromHyperbolicPropagate([]float64{0.5, 1.6}, []float64{0.001, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v\n", r.Output, r.Gradient)
```

```text
0.9429753491211194 +/- 0.0016374486769407547 [1.553092764476008 -0.5187880439517654]
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call.

### TrueFromParabolicMeanU

**In plain words:** Gives the result of `TrueFromParabolicMean` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func TrueFromParabolicMeanU[T Float](meanAnomaly Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly` | `Measured[T]` | rad | parabolic mean anomaly, value and standard deviation | finite. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TrueFromParabolicMeanU(orbit.Measured[float64]{Value: 0.5, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.8725214781631504 +/- 0
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call.

### TrueFromParabolicMeanPropagate

**In plain words:** Gives the result of `TrueFromParabolicMean`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func TrueFromParabolicMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 1 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 1 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TrueFromParabolicMeanPropagate([]float64{0.5}, []float64{0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v\n", r.Output, r.Gradient)
```

```text
0.8725214781631504 +/- 0.0013495557046130037 [1.3495557046130036]
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call.

### FlightPathAngleU

**In plain words:** Gives the result of `FlightPathAngle` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func FlightPathAngleU[T Float](e, nu Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Measured[T]` | 1 | eccentricity, value and standard deviation | finite, at least 0. The standard deviation is finite and at least 0. |
| `nu` | `Measured[T]` | rad | true anomaly, value and standard deviation | finite; 1+e cos(nu) above 0. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.FlightPathAngleU(orbit.Measured[float64]{Value: 0.3, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.5, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.11336488169812205 +/- 0.0002965733666622527
```

**Method:** Differentiates the arctangent of the plain formula by the chain rule.

### FlightPathAnglePropagate

**In plain words:** Gives the result of `FlightPathAngle`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func FlightPathAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.FlightPathAnglePropagate([]float64{0.3, 0.5}, []float64{0.001, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v\n", r.Output, r.Gradient)
```

```text
0.11336488169812205 +/- 0.00036839364815936 [0.2965733666622527 0.2185363086326374]
```

**Method:** Differentiates the arctangent of the plain formula by the chain rule.

### RadiusAtTrueU

**In plain words:** Gives the result of `RadiusAtTrue` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func RadiusAtTrueU[T Float](p, e, nu Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Measured[T]` | L | semi-latus rectum, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | 1 | eccentricity, value and standard deviation | finite, at least 0. The standard deviation is finite and at least 0. |
| `nu` | `Measured[T]` | rad | true anomaly, value and standard deviation | finite; 1+e cos(nu) above 0. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.RadiusAtTrueU(orbit.Measured[float64]{Value: 7000.0, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.3, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.5, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
5541.153970754798 +/- 3.849376494569529
```

**Method:** Differentiates the plain formula by the quotient rule.

### RadiusAtTruePropagate

**In plain words:** Gives the result of `RadiusAtTrue`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func RadiusAtTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 3 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 3 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.RadiusAtTruePropagate([]float64{7000.0, 0.3, 0.5}, []float64{0.001, 0.001, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v\n", r.Output, r.Gradient)
```

```text
5541.153970754798 +/- 3.900731393945545 [0.7915934243935426 -3849.3764131771063 630.8771756593839]
```

**Method:** Differentiates the plain formula by the quotient rule.

### SpeedAtTrueU

**In plain words:** Gives the result of `SpeedAtTrue` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func SpeedAtTrueU[T Float](p, e, nu, mu Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Measured[T]` | L | semi-latus rectum, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | 1 | eccentricity, value and standard deviation | finite, at least 0. The standard deviation is finite and at least 0. |
| `nu` | `Measured[T]` | rad | true anomaly, value and standard deviation | finite; 1+e cos(nu) above 0. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | L^3/t^2 | gravity strength, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.SpeedAtTrueU(orbit.Measured[float64]{Value: 7000.0, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.3, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.5, StdDev: 0.001}, orbit.Measured[float64]{Value: 398600.4418, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
9.59432391493821 +/- 0.00704096429532534
```

**Method:** Differentiates the plain formula by the chain rule.

### SpeedAtTruePropagate

**In plain words:** Gives the result of `SpeedAtTrue`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func SpeedAtTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 4 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 4 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.SpeedAtTruePropagate([]float64{7000.0, 0.3, 0.5, 398600.4418}, []float64{0.001, 0.001, 0.001, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v\n", r.Output, r.Gradient)
```

```text
9.59432391493821 +/- 0.007040964295335626 [-0.000685308851067015 6.989027107321435 -0.8536262832904169 1.2035014150526477e-05]
```

**Method:** Differentiates the plain formula by the chain rule.

### PlaneChangeU

**In plain words:** Gives the result of `PlaneChange` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func PlaneChangeU[T Float](v, angle Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `Measured[T]` | L/t | speed, value and standard deviation | finite, at least 0. The standard deviation is finite and at least 0. |
| `angle` | `Measured[T]` | rad | plane change angle, value and standard deviation | finite, from 0 to pi. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.PlaneChangeU(orbit.Measured[float64]{Value: 7.5, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.1, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.7496875390601749 +/- 9.995833854135666e-05
```

**Method:** Differentiates 2 v sin(angle/2).

### PlaneChangePropagate

**In plain words:** Gives the result of `PlaneChange`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func PlaneChangePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.PlaneChangePropagate([]float64{7.5, 0.1}, []float64{0.001, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v\n", r.Output, r.Gradient)
```

```text
0.7496875390601749 +/- 0.007491293868077024 [0.09995833854135666 7.490626952962247]
```

**Method:** Differentiates 2 v sin(angle/2).

### DepartureDeltaVU

**In plain words:** Gives the result of `DepartureDeltaV` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func DepartureDeltaVU[T Float](r, vInf, mu Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `Measured[T]` | L | parking radius, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |
| `vInf` | `Measured[T]` | L/t | hyperbolic excess speed, value and standard deviation | finite, at least 0. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | L^3/t^2 | gravity strength, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.DepartureDeltaVU(orbit.Measured[float64]{Value: 7000.0, StdDev: 0.001}, orbit.Measured[float64]{Value: 2.5, StdDev: 0.001}, orbit.Measured[float64]{Value: 398600.4418, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
3.4145963491376476 +/- 0.00022808876061865187
```

**Method:** Differentiates the rationalized difference of speeds by the quotient rule.

### DepartureDeltaVPropagate

**In plain words:** Gives the result of `DepartureDeltaV`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func DepartureDeltaVPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 3 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 3 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.DepartureDeltaVPropagate([]float64{7000.0, 2.5, 398600.4418}, []float64{0.001, 0.001, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v\n", r.Output, r.Gradient)
```

```text
3.4145963491376476 +/- 0.0002280887606465583 [-0.0002031696195576602 0.22808867013216233 3.567952234275776e-06]
```

**Method:** Differentiates the rationalized difference of speeds by the quotient rule.

### RendezvousPhaseAngleU

**In plain words:** Gives the result of `RendezvousPhaseAngle` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func RendezvousPhaseAngleU[T Float](r1, r2, mu Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `Measured[T]` | L | radius of the first orbit, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |
| `r2` | `Measured[T]` | L | radius of the second orbit, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | L^3/t^2 | gravity strength, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.RendezvousPhaseAngleU(orbit.Measured[float64]{Value: 7000.0, StdDev: 0.001}, orbit.Measured[float64]{Value: 14000.0, StdDev: 0.001}, orbit.Measured[float64]{Value: 398600.4418, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
1.101068368826298 +/- 1.6295539323108262e-07
```

**Method:** Differentiates the power of the radius ratio of the plain formula.

### RendezvousPhaseAnglePropagate

**In plain words:** Gives the result of `RendezvousPhaseAngle`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func RendezvousPhaseAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 3 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 3 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.RendezvousPhaseAnglePropagate([]float64{7000.0, 14000.0, 398600.4418}, []float64{0.001, 0.001, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v\n", r.Output, r.Gradient)
```

```text
1.101068368826298 +/- 1.6295539323108262e-07 [-0.00014575173462596394 7.287586731298197e-05 0]
```

**Method:** Differentiates the power of the radius ratio of the plain formula.

### NewHohmannU

**In plain words:** Gives the result of `NewHohmann` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func NewHohmannU[T Float](r1, r2, mu Measured[T]) (HohmannU[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `Measured[T]` | L | starting circular radius, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |
| `r2` | `Measured[T]` | L | ending circular radius, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | L^3/t^2 | gravity strength, value and standard deviation | finite and above 0. The standard deviation is finite and at least 0. |

**Result:** `HohmannU[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value (a difference for a temperature). A warning is set when an input is close to its limit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.NewHohmannU(orbit.Measured[float64]{Value: 7000.0, StdDev: 0.001}, orbit.Measured[float64]{Value: 14000.0, StdDev: 0.001}, orbit.Measured[float64]{Value: 398600.4418, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v %v %v\n", r.Dv1, r.Dv2, r.Tof)
```

```text
1.1673785066181588 +/- 3.0879131117581836e-07 0.9791495542672501 +/- 2.1856103949662876e-07 5353.834394869871 +/- 0.0005408189437088947
```

**Method:** Differentiates the burns and the half period of the plain formulas by the quotient and chain rules.

### NewHohmannPropagate

**In plain words:** Gives the result of `NewHohmann`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func NewHohmannPropagate[T Float](values, stdDev []T, correlation [][]T) (HohmannPropagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 3 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 3 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `HohmannPropagated[T]`. each of `Dv1`, `Dv2` and `Tof` holds `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.NewHohmannPropagate([]float64{7000.0, 14000.0, 398600.4418}, []float64{0.001, 0.001, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v %v %v\n", r.Dv1.Output, r.Dv2.Output, r.Tof.Output)
fmt.Printf("%v\n", r.Dv1.Gradient)
```

```text
1.1673785066181588 +/- 3.08794783260704e-07 0.9791495542672501 +/- 2.18564490587114e-07 5353.834394869871 +/- 0.0005408606398334641
[-0.0002908468408709566 0.0001037313309134012 1.464346729454828e-06]
```

**Method:** Differentiates the burns and the half period of the plain formulas by the quotient and chain rules.

## Errors

Success returns a nil error. Invalid inputs report the first failing argument in check order.
Use `errors.Is` for a category, including a wrapped error.
Use `errors.As` for the fields of a concrete error, as shown in the quick start.

| Category | Concrete error type | Fields | Action |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | Correct the named input. |
| `ErrNoValue` | `*NoValueError` | `Reason` | Choose a path with a finite answer and a representable scale. |
| `ErrNoConvergence` | `*NoConvergenceError` | `Reason` | Check the inputs and try a less extreme case. |

Error text has these forms: `invalid input {name}: {reason}`, `no value: {reason}`,
and `no convergence: {reason}`.
Vector helpers return values directly and do not report errors.

## Number types

`Float` is the constraint `~float32 | ~float64`. It also accepts defined types with these underlying types.
`float32` uses single precision. `float64` uses double precision.
All numeric inputs and numeric fields in one call must use the same type.
Use double precision when small changes or long travel times need more digits.
`revs` is `uint32`. `rightBranch` is `bool`. `direction` is `Direction`.
Use `DirectionPrograde` for nonnegative z angular momentum or `DirectionRetrograde` for nonpositive z angular momentum.
`Direction.String()` returns `Prograde`, `Retrograde`, or `Direction(?)` for an unknown value.
`Version` gives the library version; it does not mean a Go package release exists.

The Rust float helper methods are not public functions in this Go package. Use Go number operations and the standard `math` package where needed.

Not in this language: `to_f64`, `abs`, `min`, `max`, `copysign`, `round`, `sqrt`, `cbrt`, `hypot`, `exp`, `exp_m1`, `ln`, `ln_1p`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh`, `atanh`, `is_nan`, `is_finite`


## Accuracy

The Go functions follow the calculation steps of the Rust code.
Go uses its standard `math` functions. Rust uses `libm`.
A transcendental function includes functions such as sine, cosine, and logarithm.
Go calculates these functions for single-precision inputs in double precision, then rounds to single precision.
Thus Go results can differ from Rust results in the last bits.
The tests compare both number types with high-precision reference values and available independent double-precision values.
Input sensitivity measures how much a small input change can change the answer.
Each comparison has a bound based on input sensitivity and rounding.
The largest measured scaled errors were 38.6 for double precision and 52.8 for single precision,
both in multi-revolution Lambert comparisons.
A scaled error divides the absolute error by the number type's rounding step near one and by the input sensitivity scale.
The rounding steps are `2^-52` for double precision and `2^-23` for single precision.
These numbers are not errors in kilometres or a relative-error promise.
All compared results meet their own bounds. This is a bound for the tested inputs, not for every possible input.

## Release notes

### StumpffC2U

**In plain words:** Gives the result of `StumpffC2` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func StumpffC2U[T Float](psi Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `Measured[T]` | as the plain call | value and standard deviation of the input `psi` of `StumpffC2` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.StumpffC2U(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.4795108058487397 +/- 0.00040296241831910953
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### StumpffC2Propagate

**In plain words:** Gives the result of `StumpffC2`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func StumpffC2Propagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 1 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 1 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.StumpffC2Propagate([]float64{0.5}, []float64{0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.4795108058487397 +/- 0.00040296241831910953
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### StumpffC3U

**In plain words:** Gives the result of `StumpffC3` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func StumpffC3U[T Float](psi Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `Measured[T]` | as the plain call | value and standard deviation of the input `psi` of `StumpffC3` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.StumpffC3U(orbit.Measured[float64]{Value: 2.5, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.14703131748744389 +/- 7.39140498004961e-05
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### StumpffC3Propagate

**In plain words:** Gives the result of `StumpffC3`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func StumpffC3Propagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 1 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 1 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.StumpffC3Propagate([]float64{2.5}, []float64{0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.14703131748744389 +/- 7.39140498004961e-05
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### MeanFromEccentricU

**In plain words:** Gives the result of `MeanFromEccentric` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func MeanFromEccentricU[T Float](eccentricAnomaly, e Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentricAnomaly` | `Measured[T]` | as the plain call | value and standard deviation of the input `eccentricAnomaly` of `MeanFromEccentric` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `MeanFromEccentric` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.MeanFromEccentricU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.3561723384187391 +/- 0.007367252314328883
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### MeanFromEccentricPropagate

**In plain words:** Gives the result of `MeanFromEccentric`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func MeanFromEccentricPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.MeanFromEccentricPropagate([]float64{0.5, 0.3}, []float64{0.01, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.3561723384187391 +/- 0.007367252314328883
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### MeanFromHyperbolicU

**In plain words:** Gives the result of `MeanFromHyperbolic` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func MeanFromHyperbolicU[T Float](hyperbolicAnomaly, e Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolicAnomaly` | `Measured[T]` | as the plain call | value and standard deviation of the input `hyperbolicAnomaly` of `MeanFromHyperbolic` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `MeanFromHyperbolic` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.MeanFromHyperbolicU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 1.6, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.3337524887899958 +/- 0.008042015443302093
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### MeanFromHyperbolicPropagate

**In plain words:** Gives the result of `MeanFromHyperbolic`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func MeanFromHyperbolicPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.MeanFromHyperbolicPropagate([]float64{0.5, 1.6}, []float64{0.01, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.3337524887899958 +/- 0.008042015443302093
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### HyperbolicFromTrueU

**In plain words:** Gives the result of `HyperbolicFromTrue` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func HyperbolicFromTrueU[T Float](trueAnomaly, e Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueAnomaly` | `Measured[T]` | as the plain call | value and standard deviation of the input `trueAnomaly` of `HyperbolicFromTrue` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `HyperbolicFromTrue` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.HyperbolicFromTrueU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 1.6, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.24656619850877792 +/- 0.0051952203466125
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### HyperbolicFromTruePropagate

**In plain words:** Gives the result of `HyperbolicFromTrue`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func HyperbolicFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.HyperbolicFromTruePropagate([]float64{0.5, 1.6}, []float64{0.01, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.24656619850877792 +/- 0.0051952203466125
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### CombinedPlaneChangeU

**In plain words:** Gives the result of `CombinedPlaneChange` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func CombinedPlaneChangeU[T Float](v1, v2, angle Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v1` | `Measured[T]` | as the plain call | value and standard deviation of the input `v1` of `CombinedPlaneChange` | as the plain call needs. The standard deviation is finite and at least 0. |
| `v2` | `Measured[T]` | as the plain call | value and standard deviation of the input `v2` of `CombinedPlaneChange` | as the plain call needs. The standard deviation is finite and at least 0. |
| `angle` | `Measured[T]` | as the plain call | value and standard deviation of the input `angle` of `CombinedPlaneChange` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.CombinedPlaneChangeU(orbit.Measured[float64]{Value: 7, StdDev: 0.01}, orbit.Measured[float64]{Value: 5, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
3.5453096716188153 +/- 0.007367726468180246
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### CombinedPlaneChangePropagate

**In plain words:** Gives the result of `CombinedPlaneChange`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func CombinedPlaneChangePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 3 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 3 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.CombinedPlaneChangePropagate([]float64{7, 5, 0.5}, []float64{0.01, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
3.5453096716188153 +/- 0.007367726468180246
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### BiellipticU

**In plain words:** Gives the result of `Bielliptic` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func BiellipticU[T Float](r1, rb, r2, mu Measured[T]) (BiEllipticU[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `Measured[T]` | as the plain call | value and standard deviation of the input `r1` of `Bielliptic` | as the plain call needs. The standard deviation is finite and at least 0. |
| `rb` | `Measured[T]` | as the plain call | value and standard deviation of the input `rb` of `Bielliptic` | as the plain call needs. The standard deviation is finite and at least 0. |
| `r2` | `Measured[T]` | as the plain call | value and standard deviation of the input `r2` of `Bielliptic` | as the plain call needs. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | as the plain call | value and standard deviation of the input `mu` of `Bielliptic` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `BiEllipticU[T]`. Each output holds the value, the standard deviation and the warning. The value is the plain result bit for bit. An output without a correct deviation has `Err` set and NaN values.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.BiellipticU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 5, StdDev: 0}, orbit.Measured[float64]{Value: 3, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Dv1)
```

```text
0.29099444873580566 +/- 0.002530800950958867
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### BiellipticPropagate

**In plain words:** Gives the result of `Bielliptic`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func BiellipticPropagate[T Float](values, stdDev []T, correlation [][]T) (BiEllipticPropagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 4 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 4 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `BiEllipticPropagated[T]`. Each output is a `Propagated[T]` with the value, the standard deviation, the warning and the gradient for each input. An output without a correct deviation has `Err` set.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.BiellipticPropagate([]float64{1, 5, 3, 1}, []float64{0.01, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Dv1.Output)
```

```text
0.29099444873580566 +/- 0.002530800950958867
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### PhasingU

**In plain words:** Gives the result of `Phasing` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func PhasingU[T Float](r, phase Measured[T], revs uint32, mu Measured[T]) (HohmannU[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `Measured[T]` | as the plain call | value and standard deviation of the input `r` of `Phasing` | as the plain call needs. The standard deviation is finite and at least 0. |
| `phase` | `Measured[T]` | as the plain call | value and standard deviation of the input `phase` of `Phasing` | as the plain call needs. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | as the plain call | value and standard deviation of the input `mu` of `Phasing` | as the plain call needs. The standard deviation is finite and at least 0. |
| `revs` | `uint32` | 1 | whole number of orbits, never differentiated | greater than 0. |

**Result:** `HohmannU[T]`. Each output holds the value, the standard deviation and the warning. The value is the plain result bit for bit. An output without a correct deviation has `Err` set and NaN values.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.PhasingU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, 2, orbit.Measured[float64]{Value: 1, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Dv1)
```

```text
0.013814233094886965 +/- 6.907116547443483e-05
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### PhasingPropagate

**In plain words:** Gives the result of `Phasing`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func PhasingPropagate[T Float](values []T, revs uint32, stdDev []T, correlation [][]T) (HohmannPropagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 3 entries, each as the plain call needs. |
| `revs` | `uint32` | 1 | whole number of orbits, never differentiated | greater than 0. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 3 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `HohmannPropagated[T]`. Each output is a `Propagated[T]` with the value, the standard deviation, the warning and the gradient for each input. An output without a correct deviation has `Err` set.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.PhasingPropagate([]float64{1, 0.5, 1}, 2, []float64{0.01, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Dv1.Output)
```

```text
0.013814233094886965 +/- 6.907116547443483e-05
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### NewJ2RatesU

**In plain words:** Gives the result of `NewJ2Rates` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func NewJ2RatesU[T Float](a, e, i, mu, j2, rEq Measured[T]) (J2RatesU[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Measured[T]` | as the plain call | value and standard deviation of the input `a` of `NewJ2Rates` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `NewJ2Rates` | as the plain call needs. The standard deviation is finite and at least 0. |
| `i` | `Measured[T]` | as the plain call | value and standard deviation of the input `i` of `NewJ2Rates` | as the plain call needs. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | as the plain call | value and standard deviation of the input `mu` of `NewJ2Rates` | as the plain call needs. The standard deviation is finite and at least 0. |
| `j2` | `Measured[T]` | as the plain call | value and standard deviation of the input `j2` of `NewJ2Rates` | as the plain call needs. The standard deviation is finite and at least 0. |
| `rEq` | `Measured[T]` | as the plain call | value and standard deviation of the input `rEq` of `NewJ2Rates` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `J2RatesU[T]`. Each output holds the value, the standard deviation and the warning. The value is the plain result bit for bit. An output without a correct deviation has `Err` set and NaN values.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.NewJ2RatesU(orbit.Measured[float64]{Value: 1.3, StdDev: 1e-06}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.RaanDot)
```

```text
-0.0002627260895460164 +/- 7.073394718546594e-10
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### NewJ2RatesPropagate

**In plain words:** Gives the result of `NewJ2Rates`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func NewJ2RatesPropagate[T Float](values, stdDev []T, correlation [][]T) (J2RatesPropagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 6 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 6 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `J2RatesPropagated[T]`. Each output is a `Propagated[T]` with the value, the standard deviation, the warning and the gradient for each input. An output without a correct deviation has `Err` set.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.NewJ2RatesPropagate([]float64{1.3, 0.1, 0.5, 1, 0.001, 0.7}, []float64{1e-06, 0, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.RaanDot.Output)
```

```text
-0.0002627260895460164 +/- 7.073394718546594e-10
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### NodalPeriodU

**In plain words:** Gives the result of `NodalPeriod` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func NodalPeriodU[T Float](a, e, i, mu, j2, rEq Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Measured[T]` | as the plain call | value and standard deviation of the input `a` of `NodalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `NodalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |
| `i` | `Measured[T]` | as the plain call | value and standard deviation of the input `i` of `NodalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | as the plain call | value and standard deviation of the input `mu` of `NodalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |
| `j2` | `Measured[T]` | as the plain call | value and standard deviation of the input `j2` of `NodalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |
| `rEq` | `Measured[T]` | as the plain call | value and standard deviation of the input `rEq` of `NodalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.NodalPeriodU(orbit.Measured[float64]{Value: 1.3, StdDev: 1e-06}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
9.304536659611205 +/- 1.0749186859151158e-05
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### NodalPeriodPropagate

**In plain words:** Gives the result of `NodalPeriod`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func NodalPeriodPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 6 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 6 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.NodalPeriodPropagate([]float64{1.3, 0.1, 0.5, 1, 0.001, 0.7}, []float64{1e-06, 0, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
9.304536659611205 +/- 1.0749186859151158e-05
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### ApsidalPeriodU

**In plain words:** Gives the result of `ApsidalPeriod` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func ApsidalPeriodU[T Float](a, e, i, mu, j2, rEq Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Measured[T]` | as the plain call | value and standard deviation of the input `a` of `ApsidalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `ApsidalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |
| `i` | `Measured[T]` | as the plain call | value and standard deviation of the input `i` of `ApsidalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | as the plain call | value and standard deviation of the input `mu` of `ApsidalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |
| `j2` | `Measured[T]` | as the plain call | value and standard deviation of the input `j2` of `ApsidalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |
| `rEq` | `Measured[T]` | as the plain call | value and standard deviation of the input `rEq` of `ApsidalPeriod` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.ApsidalPeriodU(orbit.Measured[float64]{Value: 1.3, StdDev: 1e-06}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
14724.299274798545 +/- 0.0396423442013807
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### ApsidalPeriodPropagate

**In plain words:** Gives the result of `ApsidalPeriod`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func ApsidalPeriodPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 6 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 6 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.ApsidalPeriodPropagate([]float64{1.3, 0.1, 0.5, 1, 0.001, 0.7}, []float64{1e-06, 0, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
14724.299274798545 +/- 0.0396423442013807
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### SunSynchronousInclinationU

**In plain words:** Gives the result of `SunSynchronousInclination` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func SunSynchronousInclinationU[T Float](a, e, raanDot, mu, j2, rEq Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Measured[T]` | as the plain call | value and standard deviation of the input `a` of `SunSynchronousInclination` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `SunSynchronousInclination` | as the plain call needs. The standard deviation is finite and at least 0. |
| `raanDot` | `Measured[T]` | as the plain call | value and standard deviation of the input `raanDot` of `SunSynchronousInclination` | as the plain call needs. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | as the plain call | value and standard deviation of the input `mu` of `SunSynchronousInclination` | as the plain call needs. The standard deviation is finite and at least 0. |
| `j2` | `Measured[T]` | as the plain call | value and standard deviation of the input `j2` of `SunSynchronousInclination` | as the plain call needs. The standard deviation is finite and at least 0. |
| `rEq` | `Measured[T]` | as the plain call | value and standard deviation of the input `rEq` of `SunSynchronousInclination` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.SunSynchronousInclinationU(orbit.Measured[float64]{Value: 1.3, StdDev: 1e-06}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: -0.0001, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
1.2302209574751353 +/- 9.541117789827556e-07
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### SunSynchronousInclinationPropagate

**In plain words:** Gives the result of `SunSynchronousInclination`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func SunSynchronousInclinationPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 6 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 6 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.SunSynchronousInclinationPropagate([]float64{1.3, 0.1, -0.0001, 1, 0.001, 0.7}, []float64{1e-06, 0, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
1.2302209574751353 +/- 9.541117789827556e-07
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### SunSynchronousSemiMajorAxisU

**In plain words:** Gives the result of `SunSynchronousSemiMajorAxis` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func SunSynchronousSemiMajorAxisU[T Float](e, i, raanDot, mu, j2, rEq Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `SunSynchronousSemiMajorAxis` | as the plain call needs. The standard deviation is finite and at least 0. |
| `i` | `Measured[T]` | as the plain call | value and standard deviation of the input `i` of `SunSynchronousSemiMajorAxis` | as the plain call needs. The standard deviation is finite and at least 0. |
| `raanDot` | `Measured[T]` | as the plain call | value and standard deviation of the input `raanDot` of `SunSynchronousSemiMajorAxis` | as the plain call needs. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | as the plain call | value and standard deviation of the input `mu` of `SunSynchronousSemiMajorAxis` | as the plain call needs. The standard deviation is finite and at least 0. |
| `j2` | `Measured[T]` | as the plain call | value and standard deviation of the input `j2` of `SunSynchronousSemiMajorAxis` | as the plain call needs. The standard deviation is finite and at least 0. |
| `rEq` | `Measured[T]` | as the plain call | value and standard deviation of the input `rEq` of `SunSynchronousSemiMajorAxis` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.SunSynchronousSemiMajorAxisU(orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 2, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 1e-06}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.8790615336160117 +/- 0.00025116043817600335
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### SunSynchronousSemiMajorAxisPropagate

**In plain words:** Gives the result of `SunSynchronousSemiMajorAxis`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func SunSynchronousSemiMajorAxisPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 6 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 6 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.SunSynchronousSemiMajorAxisPropagate([]float64{0.1, 2, 0.001, 1, 0.001, 1}, []float64{0, 0, 1e-06, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.8790615336160117 +/- 0.00025116043817600335
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### EccentricFromMeanU

**In plain words:** Gives the result of `EccentricFromMean` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func EccentricFromMeanU[T Float](meanAnomaly, e Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly` | `Measured[T]` | as the plain call | value and standard deviation of the input `meanAnomaly` of `EccentricFromMean` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `EccentricFromMean` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.EccentricFromMeanU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.6912502895937312 +/- 0.013006182190394688
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### EccentricFromMeanPropagate

**In plain words:** Gives the result of `EccentricFromMean`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func EccentricFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.EccentricFromMeanPropagate([]float64{0.5, 0.3}, []float64{0.01, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.6912502895937312 +/- 0.013006182190394688
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### HyperbolicFromMeanU

**In plain words:** Gives the result of `HyperbolicFromMean` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func HyperbolicFromMeanU[T Float](meanAnomaly, e Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly` | `Measured[T]` | as the plain call | value and standard deviation of the input `meanAnomaly` of `HyperbolicFromMean` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `HyperbolicFromMean` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.HyperbolicFromMeanU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 1.6, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.6862660597202612 +/- 0.010082780232296314
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### HyperbolicFromMeanPropagate

**In plain words:** Gives the result of `HyperbolicFromMean`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func HyperbolicFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.HyperbolicFromMeanPropagate([]float64{0.5, 1.6}, []float64{0.01, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.6862660597202612 +/- 0.010082780232296314
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### ParabolicMeanFromTrueU

**In plain words:** Gives the result of `ParabolicMeanFromTrue` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func ParabolicMeanFromTrueU[T Float](trueAnomaly Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueAnomaly` | `Measured[T]` | as the plain call | value and standard deviation of the input `trueAnomaly` of `ParabolicMeanFromTrue` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.ParabolicMeanFromTrueU(orbit.Measured[float64]{Value: 1, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.6006498288743455 +/- 0.0084298154035269
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### ParabolicMeanFromTruePropagate

**In plain words:** Gives the result of `ParabolicMeanFromTrue`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func ParabolicMeanFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 1 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 1 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.ParabolicMeanFromTruePropagate([]float64{1}, []float64{0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.6006498288743455 +/- 0.0084298154035269
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### TrueFromMeanU

**In plain words:** Gives the result of `TrueFromMean` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func TrueFromMeanU[T Float](meanAnomaly, e Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly` | `Measured[T]` | as the plain call | value and standard deviation of the input `meanAnomaly` of `TrueFromMean` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `TrueFromMean` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TrueFromMeanU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.9123670153609078 +/- 0.01613690947764932
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### TrueFromMeanPropagate

**In plain words:** Gives the result of `TrueFromMean`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func TrueFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 2 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 2 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TrueFromMeanPropagate([]float64{0.5, 0.3}, []float64{0.01, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.9123670153609078 +/- 0.01613690947764932
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### TimeOfFlightU

**In plain words:** Gives the result of `TimeOfFlight` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func TimeOfFlightU[T Float](p, e, nu1, nu2, mu Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Measured[T]` | as the plain call | value and standard deviation of the input `p` of `TimeOfFlight` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `TimeOfFlight` | as the plain call needs. The standard deviation is finite and at least 0. |
| `nu1` | `Measured[T]` | as the plain call | value and standard deviation of the input `nu1` of `TimeOfFlight` | as the plain call needs. The standard deviation is finite and at least 0. |
| `nu2` | `Measured[T]` | as the plain call | value and standard deviation of the input `nu2` of `TimeOfFlight` | as the plain call needs. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | as the plain call | value and standard deviation of the input `mu` of `TimeOfFlight` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TimeOfFlightU(orbit.Measured[float64]{Value: 1, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.5209747615727163 +/- 0.0007814621423590744
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### TimeOfFlightPropagate

**In plain words:** Gives the result of `TimeOfFlight`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func TimeOfFlightPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 5 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 5 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TimeOfFlightPropagate([]float64{1, 0.3, 0.2, 1, 1}, []float64{0.001, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.5209747615727163 +/- 0.0007814621423590744
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### TrueAtTimeU

**In plain words:** Gives the result of `TrueAtTime` with its standard deviation. Use it when each input is a measured number with a standard deviation.

**Call:** `func TrueAtTimeU[T Float](p, e, nu0, dt, mu Measured[T]) (Uncertain[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Measured[T]` | as the plain call | value and standard deviation of the input `p` of `TrueAtTime` | as the plain call needs. The standard deviation is finite and at least 0. |
| `e` | `Measured[T]` | as the plain call | value and standard deviation of the input `e` of `TrueAtTime` | as the plain call needs. The standard deviation is finite and at least 0. |
| `nu0` | `Measured[T]` | as the plain call | value and standard deviation of the input `nu0` of `TrueAtTime` | as the plain call needs. The standard deviation is finite and at least 0. |
| `dt` | `Measured[T]` | as the plain call | value and standard deviation of the input `dt` of `TrueAtTime` | as the plain call needs. The standard deviation is finite and at least 0. |
| `mu` | `Measured[T]` | as the plain call | value and standard deviation of the input `mu` of `TrueAtTime` | as the plain call needs. The standard deviation is finite and at least 0. |

**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TrueAtTimeU(orbit.Measured[float64]{Value: 1, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r)
```

```text
0.9715002496864995 +/- 0.001025303764687628
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### TrueAtTimePropagate

**In plain words:** Gives the result of `TrueAtTime`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.

**Call:** `func TrueAtTimePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | 5 entries, each as the plain call needs. |
| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | 5 entries, finite and at least 0. |
| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |

**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.
- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.
- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.
- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.

Causes for this call: An input breaks the limits above, or a slope is not finite.

**Example:**

```go
r, err := orbit.TrueAtTimePropagate([]float64{1, 0.3, 0.2, 0.5, 1}, []float64{0.001, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%v\n", r.Output)
```

```text
0.9715002496864995 +/- 0.001025303764687628
```

**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.

### Checkout — no Go release as of 2026-12-13

- Build the Go port from this repository. There is no Go registry release yet.
- Use all 55 public calculation functions with `float32` or `float64`.
- Use typed errors to find invalid inputs, missing answers, and failed searches.

See the [full release notes](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md).
Version v0 makes no stability promise. The intended tag form is `go/vX.Y.Z`.

## Help

Report a problem or ask for help on the [issues page](https://github.com/ricemath/ricemath-orbit/issues).
See the [Go API guide](https://github.com/ricemath/ricemath-orbit/blob/main/docs/go.md) for the port map and build checks.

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

## Technical notes

The pure Go package is a port of the Rust crate. It needs only the standard library.
Products that feed a sum use `T(x*y) + z` to round before addition and prevent fused multiply-add.
Vector operations keep the Rust operation order.
Tests replay the generated fixtures with the same per-row bounds as Rust and also check round trips and limits.
The [Go API guide](https://github.com/ricemath/ricemath-orbit/blob/main/docs/go.md) lists all validation sets and commands.
The optional `ricemath.com/orbit/cgo` package calls the Rust static library with the `ricemath_capi` build tag.
It needs a C compiler and a built Rust C library. It covers 28 functions in double and single precision.
Choose pure Go for portability and cheap small calls. Choose cgo when you need Rust's exact results.
The existing guide gives the cgo build command and measured call costs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
