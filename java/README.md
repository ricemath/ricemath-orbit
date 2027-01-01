# orbit, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

## Install

The Java package requires Java 22 or newer, and Rust to build the C library.

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-orbit</artifactId>
  <version>0.1.2</version>
</dependency>
```

With Gradle:

```groovy
repositories { mavenCentral() }
dependencies { implementation 'com.ricemath:ricemath-orbit:0.1.2' }
```

If the registry does not have this version, build it from the source:

```sh
git clone https://github.com/ricemath/ricemath-orbit
cd ricemath-orbit
cargo build --release -p ricemath-orbit-capi
mkdir -p target/java/main
javac --release 22 -d target/java/main $(find java/src/main/java -name '*.java')
jar --create --file target/java/ricemath-orbit.jar -C target/java/main .
```

Put `target/java/ricemath-orbit.jar` on the class path. Name the C library with the system property `ricemath.orbit.lib`:

```sh
java --enable-native-access=ALL-UNNAMED \
     -Dricemath.orbit.lib=target/release/libricemath_orbit_capi.so \
     -cp target/java/ricemath-orbit.jar:. Example
```

On macOS the library is `libricemath_orbit_capi.dylib`, and on Windows it is `ricemath_orbit_capi.dll`.

Run with `--enable-native-access=ALL-UNNAMED`. The published jar includes the C library for
Linux (glibc) x86_64 and aarch64, macOS x86_64 and aarch64, and Windows x86_64.
Windows aarch64 is not bundled. No separate C installation, JNI, or other Java dependency is needed.
The loader extracts the matching library to a private temporary directory for this process,
then unloads it and removes the extracted file and directory at JVM shutdown.

The package is `com.ricemath.orbit`. The class `Orbit` holds each function as a static method.

The library file is found in this order:

1. The file named by the system property `ricemath.orbit.lib`.
2. The file named by the environment variable `RICEMATH_ORBIT_LIB`.
3. A library packed in the jar, under `native/<os>-<arch>/`.
4. The system library path, by the file name `libricemath_orbit_capi.so` (on macOS `libricemath_orbit_capi.dylib`, on Windows `ricemath_orbit_capi.dll`).

When none works, the error names the normalized platform (for example `linux-aarch64`),
the property `ricemath.orbit.lib`, and the expected resource and file name.

## Quick start

This program moves a satellite on its path for 600 seconds, plans a transfer burn, and shows one error.
Distances are in km, times in s, and speeds in km/s.

```java
public final class Example {
    private Example() {
    }

