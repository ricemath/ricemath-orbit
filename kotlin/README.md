# orbit, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.

## Install

The Kotlin package is a thin layer over the Java package. It needs a desktop or server JVM with
Java 22 or later, and it does not run on Android. It adds named and default arguments and one
documentation comment for each name. It does no calculation itself.

Build it from the source folder with `javac` and `kotlinc`:

```sh
git clone https://github.com/ricemath/ricemath-orbit
cd ricemath-orbit
cargo build --release -p ricemath-orbit-capi
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
    $(find kotlin/src/main -name '*.kt') Example.kt
```

Run a program with `--enable-native-access=ALL-UNNAMED` and name the C library with the system
property `ricemath.orbit.lib`. Put the Kotlin runtime `kotlin-stdlib.jar` on the class path too.

## Quick start

This program moves a satellite on its path for 600 seconds, plans a transfer burn, and shows one error.
Distances are in km, times in s, and speeds in km/s.

```kotlin
import com.ricemath.orbit.kotlin.OrbitException
import com.ricemath.orbit.kotlin.State
import com.ricemath.orbit.kotlin.hohmann
import com.ricemath.orbit.kotlin.propagate
import com.ricemath.orbit.kotlin.trueFromEccentric

fun main() {
    val start = State(7000.0, 0.0, 0.0, 0.0, 7.5, 0.0)
    val later = propagate(state = start, dt = 600.0)
    println("position after 600 s: %.3f %.3f %.3f km".format(java.util.Locale.ROOT, later.rx(), later.ry(), later.rz()))
    val burn = hohmann(r1 = 7000.0, r2 = 42164.0)
    println("first burn: %.4f km/s".format(java.util.Locale.ROOT, burn.dv1()))
    try {
        trueFromEccentric(eccentricAnomaly = Double.NaN, e = 0.5)
    } catch (e: OrbitException) {
        println("error kind: " + e.kind())
        println("error field: " + e.field())
        println("error reason: " + e.reason())
    }
}
```

Its output:

```text
position after 600 s: 5584.428 4192.052 0.000 km
first burn: 2.3368 km/s
error kind: INVALID_INPUT
error field: eccentric_anomaly
error reason: must be finite
```

## How to call a function

- Each C function has a function in lowerCamelCase, such as `trueFromEccentric`, in the package `com.ricemath.orbit.kotlin`.
- Use the names of the inputs: `propagate(state = start, dt = 600.0)`. The input `mu` has the default of the Earth, 398600.4418 km^3/s^2, and a direction has the default `Direction.PROGRADE`.
- A `Double` input uses 64-bit numbers. A `Float` input uses 32-bit numbers.
- A result with several numbers is a record with named fields, such as `State` or `HohmannResult`. Read a field with its name, for example `later.rx()`.
- Angles are in radians. Distances, times and speeds use one set of units that you choose, with `mu` in the matching units.

## How to read an error

A call that the C library rejects throws `OrbitException`. It is an unchecked exception.
It has these parts:

- `kind()`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `field()` and `reason()`: the name of the input and the reason in plain words.
- `argument()`: the position of the argument that failed, counted from zero, or -1.

The program stays alive. In the example above the error is:

```text
error kind: INVALID_INPUT
error field: eccentric_anomaly
error reason: must be finite
```

## How to read a result with a standard deviation

A call with `Measured` inputs, such as `Measured(1.0, 0.01)`, gives an `UncertainResult`. A call with
the name ending in `Propagate` gives one `UncertainResult` for each output.
Read `value()` and `stdDev()`. `warnings()` has a note such as `near_limit`, and `isAvailable()` is false
when the output has no value: then `value()` throws `OrbitException`.

## Functions without a Kotlin function

The list is in the file `kotlin/not-in-this-package.tsv`: one line for each C function, with its reason.

## Functions

Each function has the words of the shared function page. Each `Float` form has the same name.
The `Measured` form and the `Propagate` form are the uncertain forms of the same function.

