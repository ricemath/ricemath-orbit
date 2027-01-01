# orbit, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This package lets a Swift 6 program on Linux call the orbit functions of the ricemath-orbit C library. It gives you the same numbers as the other languages of this project.

- Each function has a `Double` form and a `Float` form.
- A function that can fail is a function that throws. The error tells you the kind of the fault and the input that caused it.
- A result is a `struct` that you can send to another thread (`Sendable`).
- A call with a standard deviation (`Measured`) gives a result with its standard deviation and a note.

The package is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. The package is not on a package index. You build it from the source.

## Install

1. Build the C library with cargo, from the root of the repository:

   ```text
   cargo build --release -p ricemath-orbit-capi
   ```

   This makes `target/release/libricemath_orbit_capi.so`.

2. In your own `Package.swift`, add the `swift/` folder of the repository as a path dependency:

   ```text
   dependencies: [.package(path: "../ricemath-orbit/swift")],
   targets: [.executableTarget(name: "App", dependencies: [.product(name: "RiceMathOrbit", package: "swift")])]
   ```

3. Tell the linker where the library is. Use the full path of `target/release`:

   ```text
   swift build -Xlinker -L -Xlinker /path/to/ricemath-orbit/target/release -Xlinker -rpath -Xlinker /path/to/ricemath-orbit/target/release
   ```

The package has no other dependency.

## Example

This program finds the two burns and the flight time of a transfer from a low orbit to a geostationary orbit. It also shows a result with a standard deviation, and an error. Distances are in km, speeds in km/s, times in s.

```swift
import Foundation
import RiceMathOrbit

// Earth gravity: 398600.4418 km^3/s^2. A low orbit and a geostationary orbit, radii in km.
let mu = 398_600.4418
do {
    let transfer = try hohmann(r1: 6678.137, r2: 42164.169, mu: mu)
    print(String(format: "first burn  %.4f km/s", transfer.dv1))
    print(String(format: "second burn %.4f km/s", transfer.dv2))
    print(String(format: "flight time %.1f s", transfer.tof))

    let measured = try hohmannMeasured(
        r1: Measured(value: 6678.137, stdDev: 1.0),
        r2: Measured(value: 42164.169, stdDev: 1.0),
        mu: Measured(value: mu, stdDev: 0.001))
    print(String(format: "first burn  %.4f +/- %.6f km/s, note: %@",
                 measured.dv1.value, measured.dv1.stdDev, measured.dv1.noteDescription))

    _ = try hohmann(r1: -1.0, r2: 42164.169, mu: mu)
} catch let error as OrbitError {
    print("error: \(error.kind), input \(error.field ?? "unknown")")
}
```

Output:

```text
first burn  2.4257 km/s
second burn 1.4668 km/s
flight time 18990.2 s
first burn  2.4257 +/- 0.000286 km/s, note: none
error: invalidInput, input r1
```

## How to read an error

A call that fails throws an `OrbitError`. Catch it as in the example. It has these parts:

- `kind`: an `ErrorKind`. `invalidInput` means that an input breaks the limits of the function. `noValue` means that no finite value exists. `noConvergence` means that the iteration did not end. The other kinds (`nullPointer`, `panic`, `unknownError`) should not occur.
- `field`: the name of the input that caused the fault, or `nil`.
- `argumentIndex`: the position of that input, counted from zero, or `nil`.
- `reason`: a short text from the library, or `nil`.

A vector (`[Double]`) must have 3 numbers, and a 6 by 6 matrix has 36 numbers, row by row. A wrong count throws `invalidInput` with the name of the input.

## How to read a result with a standard deviation

A function with the ending `Measured` takes `Measured(value:stdDev:)` for each input. It gives `MeasuredOut` values: `value`, `stdDev` and `note`. A note of 0 means that there is nothing to report.

- `noteKind` 1 is `near_limit`: an input is near a limit of the function.
- `noteKind` 2 is `unavailable`: there is no uncertainty value, and `value` and `stdDev` are not numbers.
- `inputPosition` tells which input the note is about, counted from zero, or `nil`.
- `noteDescription` gives the note as text.

A function with the ending `Propagate` takes inputs that are linked. Give `values`, `stdDevs` and, if you know it, the matrix `corr` (row by row). It gives `values`, `stdDevs`, `notes` and a `gradient` with one row of partial derivatives for each result.

<!-- BEGIN functions (written by tools/gen_swift.py) -->
## Functions

Each line of the table is one function.
The `Float` form and the form with a standard deviation (`Measured`, `Propagate`)
share the line of the function.

