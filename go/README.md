# orbit, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.


[![Go Reference](https://pkg.go.dev/badge/ricemath.com/orbit.svg)](https://pkg.go.dev/ricemath.com/orbit)

## Install

Install the released module (v0.1.2) with `go get ricemath.com/orbit@v0.1.2`.
Or build from a checkout with Go 1.24 or newer:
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
- [CwStateTransition](#cwstatetransition)
- [CwPropagate](#cwpropagate)
- [CwTwoImpulse](#cwtwoimpulse)
- [HillDriftPerOrbit](#hilldriftperorbit)
- [HillDriftRate](#hilldriftrate)
- [EdelbaumDeltaV](#edelbaumdeltav)
- [EdelbaumStartYaw](#edelbaumstartyaw)
- [ConstantAccelerationTime](#constantaccelerationtime)
- [OberthExcessSpeed](#oberthexcessspeed)
- [GroundTrackShift](#groundtrackshift)
- [RepeatGroundTrackSemiMajorAxis](#repeatgroundtracksemimajoraxis)
- [DepartureDeltaV](#departuredeltav)
- [Phasing](#phasing)
- [RendezvousPhaseAngle](#rendezvousphaseangle)
- [NewJ2Rates](#newj2rates)
- [SunSynchronousInclination](#sunsynchronousinclination)
- [NodalPeriod](#nodalperiod)
- [ApsidalPeriod](#apsidalperiod)
- [SunSynchronousSemiMajorAxis](#sunsynchronoussemimajoraxis)
- [Cr3bpMassRatio](#cr3bpmassratio)
- [Cr3bpAcceleration](#cr3bpacceleration)
- [JacobiConstant](#jacobiconstant)
- [NewLagrangePoints](#newlagrangepoints)
- [Cr3bpAngularRate](#cr3bpangularrate)
- [Cr3bpToSI](#cr3bptosi)
- [Cr3bpFromSI](#cr3bpfromsi)
- [Cr3bpTimeToSI](#cr3bptimetosi)
- [Cr3bpTimeFromSI](#cr3bptimefromsi)
- [StateTransitionMatrix](#statetransitionmatrix)
- [PropagateCovariance](#propagatecovariance)
- [PropagateCovarianceWithNoise](#propagatecovariancewithnoise)
- [StumpffC2](#stumpffc2)
- [StumpffC3](#stumpffc3)
- [Add](#add)
- [Sub](#sub)
- [Scale](#scale)
- [Dot](#dot)
- [Cross](#cross)
- [Norm](#norm)
- [ClassicalToEquinoctialU](#classicaltoequinoctialu)
- [ClassicalToEquinoctialPropagate](#classicaltoequinoctialpropagate)
- [EquinoctialToClassicalU](#equinoctialtoclassicalu)
- [EquinoctialToClassicalPropagate](#equinoctialtoclassicalpropagate)
- [TrueAtRadiusU](#trueatradiusu)
- [TrueAtRadiusPropagate](#trueatradiuspropagate)
- [ClassicalToStateU](#classicaltostateu)
- [ClassicalToStatePropagate](#classicaltostatepropagate)
- [ClassicalToDelaunayU](#classicaltodelaunayu)
- [ClassicalToDelaunayPropagate](#classicaltodelaunaypropagate)
- [DelaunayToClassicalU](#delaunaytoclassicalu)
- [DelaunayToClassicalPropagate](#delaunaytoclassicalpropagate)
- [EquinoctialToStateU](#equinoctialtostateu)
- [EquinoctialToStatePropagate](#equinoctialtostatepropagate)
- [MeanLongitudeFromTrueU](#meanlongitudefromtrueu)
- [MeanLongitudeFromTruePropagate](#meanlongitudefromtruepropagate)
- [EccentricLongitudeFromMeanU](#eccentriclongitudefrommeanu)
- [EccentricLongitudeFromMeanPropagate](#eccentriclongitudefrommeanpropagate)
- [TrueLongitudeFromMeanU](#truelongitudefrommeanu)
- [TrueLongitudeFromMeanPropagate](#truelongitudefrommeanpropagate)
- [UniversalAnomalyU](#universalanomalyu)
- [UniversalAnomalyPropagate](#universalanomalypropagate)
- [PropagateJ2SecularU](#propagatej2secularu)
- [PropagateJ2SecularPropagate](#propagatej2secularpropagate)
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

### CwStateTransition

**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

**Call:** `func CwStateTransition[T Float](n, t T) (Matrix6[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` | rad/s | mean motion of the target | finite and greater than zero. |
| `t` | `T` | s | elapsed time | finite, may be negative. |

**Result:** `Matrix6[T]`. A 6 by 6 matrix with the state order `x, y, z, vx, vy, vz`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
m, err := orbit.CwStateTransition(0.00113, 1700.0)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", m[0][0])
```

```text
+5.029267376
```

**Method:** Evaluates the closed-form Clohessy-Wiltshire solution with sine and cosine of `n t`.

### CwPropagate

**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

**Call:** `func CwPropagate[T Float](r0, v0 [3]T, n, t T) (State[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r0` | `[3]T` | L | start position of the chaser in the frame of the target | three finite numbers. |
| `v0` | `[3]T` | L/t | start velocity | three finite numbers. |
| `n` | `T` | rad/s | mean motion of the target | finite and greater than zero. |
| `t` | `T` | s | elapsed time | finite, may be negative. |

**Result:** `State[T]`. Position `R` in `L` and velocity `V` in `L/t` at time `t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
s, err := orbit.CwPropagate([3]float64{100, -250, 40}, [3]float64{0.2, -0.1, 0.05}, 0.00113, 1700.0)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", s.R[0])
```

```text
+431.460141
```

**Method:** Multiplies the transition matrix with the start state.

### CwTwoImpulse

**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

**Call:** `func CwTwoImpulse[T Float](r0, v0 [3]T, n, tof T) (TwoImpulse[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r0` | `[3]T` | L | start position | three finite numbers. |
| `v0` | `[3]T` | L/t | start velocity | three finite numbers. |
| `n` | `T` | rad/s | mean motion of the target | finite and greater than zero. |
| `tof` | `T` | s | flight time | finite and greater than zero. |

**Result:** `TwoImpulse[T]`. The first burn `Dv1` and the second burn `Dv2`, each three numbers in `L/t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
b, err := orbit.CwTwoImpulse([3]float64{100, 0, 0}, [3]float64{}, 0.0011, 2000.0)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", b.Dv1[0])
```

```text
-0.1062123413
```

**Method:** Solves the position block of the transition matrix for the start velocity, then cancels the arrival velocity. A singular block (`n tof` near a multiple of pi) gives `NoValueError`.

### HillDriftPerOrbit

**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

**Call:** `func HillDriftPerOrbit[T Float](da T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `T` | L | semi-major axis of the chaser minus that of the target | finite. |

**Result:** `T`. Along-track drift per orbit in `L`; negative when `da` is positive.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
d, err := orbit.HillDriftPerOrbit(1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", d)
```

```text
-9.424777961
```

**Method:** Returns minus three pi times `da`.

### HillDriftRate

**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

**Call:** `func HillDriftRate[T Float](n, da T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` | rad/s | mean motion of the target | finite and greater than zero. |
| `da` | `T` | L | semi-major axis of the chaser minus that of the target | finite. |

**Result:** `T`. Along-track drift rate in `L/t`; negative when `da` is positive.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
d, err := orbit.HillDriftRate(0.001, 10.0)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", d)
```

```text
-0.015
```

**Method:** Returns minus one and a half times `n` times `da`.

### EdelbaumDeltaV

**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

**Call:** `func EdelbaumDeltaV[T Float](v0, vf, di T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v0` | `T` | L/t | circular speed of the start orbit | finite and greater than zero. |
| `vf` | `T` | L/t | circular speed of the final orbit | finite and greater than zero. |
| `di` | `T` | rad | inclination change | finite in `[0, 2]`. |

**Result:** `T`. Delta-v of the whole low-thrust transfer in `L/t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
d, err := orbit.EdelbaumDeltaV(7.726, 3.0747, 0.4974188368183839)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", d)
```

```text
+5.950974108
```

**Method:** Uses the Edelbaum formula written with `hypot` to avoid cancellation.

### EdelbaumStartYaw

**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

**Call:** `func EdelbaumStartYaw[T Float](v0, vf, di T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v0` | `T` | L/t | circular speed of the start orbit | finite and greater than zero. |
| `vf` | `T` | L/t | circular speed of the final orbit | finite and greater than zero. |
| `di` | `T` | rad | inclination change | finite in `[0, 2]`. |

**Result:** `T`. Yaw angle of the thrust at the start in rad, in `[0, pi]`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
b, err := orbit.EdelbaumStartYaw(7.0, 7.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", b)
```

```text
+1.178097245
```

**Method:** Uses `atan2` of the sine of the plane-change angle and the speed ratio term.

### ConstantAccelerationTime

**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

**Call:** `func ConstantAccelerationTime[T Float](dv, a T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dv` | `T` | L/t | speed change | finite and at least zero. |
| `a` | `T` | L/t^2 | acceleration | finite and greater than zero. |

**Result:** `T`. Burn time in s when `dv` is in `L/t` with `t` in s.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
d, err := orbit.ConstantAccelerationTime(3.0, 0.001)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", d)
```

```text
+3000
```

**Method:** Divides the speed change by the acceleration.

### OberthExcessSpeed

**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

**Call:** `func OberthExcessSpeed[T Float](vInf, dv, rp, mu T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vInf` | `T` | L/t | excess speed before the burn | finite and at least zero. |
| `dv` | `T` | L/t | burn along the velocity at periapsis | finite, may be negative. |
| `rp` | `T` | L | periapsis radius | finite and greater than zero. |
| `mu` | `T` | L^3/t^2 | gravitational parameter | finite and greater than zero. |

**Result:** `T`. Excess speed after the burn in `L/t`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
v, err := orbit.OberthExcessSpeed(0.0, 1.0, 7000.0, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", v)
```

```text
+4.726887116
```

**Method:** Uses the energy equation at periapsis, written to avoid cancellation. A burn that leaves the orbit bound gives `NoValueError`.

### GroundTrackShift

**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

**Call:** `func GroundTrackShift[T Float](period, omega T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | `T` | s | orbit period | finite and greater than zero. |
| `omega` | `T` | rad/s | rotation rate of the body | finite. |

**Result:** `T`. Shift of the ground track per orbit in rad; west is negative.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
d, err := orbit.GroundTrackShift(5400.0, 7.2921159e-5)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", d)
```

```text
-0.3937742586
```

**Method:** Returns minus `omega` times the period.

### RepeatGroundTrackSemiMajorAxis

**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

**Call:** `func RepeatGroundTrackSemiMajorAxis[T Float](revs, days uint32, omega, mu T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `revs` | `uint32` | 1 | orbits in one repeat cycle | greater than zero. |
| `days` | `uint32` | 1 | body rotations in one repeat cycle | greater than zero. |
| `omega` | `T` | rad/s | rotation rate of the body | finite and greater than zero. |
| `mu` | `T` | L^3/t^2 | gravitational parameter | finite and greater than zero. |

**Result:** `T`. Semi-major axis of the circular repeat orbit in `L`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): no finite result exists for this calculation. Use a representable scale and a path that has the requested result.

Causes for this call: An input breaks the limits above, or a calculated value is not finite.

**Example:**

```go
a, err := orbit.RepeatGroundTrackSemiMajorAxis(15, 1, 7.2921159e-5, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%+.10g\n", a)
```

```text
+6932.385589
```

**Method:** Finds the period from the cycle and applies Kepler's third law.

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

### Cr3bpMassRatio

**In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

**Call:** `func Cr3bpMassRatio[T Float](m1, m2 T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m1` | `T` | - | mass of the larger body in any one unit | finite and greater than zero. |
| `m2` | `T` | - | mass of the smaller body in the same unit | finite, greater than zero and at most `m1`. |

**Result:** The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: `m1` or `m2` breaks the limits above.

**Example:**

```go
value, err := orbit.Cr3bpMassRatio(5.972e24, 7.342e22)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", value)
```

```text
0.01214473105
```

**Method:** Divides the smaller mass by the total mass.

### Cr3bpAcceleration

**In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

**Call:** `func Cr3bpAcceleration[T Float](r, v [3]T, m T) ([3]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `T` | - | position in distance units | three finite numbers, not at a body. |
| `v` | `T` | - | velocity in the rotating frame | three finite numbers. |
| `m` | `T` | - | mass ratio | finite, greater than zero and at most 1/2. |

**Result:** The acceleration `[ax, ay, az]` in the same units.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: An input breaks the limits above, or a value is not finite.

**Example:**

```go
a, err := orbit.Cr3bpAcceleration([3]float64{0.8, 0.1, 0.05}, [3]float64{0, 0.2, 0}, 0.01215058560962404)
if err != nil {
	panic(err)
}
fmt.Printf("%+.8g %+.8g %+.8g\n", a[0], a[1], a[2])
```

```text
-0.037595031 -0.19560058 -0.14780029
```

**Method:** Adds the two gravity terms, the centrifugal term and the Coriolis term.

### JacobiConstant

**In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

**Call:** `func JacobiConstant[T Float](r, v [3]T, m T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `T` | - | position in distance units | three finite numbers, not at a body. |
| `v` | `T` | - | velocity in the rotating frame | three finite numbers. |
| `m` | `T` | - | mass ratio | finite, greater than zero and at most 1/2. |

**Result:** The Jacobi constant, a number without unit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: An input breaks the limits above, or a value is not finite.

**Example:**

```go
c, err := orbit.JacobiConstant([3]float64{0.8, 0.1, 0.05}, [3]float64{0, 0.2, 0}, 0.01215058560962404)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", c)
```

```text
3.131112591
```

**Method:** Evaluates the closed form of the constant.

### NewLagrangePoints

**In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

**Call:** `func NewLagrangePoints[T Float](m T) (LagrangePoints[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `T` | - | mass ratio | finite, greater than zero and at most 1/2. |

**Result:** The five points `l1` to `l5`, each as `[x, y, z]` in distance units.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: `m` breaks the limits above, or the search does not converge in 200 steps.

**Example:**

```go
p, err := orbit.NewLagrangePoints(0.01215058560962404)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", p.L1[0], p.L4[1])
```

```text
0.8369151258 0.8660254038
```

**Method:** Solves the x-axis acceleration for the three line points with Newton steps kept in a bracket.

### Cr3bpAngularRate

**In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

**Call:** `func Cr3bpAngularRate[T Float](muTotal, a T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `muTotal` | `T` | - | summed gravity strength in `m^3/s^2` | finite and greater than zero. |
| `a` | `T` | - | distance between the bodies in m | finite and greater than zero. |

**Result:** The angular rate in rad/s.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: An input breaks the limits above, or the result is not finite.

**Example:**

```go
n, err := orbit.Cr3bpAngularRate(4.035032e14, 3.844e8)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", n)
```

```text
2.665314262e-06
```

**Method:** Takes the square root of `mu_total / a^3`.

### Cr3bpToSI

**In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

**Call:** `func Cr3bpToSI[T Float](state State[T], a, n T) (State[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | `T` | - | position and velocity in three-body units | finite numbers. |
| `a` | `T` | - | distance between the bodies in m | finite and greater than zero. |
| `n` | `T` | - | angular rate in rad/s | finite and greater than zero. |

**Result:** The state in m and m/s.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: An input breaks the limits above, or a value is not finite.

**Example:**

```go
s, err := orbit.Cr3bpToSI(orbit.State[float64]{R: [3]float64{0.8, 0.1, 0.05}, V: [3]float64{0, 0.2, 0}}, 3.844e8, 2.665e-6)
if err != nil {
	panic(err)
}
fmt.Printf("%.8g %.8g\n", s.R[0], s.V[1])
```

```text
3.0752e+08 204.8852
```

**Method:** Multiplies each part by its unit factor.

### Cr3bpFromSI

**In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

**Call:** `func Cr3bpFromSI[T Float](state State[T], a, n T) (State[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | `T` | - | position in m and velocity in m/s | finite numbers. |
| `a` | `T` | - | distance between the bodies in m | finite and greater than zero. |
| `n` | `T` | - | angular rate in rad/s | finite and greater than zero. |

**Result:** The state in three-body units.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: An input breaks the limits above, or a value is not finite.

**Example:**

```go
s, err := orbit.Cr3bpFromSI(orbit.State[float64]{R: [3]float64{3.0752e8, 3.844e7, 1.922e7}, V: [3]float64{0, 204.9, 0}}, 3.844e8, 2.665e-6)
if err != nil {
	panic(err)
}
fmt.Printf("%.8g %.8g\n", s.R[0], s.V[1])
```

```text
0.8 0.20001445
```

**Method:** Divides each part by its unit factor.

### Cr3bpTimeToSI

**In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

**Call:** `func Cr3bpTimeToSI[T Float](t, n T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | - | time in three-body units | finite. |
| `n` | `T` | - | angular rate in rad/s | finite and greater than zero. |

**Result:** The time in s.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: An input breaks the limits above, or the result is not finite.

**Example:**

```go
v, err := orbit.Cr3bpTimeToSI(6.283185307179586, 2.665e-6)
if err != nil {
	panic(err)
}
fmt.Printf("%.8g\n", v)
```

```text
2357668
```

**Method:** Divides the time by the angular rate.

### Cr3bpTimeFromSI

**In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

**Call:** `func Cr3bpTimeFromSI[T Float](t, n T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | - | time in s | finite. |
| `n` | `T` | - | angular rate in rad/s | finite and greater than zero. |

**Result:** The time in three-body units.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: An input breaks the limits above, or the result is not finite.

**Example:**

```go
v, err := orbit.Cr3bpTimeFromSI(2.358e6, 2.665e-6)
if err != nil {
	panic(err)
}
fmt.Printf("%.8g\n", v)
```

```text
6.28407
```

**Method:** Multiplies the time by the angular rate.

### StateTransitionMatrix

**In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

**Call:** `func StateTransitionMatrix[T Float](state State[T], dt, mu T) (Matrix6[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | `T` | - | position in `L` and velocity in `L/t` | finite, position not zero. |
| `dt` | `T` | - | time step in `t` | finite, may be negative. |
| `mu` | `T` | - | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** A 6 by 6 matrix of numbers, row by row.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: An input breaks the limits above, or the propagation or an entry is not finite.

**Example:**

```go
m, err := orbit.StateTransitionMatrix(orbit.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 1}}, 600.0, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%.8g %.8g\n", m[0][0], m[3][4])
```

```text
1.4017981 0.22536762
```

**Method:** Takes forward derivatives of the universal-variable step with the implicit derivative of the Kepler equation.

### PropagateCovariance

**In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

**Call:** `func PropagateCovariance[T Float](state State[T], cov Matrix6[T], dt, mu T) (Matrix6[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | `T` | - | position in `L` and velocity in `L/t` | finite, position not zero. |
| `cov` | `T` | - | 6 by 6 covariance of the state | finite, symmetric, no negative diagonal. |
| `dt` | `T` | - | time step in `t` | finite, may be negative. |
| `mu` | `T` | - | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: An input breaks the limits above, or an entry is not finite.

**Example:**

```go
var p orbit.Matrix6[float64]
for i := range p {
	p[i][i] = 1e-6
}
c, err := orbit.PropagateCovariance(orbit.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 1}}, p, 600.0, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%.8g %.8g\n", c[0][0], c[1][1])
```

```text
0.45264961 0.33053086
```

**Method:** Multiplies the matrix, the covariance and the transposed matrix.

### PropagateCovarianceWithNoise

**In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

**Call:** `func PropagateCovarianceWithNoise[T Float](state State[T], cov, noise Matrix6[T], dt, mu T) (Matrix6[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | `T` | - | position in `L` and velocity in `L/t` | finite, position not zero. |
| `cov` | `T` | - | 6 by 6 covariance of the state | finite, symmetric, no negative diagonal. |
| `noise` | `T` | - | 6 by 6 process noise to add | finite, symmetric, no negative diagonal. |
| `dt` | `T` | - | time step in `t` | finite, may be negative. |
| `mu` | `T` | - | gravity strength in `L^3/t^2` | finite and greater than zero. |

**Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit.

**Errors:**

- `*InvalidInputError` (`ErrInvalidInput`): an input is not finite or breaks its limits. Correct the named input using the table above.
- `*NoValueError` (`ErrNoValue`): a calculated value is not finite. Choose inputs with a representable result.

Causes for this call: An input breaks the limits above, or an entry is not finite.

**Example:**

```go
var p orbit.Matrix6[float64]
for i := range p {
	p[i][i] = 1e-6
}
c, err := orbit.PropagateCovarianceWithNoise(orbit.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 1}}, p, p, 600.0, 398600.4418)
if err != nil {
	panic(err)
}
fmt.Printf("%.8g %.8g\n", c[0][0], c[1][1])
```

```text
0.45265061 0.33053186
```

**Method:** Adds the noise matrix to `M P M^T`.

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


## Numbers with an uncertainty

This section is optional. Everything above works without it.

Plain call:

```go
nu, err := orbit.TrueFromMean(1.0, 0.1)
fmt.Println(err == nil, nu)
```

```text
true 1.1794692626997687
```

Call with a measured number (value and standard deviation) for each input, in the same order:

```go
nu, err := orbit.TrueFromMeanU(orbit.Measured[float64]{Value: 1.0, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.1, StdDev: 0.005})
fmt.Println(err == nil, nu.Value)
```

```text
true 1.1794692626997687
```

The value is the same as the plain result, bit for bit. The guide [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side, warnings, unavailable outputs and correlated inputs.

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

## Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

<<<<<<< HEAD
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_batch, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, eccentric_from_mean_batch, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, stumpff_c2_batch, true_from_mean_batch
=======
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u
>>>>>>> origin/dev-001

## Release notes

### StumpffC2U
**In plain words:** Gives the result of `StumpffC2` with its standard deviation, for measured inputs.
**Call:** `func StumpffC2U[T Float](psi Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.StumpffC2U(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}); fmt.Printf("%v\n", r)
```
```text
0.4795108058487397 +/- 0.00040296241831910953
```
### StumpffC2Propagate
**In plain words:** Gives the result of `StumpffC2`, its standard deviation and its gradient.
**Call:** `func StumpffC2Propagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 1 values, 1 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.StumpffC2Propagate([]float64{0.5}, []float64{0.01}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.4795108058487397 +/- 0.00040296241831910953
```
### StumpffC3U
**In plain words:** Gives the result of `StumpffC3` with its standard deviation, for measured inputs.
**Call:** `func StumpffC3U[T Float](psi Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.StumpffC3U(orbit.Measured[float64]{Value: 2.5, StdDev: 0.01}); fmt.Printf("%v\n", r)
```
```text
0.14703131748744389 +/- 7.39140498004961e-05
```
### StumpffC3Propagate
**In plain words:** Gives the result of `StumpffC3`, its standard deviation and its gradient.
**Call:** `func StumpffC3Propagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 1 values, 1 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.StumpffC3Propagate([]float64{2.5}, []float64{0.01}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.14703131748744389 +/- 7.39140498004961e-05
```
### MeanFromEccentricU
**In plain words:** Gives the result of `MeanFromEccentric` with its standard deviation, for measured inputs.
**Call:** `func MeanFromEccentricU[T Float](eccentricAnomaly, e Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentricAnomaly`, `e` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.MeanFromEccentricU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.3561723384187391 +/- 0.007367252314328883
```
### MeanFromEccentricPropagate
**In plain words:** Gives the result of `MeanFromEccentric`, its standard deviation and its gradient.
**Call:** `func MeanFromEccentricPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.MeanFromEccentricPropagate([]float64{0.5, 0.3}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.3561723384187391 +/- 0.007367252314328883
```
### MeanFromHyperbolicU
**In plain words:** Gives the result of `MeanFromHyperbolic` with its standard deviation, for measured inputs.
**Call:** `func MeanFromHyperbolicU[T Float](hyperbolicAnomaly, e Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolicAnomaly`, `e` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.MeanFromHyperbolicU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 1.6, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.3337524887899958 +/- 0.008042015443302093
```
### MeanFromHyperbolicPropagate
**In plain words:** Gives the result of `MeanFromHyperbolic`, its standard deviation and its gradient.
**Call:** `func MeanFromHyperbolicPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.MeanFromHyperbolicPropagate([]float64{0.5, 1.6}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.3337524887899958 +/- 0.008042015443302093
```
### HyperbolicFromTrueU
**In plain words:** Gives the result of `HyperbolicFromTrue` with its standard deviation, for measured inputs.
**Call:** `func HyperbolicFromTrueU[T Float](trueAnomaly, e Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueAnomaly`, `e` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.HyperbolicFromTrueU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 1.6, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.24656619850877792 +/- 0.0051952203466125
```
### HyperbolicFromTruePropagate
**In plain words:** Gives the result of `HyperbolicFromTrue`, its standard deviation and its gradient.
**Call:** `func HyperbolicFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.HyperbolicFromTruePropagate([]float64{0.5, 1.6}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.24656619850877792 +/- 0.0051952203466125
```
### CombinedPlaneChangeU
**In plain words:** Gives the result of `CombinedPlaneChange` with its standard deviation, for measured inputs.
**Call:** `func CombinedPlaneChangeU[T Float](v1, v2, angle Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v1`, `v2`, `angle` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.CombinedPlaneChangeU(orbit.Measured[float64]{Value: 7, StdDev: 0.01}, orbit.Measured[float64]{Value: 5, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
3.5453096716188153 +/- 0.007367726468180246
```
### CombinedPlaneChangePropagate
**In plain words:** Gives the result of `CombinedPlaneChange`, its standard deviation and its gradient.
**Call:** `func CombinedPlaneChangePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 3 values, 3 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.CombinedPlaneChangePropagate([]float64{7, 5, 0.5}, []float64{0.01, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
3.5453096716188153 +/- 0.007367726468180246
```
### BiellipticU
**In plain words:** Gives the result of `Bielliptic` with its standard deviation, for measured inputs.
**Call:** `func BiellipticU[T Float](r1, rb, r2, mu Measured[T]) (BiEllipticU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1`, `rb`, `r2`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `BiEllipticU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.BiellipticU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 5, StdDev: 0}, orbit.Measured[float64]{Value: 3, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r.Dv1)
```
```text
0.29099444873580566 +/- 0.002530800950958867
```
### BiellipticPropagate
**In plain words:** Gives the result of `Bielliptic`, its standard deviation and its gradient.
**Call:** `func BiellipticPropagate[T Float](values, stdDev []T, correlation [][]T) (BiEllipticPropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 4 values, 4 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `BiEllipticPropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.BiellipticPropagate([]float64{1, 5, 3, 1}, []float64{0.01, 0, 0, 0}, nil); fmt.Printf("%v\n", r.Dv1.Output)
```
```text
0.29099444873580566 +/- 0.002530800950958867
```
### PhasingU
**In plain words:** Gives the result of `Phasing` with its standard deviation, for measured inputs.
**Call:** `func PhasingU[T Float](r, phase Measured[T], revs uint32, mu Measured[T]) (HohmannU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r`, `phase`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `HohmannU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.PhasingU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, 2, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r.Dv1)
```
```text
0.013814233094886965 +/- 6.907116547443483e-05
```
### PhasingPropagate
**In plain words:** Gives the result of `Phasing`, its standard deviation and its gradient.
**Call:** `func PhasingPropagate[T Float](values []T, revs uint32, stdDev []T, correlation [][]T) (HohmannPropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 3 values, 3 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `HohmannPropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.PhasingPropagate([]float64{1, 0.5, 1}, 2, []float64{0.01, 0, 0}, nil); fmt.Printf("%v\n", r.Dv1.Output)
```
```text
0.013814233094886965 +/- 6.907116547443483e-05
```
### NewJ2RatesU
**In plain words:** Gives the result of `NewJ2Rates` with its standard deviation, for measured inputs.
**Call:** `func NewJ2RatesU[T Float](a, e, i, mu, j2, rEq Measured[T]) (J2RatesU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a`, `e`, `i`, `mu`, `j2`, `rEq` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `J2RatesU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.NewJ2RatesU(orbit.Measured[float64]{Value: 1.3, StdDev: 1e-06}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0}); fmt.Printf("%v\n", r.RaanDot)
```
```text
-0.0002627260895460164 +/- 7.073394718546594e-10
```
### NewJ2RatesPropagate
**In plain words:** Gives the result of `NewJ2Rates`, its standard deviation and its gradient.
**Call:** `func NewJ2RatesPropagate[T Float](values, stdDev []T, correlation [][]T) (J2RatesPropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 6 values, 6 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `J2RatesPropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.NewJ2RatesPropagate([]float64{1.3, 0.1, 0.5, 1, 0.001, 0.7}, []float64{1e-06, 0, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.RaanDot.Output)
```
```text
-0.0002627260895460164 +/- 7.073394718546594e-10
```
### NodalPeriodU
**In plain words:** Gives the result of `NodalPeriod` with its standard deviation, for measured inputs.
**Call:** `func NodalPeriodU[T Float](a, e, i, mu, j2, rEq Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a`, `e`, `i`, `mu`, `j2`, `rEq` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.NodalPeriodU(orbit.Measured[float64]{Value: 1.3, StdDev: 1e-06}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
9.304536659611205 +/- 1.0749186859151158e-05
```
### NodalPeriodPropagate
**In plain words:** Gives the result of `NodalPeriod`, its standard deviation and its gradient.
**Call:** `func NodalPeriodPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 6 values, 6 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.NodalPeriodPropagate([]float64{1.3, 0.1, 0.5, 1, 0.001, 0.7}, []float64{1e-06, 0, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
9.304536659611205 +/- 1.0749186859151158e-05
```
### ApsidalPeriodU
**In plain words:** Gives the result of `ApsidalPeriod` with its standard deviation, for measured inputs.
**Call:** `func ApsidalPeriodU[T Float](a, e, i, mu, j2, rEq Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a`, `e`, `i`, `mu`, `j2`, `rEq` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.ApsidalPeriodU(orbit.Measured[float64]{Value: 1.3, StdDev: 1e-06}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
14724.299274798545 +/- 0.0396423442013807
```
### ApsidalPeriodPropagate
**In plain words:** Gives the result of `ApsidalPeriod`, its standard deviation and its gradient.
**Call:** `func ApsidalPeriodPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 6 values, 6 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.ApsidalPeriodPropagate([]float64{1.3, 0.1, 0.5, 1, 0.001, 0.7}, []float64{1e-06, 0, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
14724.299274798545 +/- 0.0396423442013807
```
### SunSynchronousInclinationU
**In plain words:** Gives the result of `SunSynchronousInclination` with its standard deviation, for measured inputs.
**Call:** `func SunSynchronousInclinationU[T Float](a, e, raanDot, mu, j2, rEq Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a`, `e`, `raanDot`, `mu`, `j2`, `rEq` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.SunSynchronousInclinationU(orbit.Measured[float64]{Value: 1.3, StdDev: 1e-06}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: -0.0001, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
1.2302209574751353 +/- 9.541117789827556e-07
```
### SunSynchronousInclinationPropagate
**In plain words:** Gives the result of `SunSynchronousInclination`, its standard deviation and its gradient.
**Call:** `func SunSynchronousInclinationPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 6 values, 6 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.SunSynchronousInclinationPropagate([]float64{1.3, 0.1, -0.0001, 1, 0.001, 0.7}, []float64{1e-06, 0, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
1.2302209574751353 +/- 9.541117789827556e-07
```
### SunSynchronousSemiMajorAxisU
**In plain words:** Gives the result of `SunSynchronousSemiMajorAxis` with its standard deviation, for measured inputs.
**Call:** `func SunSynchronousSemiMajorAxisU[T Float](e, i, raanDot, mu, j2, rEq Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e`, `i`, `raanDot`, `mu`, `j2`, `rEq` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.SunSynchronousSemiMajorAxisU(orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 2, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 1e-06}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.001, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.8790615336160117 +/- 0.00025116043817600335
```
### SunSynchronousSemiMajorAxisPropagate
**In plain words:** Gives the result of `SunSynchronousSemiMajorAxis`, its standard deviation and its gradient.
**Call:** `func SunSynchronousSemiMajorAxisPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 6 values, 6 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.SunSynchronousSemiMajorAxisPropagate([]float64{0.1, 2, 0.001, 1, 0.001, 1}, []float64{0, 0, 1e-06, 0, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.8790615336160117 +/- 0.00025116043817600335
```
### EccentricFromMeanU
**In plain words:** Gives the result of `EccentricFromMean` with its standard deviation, for measured inputs.
**Call:** `func EccentricFromMeanU[T Float](meanAnomaly, e Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly`, `e` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.EccentricFromMeanU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.6912502895937312 +/- 0.013006182190394688
```
### EccentricFromMeanPropagate
**In plain words:** Gives the result of `EccentricFromMean`, its standard deviation and its gradient.
**Call:** `func EccentricFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.EccentricFromMeanPropagate([]float64{0.5, 0.3}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.6912502895937312 +/- 0.013006182190394688
```
### HyperbolicFromMeanU
**In plain words:** Gives the result of `HyperbolicFromMean` with its standard deviation, for measured inputs.
**Call:** `func HyperbolicFromMeanU[T Float](meanAnomaly, e Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly`, `e` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.HyperbolicFromMeanU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 1.6, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.6862660597202612 +/- 0.010082780232296314
```
### HyperbolicFromMeanPropagate
**In plain words:** Gives the result of `HyperbolicFromMean`, its standard deviation and its gradient.
**Call:** `func HyperbolicFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.HyperbolicFromMeanPropagate([]float64{0.5, 1.6}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.6862660597202612 +/- 0.010082780232296314
```
### ParabolicMeanFromTrueU
**In plain words:** Gives the result of `ParabolicMeanFromTrue` with its standard deviation, for measured inputs.
**Call:** `func ParabolicMeanFromTrueU[T Float](trueAnomaly Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueAnomaly` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.ParabolicMeanFromTrueU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}); fmt.Printf("%v\n", r)
```
```text
0.6006498288743455 +/- 0.0084298154035269
```
### ParabolicMeanFromTruePropagate
**In plain words:** Gives the result of `ParabolicMeanFromTrue`, its standard deviation and its gradient.
**Call:** `func ParabolicMeanFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 1 values, 1 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.ParabolicMeanFromTruePropagate([]float64{1}, []float64{0.01}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.6006498288743455 +/- 0.0084298154035269
```
### TrueFromMeanU
**In plain words:** Gives the result of `TrueFromMean` with its standard deviation, for measured inputs.
**Call:** `func TrueFromMeanU[T Float](meanAnomaly, e Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly`, `e` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueFromMeanU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.9123670153609078 +/- 0.01613690947764932
```
### TrueFromMeanPropagate
**In plain words:** Gives the result of `TrueFromMean`, its standard deviation and its gradient.
**Call:** `func TrueFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueFromMeanPropagate([]float64{0.5, 0.3}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.9123670153609078 +/- 0.01613690947764932
```
### TimeOfFlightU
**In plain words:** Gives the result of `TimeOfFlight` with its standard deviation, for measured inputs.
**Call:** `func TimeOfFlightU[T Float](p, e, nu1, nu2, mu Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `e`, `nu1`, `nu2`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TimeOfFlightU(orbit.Measured[float64]{Value: 1, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.5209747615727163 +/- 0.0007814621423590744
```
### TimeOfFlightPropagate
**In plain words:** Gives the result of `TimeOfFlight`, its standard deviation and its gradient.
**Call:** `func TimeOfFlightPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 5 values, 5 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TimeOfFlightPropagate([]float64{1, 0.3, 0.2, 1, 1}, []float64{0.001, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.5209747615727163 +/- 0.0007814621423590744
```
### TrueAtTimeU
**In plain words:** Gives the result of `TrueAtTime` with its standard deviation, for measured inputs.
**Call:** `func TrueAtTimeU[T Float](p, e, nu0, dt, mu Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `e`, `nu0`, `dt`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueAtTimeU(orbit.Measured[float64]{Value: 1, StdDev: 0.001}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.9715002496864995 +/- 0.001025303764687628
```
### TrueAtTimePropagate
**In plain words:** Gives the result of `TrueAtTime`, its standard deviation and its gradient.
**Call:** `func TrueAtTimePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 5 values, 5 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueAtTimePropagate([]float64{1, 0.3, 0.2, 0.5, 1}, []float64{0.001, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.9715002496864995 +/- 0.001025303764687628
```
### TrueFromEccentricU
**In plain words:** Gives the result of `TrueFromEccentric` with its standard deviation, for measured inputs.
**Call:** `func TrueFromEccentricU[T Float](eccentricAnomaly, e Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentricAnomaly`, `e` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueFromEccentricU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.6697346774459925 +/- 0.012948371532784194
```
### TrueFromEccentricPropagate
**In plain words:** Gives the result of `TrueFromEccentric`, its standard deviation and its gradient.
**Call:** `func TrueFromEccentricPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueFromEccentricPropagate([]float64{0.5, 0.3}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.6697346774459925 +/- 0.012948371532784194
```
### EccentricFromTrueU
**In plain words:** Gives the result of `EccentricFromTrue` with its standard deviation, for measured inputs.
**Call:** `func EccentricFromTrueU[T Float](trueAnomaly, e Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueAnomaly`, `e` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.EccentricFromTrueU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.3704442314423711 +/- 0.007551319991128814
```
### EccentricFromTruePropagate
**In plain words:** Gives the result of `EccentricFromTrue`, its standard deviation and its gradient.
**Call:** `func EccentricFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.EccentricFromTruePropagate([]float64{0.5, 0.3}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.3704442314423711 +/- 0.007551319991128814
```
### TrueFromHyperbolicU
**In plain words:** Gives the result of `TrueFromHyperbolic` with its standard deviation, for measured inputs.
**Call:** `func TrueFromHyperbolicU[T Float](hyperbolicAnomaly, e Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolicAnomaly`, `e` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueFromHyperbolicU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}, orbit.Measured[float64]{Value: 1.6, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.9429753491211194 +/- 0.01553092764476008
```
### TrueFromHyperbolicPropagate
**In plain words:** Gives the result of `TrueFromHyperbolic`, its standard deviation and its gradient.
**Call:** `func TrueFromHyperbolicPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueFromHyperbolicPropagate([]float64{0.5, 1.6}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.9429753491211194 +/- 0.01553092764476008
```
### TrueFromParabolicMeanU
**In plain words:** Gives the result of `TrueFromParabolicMean` with its standard deviation, for measured inputs.
**Call:** `func TrueFromParabolicMeanU[T Float](meanAnomaly Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meanAnomaly` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueFromParabolicMeanU(orbit.Measured[float64]{Value: 0.5, StdDev: 0.01}); fmt.Printf("%v\n", r)
```
```text
0.8725214781631504 +/- 0.013495557046130036
```
### TrueFromParabolicMeanPropagate
**In plain words:** Gives the result of `TrueFromParabolicMean`, its standard deviation and its gradient.
**Call:** `func TrueFromParabolicMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 1 values, 1 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueFromParabolicMeanPropagate([]float64{0.5}, []float64{0.01}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.8725214781631504 +/- 0.013495557046130036
```
### FlightPathAngleU
**In plain words:** Gives the result of `FlightPathAngle` with its standard deviation, for measured inputs.
**Call:** `func FlightPathAngleU[T Float](e, nu Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e`, `nu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.FlightPathAngleU(orbit.Measured[float64]{Value: 0.3, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.11336488169812205 +/- 0.002965733666622527
```
### FlightPathAnglePropagate
**In plain words:** Gives the result of `FlightPathAngle`, its standard deviation and its gradient.
**Call:** `func FlightPathAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.FlightPathAnglePropagate([]float64{0.3, 0.5}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.11336488169812205 +/- 0.002965733666622527
```
### RadiusAtTrueU
**In plain words:** Gives the result of `RadiusAtTrue` with its standard deviation, for measured inputs.
**Call:** `func RadiusAtTrueU[T Float](p, e, nu Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `e`, `nu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.RadiusAtTrueU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.7915934243935426 +/- 0.007915934243935427
```
### RadiusAtTruePropagate
**In plain words:** Gives the result of `RadiusAtTrue`, its standard deviation and its gradient.
**Call:** `func RadiusAtTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 3 values, 3 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.RadiusAtTruePropagate([]float64{1, 0.3, 0.5}, []float64{0.01, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.7915934243935426 +/- 0.007915934243935427
```
### SpeedAtTrueU
**In plain words:** Gives the result of `SpeedAtTrue` with its standard deviation, for measured inputs.
**Call:** `func SpeedAtTrueU[T Float](p, e, nu, mu Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `e`, `nu`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.SpeedAtTrueU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
1.271436013778996 +/- 0.00635718006889498
```
### SpeedAtTruePropagate
**In plain words:** Gives the result of `SpeedAtTrue`, its standard deviation and its gradient.
**Call:** `func SpeedAtTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 4 values, 4 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.SpeedAtTruePropagate([]float64{1, 0.3, 0.5, 1}, []float64{0.01, 0, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
1.271436013778996 +/- 0.00635718006889498
```
### PlaneChangeU
**In plain words:** Gives the result of `PlaneChange` with its standard deviation, for measured inputs.
**Call:** `func PlaneChangeU[T Float](v, angle Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v`, `angle` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.PlaneChangeU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.4948079185090459 +/- 0.004948079185090459
```
### PlaneChangePropagate
**In plain words:** Gives the result of `PlaneChange`, its standard deviation and its gradient.
**Call:** `func PlaneChangePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 2 values, 2 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.PlaneChangePropagate([]float64{1, 0.5}, []float64{0.01, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.4948079185090459 +/- 0.004948079185090459
```
### DepartureDeltaVU
**In plain words:** Gives the result of `DepartureDeltaV` with its standard deviation, for measured inputs.
**Call:** `func DepartureDeltaVU[T Float](r, vInf, mu Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r`, `vInf`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.DepartureDeltaVU(orbit.Measured[float64]{Value: 2, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.4109272075633473 +/- 0.00046830102453342083
```
### DepartureDeltaVPropagate
**In plain words:** Gives the result of `DepartureDeltaV`, its standard deviation and its gradient.
**Call:** `func DepartureDeltaVPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 3 values, 3 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.DepartureDeltaVPropagate([]float64{2, 0.5, 1}, []float64{0.01, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.4109272075633473 +/- 0.00046830102453342083
```
### RendezvousPhaseAngleU
**In plain words:** Gives the result of `RendezvousPhaseAngle` with its standard deviation, for measured inputs.
**Call:** `func RendezvousPhaseAngleU[T Float](r1, r2, mu Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1`, `r2`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.RendezvousPhaseAngleU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 2, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
1.101068368826298 +/- 0.010202621423817474
```
### RendezvousPhaseAnglePropagate
**In plain words:** Gives the result of `RendezvousPhaseAngle`, its standard deviation and its gradient.
**Call:** `func RendezvousPhaseAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 3 values, 3 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.RendezvousPhaseAnglePropagate([]float64{1, 2, 1}, []float64{0.01, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
1.101068368826298 +/- 0.010202621423817474
```
### NewHohmannU
**In plain words:** Gives the result of `NewHohmann` with its standard deviation, for measured inputs.
**Call:** `func NewHohmannU[T Float](r1, r2, mu Measured[T]) (HohmannU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1`, `r2`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `HohmannU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.NewHohmannU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 2, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r.Dv1)
```
```text
0.15470053837925152 +/- 0.0026980035891950105
```
### NewHohmannPropagate
**In plain words:** Gives the result of `NewHohmann`, its standard deviation and its gradient.
**Call:** `func NewHohmannPropagate[T Float](values, stdDev []T, correlation [][]T) (HohmannPropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 3 values, 3 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `HohmannPropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.NewHohmannPropagate([]float64{1, 2, 1}, []float64{0.01, 0, 0}, nil); fmt.Printf("%v\n", r.Dv1.Output)
```
```text
0.15470053837925152 +/- 0.0026980035891950105
```
### TrueAtRadiusU
**In plain words:** Gives the result of `TrueAtRadius` with its standard deviation, for measured inputs.
**Call:** `func TrueAtRadiusU[T Float](p, e, r Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `e`, `r` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueAtRadiusU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 1.2, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
1.9106332362490184 +/- 0.017677669529663688
```
### TrueAtRadiusPropagate
**In plain words:** Gives the result of `TrueAtRadius`, its standard deviation and its gradient.
**Call:** `func TrueAtRadiusPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 3 values, 3 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueAtRadiusPropagate([]float64{1, 0.5, 1.2}, []float64{0.01, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
1.9106332362490184 +/- 0.017677669529663688
```
### ClassicalToStateU
**In plain words:** Gives the result of `ClassicalToState` with its standard deviation, for measured inputs.
**Call:** `func ClassicalToStateU[T Float](p, e, i, raan, argp, nu, mu Measured[T]) (StateU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `e`, `i`, `raan`, `argp`, `nu`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `StateU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.ClassicalToStateU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 0.4, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r.R[0])
```
```text
0.5878887971410273 +/- 0.005878887971410273
```
### ClassicalToStatePropagate
**In plain words:** Gives the result of `ClassicalToState`, its standard deviation and its gradient.
**Call:** `func ClassicalToStatePropagate[T Float](values, stdDev []T, correlation [][]T) (StatePropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 7 values, 7 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `StatePropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.ClassicalToStatePropagate([]float64{1, 0.1, 0.5, 0.3, 0.2, 0.4, 1}, []float64{0.01, 0, 0, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.R[0].Output)
```
```text
0.5878887971410273 +/- 0.005878887971410273
```
### ClassicalToDelaunayU
**In plain words:** Gives the result of `ClassicalToDelaunay` with its standard deviation, for measured inputs.
**Call:** `func ClassicalToDelaunayU[T Float](p, e, i, raan, argp, nu, mu Measured[T]) (DelaunayU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `e`, `i`, `raan`, `argp`, `nu`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `DelaunayU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.ClassicalToDelaunayU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 0.4, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r.BigL)
```
```text
1.005037815259212 +/- 0.005025189076296061
```
### ClassicalToDelaunayPropagate
**In plain words:** Gives the result of `ClassicalToDelaunay`, its standard deviation and its gradient.
**Call:** `func ClassicalToDelaunayPropagate[T Float](values, stdDev []T, correlation [][]T) (DelaunayPropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 7 values, 7 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `DelaunayPropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.ClassicalToDelaunayPropagate([]float64{1, 0.1, 0.5, 0.3, 0.2, 0.4, 1}, []float64{0.01, 0, 0, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.BigL.Output)
```
```text
1.005037815259212 +/- 0.005025189076296061
```
### DelaunayToClassicalU
**In plain words:** Gives the result of `DelaunayToClassical` with its standard deviation, for measured inputs.
**Call:** `func DelaunayToClassicalU[T Float](bigL, bigG, bigH, l, g, h, mu Measured[T]) (ClassicalU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bigL`, `bigG`, `bigH`, `l`, `g`, `h`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `ClassicalU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.DelaunayToClassicalU(orbit.Measured[float64]{Value: 1.4, StdDev: 0.01}, orbit.Measured[float64]{Value: 1.2, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 0.8, StdDev: 0}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.6, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r.E)
```
```text
0.5150787536377127 +/- 0.010188370951075635
```
### DelaunayToClassicalPropagate
**In plain words:** Gives the result of `DelaunayToClassical`, its standard deviation and its gradient.
**Call:** `func DelaunayToClassicalPropagate[T Float](values, stdDev []T, correlation [][]T) (ClassicalPropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 7 values, 7 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `ClassicalPropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.DelaunayToClassicalPropagate([]float64{1.4, 1.2, 0.5, 0.8, 0.3, 0.6, 1}, []float64{0.01, 0, 0, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.E.Output)
```
```text
0.5150787536377127 +/- 0.010188370951075635
```
### EquinoctialToStateU
**In plain words:** Gives the result of `EquinoctialToState` with its standard deviation, for measured inputs.
**Call:** `func EquinoctialToStateU[T Float](p, f, g, h, k, l, mu Measured[T]) (StateU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `f`, `g`, `h`, `k`, `l`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `StateU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.EquinoctialToStateU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.05, StdDev: 0}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r.R[0])
```
```text
0.6988534437379034 +/- 0.006988534437379033
```
### EquinoctialToStatePropagate
**In plain words:** Gives the result of `EquinoctialToState`, its standard deviation and its gradient.
**Call:** `func EquinoctialToStatePropagate[T Float](values, stdDev []T, correlation [][]T) (StatePropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 7 values, 7 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `StatePropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.EquinoctialToStatePropagate([]float64{1, 0.1, 0.05, 0.2, 0.1, 0.7, 1}, []float64{0.01, 0, 0, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.R[0].Output)
```
```text
0.6988534437379034 +/- 0.006988534437379033
```
### MeanLongitudeFromTrueU
**In plain words:** Gives the result of `MeanLongitudeFromTrue` with its standard deviation, for measured inputs.
**Call:** `func MeanLongitudeFromTrueU[T Float](f, g, trueLongitude Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f`, `g`, `trueLongitude` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.MeanLongitudeFromTrueU(orbit.Measured[float64]{Value: 0.1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
1.040836682915919 +/- 0.014516861573404283
```
### MeanLongitudeFromTruePropagate
**In plain words:** Gives the result of `MeanLongitudeFromTrue`, its standard deviation and its gradient.
**Call:** `func MeanLongitudeFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 3 values, 3 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.MeanLongitudeFromTruePropagate([]float64{0.1, 0.2, 1}, []float64{0.01, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
1.040836682915919 +/- 0.014516861573404283
```
### EccentricLongitudeFromMeanU
**In plain words:** Gives the result of `EccentricLongitudeFromMean` with its standard deviation, for measured inputs.
**Call:** `func EccentricLongitudeFromMeanU[T Float](f, g, meanLongitude Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f`, `g`, `meanLongitude` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.EccentricLongitudeFromMeanU(orbit.Measured[float64]{Value: 0.1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.9692661119352454 +/- 0.010590293074062496
```
### EccentricLongitudeFromMeanPropagate
**In plain words:** Gives the result of `EccentricLongitudeFromMean`, its standard deviation and its gradient.
**Call:** `func EccentricLongitudeFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 3 values, 3 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.EccentricLongitudeFromMeanPropagate([]float64{0.1, 0.2, 1}, []float64{0.01, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.9692661119352454 +/- 0.010590293074062496
```
### TrueLongitudeFromMeanU
**In plain words:** Gives the result of `TrueLongitudeFromMean` with its standard deviation, for measured inputs.
**Call:** `func TrueLongitudeFromMeanU[T Float](f, g, meanLongitude Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f`, `g`, `meanLongitude` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueLongitudeFromMeanU(orbit.Measured[float64]{Value: 0.1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.9342092662476258 +/- 0.022527564874594376
```
### TrueLongitudeFromMeanPropagate
**In plain words:** Gives the result of `TrueLongitudeFromMean`, its standard deviation and its gradient.
**Call:** `func TrueLongitudeFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 3 values, 3 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.TrueLongitudeFromMeanPropagate([]float64{0.1, 0.2, 1}, []float64{0.01, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.9342092662476258 +/- 0.022527564874594376
```
### UniversalAnomalyU
**In plain words:** Gives the result of `UniversalAnomaly` with its standard deviation, for measured inputs.
**Call:** `func UniversalAnomalyU[T Float](r0, rv0, alpha, dt, mu Measured[T]) (Uncertain[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r0`, `rv0`, `alpha`, `dt`, `mu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `Uncertain[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.UniversalAnomalyU(orbit.Measured[float64]{Value: 1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0}, orbit.Measured[float64]{Value: 1, StdDev: 0}); fmt.Printf("%v\n", r)
```
```text
0.6405331709836273 +/- 0.005067664272582226
```
### UniversalAnomalyPropagate
**In plain words:** Gives the result of `UniversalAnomaly`, its standard deviation and its gradient.
**Call:** `func UniversalAnomalyPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 5 values, 5 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `Propagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.UniversalAnomalyPropagate([]float64{1, 0.3, 1, 0.7, 1}, []float64{0.01, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.Output)
```
```text
0.6405331709836273 +/- 0.005067664272582226
```
### PropagateJ2SecularU
**In plain words:** Gives the result of `PropagateJ2Secular` with its standard deviation, for measured inputs.
**Call:** `func PropagateJ2SecularU[T Float](p, e, i, raan, argp, nu, dt, mu, j2, rEq Measured[T]) (ClassicalU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `e`, `i`, `raan`, `argp`, `nu`, `dt`, `mu`, `j2`, `rEq` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `ClassicalU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.PropagateJ2SecularU(orbit.Measured[float64]{Value: 1.2e+07, StdDev: 0}, orbit.Measured[float64]{Value: 0.1, StdDev: 0}, orbit.Measured[float64]{Value: 0.9, StdDev: 0}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.4, StdDev: 0}, orbit.Measured[float64]{Value: 3600, StdDev: 1}, orbit.Measured[float64]{Value: 3.986e+14, StdDev: 0}, orbit.Measured[float64]{Value: 0.00108, StdDev: 0}, orbit.Measured[float64]{Value: 6.378e+06, StdDev: 0}); fmt.Printf("%v\n", r.Raan)
```
```text
0.4995155024410024 +/- 1.3458265527711443e-07
```
### PropagateJ2SecularPropagate
**In plain words:** Gives the result of `PropagateJ2Secular`, its standard deviation and its gradient.
**Call:** `func PropagateJ2SecularPropagate[T Float](values, stdDev []T, correlation [][]T) (ClassicalPropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 10 values, 10 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `ClassicalPropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.PropagateJ2SecularPropagate([]float64{1.2e+07, 0.1, 0.9, 0.5, 0.3, 0.4, 3600, 3.986e+14, 0.00108, 6.378e+06}, []float64{0, 0, 0, 0, 0, 0, 1, 0, 0, 0}, nil); fmt.Printf("%v\n", r.Raan.Output)
```
```text
0.4995155024410024 +/- 1.3458265527711443e-07
```
### ClassicalToEquinoctialU
**In plain words:** Gives the result of `ClassicalToEquinoctial` with its standard deviation, for measured inputs.
**Call:** `func ClassicalToEquinoctialU[T Float](p, e, i, raan, argp, nu Measured[T]) (EquinoctialU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `e`, `i`, `raan`, `argp`, `nu` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `EquinoctialU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.ClassicalToEquinoctialU(orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.5, StdDev: 0}, orbit.Measured[float64]{Value: 0.3, StdDev: 0}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0}); fmt.Printf("%v\n", r.F)
```
```text
0.08775825618903728 +/- 0.008775825618903728
```
### ClassicalToEquinoctialPropagate
**In plain words:** Gives the result of `ClassicalToEquinoctial`, its standard deviation and its gradient.
**Call:** `func ClassicalToEquinoctialPropagate[T Float](values, stdDev []T, correlation [][]T) (EquinoctialPropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 6 values, 6 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `EquinoctialPropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.ClassicalToEquinoctialPropagate([]float64{1, 0.1, 0.5, 0.3, 0.2, 0.7}, []float64{0, 0.01, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.F.Output)
```
```text
0.08775825618903728 +/- 0.008775825618903728
```
### EquinoctialToClassicalU
**In plain words:** Gives the result of `EquinoctialToClassical` with its standard deviation, for measured inputs.
**Call:** `func EquinoctialToClassicalU[T Float](p, f, g, h, k, l Measured[T]) (ClassicalU[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p`, `f`, `g`, `h`, `k`, `l` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |
**Result:** `ClassicalU[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.EquinoctialToClassicalU(orbit.Measured[float64]{Value: 1, StdDev: 0}, orbit.Measured[float64]{Value: 0.1, StdDev: 0.01}, orbit.Measured[float64]{Value: 0.2, StdDev: 0}, orbit.Measured[float64]{Value: 0.05, StdDev: 0}, orbit.Measured[float64]{Value: 0.03, StdDev: 0}, orbit.Measured[float64]{Value: 0.7, StdDev: 0}); fmt.Printf("%v\n", r.E)
```
```text
0.223606797749979 +/- 0.00447213595499958
```
### EquinoctialToClassicalPropagate
**In plain words:** Gives the result of `EquinoctialToClassical`, its standard deviation and its gradient.
**Call:** `func EquinoctialToClassicalPropagate[T Float](values, stdDev []T, correlation [][]T) (ClassicalPropagated[T], error)` **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | 6 values, 6 deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |
**Result:** `ClassicalPropagated[T]`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**
```go
r, _ := orbit.EquinoctialToClassicalPropagate([]float64{1, 0.1, 0.2, 0.05, 0.03, 0.7}, []float64{0, 0.01, 0, 0, 0, 0}, nil); fmt.Printf("%v\n", r.E.Output)
```
```text
0.223606797749979 +/- 0.00447213595499958
```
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