    /**
     * Prints one orbit calculation and one error.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Orbit.State start = new Orbit.State(7000.0, 0.0, 0.0, 0.0, 7.5, 0.0);
        Orbit.State later = Orbit.propagate(start, 600.0, 398600.4418);
        System.out.printf("position after 600 s: %.3f %.3f %.3f km%n",
                later.rx(), later.ry(), later.rz());
        Orbit.HohmannResult burn = Orbit.hohmann(7000.0, 42164.0, 398600.4418);
        System.out.printf("first burn: %.4f km/s%n", burn.dv1());
        try {
            Orbit.trueFromEccentric(Double.NaN, 0.5);
        } catch (OrbitException e) {
            System.out.println("error kind: " + e.kind());
            System.out.println("error field: " + e.field());
            System.out.println("error reason: " + e.reason());
        }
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

- Each C function has a method in lowerCamelCase, such as `trueFromEccentric`.
- A method with `double` arguments uses 64-bit numbers. A method with `float` arguments uses 32-bit numbers.
  Write literals as `0.0`: a call with only `int` arguments picks the `float` form.
- A result with several numbers is a `record`, such as `Orbit.State` or `Orbit.HohmannResult`. The 32-bit form ends in `F32`.
- A vector is a `double[]` or `float[]` with 3 numbers. A vector result is `Orbit.Vector`.
- A direction is `Direction.PROGRADE` or `Direction.RETROGRADE`.
- Angles are in radians. Distances, times and speeds use one set of units that you choose, with `mu` in the matching units.
- Each call uses its own memory and frees it before it returns. Methods are safe to call from more than one thread.
- The C library has no callback, so no method takes a function.

## How to read an error

A call that the C library rejects throws `OrbitException`. It is an unchecked exception.
It has these parts:

- `kind()`: an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `argument()`: the position of the argument that failed, counted from zero, or -1.
- `field()` and `reason()`: the name of the input and the reason in plain words.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`: extra numbers, empty when the library gave none.

The program stays alive. In the example above the error is:

```text
error kind: INVALID_INPUT
error field: eccentric_anomaly
error reason: must be finite
```

## Functions without a Java method

The status codes of the C library do not go back to the caller as numbers. These two functions read a status code, so the package calls them inside and gives no method:

- `rm_orbit_error_kind`: it turns a status code into the kind. The package uses it to build `ErrorKind`.
- `rm_orbit_error_kind_name`: it gives the text name of a status code. `ErrorKind` names the kinds instead.

The three-body and covariance functions have a method of the same name in `Orbit` (`cr3bpMassRatio`, `cr3bpAngularRate`, `cr3bpTimeToSi`, `cr3bpTimeFromSi`, `cr3bpToSi`, `cr3bpFromSi`, `cr3bpAcceleration`, `jacobiConstant`, `lagrangePoints`, `stateTransitionMatrix`, `propagateCovariance` and `propagateCovarianceWithNoise`). A 6 by 6 matrix is a `double[]` of 36 numbers, row by row; the five rest points are an `Orbit.Lagrange`. Each has a `float` form with `F32` types. This example finds the first rest point of the Earth-Moon system and its Jacobi constant:

```java
double m = 0.01215058560962404;
Orbit.Lagrange p = Orbit.lagrangePoints(m);
double c = Orbit.jacobiConstant(
        new double[] {p.l1().vx(), p.l1().vy(), p.l1().vz()},
        new double[] {0.0, 0.0, 0.0}, m);
System.out.printf(java.util.Locale.ROOT, "L1 x = %.9f, Jacobi constant at L1 = %.9f%n", p.l1().vx(), c);
```

Output:

```text
L1 x = 0.836915126, Jacobi constant at L1 = 3.188341118
```

## Functions

Each function below has the plain words of the shared function page.
Names of inputs are in lowerCamelCase. Each function also has a `float` form.

### trueFromEccentric

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

**Inputs:**

- `eccentricAnomaly`: eccentric anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** True anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### eccentricFromTrue

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

**Inputs:**

- `trueAnomaly`: true anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Eccentric anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### meanFromEccentric

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

**Inputs:**

- `eccentricAnomaly`: eccentric anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Elliptic mean anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### trueFromHyperbolic

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

**Inputs:**

- `hyperbolicAnomaly`: dimensionless hyperbolic anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** True anomaly in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### hyperbolicFromTrue

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

**Inputs:**

- `trueAnomaly`: true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic anomaly.

**It fails when:** An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted.

### meanFromHyperbolic

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

**Inputs:**

- `hyperbolicAnomaly`: dimensionless hyperbolic anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic mean anomaly.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### eccentricFromMean

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

**Inputs:**

- `meanAnomaly`: elliptic mean anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Eccentric anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

### hyperbolicFromMean

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

**Inputs:**

- `meanAnomaly`: dimensionless hyperbolic mean anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic anomaly.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

### trueFromParabolicMean

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

**Inputs:**

- `meanAnomaly`: dimensionless parabolic mean anomaly from Barker's equation; any finite value.

**Result:** True anomaly in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### parabolicMeanFromTrue

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

**Inputs:**

- `trueAnomaly`: true anomaly, with magnitude less than mathematical pi in rad; any finite value.

**Result:** Dimensionless parabolic mean anomaly.

**It fails when:** The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside.

### trueFromMean

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

**Inputs:**

- `meanAnomaly`: finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola.
- `e`: dimensionless eccentricity; finite and at least zero.

**Result:** True anomaly in rad; full turns are retained for an ellipse.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

### stumpffC2

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Inputs:**

- `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value.

**Result:** Dimensionless helper value; at zero the value is one half.

**It fails when:** The input is not finite or the result overflows the selected float type.

### stumpffC3

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Inputs:**

- `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value.

**Result:** Dimensionless helper value; at zero the value is one sixth.

**It fails when:** The input is not finite or the result overflows the selected float type.

### classicalToState

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

**Inputs:**

- `elements`: classical input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`.

**It fails when:** An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite.

### stateToClassical

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Classical elements with the units and principal angle ranges above.

**It fails when:** An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite.

### equinoctialToState

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

**Inputs:**

- `elements`: equinoctial input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`.

**It fails when:** An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite.

### stateToEquinoctial

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad.

**It fails when:** An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite.

### classicalToEquinoctial

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

**Inputs:**

- `elements`: classical input, with the fields and limits above.

**Result:** Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### equinoctialToClassical

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

**Inputs:**

- `elements`: equinoctial input, with the fields and limits above.

**Result:** Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### propagate

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`, in the input frame.

**It fails when:** An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails.

### Read two-line element sets

These 4 methods work with a two-line element set (TLE): the 2 lines of text that give the mean orbit of an Earth satellite. They take and give `double` only. Angles stay in degrees, as in the file. Mean motion is in revolutions per day. Position is in km and velocity is in km/s.

This example uses all 4 methods and shows one error:

```java
import com.ricemath.orbit.Orbit;
import com.ricemath.orbit.OrbitException;

public final class TleExample {
    private TleExample() {
    }

    public static void main(String[] args) {
        String line1 = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4731";
        String line2 = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 41305";
        System.out.println("checksum: " + Orbit.tleChecksum(line1.substring(0, 68)));
        Orbit.Tle tle = Orbit.parseTle(line1, line2);
        System.out.printf("satnum: %d%nepoch year: %d%nmean motion: %.8f%n",
                tle.satnum(), tle.epochYear(), tle.meanMotion());
        Orbit.Sgp4Model model = Orbit.sgp4Init(tle, Orbit.GRAVITY_WGS72);
        Orbit.State state = Orbit.sgp4Propagate(model, 0.0);
        System.out.printf("%.8f %.8f %.8f%n%.9f %.9f %.9f%n",
                state.rx(), state.ry(), state.rz(), state.vx(), state.vy(), state.vz());
        try {
            Orbit.parseTle(line1.substring(0, 68) + "0", line2);
        } catch (OrbitException e) {
            System.out.println("bad line: kind " + e.kind() + ", field " + e.field());
        }
    }
}
```

```text
checksum: 1
satnum: 5
epoch year: 2000
mean motion: 10.82419157
7022.46529266 -1400.08296755 0.03995155
1.893841015 6.405893759 4.534807250
bad line: kind INVALID_INPUT, field line1.checksum
```

### sgp4Init

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

**Call:** `public static Sgp4Model sgp4Init(Tle tle, int gravity)`

**Inputs:**

- `tle`: the parsed element set from `parseTle`; angles in degrees, mean motion in rev/day. Eccentricity in [0, 1); mean motion positive and finite; recovered period below 225 minutes. Not null.
- `gravity`: `Orbit.GRAVITY_WGS72` (0, the default of the published cases) or `Orbit.GRAVITY_WGS84` (1).

**Result:** An `Orbit.Sgp4Model`. It is immutable and holds opaque words. Pass it to `sgp4Propagate`.

**It fails when:** An element is outside its limits, `gravity` is not 0 or 1, or the recovered period is 225 minutes or more (deep space). It throws `OrbitException`.

### sgp4Propagate

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

**Call:** `public static State sgp4Propagate(Sgp4Model model, double minutes)`

**Inputs:**

- `model`: a model from `sgp4Init`. Not null.
- `minutes`: time from the element set epoch, in minutes; finite, positive or negative.

**Result:** A `State`: position `rx`, `ry`, `rz` in km and velocity `vx`, `vy`, `vz` in km/s, in the TEME frame of date.

**It fails when:** `minutes` is not finite, the propagated eccentricity is not valid, the satellite has decayed, or the calculation fails. It throws `OrbitException`.

### tleChecksum

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

**Call:** `public static int tleChecksum(String line)`

**Inputs:**

- `line`: the first 68 characters of one TLE line. Not null.

**Result:** An `int` from 0 to 9: the sum of all digits plus 1 for each minus sign, modulo 10. Letters, spaces, periods and plus signs count 0.

**It fails when:** It does not fail for text input.

### parseTle

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

**Call:** `public static Tle parseTle(String line1, String line2)`

**Inputs:**

- `line1`: line 1 of the element set: 69 ASCII characters with a correct check digit.
- `line2`: line 2: 69 ASCII characters with a correct check digit and the same satellite number as line 1.

**Result:** An `Orbit.Tle` record with `satnum`, `classification`, `designator`, `epochYear` (4 digits), `epochDay`, `ndot`, `nddot`, `bstar` (1/earth radii), `ephemerisType`, `elementNumber`, `inclination`, `raan`, `eccentricity`, `argPerigee`, `meanAnomaly` (degrees), `meanMotion` (rev/day) and `revNumber`.

**It fails when:** A line has the wrong length, line number or check digit, or a field is not a number or is outside its limits. It throws `OrbitException`; `field()` names the first bad field, for example `line1.checksum`.

### j2Rates

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `rEq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### hohmann

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `r2`: ending circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### bielliptic

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `rb`: intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`.
- `r2`: ending circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### planeChange

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

**Inputs:**

- `v`: speed before and after the turn in `L/t`; finite and at least zero.
- `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`.

**Result:** Nonnegative delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### combinedPlaneChange

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

**Inputs:**

- `v1`: speed before the burn in `L/t`; finite and at least zero.
- `v2`: speed after the burn in `L/t`; finite and at least zero.
- `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`.

**Result:** Nonnegative delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### universalAnomaly

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

**Inputs:**

- `r0`: starting radius in `L`; finite and greater than zero.
- `rv0`: starting position dot velocity in `L^2/t`; any finite value.
- `alpha`: reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Universal anomaly `chi` in `sqrt(L)`.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

### sunSynchronousInclination

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `raanDot`: desired node longitude rate in `rad/t`; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `rEq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Inclination in `[0, pi]` rad.

**It fails when:** An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite.

### lambert

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish.

### nodalPeriod

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `rEq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Node-to-node period in `t`.

**It fails when:** An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite.

### apsidalPeriod

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `rEq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Periapsis rotation period in `t`, using the magnitude of its rate.

**It fails when:** An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite.

### sunSynchronousSemiMajorAxis

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

**Inputs:**

- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `raanDot`: desired node longitude rate in `rad/t`; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `rEq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Semi-major axis in `L`.

**It fails when:** An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite.

### timeOfFlight

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu1`: starting true anomaly in rad; any finite value.
- `nu2`: ending true anomaly in rad; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Time in `t`; in `[0, period)` for an ellipse, and signed for an open path.

**It fails when:** An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite.

### trueAtTime

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu0`: starting true anomaly in rad; any finite value.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** True anomaly in `(-pi, pi]` rad.

**It fails when:** An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails.

### departureDeltaV

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

**Inputs:**

- `r`: starting circular radius in `L`; finite and greater than zero.
- `vInf`: speed remaining far from the central body in `L/t`; finite and at least zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Departure delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### rendezvousPhaseAngle

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `r2`: target circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Target lead angle in rad, without wrapping; a negative value means the target is behind.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### phasing

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

**Inputs:**

- `r`: circular radius in `L`; finite and greater than zero.
- `phase`: target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period.
- `revs`: temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`.

**It fails when:** An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite.

### flightPathAngle

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

**Inputs:**

- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.

**Result:** Flight-path angle in rad; positive for motion away from the centre.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

### radiusAtTrue

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.

**Result:** Radius in `L`, measured from the centre rather than the surface.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

### speedAtTrue

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Speed in `L/t`.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

### trueAtRadius

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `r`: required radius in `L`; finite and greater than zero.

**Result:** Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing.

**It fails when:** An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite.

### meanLongitudeFromTrue

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `trueLongitude`: true longitude in rad; any finite value.

**Result:** Mean longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, or the shape is not elliptic.

### eccentricLongitudeFromMean

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `meanLongitude`: mean longitude in rad; any finite value.

**Result:** Eccentric longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

### trueLongitudeFromMean

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `meanLongitude`: mean longitude in rad; any finite value.

**Result:** True longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

### propagateJ2Secular

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

**Inputs:**

- `elements`: elliptic classical input, with the fields and limits above.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value.
- `rEq`: central body equatorial radius in `L`; finite and greater than zero.

**Result:** Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

### add

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame and unit; no range checks.

**Result:** Three-part sum in the input unit.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### sub

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame and unit; no range checks.

**Result:** Three-part difference in the input unit.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### scale

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

**Inputs:**

- `s`: multiplier; any float value, with the unit needed for the calculation.
- `a`: three-part vector; any float parts in a common unit.

**Result:** A vector whose unit is the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### dot

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame; no range checks.

**Result:** One number with the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### cross

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame; no range checks.

**Result:** A perpendicular vector with the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### norm

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

**Inputs:**

- `a`: three-part vector with a common unit; no range checks.

**Result:** Nonnegative vector length in the input unit for finite inputs.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### classicalToDelaunay

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

**Inputs:**

- `elements`: elliptic classical input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### delaunayToClassical

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

**Inputs:**

- `d.big_l`: first action in `L^2/t`; finite and positive.
- `d.big_g`: angular momentum action in `L^2/t`; finite in `(0, d.big_l]`.
- `d.big_h`: action along `z` in `L^2/t`; finite in `[-d.big_g, d.big_g]`.
- `d.l`, `d.g`, `d.h`: mean anomaly, periapsis argument, and node longitude in rad; any finite values.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained.

**It fails when:** An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails.

### lambertMulti

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.
- `revs`: number of full revolutions; integer in `[0, 4294967295]`, dimensionless.
- `rightBranch`: Boolean; `true` selects the higher universal-variable solution, `false` the lower; ignored when `revs = 0`.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable.

### lambertIzzo

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite.

### lambertIzzoMulti

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.
- `revs`: number of full revolutions; integer in `[0, 65535]`, dimensionless.
- `rightBranch`: Boolean; `true` selects the root with larger `x`, `false` the other; ignored when `revs = 0`. Larger `x` is the low universal-variable branch, so this flag is the opposite of `lambert_multi`.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite. It also fails if `revs` is above 65535 or travel time is below the minimum.

### lambertMinEnergy

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

### cwStateTransition

**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

**Inputs:**

- `n`: mean motion of the target in rad/t; finite and greater than zero.
- `t`: time in `t`; finite and not negative.

**Result:** A `double[6][6]` matrix (`float[6][6]` for single precision); state order x, y, z, vx, vy, vz.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### cwPropagate

**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

**Inputs:**

- `state`: start position `r` in `L` and velocity `v` in `L/t` in the frame of the target.
- `n`: mean motion of the target in rad/t; finite and greater than zero.
- `t`: time in `t`; finite and not negative.

**Result:** A `State` with `rx`, `ry`, `rz`, `vx`, `vy`, `vz`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### cwTwoImpulse

**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

**Inputs:**

- `state`: start position `r` in `L` and velocity `v` in `L/t` in the frame of the target.
- `n`: mean motion of the target in rad/t; finite and greater than zero.
- `tof`: flight time in `t`; finite and greater than zero. A value near a multiple of half an orbit gives a no-value error.

**Result:** A `LambertResult`: `v1x`, `v1y`, `v1z` is the first burn and `v2x`, `v2y`, `v2z` is the second burn, in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### hillDriftPerOrbit

**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

**Inputs:**

- `da`: difference of semi-major axis, chaser minus target, in `L`; finite and not zero is allowed.

**Result:** Along-track drift per orbit in L (negative when the chaser is lower).

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### hillDriftRate

**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

**Inputs:**

- `n`: mean motion of the target in rad/t; finite and greater than zero.
- `da`: difference of semi-major axis, chaser minus target, in `L`; finite.

**Result:** Along-track drift speed in L/t.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### edelbaumDeltaV

**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

**Inputs:**

- `v0`: start circular speed in `L/t`; finite and greater than zero.
- `vf`: end circular speed in `L/t`; finite and greater than zero.
- `di`: change of inclination in rad; finite.

**Result:** Total speed change in L/t.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### edelbaumStartYaw

**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

**Inputs:**

- `v0`: start circular speed in `L/t`; finite and greater than zero.
- `vf`: end circular speed in `L/t`; finite and greater than zero.
- `di`: change of inclination in rad; finite.

**Result:** Start yaw angle in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### constantAccelerationTime

**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

**Inputs:**

- `dv`: speed change in `L/t`; finite and greater than zero.
- `a`: acceleration in `L/t^2`; finite and greater than zero.

**Result:** Time in t.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### oberthExcessSpeed

**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

**Inputs:**

- `v_inf`: excess speed before the burn in `L/t`; finite and not negative.
- `dv`: speed change of the burn in `L/t`; finite.
- `rp`: distance of the closest point in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Excess speed after the burn in L/t. A burn that leaves a bound orbit gives a no-value error.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### groundTrackShift

**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

**Inputs:**

- `period`: orbit period in `t`; finite and greater than zero.
- `omega`: rotation rate of the central body in rad/t; finite.

**Result:** Shift of the track per orbit in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### repeatGroundTrackSemiMajorAxis

**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

**Inputs:**

- `revs`: number of revolutions; greater than zero.
- `days`: number of days; greater than zero.
- `omega`: rotation rate of the central body in rad/t; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Semi-major axis in L.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### lambertParabolicTime

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** Parabolic transfer time in `t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

### cr3bpMassRatio

**In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

**Inputs:**

- `m1`: mass of the larger body in any one unit; finite and greater than zero.
- `m2`: mass of the smaller body in the same unit; finite, greater than zero and at most `m1`.

**Result:** The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`.

**It fails when:** `m1` or `m2` breaks the limits above.

### cr3bpAngularRate

**In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

**Inputs:**

- `muTotal`: summed gravity strength in `m^3/s^2`; finite and greater than zero.
- `a`: distance between the bodies in m; finite and greater than zero.

**Result:** The angular rate in rad/s.

**It fails when:** An input breaks the limits above, or the result is not finite.

### cr3bpTimeToSi

**In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

**Inputs:**

- `t`: time in three-body units; finite.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The time in s.

**It fails when:** An input breaks the limits above, or the result is not finite.

### cr3bpTimeFromSi

**In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

**Inputs:**

- `t`: time in s; finite.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The time in three-body units.

**It fails when:** An input breaks the limits above, or the result is not finite.

### cr3bpToSi

**In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

**Inputs:**

- `state`: position and velocity in three-body units; finite numbers.
- `a`: distance between the bodies in m; finite and greater than zero.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The state in m and m/s.

**It fails when:** An input breaks the limits above, or a value is not finite.

### cr3bpFromSi

**In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

**Inputs:**

- `state`: position in m and velocity in m/s; finite numbers.
- `a`: distance between the bodies in m; finite and greater than zero.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The state in three-body units.

**It fails when:** An input breaks the limits above, or a value is not finite.

### cr3bpAcceleration

**In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

**Inputs:**

- `r`: position in distance units; three finite numbers, not at a body.
- `v`: velocity in the rotating frame; three finite numbers.
- `m`: mass ratio; finite, greater than zero and at most 1/2.

**Result:** The acceleration `[ax, ay, az]` in the same units.

**It fails when:** An input breaks the limits above, or a value is not finite.

### jacobiConstant

**In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

**Inputs:**

- `r`: position in distance units; three finite numbers, not at a body.
- `v`: velocity in the rotating frame; three finite numbers.
- `m`: mass ratio; finite, greater than zero and at most 1/2.

**Result:** The Jacobi constant, a number without unit.

**It fails when:** An input breaks the limits above, or a value is not finite.

### lagrangePoints

**In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

**Inputs:**

- `m`: mass ratio; finite, greater than zero and at most 1/2.

**Result:** The five points `l1` to `l5`, each as `[x, y, z]` in distance units.

**It fails when:** `m` breaks the limits above, or the search does not converge in 200 steps.

### stateTransitionMatrix

**In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

**Inputs:**

- `state`: position in `L` and velocity in `L/t`; finite, position not zero.
- `dt`: time step in `t`; finite, may be negative.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A 6 by 6 matrix of numbers, row by row.

**It fails when:** An input breaks the limits above, or the propagation or an entry is not finite.

### propagateCovariance

**In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

**Inputs:**

- `state`: position in `L` and velocity in `L/t`; finite, position not zero.
- `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.
- `dt`: time step in `t`; finite, may be negative.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit.

**It fails when:** An input breaks the limits above, or an entry is not finite.

### propagateCovarianceWithNoise

**In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

**Inputs:**

- `state`: position in `L` and velocity in `L/t`; finite, position not zero.
- `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.
- `noise`: 6 by 6 process noise to add; finite, symmetric, no negative diagonal.
- `dt`: time step in `t`; finite, may be negative.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit.

**It fails when:** An input breaks the limits above, or an entry is not finite.

Not in this language: `to_f64`, `abs`, `min`, `max`, `copysign`, `round`, `sqrt`, `cbrt`, `hypot`, `exp`, `exp_m1`, `ln`, `ln_1p`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh`, `atanh`, `is_nan`, `is_finite`

## Inputs with uncertainty

Plain calls do not change. Every plain method above keeps its arguments, its result and its errors,
and it runs no uncertainty calculation. This section adds a second form for inputs that you know only
within a standard deviation.

A `Measured` input holds a value and its standard deviation, in the same unit as the value.
`Measured.exact(x)` is an input with standard deviation zero. A measured call takes its inputs in the
same order as the plain call and returns an `UncertainResult` (or an array of them, one for each output):

```java
double plain = Orbit.trueFromEccentric(1.0, 0.5);
UncertainResult measured = Orbit.trueFromEccentric(new Measured(1.0, 0.01), Measured.exact(0.5));
System.out.println(measured.value() + " +/- " + measured.stdDev() + " (plain " + plain + ")");
```

With `Measured.exact(1.0)` for each input, `value()` equals the plain result bit for bit and `stdDev()` is zero.

- `value()` is the nominal result and `stdDev()` is its standard deviation, in units of the result.
  `gradient()` gives the slope of the result for each input, in plain argument order.
- `warnings()` holds a `near_limit` text when an input lies near a corner or a limit of the function.
  The result is still given, and the warning is also sent to the logger of the package.
- An output that has no usable value, for example next to a jump, is unavailable:
  `isAvailable()` is false and `value()` throws `OrbitException` of kind `UNAVAILABLE_OUTPUT`.
- A negative, infinite or not-a-number standard deviation throws `OrbitException` of kind `INVALID_STD_DEV`
  that names `std_dev`. A nominal value that the plain call rejects gives the same error as the plain call.

The guide [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side, warnings, unavailable outputs and correlated inputs. Without uncertainty nothing changes: the plain calls above stay as they are.

These caller-buffer batch calls are exposed by Rust, C and Python. Java callers
use the scalar methods for each table row:

- `rm_orbit_eccentric_from_mean_batch`: use `Orbit.eccentricFromMean` for each row.
- `rm_orbit_true_from_mean_batch`: use `Orbit.trueFromMean` for each row.
- `rm_orbit_stumpff_c2_batch`: use `Orbit.stumpffC2` for each row.
- `rm_orbit_cr3bp_angular_rate_batch`: use `Orbit.cr3bpAngularRate` for each row.

## Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

<<<<<<< HEAD
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_batch, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, eccentric_from_mean_batch, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, stumpff_c2_batch, true_from_mean_batch
=======
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u
>>>>>>> origin/dev-001

## Release notes

Java has no release yet. The first release will hold each function above, with a 64-bit and a 32-bit form.

More: [the Java files in the repository](https://github.com/ricemath/ricemath-orbit/tree/main/java).

Number-form exclusions:

- `rm_orbit_true_from_eccentric_ratio`: the forms of this language come with its own task.
- `rm_orbit_true_from_eccentric_i64`: the forms of this language come with its own task.
- `rm_orbit_eccentric_from_true_ratio`: the forms of this language come with its own task.
- `rm_orbit_eccentric_from_true_i64`: the forms of this language come with its own task.
- `rm_orbit_mean_from_eccentric_ratio`: the forms of this language come with its own task.
- `rm_orbit_mean_from_eccentric_i64`: the forms of this language come with its own task.
- `rm_orbit_true_from_hyperbolic_ratio`: the forms of this language come with its own task.
- `rm_orbit_true_from_hyperbolic_i64`: the forms of this language come with its own task.
- `rm_orbit_hyperbolic_from_true_ratio`: the forms of this language come with its own task.
- `rm_orbit_hyperbolic_from_true_i64`: the forms of this language come with its own task.
- `rm_orbit_mean_from_hyperbolic_ratio`: the forms of this language come with its own task.
- `rm_orbit_mean_from_hyperbolic_i64`: the forms of this language come with its own task.
- `rm_orbit_flight_path_angle_ratio`: the forms of this language come with its own task.
- `rm_orbit_flight_path_angle_i64`: the forms of this language come with its own task.
- `rm_orbit_radius_at_true_ratio`: the forms of this language come with its own task.
- `rm_orbit_radius_at_true_i64`: the forms of this language come with its own task.
- `rm_orbit_speed_at_true_ratio`: the forms of this language come with its own task.
- `rm_orbit_speed_at_true_i64`: the forms of this language come with its own task.
- `rm_orbit_true_at_radius_ratio`: the forms of this language come with its own task.
- `rm_orbit_true_at_radius_i64`: the forms of this language come with its own task.
- `rm_orbit_mean_longitude_from_true_ratio`: the forms of this language come with its own task.
- `rm_orbit_mean_longitude_from_true_i64`: the forms of this language come with its own task.
- `rm_orbit_eccentric_longitude_from_mean_ratio`: the forms of this language come with its own task.
- `rm_orbit_eccentric_longitude_from_mean_i64`: the forms of this language come with its own task.
- `rm_orbit_true_longitude_from_mean_ratio`: the forms of this language come with its own task.
- `rm_orbit_true_longitude_from_mean_i64`: the forms of this language come with its own task.
- `rm_orbit_j2_rates_ratio`: the forms of this language come with its own task.
- `rm_orbit_j2_rates_i64`: the forms of this language come with its own task.
- `rm_orbit_sun_synchronous_inclination_ratio`: the forms of this language come with its own task.
- `rm_orbit_sun_synchronous_inclination_i64`: the forms of this language come with its own task.
- `rm_orbit_nodal_period_ratio`: the forms of this language come with its own task.
- `rm_orbit_nodal_period_i64`: the forms of this language come with its own task.
- `rm_orbit_apsidal_period_ratio`: the forms of this language come with its own task.
- `rm_orbit_apsidal_period_i64`: the forms of this language come with its own task.
- `rm_orbit_sun_synchronous_semi_major_axis_ratio`: the forms of this language come with its own task.
- `rm_orbit_sun_synchronous_semi_major_axis_i64`: the forms of this language come with its own task.
- `rm_orbit_eccentric_from_mean_ratio`: the forms of this language come with its own task.
- `rm_orbit_eccentric_from_mean_i64`: the forms of this language come with its own task.
- `rm_orbit_hyperbolic_from_mean_ratio`: the forms of this language come with its own task.
- `rm_orbit_hyperbolic_from_mean_i64`: the forms of this language come with its own task.
- `rm_orbit_true_from_parabolic_mean_ratio`: the forms of this language come with its own task.
- `rm_orbit_true_from_parabolic_mean_i64`: the forms of this language come with its own task.
- `rm_orbit_parabolic_mean_from_true_ratio`: the forms of this language come with its own task.
- `rm_orbit_parabolic_mean_from_true_i64`: the forms of this language come with its own task.
- `rm_orbit_true_from_mean_ratio`: the forms of this language come with its own task.
- `rm_orbit_true_from_mean_i64`: the forms of this language come with its own task.
- `rm_orbit_time_of_flight_ratio`: the forms of this language come with its own task.
- `rm_orbit_time_of_flight_i64`: the forms of this language come with its own task.
- `rm_orbit_true_at_time_ratio`: the forms of this language come with its own task.
- `rm_orbit_true_at_time_i64`: the forms of this language come with its own task.
- `rm_orbit_edelbaum_delta_v_ratio`: the forms of this language come with its own task.
- `rm_orbit_edelbaum_delta_v_i64`: the forms of this language come with its own task.
- `rm_orbit_edelbaum_start_yaw_ratio`: the forms of this language come with its own task.
- `rm_orbit_edelbaum_start_yaw_i64`: the forms of this language come with its own task.
- `rm_orbit_constant_acceleration_time_ratio`: the forms of this language come with its own task.
- `rm_orbit_constant_acceleration_time_i64`: the forms of this language come with its own task.
- `rm_orbit_oberth_excess_speed_ratio`: the forms of this language come with its own task.
- `rm_orbit_oberth_excess_speed_i64`: the forms of this language come with its own task.
- `rm_orbit_ground_track_shift_ratio`: the forms of this language come with its own task.
- `rm_orbit_ground_track_shift_i64`: the forms of this language come with its own task.
- `rm_orbit_repeat_ground_track_semi_major_axis_ratio`: the forms of this language come with its own task.
- `rm_orbit_repeat_ground_track_semi_major_axis_i64`: the forms of this language come with its own task.
- `rm_orbit_hohmann_ratio`: the forms of this language come with its own task.
- `rm_orbit_hohmann_i64`: the forms of this language come with its own task.
- `rm_orbit_bielliptic_ratio`: the forms of this language come with its own task.
- `rm_orbit_bielliptic_i64`: the forms of this language come with its own task.
- `rm_orbit_plane_change_ratio`: the forms of this language come with its own task.
- `rm_orbit_plane_change_i64`: the forms of this language come with its own task.
- `rm_orbit_combined_plane_change_ratio`: the forms of this language come with its own task.
- `rm_orbit_combined_plane_change_i64`: the forms of this language come with its own task.
- `rm_orbit_departure_delta_v_ratio`: the forms of this language come with its own task.
- `rm_orbit_departure_delta_v_i64`: the forms of this language come with its own task.
- `rm_orbit_phasing_ratio`: the forms of this language come with its own task.
- `rm_orbit_phasing_i64`: the forms of this language come with its own task.
- `rm_orbit_rendezvous_phase_angle_ratio`: the forms of this language come with its own task.
- `rm_orbit_rendezvous_phase_angle_i64`: the forms of this language come with its own task.
- `rm_orbit_universal_anomaly_ratio`: the forms of this language come with its own task.
- `rm_orbit_universal_anomaly_i64`: the forms of this language come with its own task.
- `rm_orbit_cw_state_transition_ratio`: the forms of this language come with its own task.
- `rm_orbit_cw_state_transition_i64`: the forms of this language come with its own task.
- `rm_orbit_hill_drift_per_orbit_ratio`: the forms of this language come with its own task.
- `rm_orbit_hill_drift_per_orbit_i64`: the forms of this language come with its own task.
- `rm_orbit_hill_drift_rate_ratio`: the forms of this language come with its own task.
- `rm_orbit_hill_drift_rate_i64`: the forms of this language come with its own task.
- `rm_orbit_stumpff_c2_ratio`: the forms of this language come with its own task.
- `rm_orbit_stumpff_c2_i64`: the forms of this language come with its own task.
- `rm_orbit_stumpff_c3_ratio`: the forms of this language come with its own task.
- `rm_orbit_stumpff_c3_i64`: the forms of this language come with its own task.
- `rm_orbit_cr3bp_mass_ratio_ratio`: the forms of this language come with its own task.
- `rm_orbit_cr3bp_mass_ratio_i64`: the forms of this language come with its own task.
- `rm_orbit_lagrange_points_ratio`: the forms of this language come with its own task.
- `rm_orbit_lagrange_points_i64`: the forms of this language come with its own task.
- `rm_orbit_cr3bp_angular_rate_ratio`: the forms of this language come with its own task.
- `rm_orbit_cr3bp_angular_rate_i64`: the forms of this language come with its own task.
- `rm_orbit_cr3bp_time_to_si_ratio`: the forms of this language come with its own task.
- `rm_orbit_cr3bp_time_to_si_i64`: the forms of this language come with its own task.
- `rm_orbit_cr3bp_time_from_si_ratio`: the forms of this language come with its own task.
- `rm_orbit_cr3bp_time_from_si_i64`: the forms of this language come with its own task.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