| Function | Swift call | Inputs, with units | Result, with unit |
| --- | --- | --- | --- |
| `true_from_eccentric` | `trueFromEccentricMeasured`, `trueFromEccentricPropagate`, `trueFromEccentric` (`Double` and `Float`) | `eccentric_anomaly`: eccentric anomaly in rad; `e`: dimensionless eccentricity | True anomaly in rad, with full turns retained. |
| `eccentric_from_true` | `eccentricFromTrueMeasured`, `eccentricFromTruePropagate`, `eccentricFromTrue` (`Double` and `Float`) | `true_anomaly`: true anomaly in rad; `e`: dimensionless eccentricity | Eccentric anomaly in rad, with full turns retained. |
| `mean_from_eccentric` | `meanFromEccentricMeasured`, `meanFromEccentricPropagate`, `meanFromEccentric` (`Double` and `Float`) | `eccentric_anomaly`: eccentric anomaly in rad; `e`: dimensionless eccentricity | Elliptic mean anomaly in rad, with full turns retained. |
| `true_from_hyperbolic` | `trueFromHyperbolicMeasured`, `trueFromHyperbolicPropagate`, `trueFromHyperbolic` (`Double` and `Float`) | `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; `e`: dimensionless eccentricity | True anomaly in rad. |
| `hyperbolic_from_true` | `hyperbolicFromTrueMeasured`, `hyperbolicFromTruePropagate`, `hyperbolicFromTrue` (`Double` and `Float`) | `true_anomaly`: true anomaly; `e`: dimensionless eccentricity | Dimensionless hyperbolic anomaly. |
| `mean_from_hyperbolic` | `meanFromHyperbolicMeasured`, `meanFromHyperbolicPropagate`, `meanFromHyperbolic` (`Double` and `Float`) | `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; `e`: dimensionless eccentricity | Dimensionless hyperbolic mean anomaly. |
| `eccentric_from_mean` | `eccentricFromMeanMeasured`, `eccentricFromMeanPropagate`, `eccentricFromMean` (`Double` and `Float`) | `mean_anomaly`: elliptic mean anomaly in rad; `e`: dimensionless eccentricity | Eccentric anomaly in rad, with full turns retained. |
| `hyperbolic_from_mean` | `hyperbolicFromMeanMeasured`, `hyperbolicFromMeanPropagate`, `hyperbolicFromMean` (`Double` and `Float`) | `mean_anomaly`: dimensionless hyperbolic mean anomaly; `e`: dimensionless eccentricity | Dimensionless hyperbolic anomaly. |
| `true_from_parabolic_mean` | `trueFromParabolicMeanMeasured`, `trueFromParabolicMeanPropagate`, `trueFromParabolicMean` (`Double` and `Float`) | `mean_anomaly`: dimensionless parabolic mean anomaly from Barker's equation | True anomaly in rad. |
| `parabolic_mean_from_true` | `parabolicMeanFromTrueMeasured`, `parabolicMeanFromTruePropagate`, `parabolicMeanFromTrue` (`Double` and `Float`) | `true_anomaly`: true anomaly, with magnitude less than mathematical pi in rad | Dimensionless parabolic mean anomaly. |
| `true_from_mean` | `trueFromMeanMeasured`, `trueFromMeanPropagate`, `trueFromMean` (`Double` and `Float`) | `mean_anomaly`: finite mean anomaly; `e`: dimensionless eccentricity | True anomaly in rad; full turns are retained for an ellipse. |
| `time_of_flight` | `timeOfFlightMeasured`, `timeOfFlightPropagate`, `timeOfFlight` (`Double` and `Float`) | `p`: semi-latus rectum in `L`; `e`: dimensionless eccentricity; `nu1`: starting true anomaly in rad; `nu2`: ending true anomaly in rad; `mu`: gravity strength in `L^3/t^2` | Time in `t`; in `[0, period)` for an ellipse, and signed for an open path. |
| `true_at_time` | `trueAtTimeMeasured`, `trueAtTimePropagate`, `trueAtTime` (`Double` and `Float`) | `p`: semi-latus rectum in `L`; `e`: dimensionless eccentricity; `nu0`: starting true anomaly in rad; `dt`: time step in `t`; `mu`: gravity strength in `L^3/t^2` | True anomaly in `(-pi, pi]` rad. |
| `universal_anomaly` | `universalAnomalyMeasured`, `universalAnomalyPropagate`, `universalAnomaly` (`Double` and `Float`) | `r0`: starting radius in `L`; `rv0`: starting position dot velocity in `L^2/t`; `alpha`: reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; `dt`: time step in `t`; `mu`: gravity strength in `L^3/t^2` | Universal anomaly `chi` in `sqrt(L)`. |
| `propagate` | `propagate` (`Double` and `Float`) | `state`: state input, with the fields and limits above.; `dt`: time step in `t`; `mu`: gravity strength in `L^3/t^2` | A state with position in `L` and velocity in `L/t`, in the input frame. |
| `propagate_j2_secular` | `propagateJ2SecularMeasured`, `propagateJ2SecularPropagate`, `propagateJ2Secular` (`Double` and `Float`) | `elements`: elliptic classical input, with the fields and limits above.; `dt`: time step in `t`; `mu`: gravity strength in `L^3/t^2`; `j2`: dimensionless bulge coefficient; `r_eq`: central body equatorial radius in `L` | Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad. |
| `classical_to_state` | `classicalToStateMeasured`, `classicalToStatePropagate`, `classicalToState` (`Double` and `Float`) | `elements`: classical input, with the fields and limits above.; `mu`: gravity strength in `L^3/t^2` | A state with position in `L` and velocity in `L/t`. |
| `state_to_classical` | `stateToClassical` (`Double` and `Float`) | `state`: state input, with the fields and limits above.; `mu`: gravity strength in `L^3/t^2` | Classical elements with the units and principal angle ranges above. |
| `equinoctial_to_state` | `equinoctialToStateMeasured`, `equinoctialToStatePropagate`, `equinoctialToState` (`Double` and `Float`) | `elements`: equinoctial input, with the fields and limits above.; `mu`: gravity strength in `L^3/t^2` | A state with position in `L` and velocity in `L/t`. |
| `state_to_equinoctial` | `stateToEquinoctial` (`Double` and `Float`) | `state`: state input, with the fields and limits above.; `mu`: gravity strength in `L^3/t^2` | Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad. |
| `classical_to_equinoctial` | `classicalToEquinoctialMeasured`, `classicalToEquinoctialPropagate`, `classicalToEquinoctial` (`Double` and `Float`) | `elements`: classical input, with the fields and limits above. | Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained. |
| `equinoctial_to_classical` | `equinoctialToClassicalMeasured`, `equinoctialToClassicalPropagate`, `equinoctialToClassical` (`Double` and `Float`) | `elements`: equinoctial input, with the fields and limits above. | Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude. |
| `classical_to_delaunay` | `classicalToDelaunayMeasured`, `classicalToDelaunayPropagate`, `classicalToDelaunay` (`Double` and `Float`) | `elements`: elliptic classical input, with the fields and limits above.; `mu`: gravity strength in `L^3/t^2` | Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained. |
| `delaunay_to_classical` | `delaunayToClassicalMeasured`, `delaunayToClassicalPropagate`, `delaunayToClassical` (`Double` and `Float`) | `d.big_l`: first action in `L^2/t`; `d.big_g`: angular momentum action in `L^2/t`; `d.big_h`: action along `z` in `L^2/t`; `d.l`, `d.g`, `d.h`: mean anomaly, periapsis argument, and node longitude in rad; `mu`: gravity strength in `L^3/t^2` | Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained. |
| `flight_path_angle` | `flightPathAngleMeasured`, `flightPathAnglePropagate`, `flightPathAngle` (`Double` and `Float`) | `e`: dimensionless eccentricity; `nu`: true anomaly in rad | Flight-path angle in rad; positive for motion away from the centre. |
| `radius_at_true` | `radiusAtTrueMeasured`, `radiusAtTruePropagate`, `radiusAtTrue` (`Double` and `Float`) | `p`: semi-latus rectum in `L`; `e`: dimensionless eccentricity; `nu`: true anomaly in rad | Radius in `L`, measured from the centre rather than the surface. |
| `speed_at_true` | `speedAtTrueMeasured`, `speedAtTruePropagate`, `speedAtTrue` (`Double` and `Float`) | `p`: semi-latus rectum in `L`; `e`: dimensionless eccentricity; `nu`: true anomaly in rad; `mu`: gravity strength in `L^3/t^2` | Speed in `L/t`. |
| `true_at_radius` | `trueAtRadiusMeasured`, `trueAtRadiusPropagate`, `trueAtRadius` (`Double` and `Float`) | `p`: semi-latus rectum in `L`; `e`: dimensionless eccentricity; `r`: required radius in `L` | Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing. |
| `mean_longitude_from_true` | `meanLongitudeFromTrueMeasured`, `meanLongitudeFromTruePropagate`, `meanLongitudeFromTrue` (`Double` and `Float`) | `f`, `g`: dimensionless equinoctial shape coordinates; `true_longitude`: true longitude in rad | Mean longitude in `[0, 2 pi)` rad. |
| `eccentric_longitude_from_mean` | `eccentricLongitudeFromMeanMeasured`, `eccentricLongitudeFromMeanPropagate`, `eccentricLongitudeFromMean` (`Double` and `Float`) | `f`, `g`: dimensionless equinoctial shape coordinates; `mean_longitude`: mean longitude in rad | Eccentric longitude in `[0, 2 pi)` rad. |
| `true_longitude_from_mean` | `trueLongitudeFromMeanMeasured`, `trueLongitudeFromMeanPropagate`, `trueLongitudeFromMean` (`Double` and `Float`) | `f`, `g`: dimensionless equinoctial shape coordinates; `mean_longitude`: mean longitude in rad | True longitude in `[0, 2 pi)` rad. |
| `lambert` | `lambert` (`Double` and `Float`) | `r1`: starting position vector in `L`; `r2`: ending position vector in `L`; `tof`: travel time in `t`; `mu`: gravity strength in `L^3/t^2`; `direction`: `Direction::Prograde` or `Direction::Retrograde` | `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. |
| `lambert_multi` | `lambertMulti` (`Double` and `Float`) | `r1`: starting position vector in `L`; `r2`: ending position vector in `L`; `tof`: travel time in `t`; `mu`: gravity strength in `L^3/t^2`; `direction`: `Direction::Prograde` or `Direction::Retrograde`; `revs`: number of full revolutions; `right_branch`: Boolean | `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. |
| `lambert_izzo` | `lambertIzzo` (`Double` and `Float`) | `r1`: starting position vector in `L`; `r2`: ending position vector in `L`; `tof`: travel time in `t`; `mu`: gravity strength in `L^3/t^2`; `direction`: `Direction::Prograde` or `Direction::Retrograde` | `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. |
| `lambert_izzo_multi` | `lambertIzzoMulti` (`Double` and `Float`) | `r1`: starting position vector in `L`; `r2`: ending position vector in `L`; `tof`: travel time in `t`; `mu`: gravity strength in `L^3/t^2`; `direction`: `Direction::Prograde` or `Direction::Retrograde`; `revs`: number of full revolutions; `right_branch`: Boolean | `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. |
| `lambert_min_energy` | `lambertMinEnergy` (`Double` and `Float`) | `r1`: starting position vector in `L`; `r2`: ending position vector in `L`; `mu`: gravity strength in `L^3/t^2`; `direction`: `Direction::Prograde` or `Direction::Retrograde` | A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`. |
| `lambert_parabolic_time` | `lambertParabolicTime` (`Double` and `Float`) | `r1`: starting position vector in `L`; `r2`: ending position vector in `L`; `mu`: gravity strength in `L^3/t^2`; `direction`: `Direction::Prograde` or `Direction::Retrograde` | Parabolic transfer time in `t`. |
| `hohmann` | `hohmannMeasured`, `hohmannPropagate`, `hohmann` (`Double` and `Float`) | `r1`: starting circular radius in `L`; `r2`: ending circular radius in `L`; `mu`: gravity strength in `L^3/t^2` | `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative. |
| `bielliptic` | `biellipticMeasured`, `biellipticPropagate`, `bielliptic` (`Double` and `Float`) | `r1`: starting circular radius in `L`; `rb`: intermediate apoapsis radius in `L`; `r2`: ending circular radius in `L`; `mu`: gravity strength in `L^3/t^2` | `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking. |
| `plane_change` | `planeChangeMeasured`, `planeChangePropagate`, `planeChange` (`Double` and `Float`) | `v`: speed before and after the turn in `L/t`; `angle`: angle between the old and new velocity directions in rad | Nonnegative delta-v magnitude in `L/t`. |
| `combined_plane_change` | `combinedPlaneChangeMeasured`, `combinedPlaneChangePropagate`, `combinedPlaneChange` (`Double` and `Float`) | `v1`: speed before the burn in `L/t`; `v2`: speed after the burn in `L/t`; `angle`: angle between the old and new velocity directions in rad | Nonnegative delta-v magnitude in `L/t`. |
| `departure_delta_v` | `departureDeltaVMeasured`, `departureDeltaVPropagate`, `departureDeltaV` (`Double` and `Float`) | `r`: starting circular radius in `L`; `v_inf`: speed remaining far from the central body in `L/t`; `mu`: gravity strength in `L^3/t^2` | Departure delta-v magnitude in `L/t`. |
| `phasing` | `phasingMeasured`, `phasingPropagate`, `phasing` (`Double` and `Float`) | `r`: circular radius in `L`; `phase`: target angular lead in rad; `revs`: temporary-orbit revolution count; `mu`: gravity strength in `L^3/t^2` | `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`. |
| `rendezvous_phase_angle` | `rendezvousPhaseAngleMeasured`, `rendezvousPhaseAnglePropagate`, `rendezvousPhaseAngle` (`Double` and `Float`) | `r1`: starting circular radius in `L`; `r2`: target circular radius in `L`; `mu`: gravity strength in `L^3/t^2` | Target lead angle in rad, without wrapping; a negative value means the target is behind. |
| `cw_state_transition` | `cwStateTransition` (`Double` and `Float`) | `n`: mean motion of the target in rad/s; `t`: elapsed time in s | A 6 by 6 matrix of numbers, row by row. |
| `cw_propagate` | `cwPropagate` (`Double` and `Float`) | `r0`: start position in `L`; `v0`: start velocity in `L/t`; `n`: mean motion of the target in rad/s; `t`: elapsed time in s | The position in `L` and the velocity in `L/t` at time `t`. |
| `cw_two_impulse` | `cwTwoImpulse` (`Double` and `Float`) | `r0`: start position in `L`; `v0`: start velocity in `L/t`; `n`: mean motion of the target in rad/s; `tof`: flight time in s | Two burns, each three numbers in `L/t`: the first at the start and the second at arrival. |
| `hill_drift_per_orbit` | `hillDriftPerOrbit` (`Double` and `Float`) | `da`: difference in semi-major axis in `L` | The along-track drift per orbit in `L`; negative means the chaser falls behind. |
| `hill_drift_rate` | `hillDriftRate` (`Double` and `Float`) | `n`: mean motion of the target in rad/s; `da`: difference in semi-major axis in `L` | The along-track speed in `L/t`. |
| `edelbaum_delta_v` | `edelbaumDeltaV` (`Double` and `Float`) | `v0`: speed on the start circular orbit in `L/t`; `vf`: speed on the final circular orbit in `L/t`; `di`: inclination change in rad | The total speed change in `L/t`. |
| `edelbaum_start_yaw` | `edelbaumStartYaw` (`Double` and `Float`) | `v0`: speed on the start circular orbit in `L/t`; `vf`: speed on the final circular orbit in `L/t`; `di`: inclination change in rad | The yaw angle in rad. |
| `constant_acceleration_time` | `constantAccelerationTime` (`Double` and `Float`) | `dv`: speed change in `L/t`; `a`: acceleration in `L/t^2` | The time in s when `dv` is in `L/s`. |
| `oberth_excess_speed` | `oberthExcessSpeed` (`Double` and `Float`) | `v_inf`: speed far away before the burn in `L/t`; `dv`: burn along the velocity in `L/t`; `rp`: radius of the lowest point in `L`; `mu`: gravity strength in `L^3/t^2` | The speed far away after the burn in `L/t`. |
| `ground_track_shift` | `groundTrackShift` (`Double` and `Float`) | `period`: orbit period in s; `omega`: rotation rate of the planet in rad/s | The shift in rad; west is negative. |
| `repeat_ground_track_semi_major_axis` | `repeatGroundTrackSemiMajorAxis` (`Double` and `Float`) | `revs`: orbits in one repeat cycle; `days`: planet turns in one repeat cycle; `omega`: rotation rate of the planet in rad/s; `mu`: gravity strength in `L^3/t^2` | The semi-major axis in `L`. |
| `cr3bp_mass_ratio` | `cr3bpMassRatio` (`Double` and `Float`) | `m1`: mass of the larger body in any one unit; `m2`: mass of the smaller body in the same unit | The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`. |
| `cr3bp_acceleration` | `cr3bpAcceleration` (`Double` and `Float`) | `r`: position in distance units; `v`: velocity in the rotating frame; `m`: mass ratio | The acceleration `[ax, ay, az]` in the same units. |
| `jacobi_constant` | `jacobiConstant` (`Double` and `Float`) | `r`: position in distance units; `v`: velocity in the rotating frame; `m`: mass ratio | The Jacobi constant, a number without unit. |
| `lagrange_points` | `lagrangePoints` (`Double` and `Float`) | `m`: mass ratio | The five points `l1` to `l5`, each as `[x, y, z]` in distance units. |
| `cr3bp_angular_rate` | `cr3bpAngularRate` (`Double` and `Float`) | `mu_total`: summed gravity strength in `m^3/s^2`; `a`: distance between the bodies in m | The angular rate in rad/s. |
| `cr3bp_to_si` | `cr3bpToSi` (`Double` and `Float`) | `state`: position and velocity in three-body units; `a`: distance between the bodies in m; `n`: angular rate in rad/s | The state in m and m/s. |
| `cr3bp_from_si` | `cr3bpFromSi` (`Double` and `Float`) | `state`: position in m and velocity in m/s; `a`: distance between the bodies in m; `n`: angular rate in rad/s | The state in three-body units. |
| `cr3bp_time_to_si` | `cr3bpTimeToSi` (`Double` and `Float`) | `t`: time in three-body units; `n`: angular rate in rad/s | The time in s. |
| `cr3bp_time_from_si` | `cr3bpTimeFromSi` (`Double` and `Float`) | `t`: time in s; `n`: angular rate in rad/s | The time in three-body units. |
| `state_transition_matrix` | `stateTransitionMatrix` (`Double` and `Float`) | `state`: position in `L` and velocity in `L/t`; `dt`: time step in `t`; `mu`: gravity strength in `L^3/t^2` | A 6 by 6 matrix of numbers, row by row. |
| `propagate_covariance` | `propagateCovariance` (`Double` and `Float`) | `state`: position in `L` and velocity in `L/t`; `cov`: 6 by 6 covariance of the state; `dt`: time step in `t`; `mu`: gravity strength in `L^3/t^2` | The 6 by 6 covariance after `dt`, symmetric to the last bit. |
| `propagate_covariance_with_noise` | `propagateCovarianceWithNoise` (`Double` and `Float`) | `state`: position in `L` and velocity in `L/t`; `cov`: 6 by 6 covariance of the state; `noise`: 6 by 6 process noise to add; `dt`: time step in `t`; `mu`: gravity strength in `L^3/t^2` | The 6 by 6 covariance after `dt`, symmetric to the last bit. |
| `j2_rates` | `j2RatesMeasured`, `j2RatesPropagate`, `j2Rates` (`Double` and `Float`) | `a`: semi-major axis in `L`; `e`: dimensionless eccentricity; `i`: inclination in rad; `mu`: gravity strength in `L^3/t^2`; `j2`: dimensionless bulge coefficient; `r_eq`: equatorial radius of the central body in `L` | `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion. |
| `sun_synchronous_inclination` | `sunSynchronousInclinationMeasured`, `sunSynchronousInclinationPropagate`, `sunSynchronousInclination` (`Double` and `Float`) | `a`: semi-major axis in `L`; `e`: dimensionless eccentricity; `raan_dot`: desired node longitude rate in `rad/t`; `mu`: gravity strength in `L^3/t^2`; `j2`: dimensionless bulge coefficient; `r_eq`: equatorial radius of the central body in `L` | Inclination in `[0, pi]` rad. |
| `nodal_period` | `nodalPeriodMeasured`, `nodalPeriodPropagate`, `nodalPeriod` (`Double` and `Float`) | `a`: semi-major axis in `L`; `e`: dimensionless eccentricity; `i`: inclination in rad; `mu`: gravity strength in `L^3/t^2`; `j2`: dimensionless bulge coefficient; `r_eq`: equatorial radius of the central body in `L` | Node-to-node period in `t`. |
| `apsidal_period` | `apsidalPeriodMeasured`, `apsidalPeriodPropagate`, `apsidalPeriod` (`Double` and `Float`) | `a`: semi-major axis in `L`; `e`: dimensionless eccentricity; `i`: inclination in rad; `mu`: gravity strength in `L^3/t^2`; `j2`: dimensionless bulge coefficient; `r_eq`: equatorial radius of the central body in `L` | Periapsis rotation period in `t`, using the magnitude of its rate. |
| `sun_synchronous_semi_major_axis` | `sunSynchronousSemiMajorAxisMeasured`, `sunSynchronousSemiMajorAxisPropagate`, `sunSynchronousSemiMajorAxis` (`Double` and `Float`) | `e`: dimensionless eccentricity; `i`: inclination in rad; `raan_dot`: desired node longitude rate in `rad/t`; `mu`: gravity strength in `L^3/t^2`; `j2`: dimensionless bulge coefficient; `r_eq`: equatorial radius of the central body in `L` | Semi-major axis in `L`. |
| `stumpff_c2` | `stumpffC2Measured`, `stumpffC2Propagate`, `stumpffC2` (`Double` and `Float`) | `psi`: dimensionless universal-variable argument `alpha * chi^2` | Dimensionless helper value; at zero the value is one half. |
| `stumpff_c3` | `stumpffC3Measured`, `stumpffC3Propagate`, `stumpffC3` (`Double` and `Float`) | `psi`: dimensionless universal-variable argument `alpha * chi^2` | Dimensionless helper value; at zero the value is one sixth. |
| `add` | `add` (`Double` and `Float`) | `a`, `b`: three-part vectors in the same frame and unit | Three-part sum in the input unit. |
| `sub` | `sub` (`Double` and `Float`) | `a`, `b`: three-part vectors in the same frame and unit | Three-part difference in the input unit. |
| `scale` | `scale` (`Double` and `Float`) | `s`: multiplier; `a`: three-part vector | A vector whose unit is the product of the input units. |
| `dot` | `dot` (`Double` and `Float`) | `a`, `b`: three-part vectors in the same frame | One number with the product of the input units. |
| `cross` | `cross` (`Double` and `Float`) | `a`, `b`: three-part vectors in the same frame | A perpendicular vector with the product of the input units. |
| `norm` | `norm` (`Double` and `Float`) | `a`: three-part vector with a common unit | Nonnegative vector length in the input unit for finite inputs. |
| `tle_checksum` | `tleChecksum` (`Double`) | `line`: the first 68 characters of the line, as text. | A digit from 0 to 9: the sum of all digits plus one for each minus sign, modulo 10. Letters, spaces, periods and plus signs count zero. |
| `parse_tle` | `parseTle` (`Double`) | `line1`: line 1, 69 ASCII characters with a correct check digit.; `line2`: line 2, 69 ASCII characters with a correct check digit and the same satellite number. | The fields in the units of the file: angles in degrees, mean motion in rev/day, drag term `bstar` in 1/earth radii, and the epoch as a four-digit year and a day of the year with fraction. |
| `sgp4_init` | `sgp4Init` (`Double`) | none | An immutable `Sgp4` model for TEME position in km and velocity in km/s. |
| `sgp4_propagate` | `sgp4Propagate` (`Double`) | none | `State<f64>` in the TEME frame of date, with position in km and velocity in km/s. The supported recovered period is below 225 minutes. |
| `version` | `version()` | none | the version text of the C library |
| `error_kind` | `errorKind(code:)` | `code`: a status code | the `ErrorKind` of the code |
| `error_kind_name` | `errorKindName(code:)` | `code`: a status code | the kind as text |
| `note_text` | `noteText(_:)` | `note`: a note of a result with a standard deviation | the note as text |

### trueFromEccentric

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

**Swift:** `trueFromEccentric(eccentricAnomaly: Double, e: Double) throws -> Double`

### eccentricFromTrue

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

**Swift:** `eccentricFromTrue(trueAnomaly: Double, e: Double) throws -> Double`

### meanFromEccentric

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

**Swift:** `meanFromEccentric(eccentricAnomaly: Double, e: Double) throws -> Double`

### trueFromHyperbolic

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

**Swift:** `trueFromHyperbolic(hyperbolicAnomaly: Double, e: Double) throws -> Double`

### hyperbolicFromTrue

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

**Swift:** `hyperbolicFromTrue(trueAnomaly: Double, e: Double) throws -> Double`

### meanFromHyperbolic

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

**Swift:** `meanFromHyperbolic(hyperbolicAnomaly: Double, e: Double) throws -> Double`

### eccentricFromMean

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

**Swift:** `eccentricFromMean(meanAnomaly: Double, e: Double) throws -> Double`

### hyperbolicFromMean

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

**Swift:** `hyperbolicFromMean(meanAnomaly: Double, e: Double) throws -> Double`

### trueFromParabolicMean

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

**Swift:** `trueFromParabolicMean(meanAnomaly: Double) throws -> Double`

### parabolicMeanFromTrue

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

**Swift:** `parabolicMeanFromTrue(trueAnomaly: Double) throws -> Double`

### trueFromMean

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

**Swift:** `trueFromMean(meanAnomaly: Double, e: Double) throws -> Double`

### timeOfFlight

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

**Swift:** `timeOfFlight(p: Double, e: Double, nu1: Double, nu2: Double, mu: Double) throws -> Double`

### trueAtTime

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

**Swift:** `trueAtTime(p: Double, e: Double, nu0: Double, dt: Double, mu: Double) throws -> Double`

### universalAnomaly

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

**Swift:** `universalAnomaly(r0: Double, rv0: Double, alpha: Double, dt: Double, mu: Double) throws -> Double`

### propagate

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

**Swift:** `propagate(state: State, dt: Double, mu: Double) throws -> State`

### propagateJ2Secular

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

**Swift:** `propagateJ2Secular(elements: Classical, dt: Double, mu: Double, j2: Double, rEq: Double) throws -> Classical`

### classicalToState

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

**Swift:** `classicalToState(elements: Classical, mu: Double) throws -> State`

### stateToClassical

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

**Swift:** `stateToClassical(state: State, mu: Double) throws -> Classical`

### equinoctialToState

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

**Swift:** `equinoctialToState(elements: Equinoctial, mu: Double) throws -> State`

### stateToEquinoctial

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

**Swift:** `stateToEquinoctial(state: State, mu: Double) throws -> Equinoctial`

### classicalToEquinoctial

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

**Swift:** `classicalToEquinoctial(elements: Classical) throws -> Equinoctial`

### equinoctialToClassical

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

**Swift:** `equinoctialToClassical(elements: Equinoctial) throws -> Classical`

### classicalToDelaunay

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

**Swift:** `classicalToDelaunay(elements: Classical, mu: Double) throws -> Delaunay`

### delaunayToClassical

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

**Swift:** `delaunayToClassical(d: Delaunay, mu: Double) throws -> Classical`

### flightPathAngle

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

**Swift:** `flightPathAngle(e: Double, nu: Double) throws -> Double`

### radiusAtTrue

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

**Swift:** `radiusAtTrue(p: Double, e: Double, nu: Double) throws -> Double`

### speedAtTrue

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

**Swift:** `speedAtTrue(p: Double, e: Double, nu: Double, mu: Double) throws -> Double`

### trueAtRadius

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

**Swift:** `trueAtRadius(p: Double, e: Double, r: Double) throws -> Double`

### meanLongitudeFromTrue

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

**Swift:** `meanLongitudeFromTrue(f: Double, g: Double, trueLongitude: Double) throws -> Double`

### eccentricLongitudeFromMean

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

**Swift:** `eccentricLongitudeFromMean(f: Double, g: Double, meanLongitude: Double) throws -> Double`

### trueLongitudeFromMean

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

**Swift:** `trueLongitudeFromMean(f: Double, g: Double, meanLongitude: Double) throws -> Double`

### lambert

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

**Swift:** `lambert(r1: [Double], r2: [Double], tof: Double, mu: Double, direction: Direction) throws -> LambertResult`

### lambertMulti

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

**Swift:** `lambertMulti(r1: [Double], r2: [Double], tof: Double, mu: Double, direction: Direction, revs: UInt32, rightBranch: Bool) throws -> LambertResult`

### lambertIzzo

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

**Swift:** `lambertIzzo(r1: [Double], r2: [Double], tof: Double, mu: Double, direction: Direction) throws -> LambertResult`

### lambertIzzoMulti

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

**Swift:** `lambertIzzoMulti(r1: [Double], r2: [Double], tof: Double, mu: Double, direction: Direction, revs: UInt32, rightBranch: Bool) throws -> LambertResult`

### lambertMinEnergy

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

**Swift:** `lambertMinEnergy(r1: [Double], r2: [Double], mu: Double, direction: Direction) throws -> Pair`

### lambertParabolicTime

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

**Swift:** `lambertParabolicTime(r1: [Double], r2: [Double], mu: Double, direction: Direction) throws -> Double`

### hohmann

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

**Swift:** `hohmann(r1: Double, r2: Double, mu: Double) throws -> HohmannResult`

### bielliptic

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

**Swift:** `bielliptic(r1: Double, rb: Double, r2: Double, mu: Double) throws -> BiellipticResult`

### planeChange

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

**Swift:** `planeChange(v: Double, angle: Double) throws -> Double`

### combinedPlaneChange

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

**Swift:** `combinedPlaneChange(v1: Double, v2: Double, angle: Double) throws -> Double`

### departureDeltaV

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

**Swift:** `departureDeltaV(r: Double, vInf: Double, mu: Double) throws -> Double`

### phasing

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

**Swift:** `phasing(r: Double, phase: Double, revs: UInt32, mu: Double) throws -> HohmannResult`

### rendezvousPhaseAngle

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

**Swift:** `rendezvousPhaseAngle(r1: Double, r2: Double, mu: Double) throws -> Double`

### cwStateTransition

**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

**Swift:** `cwStateTransition(n: Double, t: Double) throws -> Double`

### cwPropagate

**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

**Swift:** `cwPropagate(state: State, n: Double, t: Double) throws -> State`

### cwTwoImpulse

**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

**Swift:** `cwTwoImpulse(state: State, n: Double, tof: Double) throws -> LambertResult`

### hillDriftPerOrbit

**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

**Swift:** `hillDriftPerOrbit(da: Double) throws -> Double`

### hillDriftRate

**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

**Swift:** `hillDriftRate(n: Double, da: Double) throws -> Double`

### edelbaumDeltaV

**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

**Swift:** `edelbaumDeltaV(v0: Double, vf: Double, di: Double) throws -> Double`

### edelbaumStartYaw

**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

**Swift:** `edelbaumStartYaw(v0: Double, vf: Double, di: Double) throws -> Double`

### constantAccelerationTime

**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

**Swift:** `constantAccelerationTime(dv: Double, a: Double) throws -> Double`

### oberthExcessSpeed

**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

**Swift:** `oberthExcessSpeed(vInf: Double, dv: Double, rp: Double, mu: Double) throws -> Double`

### groundTrackShift

**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

**Swift:** `groundTrackShift(period: Double, omega: Double) throws -> Double`

### repeatGroundTrackSemiMajorAxis

**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

**Swift:** `repeatGroundTrackSemiMajorAxis(revs: UInt32, days: UInt32, omega: Double, mu: Double) throws -> Double`

### cr3bpMassRatio

**In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

**Swift:** `cr3bpMassRatio(m1: Double, m2: Double) throws -> Double`

### cr3bpAcceleration

**In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

**Swift:** `cr3bpAcceleration(r: [Double], v: [Double], m: Double) throws -> Vector`

### jacobiConstant

**In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

**Swift:** `jacobiConstant(r: [Double], v: [Double], m: Double) throws -> Double`

### lagrangePoints

**In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

**Swift:** `lagrangePoints(m: Double) throws -> Lagrange`

### cr3bpAngularRate

**In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

**Swift:** `cr3bpAngularRate(muTotal: Double, a: Double) throws -> Double`

### cr3bpToSi

**In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

**Swift:** `cr3bpToSi(state: State, a: Double, n: Double) throws -> State`

### cr3bpFromSi

**In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

**Swift:** `cr3bpFromSi(state: State, a: Double, n: Double) throws -> State`

### cr3bpTimeToSi

**In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

**Swift:** `cr3bpTimeToSi(t: Double, n: Double) throws -> Double`

### cr3bpTimeFromSi

**In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

**Swift:** `cr3bpTimeFromSi(t: Double, n: Double) throws -> Double`

### stateTransitionMatrix

**In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

**Swift:** `stateTransitionMatrix(state: State, dt: Double, mu: Double) throws -> Matrix6`

### propagateCovariance

**In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

**Swift:** `propagateCovariance(state: State, cov: Matrix6, dt: Double, mu: Double) throws -> Matrix6`

### propagateCovarianceWithNoise

**In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

**Swift:** `propagateCovarianceWithNoise(state: State, cov: Matrix6, noise: Matrix6, dt: Double, mu: Double) throws -> Matrix6`

### j2Rates

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

**Swift:** `j2Rates(a: Double, e: Double, i: Double, mu: Double, j2: Double, rEq: Double) throws -> J2RatesResult`

### sunSynchronousInclination

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

**Swift:** `sunSynchronousInclination(a: Double, e: Double, raanDot: Double, mu: Double, j2: Double, rEq: Double) throws -> Double`

### nodalPeriod

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

**Swift:** `nodalPeriod(a: Double, e: Double, i: Double, mu: Double, j2: Double, rEq: Double) throws -> Double`

### apsidalPeriod

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

**Swift:** `apsidalPeriod(a: Double, e: Double, i: Double, mu: Double, j2: Double, rEq: Double) throws -> Double`

### sunSynchronousSemiMajorAxis

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

**Swift:** `sunSynchronousSemiMajorAxis(e: Double, i: Double, raanDot: Double, mu: Double, j2: Double, rEq: Double) throws -> Double`

### stumpffC2

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Swift:** `stumpffC2(psi: Double) throws -> Double`

### stumpffC3

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Swift:** `stumpffC3(psi: Double) throws -> Double`

### add

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

**Swift:** `add(a: [Double], b: [Double]) throws -> Vector`

### sub

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

**Swift:** `sub(a: [Double], b: [Double]) throws -> Vector`

### scale

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

**Swift:** `scale(s: Double, a: [Double]) throws -> Vector`

### dot

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

**Swift:** `dot(a: [Double], b: [Double]) throws -> Double`

### cross

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

**Swift:** `cross(a: [Double], b: [Double]) throws -> Vector`

### norm

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

**Swift:** `norm(a: [Double]) throws -> Double`

### tleChecksum

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

**Swift:** `tleChecksum(line: String) throws -> UInt8`

### parseTle

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

**Swift:** `parseTle(line1: String, line2: String) throws -> Tle`

### sgp4Init

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

**Swift:** `sgp4Init(tle: Tle, gravity: Gravity) throws -> Sgp4Model`

### sgp4Propagate

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

**Swift:** `sgp4Propagate(model: Sgp4Model, minutes: Double) throws -> State`

<<<<<<< HEAD
Not in this language: `abs`, `acos`, `asin`, `asinh`, `atan2`, `atan`, `atanh`, `cbrt`, `constant_acceleration_time_u`, `copysign`, `cos`, `cosh`, `cr3bp_acceleration_u`, `cr3bp_angular_rate_batch`, `cr3bp_angular_rate_u`, `cr3bp_mass_ratio_u`, `cr3bp_time_from_si_u`, `cr3bp_time_to_si_u`, `cw_propagate_u`, `cw_two_impulse_u`, `eccentric_from_mean_batch`, `edelbaum_delta_v_u`, `edelbaum_start_yaw_u`, `exp_m1`, `exp`, `ground_track_shift_u`, `hill_drift_per_orbit_u`, `hill_drift_rate_u`, `hypot`, `is_finite`, `is_nan`, `jacobi_constant_u`, `lambert_parabolic_time_u`, `ln_1p`, `ln`, `max`, `min`, `oberth_excess_speed_u`, `repeat_ground_track_semi_major_axis_u`, `round`, `scale_u`, `sin`, `sinh`, `sqrt`, `stumpff_c2_batch`, `tan`, `tanh`, `to_f64`, `true_from_mean_batch`
=======
Not in this language: `to_f64`, `abs`, `min`, `max`, `copysign`, `round`, `sqrt`, `cbrt`, `hypot`, `exp`, `exp_m1`, `ln`, `ln_1p`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh`, `atanh`, `is_nan`, `is_finite`, `edelbaum_delta_v_u`, `edelbaum_start_yaw_u`, `constant_acceleration_time_u`, `oberth_excess_speed_u`, `ground_track_shift_u`, `repeat_ground_track_semi_major_axis_u`, `hill_drift_per_orbit_u`, `hill_drift_rate_u`, `cr3bp_mass_ratio_u`, `cr3bp_angular_rate_u`, `cr3bp_time_to_si_u`, `cr3bp_time_from_si_u`, `add_u`, `sub_u`, `dot_u`, `cross_u`, `norm_u`, `scale_u`, `jacobi_constant_u`, `cr3bp_acceleration_u`, `cw_propagate_u`, `cw_two_impulse_u`, `lambert_parabolic_time_u`
>>>>>>> origin/dev-001

<!-- END functions -->

## Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u

## Release notes

No release yet. This page is for the source in the repository. The package tests run on Linux with Swift 6. The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