<!-- functions:begin -->

| Function | Forms | Inputs, with units | Result, with unit |
| --- | --- | --- | --- |
| `trueFromEccentric` | Double, Float, Measured, Propagate | `eccentricAnomaly` (eccentric anomaly in rad); `e` (dimensionless eccentricity) | True anomaly in rad, with full turns retained |
| `eccentricFromTrue` | Double, Float, Measured, Propagate | `trueAnomaly` (true anomaly in rad); `e` (dimensionless eccentricity) | Eccentric anomaly in rad, with full turns retained |
| `meanFromEccentric` | Double, Float, Measured, Propagate | `eccentricAnomaly` (eccentric anomaly in rad); `e` (dimensionless eccentricity) | Elliptic mean anomaly in rad, with full turns retained |
| `trueFromHyperbolic` | Double, Float, Measured, Propagate | `hyperbolicAnomaly` (dimensionless hyperbolic anomaly); `e` (dimensionless eccentricity) | True anomaly in rad |
| `hyperbolicFromTrue` | Double, Float, Measured, Propagate | `trueAnomaly` (true anomaly); `e` (dimensionless eccentricity) | Dimensionless hyperbolic anomaly |
| `meanFromHyperbolic` | Double, Float, Measured, Propagate | `hyperbolicAnomaly` (dimensionless hyperbolic anomaly); `e` (dimensionless eccentricity) | Dimensionless hyperbolic mean anomaly |
| `eccentricFromMean` | Double, Float, Measured, Propagate | `meanAnomaly` (elliptic mean anomaly in rad); `e` (dimensionless eccentricity) | Eccentric anomaly in rad, with full turns retained |
| `hyperbolicFromMean` | Double, Float, Measured, Propagate | `meanAnomaly` (dimensionless hyperbolic mean anomaly); `e` (dimensionless eccentricity) | Dimensionless hyperbolic anomaly |
| `trueFromParabolicMean` | Double, Float, Measured, Propagate | `meanAnomaly` (dimensionless parabolic mean anomaly from Barker's equation) | True anomaly in rad |
| `parabolicMeanFromTrue` | Double, Float, Measured, Propagate | `trueAnomaly` (true anomaly, with magnitude less than mathematical pi in rad) | Dimensionless parabolic mean anomaly |
| `trueFromMean` | Double, Float, Measured, Propagate | `meanAnomaly` (finite mean anomaly); `e` (dimensionless eccentricity) | True anomaly in rad; full turns are retained for an ellipse |
| `timeOfFlight` | Double, Float, Measured, Propagate | `p` (semi-latus rectum in `L`); `e` (dimensionless eccentricity); `nu1` (starting true anomaly in rad); `nu2` (ending true anomaly in rad); `mu` (gravity strength in `L^3/t^2`) | Time in `t`; in `[0, period)` for an ellipse, and signed for an open path |
| `trueAtTime` | Double, Float, Measured, Propagate | `p` (semi-latus rectum in `L`); `e` (dimensionless eccentricity); `nu0` (starting true anomaly in rad); `dt` (time step in `t`); `mu` (gravity strength in `L^3/t^2`) | True anomaly in `(-pi, pi]` rad |
| `universalAnomaly` | Double, Float, Measured, Propagate | `r0` (starting radius in `L`); `rv0` (starting position dot velocity in `L^2/t`); `alpha` (reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`); `dt` (time step in `t`); `mu` (gravity strength in `L^3/t^2`) | Universal anomaly `chi` in `sqrt(L)` |
| `propagate` | Double, Float | `state` (state input, with the fields and limits above); `dt` (time step in `t`); `mu` (gravity strength in `L^3/t^2`) | A state with position in `L` and velocity in `L/t`, in the input frame |
| `propagateJ2Secular` | Double, Float, Measured, Propagate | `elements` (elliptic classical input, with the fields and limits above); `dt` (time step in `t`); `mu` (gravity strength in `L^3/t^2`); `j2` (dimensionless bulge coefficient); `rEq` (central body equatorial radius in `L`) | Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad |
| `classicalToState` | Double, Float, Measured, Propagate | `elements` (classical input, with the fields and limits above); `mu` (gravity strength in `L^3/t^2`) | A state with position in `L` and velocity in `L/t` |
| `stateToClassical` | Double, Float | `state` (state input, with the fields and limits above); `mu` (gravity strength in `L^3/t^2`) | Classical elements with the units and principal angle ranges above |
| `equinoctialToState` | Double, Float, Measured, Propagate | `elements` (equinoctial input, with the fields and limits above); `mu` (gravity strength in `L^3/t^2`) | A state with position in `L` and velocity in `L/t` |
| `stateToEquinoctial` | Double, Float | `state` (state input, with the fields and limits above); `mu` (gravity strength in `L^3/t^2`) | Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad |
| `classicalToEquinoctial` | Double, Float, Measured, Propagate | `elements` (classical input, with the fields and limits above) | Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained |
| `equinoctialToClassical` | Double, Float, Measured, Propagate | `elements` (equinoctial input, with the fields and limits above) | Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude |
| `classicalToDelaunay` | Double, Float, Measured, Propagate | `elements` (elliptic classical input, with the fields and limits above); `mu` (gravity strength in `L^3/t^2`) | Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained |
| `delaunayToClassical` | Double, Float, Measured, Propagate | `mu` (gravity strength in `L^3/t^2`) | Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained |
| `flightPathAngle` | Double, Float, Measured, Propagate | `e` (dimensionless eccentricity); `nu` (true anomaly in rad) | Flight-path angle in rad; positive for motion away from the centre |
| `radiusAtTrue` | Double, Float, Measured, Propagate | `p` (semi-latus rectum in `L`); `e` (dimensionless eccentricity); `nu` (true anomaly in rad) | Radius in `L`, measured from the centre rather than the surface |
| `speedAtTrue` | Double, Float, Measured, Propagate | `p` (semi-latus rectum in `L`); `e` (dimensionless eccentricity); `nu` (true anomaly in rad); `mu` (gravity strength in `L^3/t^2`) | Speed in `L/t` |
| `trueAtRadius` | Double, Float, Measured, Propagate | `p` (semi-latus rectum in `L`); `e` (dimensionless eccentricity); `r` (required radius in `L`) | Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing |
| `meanLongitudeFromTrue` | Double, Float, Measured, Propagate | `trueLongitude` (true longitude in rad) | Mean longitude in `[0, 2 pi)` rad |
| `eccentricLongitudeFromMean` | Double, Float, Measured, Propagate | `meanLongitude` (mean longitude in rad) | Eccentric longitude in `[0, 2 pi)` rad |
| `trueLongitudeFromMean` | Double, Float, Measured, Propagate | `meanLongitude` (mean longitude in rad) | True longitude in `[0, 2 pi)` rad |
| `lambert` | Double, Float | `r1` (starting position vector in `L`); `r2` (ending position vector in `L`); `tof` (travel time in `t`); `mu` (gravity strength in `L^3/t^2`); `direction` (`Direction::Prograde` or `Direction::Retrograde`) | `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t` |
| `lambertMulti` | Double, Float | `r1` (starting position vector in `L`); `r2` (ending position vector in `L`); `tof` (travel time in `t`); `mu` (gravity strength in `L^3/t^2`); `direction` (`Direction::Prograde` or `Direction::Retrograde`); `revs` (number of full revolutions); `rightBranch` (Boolean) | `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t` |
| `lambertIzzo` | Double, Float | `r1` (starting position vector in `L`); `r2` (ending position vector in `L`); `tof` (travel time in `t`); `mu` (gravity strength in `L^3/t^2`); `direction` (`Direction::Prograde` or `Direction::Retrograde`) | `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t` |
| `lambertIzzoMulti` | Double, Float | `r1` (starting position vector in `L`); `r2` (ending position vector in `L`); `tof` (travel time in `t`); `mu` (gravity strength in `L^3/t^2`); `direction` (`Direction::Prograde` or `Direction::Retrograde`); `revs` (number of full revolutions); `rightBranch` (Boolean) | `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t` |
| `lambertMinEnergy` | Double, Float | `r1` (starting position vector in `L`); `r2` (ending position vector in `L`); `mu` (gravity strength in `L^3/t^2`); `direction` (`Direction::Prograde` or `Direction::Retrograde`) | A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t` |
| `lambertParabolicTime` | Double, Float | `r1` (starting position vector in `L`); `r2` (ending position vector in `L`); `mu` (gravity strength in `L^3/t^2`); `direction` (`Direction::Prograde` or `Direction::Retrograde`) | Parabolic transfer time in `t` |
| `hohmann` | Double, Float, Measured, Propagate | `r1` (starting circular radius in `L`); `r2` (ending circular radius in `L`); `mu` (gravity strength in `L^3/t^2`) | `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative |
| `bielliptic` | Double, Float, Measured, Propagate | `r1` (starting circular radius in `L`); `rb` (intermediate apoapsis radius in `L`); `r2` (ending circular radius in `L`); `mu` (gravity strength in `L^3/t^2`) | `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking |
| `planeChange` | Double, Float, Measured, Propagate | `v` (speed before and after the turn in `L/t`); `angle` (angle between the old and new velocity directions in rad) | Nonnegative delta-v magnitude in `L/t` |
| `combinedPlaneChange` | Double, Float, Measured, Propagate | `v1` (speed before the burn in `L/t`); `v2` (speed after the burn in `L/t`); `angle` (angle between the old and new velocity directions in rad) | Nonnegative delta-v magnitude in `L/t` |
| `departureDeltaV` | Double, Float, Measured, Propagate | `r` (starting circular radius in `L`); `vInf` (speed remaining far from the central body in `L/t`); `mu` (gravity strength in `L^3/t^2`) | Departure delta-v magnitude in `L/t` |
| `phasing` | Double, Float, Measured, Propagate | `r` (circular radius in `L`); `phase` (target angular lead in rad); `revs` (temporary-orbit revolution count); `mu` (gravity strength in `L^3/t^2`) | `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t` |
| `rendezvousPhaseAngle` | Double, Float, Measured, Propagate | `r1` (starting circular radius in `L`); `r2` (target circular radius in `L`); `mu` (gravity strength in `L^3/t^2`) | Target lead angle in rad, without wrapping; a negative value means the target is behind |
| `cwStateTransition` | Double, Float | `n` (mean motion of the target in rad/s); `t` (elapsed time in s) | A 6 by 6 matrix of numbers, row by row |
| `cwPropagate` | Double, Float | `r0` (start position in `L`); `v0` (start velocity in `L/t`); `n` (mean motion of the target in rad/s); `t` (elapsed time in s) | The position in `L` and the velocity in `L/t` at time `t` |
| `cwTwoImpulse` | Double, Float | `r0` (start position in `L`); `v0` (start velocity in `L/t`); `n` (mean motion of the target in rad/s); `tof` (flight time in s) | Two burns, each three numbers in `L/t`: the first at the start and the second at arrival |
| `hillDriftPerOrbit` | Double, Float | `da` (difference in semi-major axis in `L`) | The along-track drift per orbit in `L`; negative means the chaser falls behind |
| `hillDriftRate` | Double, Float | `n` (mean motion of the target in rad/s); `da` (difference in semi-major axis in `L`) | The along-track speed in `L/t` |
| `edelbaumDeltaV` | Double, Float | `v0` (speed on the start circular orbit in `L/t`); `vf` (speed on the final circular orbit in `L/t`); `di` (inclination change in rad) | The total speed change in `L/t` |
| `edelbaumStartYaw` | Double, Float | `v0` (speed on the start circular orbit in `L/t`); `vf` (speed on the final circular orbit in `L/t`); `di` (inclination change in rad) | The yaw angle in rad |
| `constantAccelerationTime` | Double, Float | `dv` (speed change in `L/t`); `a` (acceleration in `L/t^2`) | The time in s when `dv` is in `L/s` |
| `oberthExcessSpeed` | Double, Float | `vInf` (speed far away before the burn in `L/t`); `dv` (burn along the velocity in `L/t`); `rp` (radius of the lowest point in `L`); `mu` (gravity strength in `L^3/t^2`) | The speed far away after the burn in `L/t` |
| `groundTrackShift` | Double, Float | `period` (orbit period in s); `omega` (rotation rate of the planet in rad/s) | The shift in rad; west is negative |
| `repeatGroundTrackSemiMajorAxis` | Double, Float | `revs` (orbits in one repeat cycle); `days` (planet turns in one repeat cycle); `omega` (rotation rate of the planet in rad/s); `mu` (gravity strength in `L^3/t^2`) | The semi-major axis in `L` |
| `cr3bpMassRatio` | Double, Float | `m1` (mass of the larger body in any one unit); `m2` (mass of the smaller body in the same unit) | The ratio `m2/(m1+m2)`, a number in `(0, 1/2]` |
| `cr3bpAcceleration` | Double, Float | `r` (position in distance units); `v` (velocity in the rotating frame); `m` (mass ratio) | The acceleration `[ax, ay, az]` in the same units |
| `jacobiConstant` | Double, Float | `r` (position in distance units); `v` (velocity in the rotating frame); `m` (mass ratio) | The Jacobi constant, a number without unit |
| `lagrangePoints` | Double, Float | `m` (mass ratio) | The five points `l1` to `l5`, each as `[x, y, z]` in distance units |
| `cr3bpAngularRate` | Double, Float | `muTotal` (summed gravity strength in `m^3/s^2`); `a` (distance between the bodies in m) | The angular rate in rad/s |
| `cr3bpToSi` | Double, Float | `state` (position and velocity in three-body units); `a` (distance between the bodies in m); `n` (angular rate in rad/s) | The state in m and m/s |
| `cr3bpFromSi` | Double, Float | `state` (position in m and velocity in m/s); `a` (distance between the bodies in m); `n` (angular rate in rad/s) | The state in three-body units |
| `cr3bpTimeToSi` | Double, Float | `t` (time in three-body units); `n` (angular rate in rad/s) | The time in s |
| `cr3bpTimeFromSi` | Double, Float | `t` (time in s); `n` (angular rate in rad/s) | The time in three-body units |
| `stateTransitionMatrix` | Double, Float | `state` (position in `L` and velocity in `L/t`); `dt` (time step in `t`); `mu` (gravity strength in `L^3/t^2`) | A 6 by 6 matrix of numbers, row by row |
| `propagateCovariance` | Double, Float | `state` (position in `L` and velocity in `L/t`); `cov` (6 by 6 covariance of the state); `dt` (time step in `t`); `mu` (gravity strength in `L^3/t^2`) | The 6 by 6 covariance after `dt`, symmetric to the last bit |
| `propagateCovarianceWithNoise` | Double, Float | `state` (position in `L` and velocity in `L/t`); `cov` (6 by 6 covariance of the state); `noise` (6 by 6 process noise to add); `dt` (time step in `t`); `mu` (gravity strength in `L^3/t^2`) | The 6 by 6 covariance after `dt`, symmetric to the last bit |
| `sgp4Init` | Double | none | An immutable `Sgp4` model for TEME position in km and velocity in km/s |
| `sgp4Propagate` | Double | none | `State<f64>` in the TEME frame of date, with position in km and velocity in km/s. The supported recovered period is below 225 minutes |
| `tleChecksum` | Double | `line` (the first 68 characters of the line, as text) | A digit from 0 to 9: the sum of all digits plus one for each minus sign, modulo 10. Letters, spaces, periods and plus signs count zero |
| `parseTle` | Double | `line1` (line 1, 69 ASCII characters with a correct check digit); `line2` (line 2, 69 ASCII characters with a correct check digit and the same satellite number) | The fields in the units of the file: angles in degrees, mean motion in rev/day, drag term `bstar` in 1/earth radii, and the epoch as a four-digit year and a day of the year with fraction |
| `j2Rates` | Double, Float, Measured, Propagate | `a` (semi-major axis in `L`); `e` (dimensionless eccentricity); `i` (inclination in rad); `mu` (gravity strength in `L^3/t^2`); `j2` (dimensionless bulge coefficient); `rEq` (equatorial radius of the central body in `L`) | `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion |
| `sunSynchronousInclination` | Double, Float, Measured, Propagate | `a` (semi-major axis in `L`); `e` (dimensionless eccentricity); `raanDot` (desired node longitude rate in `rad/t`); `mu` (gravity strength in `L^3/t^2`); `j2` (dimensionless bulge coefficient); `rEq` (equatorial radius of the central body in `L`) | Inclination in `[0, pi]` rad |
| `nodalPeriod` | Double, Float, Measured, Propagate | `a` (semi-major axis in `L`); `e` (dimensionless eccentricity); `i` (inclination in rad); `mu` (gravity strength in `L^3/t^2`); `j2` (dimensionless bulge coefficient); `rEq` (equatorial radius of the central body in `L`) | Node-to-node period in `t` |
| `apsidalPeriod` | Double, Float, Measured, Propagate | `a` (semi-major axis in `L`); `e` (dimensionless eccentricity); `i` (inclination in rad); `mu` (gravity strength in `L^3/t^2`); `j2` (dimensionless bulge coefficient); `rEq` (equatorial radius of the central body in `L`) | Periapsis rotation period in `t`, using the magnitude of its rate |
| `sunSynchronousSemiMajorAxis` | Double, Float, Measured, Propagate | `e` (dimensionless eccentricity); `i` (inclination in rad); `raanDot` (desired node longitude rate in `rad/t`); `mu` (gravity strength in `L^3/t^2`); `j2` (dimensionless bulge coefficient); `rEq` (equatorial radius of the central body in `L`) | Semi-major axis in `L` |
| `stumpffC2` | Double, Float, Measured, Propagate | `psi` (dimensionless universal-variable argument `alpha * chi^2`) | Dimensionless helper value; at zero the value is one half |
| `stumpffC3` | Double, Float, Measured, Propagate | `psi` (dimensionless universal-variable argument `alpha * chi^2`) | Dimensionless helper value; at zero the value is one sixth |
| `add` | Double, Float | none | Three-part sum in the input unit |
| `sub` | Double, Float | none | Three-part difference in the input unit |
| `scale` | Double, Float | `s` (multiplier); `a` (three-part vector) | A vector whose unit is the product of the input units |
| `dot` | Double, Float | none | One number with the product of the input units |
| `cross` | Double, Float | none | A perpendicular vector with the product of the input units |
| `norm` | Double, Float | `a` (three-part vector with a common unit) | Nonnegative vector length in the input unit for finite inputs |
| `version` | Double | none | String |

<<<<<<< HEAD
Not in this language: abs, acos, asin, asinh, atan, atan2, atanh, cbrt, constantAccelerationTimeU, copysign, cos, cosh, cr3bpAccelerationU, cr3bpAngularRateBatch, cr3bpAngularRateU, cr3bpMassRatioU, cr3bpTimeFromSiU, cr3bpTimeToSiU, cwPropagateU, cwTwoImpulseU, eccentricFromMeanBatch, edelbaumDeltaVU, edelbaumStartYawU, exp, expM1, groundTrackShiftU, hillDriftPerOrbitU, hillDriftRateU, hypot, isFinite, isNan, jacobiConstantU, lambertParabolicTimeU, ln, ln1p, max, min, oberthExcessSpeedU, repeatGroundTrackSemiMajorAxisU, round, scaleU, sin, sinh, sqrt, stumpffC2Batch, tan, tanh, toF64, trueFromMeanBatch
=======
Not in this language: toF64, abs, min, max, copysign, round, sqrt, cbrt, hypot, exp, expM1, ln, ln1p, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, atanh, isNan, isFinite, edelbaumDeltaVU, edelbaumStartYawU, constantAccelerationTimeU, oberthExcessSpeedU, groundTrackShiftU, repeatGroundTrackSemiMajorAxisU, hillDriftPerOrbitU, hillDriftRateU, cr3bpMassRatioU, cr3bpAngularRateU, cr3bpTimeToSiU, cr3bpTimeFromSiU, addU, subU, dotU, crossU, normU, scaleU, jacobiConstantU, cr3bpAccelerationU, cwPropagateU, cwTwoImpulseU, lambertParabolicTimeU
>>>>>>> origin/dev-001

### trueFromEccentric

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

### eccentricFromTrue

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

### meanFromEccentric

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

### trueFromHyperbolic

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

### hyperbolicFromTrue

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

### meanFromHyperbolic

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

### eccentricFromMean

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

### hyperbolicFromMean

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

### trueFromParabolicMean

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

### parabolicMeanFromTrue

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

### trueFromMean

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

### timeOfFlight

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

### trueAtTime

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

### universalAnomaly

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

### propagate

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

### propagateJ2Secular

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

### classicalToState

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

### stateToClassical

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

### equinoctialToState

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

### stateToEquinoctial

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

### classicalToEquinoctial

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

### equinoctialToClassical

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

### classicalToDelaunay

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

### delaunayToClassical

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

### flightPathAngle

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

### radiusAtTrue

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

### speedAtTrue

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

### trueAtRadius

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

### meanLongitudeFromTrue

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

### eccentricLongitudeFromMean

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

### trueLongitudeFromMean

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

### lambert

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

### lambertMulti

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

### lambertIzzo

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

### lambertIzzoMulti

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

### lambertMinEnergy

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

### lambertParabolicTime

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

### hohmann

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

### bielliptic

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

### planeChange

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

### combinedPlaneChange

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

### departureDeltaV

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

### phasing

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

### rendezvousPhaseAngle

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

### cwStateTransition

**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

### cwPropagate

**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

### cwTwoImpulse

**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

### hillDriftPerOrbit

**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

### hillDriftRate

**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

### edelbaumDeltaV

**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

### edelbaumStartYaw

**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

### constantAccelerationTime

**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

### oberthExcessSpeed

**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

### groundTrackShift

**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

### repeatGroundTrackSemiMajorAxis

**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

### cr3bpMassRatio

**In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

### cr3bpAcceleration

**In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

### jacobiConstant

**In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

### lagrangePoints

**In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

### cr3bpAngularRate

**In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

### cr3bpToSi

**In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

### cr3bpFromSi

**In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

### cr3bpTimeToSi

**In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

### cr3bpTimeFromSi

**In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

### stateTransitionMatrix

**In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

### propagateCovariance

**In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

### propagateCovarianceWithNoise

**In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

### sgp4Init

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

### sgp4Propagate

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

### tleChecksum

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

### parseTle

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

### j2Rates

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

### sunSynchronousInclination

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

### nodalPeriod

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

### apsidalPeriod

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

### sunSynchronousSemiMajorAxis

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

### stumpffC2

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

### stumpffC3

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

### add

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

### sub

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

### scale

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

### dot

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

### cross

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

### norm

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

<!-- functions:end -->

## Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u

## Release notes

Not released yet. Build it from the source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
