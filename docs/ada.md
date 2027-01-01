# Ada API

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orbit/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library calculates satellite paths around one central body.
Use it to find a position at a later time, convert orbit coordinates, or plan burns.
It also estimates the slow effect of a planet's bulge with J2.
The native Ada 2022 code does not need the Rust or C library at runtime.

## Install

The library is not in the Alire index yet. Use a copy of this repository. You need GNAT with Ada 2022 support, GPRbuild and Alire.

```sh
git clone https://github.com/ricemath/ricemath-orbit
```

To add the library to an Alire application, run this in the folder of your application. Give the path of your copy:

```sh
alr with ricemath_orbit --use=<path of the copy>/ada
alr build
```

The crate name `ricemath_orbit` is the name in `ada/alire.toml`. The option `--use` points to the folder `ada` of your copy. Without `--use`, `alr with ricemath_orbit` fails.

To build with GPRbuild only, use the project file of the copy:

```sh
cd ricemath-orbit
gprbuild -p -j2 -P ada/ricemath_orbit.gpr
```

Add `with "ada/ricemath_orbit.gpr";` to your project file when it is at the root of the copy.
For the checked example, install AUnit and run from the clone root:

```sh
gprbuild -p -j2 -P ada/tests/ricemath_orbit_tests.gpr
ada/tests/obj/tests/orbit_example
ada/tests/obj/tests/test_runner
```

## Types, units and errors

Instantiate each generic with `Float` or `Long_Float`.
Use the same `Ty` instance for all packages that share records.
All scalar inputs below use that instance's `Real` type unless another type is shown.
Choose one length unit `L` and one time unit `t`. No unit conversion occurs.
`Mu` is in `L^3/t^2`; position is in `L`; velocity is in `L/t`; angles are in radians.
Eccentricity, J2 and equinoctial `F`, `G`, `H`, `K` have no unit.
`Ty.Vector` has indices 1 to 3. `Ty.State` holds `R` and `V` vectors.
`Ty.Classical` holds `P, E, I, Raan, Argp, Nu`.
`Ty.Equinoctial` holds `P, F, G, H, K, L`.
`C.Delaunay` holds actions `Big_L, Big_G, Big_H` in `L^2/t` and angles `L, G, H` in radians.
States must have finite fields and a nonzero position.
Classical inputs require `P > 0`, `E >= 0`, and `I` in `[0, pi]`.
Equinoctial inputs require finite fields and `P > 0`.
State conversions set `Raan = 0` for an equatorial orbit and `Argp = 0` for a circle.
They return `Nu` in `(-pi, pi]` and node and periapsis angles in `[0, 2 pi)`.
Equinoctial coordinates do not cover inclination pi.

Orbit calls return a record with `Ok`. Check it before reading the result.
On failure, read `Err`; `Display (Err)` gives the error text.
`Invalid_Input` names the first bad input. `No_Value` means that no finite answer exists.
`No_Convergence` means that a search reached its step limit.
On success, scalar and coordinate calls use `Value`; burns use `Transfer`;
J2 rates use `Rates`; minimum-energy Lambert uses `Axis` and `Time`.
`Ty.Direction` is `Prograde` or `Retrograde`. Revolution counts are `Interfaces.Unsigned_32`.

## Checked example

This program calculates a transfer in km and seconds, moves a unit circular orbit,
converts an anomaly, and reports an invalid eccentricity.

<!-- example-source -->
```ada
with Ada.Numerics;
with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Orbit;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Kepler;
with Ricemath_Orbit.Maneuver;
with Ricemath_Orbit.Propagate;

procedure Orbit_Example is
   package Ty is new Ricemath_Orbit.Types (Long_Float);
   package A is new Ricemath_Orbit.Anomaly (Long_Float);
   package K is new Ricemath_Orbit.Kepler (Long_Float);
   package M is new Ricemath_Orbit.Maneuver (Long_Float, Ty);
   package P is new Ricemath_Orbit.Propagate (Long_Float, Ty);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);
   Burn : constant M.Hohmann_Result := M.Hohmann (7000.0, 42164.0, 398600.4418);
   Initial : constant Ty.State := (R => [1.0, 0.0, 0.0], V => [0.0, 1.0, 0.0]);
   Next : constant P.State_Result := P.Propagate (Initial, Ada.Numerics.Pi / 2.0, 1.0);
   Angle : constant A.Result := A.True_From_Eccentric (1.0, 0.1);
   Bad : constant K.Result := K.Eccentric_From_Mean (1.0, 1.5);
   procedure Show (Label : String; Value : Long_Float) is
   begin
      Put (Label);
      Numbers.Put (Value, Fore => 1, Aft => 4, Exp => 0);
      New_Line;
   end Show;
begin
   if not Burn.Ok or else not Next.Ok or else not Angle.Ok then
      raise Program_Error with "example inputs must succeed";
   end if;
   Show ("first burn (km/s): ", Burn.Transfer.Dv1);
   Show ("second burn (km/s): ", Burn.Transfer.Dv2);
   Show ("flight time (s): ", Burn.Transfer.Tof);
   Show ("next y: ", Next.Value.R (2));
   Show ("true anomaly (rad): ", Angle.Value);
   if Bad.Ok then
      raise Program_Error with "invalid eccentricity must fail";
   end if;
   Put_Line (Ricemath_Orbit.Display (Bad.Err));
end Orbit_Example;
```

<!-- example-output -->
```text
first burn (km/s): 2.3368
second burn (km/s): 1.4339
flight time (s): 19178.1542
next y: 1.0000
true anomaly (rad): 1.0867
invalid input e: must be finite, at least 0 and less than 1
```

## Functions

Use these generic instances for the calls below:

```ada
package Ty is new Ricemath_Orbit.Types (Long_Float);
package A is new Ricemath_Orbit.Anomaly (Long_Float);
package K is new Ricemath_Orbit.Kepler (Long_Float);
package C is new Ricemath_Orbit.Classical (Long_Float, Ty, K, A);
package E is new Ricemath_Orbit.Equinoctial (Long_Float, Ty, A);
package J is new Ricemath_Orbit.J2 (Long_Float, Ty);
package M is new Ricemath_Orbit.Maneuver (Long_Float, Ty);
package B is new Ricemath_Orbit.Lambert (Long_Float, Ty);
package P is new Ricemath_Orbit.Propagate (Long_Float, Ty);
package S is new Ricemath_Orbit.Stumpff (Long_Float);
package V is new Ricemath_Orbit.Vector (Long_Float, Ty);
package Ops is new Ricemath_Orbit.Float_Ops (Long_Float);
```

Add a `with Ricemath_Orbit.<package>;` clause for each generic used.
Examples use `Cl : Ty.Classical := (7000.0, 0.1, 0.5, 1.0, 2.0, 0.3)`,
`Eq : Ty.Equinoctial := (7000.0, 0.05, 0.02, 0.1, 0.2, 0.7)`,
`St : Ty.State := (R => [7000.0, 0.0, 0.0], V => [0.0, 7.5, 0.0])`,
and `Dl : C.Delaunay := (52822.0, 52557.0, 46123.0, 0.2, 2.0, 1.0)`.
`U` and `W` are `Ty.Vector` values `[1.0, 0.0, 0.0]` and `[0.0, 1.0, 0.0]`.
Result type names are qualified by the package in the call.

Use `Ops.Abs_Of`, `Ops.F_Max` and `Ops.F_Min` for absolute value, maximum and minimum.
Use an Ada type conversion to change precision. The Rust names below have no Ada declaration.
Not in this language: abs, max, min, to_f64

### True_From_Eccentric

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.
**Call:** `A.True_From_Eccentric(Eccentric_Anomaly, E : Real) return Result`. **Inputs:** `eccentric_anomaly`: eccentric anomaly in rad; any finite value; `e`: dimensionless eccentricity; finite in `[0, 1)`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. True anomaly in rad, with full turns retained. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant A.Result := A.True_From_Eccentric (1.0, 0.1);`

### Eccentric_From_True

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.
**Call:** `A.Eccentric_From_True(True_Anomaly, E : Real) return Result`. **Inputs:** `true_anomaly`: true anomaly in rad; any finite value; `e`: dimensionless eccentricity; finite in `[0, 1)`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Eccentric anomaly in rad, with full turns retained. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant A.Result := A.Eccentric_From_True (1.0, 0.1);`

### Mean_From_Eccentric

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.
**Call:** `A.Mean_From_Eccentric(Eccentric_Anomaly, E : Real) return Result`. **Inputs:** `eccentric_anomaly`: eccentric anomaly in rad; any finite value; `e`: dimensionless eccentricity; finite in `[0, 1)`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Elliptic mean anomaly in rad, with full turns retained. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant A.Result := A.Mean_From_Eccentric (1.0, 0.1);`

### True_From_Hyperbolic

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.
**Call:** `A.True_From_Hyperbolic(Hyperbolic_Anomaly, E : Real) return Result`. **Inputs:** `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value; `e`: dimensionless eccentricity; finite and greater than one. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. True anomaly in rad. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant A.Result := A.True_From_Hyperbolic (0.5, 2.0);`

### Hyperbolic_From_True

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.
**Call:** `A.Hyperbolic_From_True(True_Anomaly, E : Real) return Result`. **Inputs:** `true_anomaly`: true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value; `e`: dimensionless eccentricity; finite and greater than one. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Dimensionless hyperbolic anomaly. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted. **Example:** `Answer : constant A.Result := A.Hyperbolic_From_True (0.5, 2.0);`

### Mean_From_Hyperbolic

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.
**Call:** `A.Mean_From_Hyperbolic(Hyperbolic_Anomaly, E : Real) return Result`. **Inputs:** `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value; `e`: dimensionless eccentricity; finite and greater than one. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Dimensionless hyperbolic mean anomaly. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant A.Result := A.Mean_From_Hyperbolic (0.5, 2.0);`

### Odd_Tail

**In plain words:** The finite odd series for X minus sine X, or hyperbolic sine X minus X.
**Call:** `A.Odd_Tail(X, Sign : Real) return Real`. **Inputs:** X and Sign: Real; Sign is -1 or 1. Small X is intended. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. Real. **Errors:** None. **Example:** `Answer : constant Long_Float := A.Odd_Tail (0.1, -1.0);`

### Classical_To_State

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.
**Call:** `C.Classical_To_State(Elements : Ty.Classical; Mu : Real) return State_Result`. **Inputs:** `elements`: classical input, with the fields and limits above; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `State_Result`. A state with position in `L` and velocity in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite. **Example:** `Answer : constant C.State_Result := C.Classical_To_State (Cl, 398600.0);`

### State_To_Classical

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.
**Call:** `C.State_To_Classical(State : Ty.State; Mu : Real) return Classical_Result`. **Inputs:** `state`: state input, with the fields and limits above; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Classical_Result`. Classical elements with the units and principal angle ranges above. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite. **Example:** `Answer : constant C.Classical_Result := C.State_To_Classical (St, 398600.0);`

### Classical_To_Delaunay

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.
**Call:** `C.Classical_To_Delaunay(Elements : Ty.Classical; Mu : Real) return Delaunay_Result`. **Inputs:** `elements`: elliptic classical input, with the fields and limits above; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Delaunay_Result`. Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant C.Delaunay_Result := C.Classical_To_Delaunay (Cl, 398600.0);`

### Delaunay_To_Classical

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.
**Call:** `C.Delaunay_To_Classical(D : Delaunay; Mu : Real) return Classical_Result`. **Inputs:** `d.big_l`: first action in `L^2/t`; finite and positive; `d.big_g`: angular momentum action in `L^2/t`; finite in `(0, d.big_l]`; `d.big_h`: action along `z` in `L^2/t`; finite in `[-d.big_g, d.big_g]`; `d.l`, `d.g`, `d.h`: mean anomaly, periapsis argument, and node longitude in rad; any finite values; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Classical_Result`. Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails. No_Convergence can report a search step limit. **Example:** `Answer : constant C.Classical_Result := C.Delaunay_To_Classical (Dl, 398600.0);`

### Flight_Path_Angle

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.
**Call:** `C.Flight_Path_Angle(E, Nu : Real) return Result`. **Inputs:** `e`: dimensionless eccentricity; finite and at least zero; `nu`: true anomaly in rad; any finite value. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Flight-path angle in rad; positive for motion away from the centre. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. **Example:** `Answer : constant C.Result := C.Flight_Path_Angle (0.1, 0.5);`

### Radius_At_True

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.
**Call:** `C.Radius_At_True(P, E, Nu : Real) return Result`. **Inputs:** `p`: semi-latus rectum in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite and at least zero; `nu`: true anomaly in rad; any finite value. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Radius in `L`, measured from the centre rather than the surface. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. **Example:** `Answer : constant C.Result := C.Radius_At_True (7000.0, 0.1, 0.5);`

### Speed_At_True

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.
**Call:** `C.Speed_At_True(P, E, Nu, Mu : Real) return Result`. **Inputs:** `p`: semi-latus rectum in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite and at least zero; `nu`: true anomaly in rad; any finite value; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Speed in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. **Example:** `Answer : constant C.Result := C.Speed_At_True (7000.0, 0.1, 0.5, 398600.0);`

### True_At_Radius

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.
**Call:** `C.True_At_Radius(P, E, R : Real) return Result`. **Inputs:** `p`: semi-latus rectum in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite and at least zero; `r`: required radius in `L`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite. **Example:** `Answer : constant C.Result := C.True_At_Radius (7000.0, 0.1, 7000.0);`

### Equinoctial_To_State

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.
**Call:** `E.Equinoctial_To_State(Elements : Ty.Equinoctial; Mu : Real) return State_Result`. **Inputs:** `elements`: equinoctial input, with the fields and limits above; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `State_Result`. A state with position in `L` and velocity in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite. **Example:** `Answer : constant E.State_Result := E.Equinoctial_To_State (Eq, 398600.0);`

### State_To_Equinoctial

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.
**Call:** `E.State_To_Equinoctial(State : Ty.State; Mu : Real) return Equinoctial_Result`. **Inputs:** `state`: state input, with the fields and limits above; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Equinoctial_Result`. Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite. **Example:** `Answer : constant E.Equinoctial_Result := E.State_To_Equinoctial (St, 398600.0);`

### Classical_To_Equinoctial

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.
**Call:** `E.Classical_To_Equinoctial(Elements : Ty.Classical) return Equinoctial_Result`. **Inputs:** `elements`: classical input, with the fields and limits above. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Equinoctial_Result`. Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant E.Equinoctial_Result := E.Classical_To_Equinoctial (Cl);`

### Equinoctial_To_Classical

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.
**Call:** `E.Equinoctial_To_Classical(Elements : Ty.Equinoctial) return Classical_Result`. **Inputs:** `elements`: equinoctial input, with the fields and limits above. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Classical_Result`. Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant E.Classical_Result := E.Equinoctial_To_Classical (Eq);`

### Mean_Longitude_From_True

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.
**Call:** `E.Mean_Longitude_From_True(F, G, True_Longitude : Real) return Result`. **Inputs:** `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`; `true_longitude`: true longitude in rad; any finite value. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Mean longitude in `[0, 2 pi)` rad. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. A shape coordinate or longitude is not finite, or the shape is not elliptic. **Example:** `Answer : constant E.Result := E.Mean_Longitude_From_True (0.05, 0.02, 0.7);`

### Eccentric_Longitude_From_Mean

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.
**Call:** `E.Eccentric_Longitude_From_Mean(F, G, Mean_Longitude : Real) return Result`. **Inputs:** `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`; `mean_longitude`: mean longitude in rad; any finite value. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Eccentric longitude in `[0, 2 pi)` rad. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. No_Convergence can report a search step limit. **Example:** `Answer : constant E.Result := E.Eccentric_Longitude_From_Mean (0.05, 0.02, 0.7);`

### True_Longitude_From_Mean

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.
**Call:** `E.True_Longitude_From_Mean(F, G, Mean_Longitude : Real) return Result`. **Inputs:** `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`; `mean_longitude`: mean longitude in rad; any finite value. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. True longitude in `[0, 2 pi)` rad. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. No_Convergence can report a search step limit. **Example:** `Answer : constant E.Result := E.True_Longitude_From_Mean (0.05, 0.02, 0.7);`

### Epsilon

**In plain words:** Returns the spacing above one.
**Call:** `Ops.Epsilon return Real`. **Inputs:** No parameters. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. Real. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Epsilon;`

### NaN

**In plain words:** Returns a value that is not a number.
**Call:** `Ops.NaN return Real`. **Inputs:** No parameters. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. Real. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.NaN;`

### Infinity

**In plain words:** Returns positive infinity.
**Call:** `Ops.Infinity return Real`. **Inputs:** No parameters. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. Real. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Infinity;`

### Is_Finite

**In plain words:** Checks whether a number has an ordinary finite value. Use it to reject infinity and NaN.
**Call:** `Ops.Is_Finite(X : Real) return Boolean`. **Inputs:** `self`: any float value; any physical unit is accepted, and no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Boolean`. A Boolean, true for finite numbers; no physical unit. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Boolean := Ops.Is_Finite (0.5);`

### Is_NaN

**In plain words:** Checks whether a number marks an invalid numerical result. Use it to detect NaN.
**Call:** `Ops.Is_NaN(X : Real) return Boolean`. **Inputs:** `self`: any float value; any physical unit is accepted, and no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Boolean`. A Boolean, true only for NaN; no physical unit. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Boolean := Ops.Is_NaN (0.5);`

### F_Min

**In plain words:** Returns the smaller value; uses B if A is NaN.
**Call:** `Ops.F_Min(A, B : Real) return Real`. **Inputs:** A, B : Real. Floating-point values are accepted. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. Real. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.F_Min (1.0, 2.0);`

### F_Max

**In plain words:** Returns the larger value; uses B if A is NaN.
**Call:** `Ops.F_Max(A, B : Real) return Real`. **Inputs:** A, B : Real. Floating-point values are accepted. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. Real. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.F_Max (1.0, 2.0);`

### Abs_Of

**In plain words:** Returns the absolute value.
**Call:** `Ops.Abs_Of(X : Real) return Real`. **Inputs:** X : Real. Floating-point values are accepted. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. Real. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Abs_Of (-1.0);`

### Copysign

**In plain words:** Gives one number the sign of another. Use it to retain a direction after a size calculation.
**Call:** `Ops.Copysign(X, S : Real) return Real`. **Inputs:** `self`: any float value; any physical unit is accepted, and no input check is made; `sign`: any float value; only its sign is used, so its unit does not matter. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The magnitude of `self` with the sign of `sign`, in the unit of `self`. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Copysign (1.0, -1.0);`

### Round

**In plain words:** Finds the nearest whole number. Use it to count full turns in an angle calculation.
**Call:** `Ops.Round(X : Real) return Real`. **Inputs:** `self`: any float value; any physical unit is accepted, and no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The nearest integer-valued float; halfway values round away from zero. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Round (0.5);`

### Sqrt

**In plain words:** Finds the nonnegative number whose square gives the input. Use it to recover a length from a squared length.
**Call:** `Ops.Sqrt(X : Real) return Real`. **Inputs:** `self`: nonnegative for a real result; any physical unit is accepted, and no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The square root; its unit is the square root of the input unit. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Sqrt (0.5);`

### Cbrt

**In plain words:** Finds the number whose cube gives the input. Use it to recover a length from a volume.
**Call:** `Ops.Cbrt(X : Real) return Real`. **Inputs:** `self`: any float value; any physical unit is accepted, and no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The real cube root; its unit is the cube root of the input unit. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Cbrt (0.5);`

### Hypot

**In plain words:** Finds the length from two perpendicular parts. Use it to combine two components without first squaring large numbers.
**Call:** `Ops.Hypot(X, Y : Real) return Real`. **Inputs:** `self`: any float value; any physical unit is accepted, and no input check is made; `other`: any float value in the same unit as `self`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The nonnegative hypotenuse in the input unit. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Hypot (3.0, 4.0);`

### Exp

**In plain words:** Calculates exponential growth from a number. Use it for a mathematical growth factor.
**Call:** `Ops.Exp(X : Real) return Real`. **Inputs:** `self`: dimensionless; any float value; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless natural exponential. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Exp (0.5);`

### Expm1

**In plain words:** Calculates exponential growth minus its starting value. Use it when the change is small.
**Call:** `Ops.Expm1(X : Real) return Real`. **Inputs:** `self`: dimensionless; any float value; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless natural exponential minus one. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Expm1 (0.5);`

### Ln

**In plain words:** Finds the number that gives the input through natural exponential growth. Use it to undo an exponential.
**Call:** `Ops.Ln(X : Real) return Real`. **Inputs:** `self`: dimensionless and positive for a finite real result; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless natural logarithm. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Ln (0.5);`

### Ln1p

**In plain words:** Finds the logarithm of one plus a change. Use it when that change is small.
**Call:** `Ops.Ln1p(X : Real) return Real`. **Inputs:** `self`: dimensionless and greater than -1 for a finite real result; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless natural logarithm of one plus the input. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Ln1p (0.5);`

### Sin

**In plain words:** Finds the sine of an angle. Use it to find a sideways part of a direction.
**Call:** `Ops.Sin(X : Real) return Real`. **Inputs:** `self`: angle in rad; finite for a real result; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless sine. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Sin (0.5);`

### Cos

**In plain words:** Finds the cosine of an angle. Use it to find the part of a direction along a reference axis.
**Call:** `Ops.Cos(X : Real) return Real`. **Inputs:** `self`: angle in rad; finite for a real result; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless cosine. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Cos (0.5);`

### Tan

**In plain words:** Finds the tangent of an angle. Use it to connect a slope to an angle.
**Call:** `Ops.Tan(X : Real) return Real`. **Inputs:** `self`: angle in rad; finite and away from odd multiples of pi/2 for a bounded real result; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless tangent. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Tan (0.5);`

### Asin

**In plain words:** Finds an angle from its sine. Use it when a known component ratio gives the direction.
**Call:** `Ops.Asin(X : Real) return Real`. **Inputs:** `self`: dimensionless in [-1, 1] for a real result; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. An angle in [-pi/2, pi/2] rad. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Asin (0.5);`

### Acos

**In plain words:** Finds an angle from its cosine. Use it to recover a direction from a known ratio.
**Call:** `Ops.Acos(X : Real) return Real`. **Inputs:** `self`: dimensionless in [-1, 1] for a real result; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. An angle in [0, pi] rad. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Acos (0.5);`

### Atan

**In plain words:** Finds an angle from a slope. Use it when you only need a direction within half a turn.
**Call:** `Ops.Atan(X : Real) return Real`. **Inputs:** `self`: dimensionless; any float value; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. An angle in [-pi/2, pi/2] rad. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Atan (0.5);`

### Atan2

**In plain words:** Finds a full direction from two components. Use it to keep the correct quadrant of an angle.
**Call:** `Ops.Atan2(Y, X : Real) return Real`. **Inputs:** `self`: the y component, in the same unit as `other`; any float value; no input check is made; `other`: x component in the same unit as `self`; any float value. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. An angle in [-pi, pi] rad, including signed-zero rules. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Atan2 (1.0, 1.0);`

### Sinh

**In plain words:** Calculates the hyperbolic sine of a helper coordinate. Use it in an open-path calculation.
**Call:** `Ops.Sinh(X : Real) return Real`. **Inputs:** `self`: dimensionless; any float value; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless hyperbolic sine. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Sinh (0.5);`

### Cosh

**In plain words:** Calculates the hyperbolic cosine of a helper coordinate. Use it in an open-path calculation.
**Call:** `Ops.Cosh(X : Real) return Real`. **Inputs:** `self`: dimensionless; any float value; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless hyperbolic cosine. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Cosh (0.5);`

### Tanh

**In plain words:** Calculates the hyperbolic tangent of a helper coordinate. Use it to connect an open-path coordinate to an angle.
**Call:** `Ops.Tanh(X : Real) return Real`. **Inputs:** `self`: dimensionless; any float value; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless hyperbolic tangent in [-1, 1]. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Tanh (0.5);`

### Asinh

**In plain words:** Finds a helper coordinate from its hyperbolic sine. Use it to undo an open-path relation.
**Call:** `Ops.Asinh(X : Real) return Real`. **Inputs:** `self`: dimensionless; any float value; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless inverse hyperbolic sine. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Asinh (0.5);`

### Atanh

**In plain words:** Finds a helper coordinate from its hyperbolic tangent. Use it to undo a bounded open-path relation.
**Call:** `Ops.Atanh(X : Real) return Real`. **Inputs:** `self`: dimensionless in (-1, 1) for a finite real result; no input check is made. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The dimensionless inverse hyperbolic tangent. **Errors:** No Error record. Domain failures return NaN; overflow can return infinity. **Example:** `Answer : constant Long_Float := Ops.Atanh (0.5);`

### J2_Rates

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.
**Call:** `J.J2_Rates(A, E, I, Mu, J2, R_Eq : Real) return Rates_Result`. **Inputs:** `a`: semi-major axis in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite in `[0, 1)`; `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign; `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Rates_Result`. `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant J.Rates_Result := J.J2_Rates (7000.0, 0.1, 0.5, 398600.0, 0.001, 6378.0);`

### Sun_Synchronous_Inclination

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.
**Call:** `J.Sun_Synchronous_Inclination(A, E, Raan_Dot, Mu, J2, R_Eq : Real) return Result`. **Inputs:** `a`: semi-major axis in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite in `[0, 1)`; `raan_dot`: desired node longitude rate in `rad/t`; any finite value; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign; `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Inclination in `[0, pi]` rad. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite. **Example:** `Answer : constant J.Result := J.Sun_Synchronous_Inclination (7000.0, 0.1, 2.0E-7, 398600.0, 0.001, 6378.0);`

### Nodal_Period

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.
**Call:** `J.Nodal_Period(A, E, I, Mu, J2, R_Eq : Real) return Result`. **Inputs:** `a`: semi-major axis in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite in `[0, 1)`; `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign; `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Node-to-node period in `t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite. **Example:** `Answer : constant J.Result := J.Nodal_Period (7000.0, 0.1, 0.5, 398600.0, 0.001, 6378.0);`

### Apsidal_Period

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.
**Call:** `J.Apsidal_Period(A, E, I, Mu, J2, R_Eq : Real) return Result`. **Inputs:** `a`: semi-major axis in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite in `[0, 1)`; `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign; `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Periapsis rotation period in `t`, using the magnitude of its rate. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite. **Example:** `Answer : constant J.Result := J.Apsidal_Period (7000.0, 0.1, 0.5, 398600.0, 0.001, 6378.0);`

### Sun_Synchronous_Semi_Major_Axis

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.
**Call:** `J.Sun_Synchronous_Semi_Major_Axis(E, I, Raan_Dot, Mu, J2, R_Eq : Real) return Result`. **Inputs:** `e`: dimensionless eccentricity; finite in `[0, 1)`; `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound; `raan_dot`: desired node longitude rate in `rad/t`; any finite value; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign; `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Semi-major axis in `L`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite. **Example:** `Answer : constant J.Result := J.Sun_Synchronous_Semi_Major_Axis (0.1, 1.7, 2.0E-7, 398600.0, 0.001, 6378.0);`

### Cr3bp_Mass_Ratio

**In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.
**Call:** `Tb.Cr3bp_Mass_Ratio(M1, M2 : Real) return Result`. **Inputs:** `m1`: mass of the larger body in any one unit; finite and greater than zero.; `m2`: mass of the smaller body in the same unit; finite, greater than zero and at most `m1`.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. `m1` or `m2` breaks the limits above. **Example:** `Answer : constant Tb.Result := Tb.Cr3bp_Mass_Ratio (5.972E24, 7.342E22);`

### Cr3bp_Acceleration

**In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.
**Call:** `Tb.Cr3bp_Acceleration(R, V : Ty.Vector; M : Real) return Vector_Result`. **Inputs:** `r`: position in distance units; three finite numbers, not at a body.; `v`: velocity in the rotating frame; three finite numbers.; `m`: mass ratio; finite, greater than zero and at most 1/2.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The acceleration `[ax, ay, az]` in the same units. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a value is not finite. **Example:** `Answer : constant Tb.Vector_Result := Tb.Cr3bp_Acceleration ([0.8, 0.1, 0.05], [0.0, 0.2, 0.0], 0.01215058560962404);`

### Jacobi_Constant

**In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.
**Call:** `Tb.Jacobi_Constant(R, V : Ty.Vector; M : Real) return Result`. **Inputs:** `r`: position in distance units; three finite numbers, not at a body.; `v`: velocity in the rotating frame; three finite numbers.; `m`: mass ratio; finite, greater than zero and at most 1/2.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The Jacobi constant, a number without unit. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a value is not finite. **Example:** `Answer : constant Tb.Result := Tb.Jacobi_Constant ([0.8, 0.1, 0.05], [0.0, 0.2, 0.0], 0.01215058560962404);`

### Lagrange_Points

**In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.
**Call:** `Tb.Lagrange_Points(M : Real) return Points_Result`. **Inputs:** `m`: mass ratio; finite, greater than zero and at most 1/2.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The five points `l1` to `l5`, each as `[x, y, z]` in distance units. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. `m` breaks the limits above, or the search does not converge in 200 steps. **Example:** `Answer : constant Tb.Points_Result := Tb.Lagrange_Points (0.01215058560962404);`

### Cr3bp_Angular_Rate

**In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.
**Call:** `Tb.Cr3bp_Angular_Rate(Mu_Total, A : Real) return Result`. **Inputs:** `mu_total`: summed gravity strength in `m^3/s^2`; finite and greater than zero.; `a`: distance between the bodies in m; finite and greater than zero.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The angular rate in rad/s. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or the result is not finite. **Example:** `Answer : constant Tb.Result := Tb.Cr3bp_Angular_Rate (4.035032E14, 3.844E8);`

### Cr3bp_To_Si

**In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.
**Call:** `Tb.Cr3bp_To_Si(State : Ty.State; A, N : Real) return State_Result`. **Inputs:** `state`: position and velocity in three-body units; finite numbers.; `a`: distance between the bodies in m; finite and greater than zero.; `n`: angular rate in rad/s; finite and greater than zero.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The state in m and m/s. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a value is not finite. **Example:** `Answer : constant Tb.State_Result := Tb.Cr3bp_To_Si (S, 3.844E8, 2.665E-6);`

### Cr3bp_From_Si

**In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.
**Call:** `Tb.Cr3bp_From_Si(State : Ty.State; A, N : Real) return State_Result`. **Inputs:** `state`: position in m and velocity in m/s; finite numbers.; `a`: distance between the bodies in m; finite and greater than zero.; `n`: angular rate in rad/s; finite and greater than zero.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The state in three-body units. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a value is not finite. **Example:** `Answer : constant Tb.State_Result := Tb.Cr3bp_From_Si (S, 3.844E8, 2.665E-6);`

### Cr3bp_Time_To_Si

**In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.
**Call:** `Tb.Cr3bp_Time_To_Si(T, N : Real) return Result`. **Inputs:** `t`: time in three-body units; finite.; `n`: angular rate in rad/s; finite and greater than zero.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The time in s. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or the result is not finite. **Example:** `Answer : constant Tb.Result := Tb.Cr3bp_Time_To_Si (6.283185307179586, 2.665E-6);`

### Cr3bp_Time_From_Si

**In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.
**Call:** `Tb.Cr3bp_Time_From_Si(T, N : Real) return Result`. **Inputs:** `t`: time in s; finite.; `n`: angular rate in rad/s; finite and greater than zero.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The time in three-body units. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or the result is not finite. **Example:** `Answer : constant Tb.Result := Tb.Cr3bp_Time_From_Si (2.358E6, 2.665E-6);`

### State_Transition_Matrix

**In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.
**Call:** `Cv.State_Transition_Matrix(State : Ty.State; Dt, Mu : Real) return Matrix_Result`. **Inputs:** `state`: position in `L` and velocity in `L/t`; finite, position not zero.; `dt`: time step in `t`; finite, may be negative.; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** A 6 by 6 matrix of numbers, row by row. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or the propagation or an entry is not finite. **Example:** `Answer : constant Cv.Matrix_Result := Cv.State_Transition_Matrix (S, 600.0, 398600.4418);`

### Propagate_Covariance

**In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.
**Call:** `Cv.Propagate_Covariance(State : Ty.State; Cov : Matrix6; Dt, Mu : Real) return Matrix_Result`. **Inputs:** `state`: position in `L` and velocity in `L/t`; finite, position not zero.; `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.; `dt`: time step in `t`; finite, may be negative.; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or an entry is not finite. **Example:** `Answer : constant Cv.Matrix_Result := Cv.Propagate_Covariance (S, P, 600.0, 398600.4418);`

### Propagate_Covariance_With_Noise

**In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.
**Call:** `Cv.Propagate_Covariance_With_Noise(State : Ty.State; Cov, Noise : Matrix6; Dt, Mu : Real) return Matrix_Result`. **Inputs:** `state`: position in `L` and velocity in `L/t`; finite, position not zero.; `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.; `noise`: 6 by 6 process noise to add; finite, symmetric, no negative diagonal.; `dt`: time step in `t`; finite, may be negative.; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or an entry is not finite. **Example:** `Answer : constant Cv.Matrix_Result := Cv.Propagate_Covariance_With_Noise (S, P, P, 600.0, 398600.4418);`

### Newton

**In plain words:** Solves an increasing function within a bracket.
**Call:** `K.Newton(Lo, Hi : Real) return Result`. **Inputs:** Lo and Hi: Real; Lo < Hi and the root is inside. Supply generic F and Df. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Result, with the root in Value. **Errors:** No_Convergence after 100 steps. **Example:** `function Solve is new K.Newton (F, Df); Answer : constant K.Result := Solve (0.0, 1.0);`

### Eccentric_From_Mean

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.
**Call:** `K.Eccentric_From_Mean(Mean_Anomaly, E : Real) return Result`. **Inputs:** `mean_anomaly`: elliptic mean anomaly in rad; any finite value; `e`: dimensionless eccentricity; finite in `[0, 1)`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Eccentric anomaly in rad, with full turns retained. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. No_Convergence can report a search step limit. **Example:** `Answer : constant K.Result := K.Eccentric_From_Mean (1.0, 0.1);`

### Hyperbolic_From_Mean

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.
**Call:** `K.Hyperbolic_From_Mean(Mean_Anomaly, E : Real) return Result`. **Inputs:** `mean_anomaly`: dimensionless hyperbolic mean anomaly; any finite value; `e`: dimensionless eccentricity; finite and greater than one. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Dimensionless hyperbolic anomaly. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. No_Convergence can report a search step limit. **Example:** `Answer : constant K.Result := K.Hyperbolic_From_Mean (0.5, 2.0);`

### True_From_Parabolic_Mean

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.
**Call:** `K.True_From_Parabolic_Mean(Mean_Anomaly : Real) return Result`. **Inputs:** `mean_anomaly`: dimensionless parabolic mean anomaly from Barker's equation; any finite value. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. True anomaly in rad. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant K.Result := K.True_From_Parabolic_Mean (0.5);`

### Parabolic_Mean_From_True

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.
**Call:** `K.Parabolic_Mean_From_True(True_Anomaly : Real) return Result`. **Inputs:** `true_anomaly`: true anomaly, with magnitude less than mathematical pi in rad; any finite value. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Dimensionless parabolic mean anomaly. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; the rounded Float pi can exceed mathematical pi. **Example:** `Answer : constant K.Result := K.Parabolic_Mean_From_True (0.5);`

### True_From_Mean

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.
**Call:** `K.True_From_Mean(Mean_Anomaly, E : Real) return Result`. **Inputs:** `mean_anomaly`: finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola; `e`: dimensionless eccentricity; finite and at least zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. True anomaly in rad; full turns are retained for an ellipse. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. No_Convergence can report a search step limit. **Example:** `Answer : constant K.Result := K.True_From_Mean (0.5, 0.1);`

### Time_Of_Flight

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.
**Call:** `K.Time_Of_Flight(P, E, Nu1, Nu2, Mu : Real) return Result`. **Inputs:** `p`: semi-latus rectum in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite and at least zero; `nu1`: starting true anomaly in rad; any finite value; `nu2`: ending true anomaly in rad; any finite value; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Time in `t`; in `[0, period)` for an ellipse, and signed for an open path. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite. **Example:** `Answer : constant K.Result := K.Time_Of_Flight (7000.0, 0.1, 0.0, 0.5, 398600.0);`

### True_At_Time

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.
**Call:** `K.True_At_Time(P, E, Nu0, Dt, Mu : Real) return Result`. **Inputs:** `p`: semi-latus rectum in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite and at least zero; `nu0`: starting true anomaly in rad; any finite value; `dt`: time step in `t`; finite, with either sign or zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. True anomaly in `(-pi, pi]` rad. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails. No_Convergence can report a search step limit. **Example:** `Answer : constant K.Result := K.True_At_Time (7000.0, 0.1, 0.0, 60.0, 398600.0);`

### Lambert

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.
**Call:** `B.Lambert(R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction) return Lambert_Result`. **Inputs:** `r1`: starting position vector in `L`; three finite parts and a nonzero vector; `r2`: ending position vector in `L`; three finite parts and a nonzero vector; `tof`: travel time in `t`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `direction`: `Ty.Prograde` or `Ty.Retrograde`; no physical unit. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Lambert_Result`. `Value.V1` and `Value.V2`, each a velocity vector in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. No_Convergence can report a search step limit. **Example:** `Answer : constant B.Lambert_Result := B.Lambert (U, W, 2.0, 1.0, Ty.Prograde);`

### Lambert_Multi

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.
**Call:** `B.Lambert_Multi(R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction; Revs : Revolution_Count; Right_Branch : Boolean) return Lambert_Result`. **Inputs:** `r1`: starting position vector in `L`; three finite parts and a nonzero vector; `r2`: ending position vector in `L`; three finite parts and a nonzero vector; `tof`: travel time in `t`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `direction`: `Ty.Prograde` or `Ty.Retrograde`; no physical unit; `revs`: number of full revolutions; integer in `[0, 4294967295]`, dimensionless; `right_branch`: Boolean; `true` selects the higher universal-variable solution, `false` the lower; ignored when `revs = 0`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Lambert_Result`. `Value.V1` and `Value.V2`, each a velocity vector in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable. No_Convergence can report a search step limit. **Example:** `Answer : constant B.Lambert_Result := B.Lambert_Multi (U, W, 10.0, 1.0, Ty.Prograde, 1, False);`

### Lambert_Min_Energy

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.
**Call:** `B.Lambert_Min_Energy(R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction) return Minimum_Result`. **Inputs:** `r1`: starting position vector in `L`; three finite parts and a nonzero vector; `r2`: ending position vector in `L`; three finite parts and a nonzero vector; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `direction`: `Ty.Prograde` or `Ty.Retrograde`; no physical unit. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Minimum_Result`. `Axis` and `Time`: semi-major axis in `L` and transfer time in `t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. **Example:** `Answer : constant B.Minimum_Result := B.Lambert_Min_Energy (U, W, 1.0, Ty.Prograde);`

### Lambert_Parabolic_Time

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.
**Call:** `B.Lambert_Parabolic_Time(R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction) return Result`. **Inputs:** `r1`: starting position vector in `L`; three finite parts and a nonzero vector; `r2`: ending position vector in `L`; three finite parts and a nonzero vector; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `direction`: `Ty.Prograde` or `Ty.Retrograde`; no physical unit. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Parabolic transfer time in `t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. **Example:** `Answer : constant B.Result := B.Lambert_Parabolic_Time (U, W, 1.0, Ty.Prograde);`

### Lambert_Izzo

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.
**Call:** `Z.Lambert_Izzo(R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction) return Lambert_Result`, where `Z` is `Ricemath_Orbit.Lambert_Izzo (Real, Ty)`. **Inputs:** as [`Lambert`](#lambert). **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Lambert_Result`. `Value.V1` and `Value.V2`, each a velocity vector in `L/t`. **Errors:** Invalid_Input for r1, r2, tof or mu, checked in that order. No_Value for collinear positions or a result that is not finite. Accuracy falls near the parabolic transfer. **Example:** `Answer : constant Z.Lambert_Result := Z.Lambert_Izzo (U, W, 2.0, 1.0, Ty.Prograde);`

### Lambert_Izzo_Multi

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.
**Call:** `Z.Lambert_Izzo_Multi(R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction; Revs : Revolution_Count; Right_Branch : Boolean) return Lambert_Result`. **Inputs:** as [`Lambert`](#lambert); `revs`: number of full revolutions, at most 65535; `right_branch`: `true` selects the larger Izzo x, which is the lower universal-variable solution (the opposite of `Lambert_Multi`); ignored when `revs = 0`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Lambert_Result`. `Value.V1` and `Value.V2`, each a velocity vector in `L/t`. **Errors:** As `Lambert_Izzo`; also Invalid_Input for `revs` above 65535 (checked first) and No_Value for a time below the minimum of `revs`. **Example:** `Answer : constant Z.Lambert_Result := Z.Lambert_Izzo_Multi (U, W, 10.0, 1.0, Ty.Prograde, 1, False);`

### Hohmann

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.
**Call:** `M.Hohmann(R1, R2, Mu : Real) return Hohmann_Result`. **Inputs:** `r1`: starting circular radius in `L`; finite and greater than zero; `r2`: ending circular radius in `L`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Hohmann_Result`. `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant M.Hohmann_Result := M.Hohmann (7000.0, 42164.0, 398600.0);`

### Bielliptic

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.
**Call:** `M.Bielliptic(R1, Rb, R2, Mu : Real) return Bi_Elliptic_Result`. **Inputs:** `r1`: starting circular radius in `L`; finite and greater than zero; `rb`: intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`; `r2`: ending circular radius in `L`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Bi_Elliptic_Result`. `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant M.Bi_Elliptic_Result := M.Bielliptic (7000.0, 80000.0, 42164.0, 398600.0);`

### Plane_Change

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.
**Call:** `M.Plane_Change(V, Angle : Real) return Result`. **Inputs:** `v`: speed before and after the turn in `L/t`; finite and at least zero; `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Nonnegative delta-v magnitude in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant M.Result := M.Plane_Change (7.5, 0.1);`

### Combined_Plane_Change

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.
**Call:** `M.Combined_Plane_Change(V1, V2, Angle : Real) return Result`. **Inputs:** `v1`: speed before the burn in `L/t`; finite and at least zero; `v2`: speed after the burn in `L/t`; finite and at least zero; `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Nonnegative delta-v magnitude in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant M.Result := M.Combined_Plane_Change (7.5, 7.0, 0.1);`

### Departure_Delta_V

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.
**Call:** `M.Departure_Delta_V(R, V_Inf, Mu : Real) return Result`. **Inputs:** `r`: starting circular radius in `L`; finite and greater than zero; `v_inf`: speed remaining far from the central body in `L/t`; finite and at least zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Departure delta-v magnitude in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant M.Result := M.Departure_Delta_V (7000.0, 2.0, 398600.0);`

### Phasing

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.
**Call:** `M.Phasing(R, Phase : Real; Revs : Interfaces.Unsigned_32; Mu : Real) return Hohmann_Result`. **Inputs:** `r`: circular radius in `L`; finite and greater than zero; `phase`: target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period; `revs`: temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Hohmann_Result`. `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite. **Example:** `Answer : constant M.Hohmann_Result := M.Phasing (7000.0, 0.1, 2, 398600.0);`

### Rendezvous_Phase_Angle

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.
**Call:** `M.Rendezvous_Phase_Angle(R1, R2, Mu : Real) return Result`. **Inputs:** `r1`: starting circular radius in `L`; finite and greater than zero; `r2`: target circular radius in `L`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Target lead angle in rad, without wrapping; a negative value means the target is behind. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant M.Result := M.Rendezvous_Phase_Angle (7000.0, 42164.0, 398600.0);`

### Universal_Anomaly

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.
**Call:** `P.Universal_Anomaly(R0, Rv0, Alpha, Dt, Mu : Real) return Result`. **Inputs:** `r0`: starting radius in `L`; finite and greater than zero; `rv0`: starting position dot velocity in `L^2/t`; any finite value; `alpha`: reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value; `dt`: time step in `t`; finite, with either sign or zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Universal anomaly `chi` in `sqrt(L)`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. No_Convergence can report a search step limit. **Example:** `Answer : constant P.Result := P.Universal_Anomaly (1.0, 0.0, 1.0, 0.5, 1.0);`

### Propagate

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.
**Call:** `P.Propagate(State : Ty.State; Dt, Mu : Real) return State_Result`. **Inputs:** `state`: state input, with the fields and limits above; `dt`: time step in `t`; finite, with either sign or zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `State_Result`. A state with position in `L` and velocity in `L/t`, in the input frame. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails. No_Convergence can report a search step limit. **Example:** `Answer : constant P.State_Result := P.Propagate (St, 60.0, 398600.0);`

### Propagate_J2_Secular

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.
**Call:** `P.Propagate_J2_Secular(Elements : Ty.Classical; Dt, Mu, J2, R_Eq : Real) return Classical_Result`. **Inputs:** `elements`: elliptic classical input, with the fields and limits above; `dt`: time step in `t`; finite, with either sign or zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value; `r_eq`: central body equatorial radius in `L`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Classical_Result`. Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. No_Convergence can report a search step limit. **Example:** `Answer : constant P.Classical_Result := P.Propagate_J2_Secular (Cl, 60.0, 398600.0, 0.001, 6378.0);`

### Cw_State_Transition

**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.
**Call:** `R.Cw_State_Transition(N, T : Real) return Matrix_Result`. **Inputs:** `n`: mean motion of the target in rad/s; finite and greater than zero; `t`: elapsed time in s; finite, may be negative. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Matrix_Result`. A 6 by 6 `Matrix6` with the state order x, y, z, vx, vy, vz. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant R.Matrix_Result := R.Cw_State_Transition (0.00113, 1700.0);`

### Cw_Propagate

**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.
**Call:** `R.Cw_Propagate(R0, V0 : Ty.Vector; N, T : Real) return State_Result`. **Inputs:** `r0`: start position in `L`; three finite numbers; `v0`: start velocity in `L/t`; three finite numbers; `n`: mean motion of the target in rad/s; finite and greater than zero; `t`: elapsed time in s; finite, may be negative. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `State_Result`. Position in `L` and velocity in `L/t` at time `t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant R.State_Result := R.Cw_Propagate ([100.0, -250.0, 40.0], [0.2, -0.1, 0.05], 0.00113, 1700.0);`

### Cw_Two_Impulse

**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.
**Call:** `R.Cw_Two_Impulse(R0, V0 : Ty.Vector; N, Tof : Real) return Two_Impulse_Result`. **Inputs:** `r0`: start position in `L`; three finite numbers; `v0`: start velocity in `L/t`; three finite numbers; `n`: mean motion of the target in rad/s; finite and greater than zero; `tof`: flight time in s; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Two_Impulse_Result`. The burns `Dv1` and `Dv2`, each a vector in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant R.Two_Impulse_Result := R.Cw_Two_Impulse ([100.0, 0.0, 0.0], [0.0, 0.0, 0.0], 0.0011, 2000.0);`

### Hill_Drift_Per_Orbit

**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.
**Call:** `R.Hill_Drift_Per_Orbit(Da : Real) return Result`. **Inputs:** `da`: semi-major axis of the chaser minus that of the target in `L`; finite. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Along-track drift per orbit in `L`; negative when `da` is positive. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant R.Result := R.Hill_Drift_Per_Orbit (1.0);`

### Hill_Drift_Rate

**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.
**Call:** `R.Hill_Drift_Rate(N, Da : Real) return Result`. **Inputs:** `n`: mean motion of the target in rad/s; finite and greater than zero; `da`: semi-major axis of the chaser minus that of the target in `L`; finite. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Along-track drift rate in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant R.Result := R.Hill_Drift_Rate (0.001, 10.0);`

### Edelbaum_Delta_V

**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.
**Call:** `T.Edelbaum_Delta_V(V0, Vf, Di : Real) return Result`. **Inputs:** `v0`: circular speed of the start orbit in `L/t`; finite and greater than zero; `vf`: circular speed of the final orbit in `L/t`; finite and greater than zero; `di`: inclination change in rad; finite in `[0, 2]`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Delta-v of the whole transfer in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant T.Result := T.Edelbaum_Delta_V (7.726, 3.0747, 0.497418836818);`

### Edelbaum_Start_Yaw

**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.
**Call:** `T.Edelbaum_Start_Yaw(V0, Vf, Di : Real) return Result`. **Inputs:** `v0`: circular speed of the start orbit in `L/t`; finite and greater than zero; `vf`: circular speed of the final orbit in `L/t`; finite and greater than zero; `di`: inclination change in rad; finite in `[0, 2]`. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Start yaw angle of the thrust in rad, in `[0, pi]`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant T.Result := T.Edelbaum_Start_Yaw (7.0, 7.0, 0.5);`

### Constant_Acceleration_Time

**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.
**Call:** `T.Constant_Acceleration_Time(Dv, A : Real) return Result`. **Inputs:** `dv`: speed change in `L/t`; finite and at least zero; `a`: acceleration in `L/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Burn time in s when `dv` is in `L/s`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant T.Result := T.Constant_Acceleration_Time (3.0, 0.001);`

### Oberth_Excess_Speed

**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.
**Call:** `T.Oberth_Excess_Speed(V_Inf, Dv, Rp, Mu : Real) return Result`. **Inputs:** `v_inf`: excess speed before the burn in `L/t`; finite and at least zero; `dv`: burn along the velocity at periapsis in `L/t`; finite, may be negative; `rp`: periapsis radius in `L`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Excess speed after the burn in `L/t`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant T.Result := T.Oberth_Excess_Speed (0.0, 1.0, 7000.0, 398600.4418);`

### Ground_Track_Shift

**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.
**Call:** `T.Ground_Track_Shift(Period, Omega : Real) return Result`. **Inputs:** `period`: orbit period in s; finite and greater than zero; `omega`: rotation rate of the body in rad/s; finite. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Shift of the ground track per orbit in rad; west is negative. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant T.Result := T.Ground_Track_Shift (5400.0, 7.2921159E-5);`

### Repeat_Ground_Track_Semi_Major_Axis

**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.
**Call:** `T.Repeat_Ground_Track_Semi_Major_Axis(Revs, Days : Interfaces.Unsigned_32; Omega, Mu : Real) return Result`. **Inputs:** `revs`: orbits in one repeat cycle; integer in `[1, 4294967295]`; `days`: body rotations in one repeat cycle; integer in `[1, 4294967295]`; `omega`: rotation rate of the body in rad/s; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Semi-major axis of the circular repeat orbit in `L`. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. An input breaks the limits above, or a calculated value is not finite. **Example:** `Answer : constant T.Result := T.Repeat_Ground_Track_Semi_Major_Axis (15, 1, 7.2921159E-5, 398600.4418);`

### Stumpff_C2

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
**Call:** `S.Stumpff_C2(Psi : Real) return Result`. **Inputs:** `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Dimensionless helper value; at zero the value is one half. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. The input is not finite or the result overflows the selected float type. **Example:** `Answer : constant S.Result := S.Stumpff_C2 (0.0);`

### Stumpff_C3

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
**Call:** `S.Stumpff_C3(Psi : Real) return Result`. **Inputs:** `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Result`. Dimensionless helper value; at zero the value is one sixth. **Errors:** Invalid_Input for bad inputs. No_Value for absent or nonfinite results. The input is not finite or the result overflows the selected float type. **Example:** `Answer : constant S.Result := S.Stumpff_C3 (0.0);`

### Series

**In plain words:** The finite Stumpff series near zero.
**Call:** `S.Series(Psi : Real; First : Positive) return Real`. **Inputs:** Psi: Real; First: Positive, 2 or 3. Use abs(Psi) <= 1. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. Real. **Errors:** None. **Example:** `Answer : constant Long_Float := S.Series (0.0, 2);`

### C3_Large

**In plain words:** The large negative-input Stumpff c3 helper.
**Call:** `S.C3_Large(X, S : Real) return Real`. **Inputs:** X and S: Real; X > 0 and S is sqrt(X). **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. Real; can overflow. **Errors:** None; use Stumpff_C3 for checked input. **Example:** `Answer : constant Long_Float := S.C3_Large (100.0, 10.0);`

### Add

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.
**Call:** `V.Add(A, B : Vec) return Vec`. **Inputs:** `a`, `b`: three-part vectors in the same frame and unit; no range checks. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Vec`. Three-part sum in the input unit. **Errors:** No Error record; NaN and infinity follow floating-point rules. **Example:** `Answer : constant Ty.Vector := V.Add (U, W);`

### Sub

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.
**Call:** `V.Sub(A, B : Vec) return Vec`. **Inputs:** `a`, `b`: three-part vectors in the same frame and unit; no range checks. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Vec`. Three-part difference in the input unit. **Errors:** No Error record; NaN and infinity follow floating-point rules. **Example:** `Answer : constant Ty.Vector := V.Sub (U, W);`

### Scale

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.
**Call:** `V.Scale(S : Real; A : Vec) return Vec`. **Inputs:** `s`: multiplier; any float value, with the unit needed for the calculation; `a`: three-part vector; any float parts in a common unit. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Vec`. A vector whose unit is the product of the input units. **Errors:** No Error record; NaN and infinity follow floating-point rules. **Example:** `Answer : constant Ty.Vector := V.Scale (2.0, U);`

### Dot

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.
**Call:** `V.Dot(A, B : Vec) return Real`. **Inputs:** `a`, `b`: three-part vectors in the same frame; no range checks. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. One number with the product of the input units. **Errors:** No Error record; NaN and infinity follow floating-point rules. **Example:** `Answer : constant Long_Float := V.Dot (U, W);`

### Cross

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.
**Call:** `V.Cross(A, B : Vec) return Vec`. **Inputs:** `a`, `b`: three-part vectors in the same frame; no range checks. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Vec`. A perpendicular vector with the product of the input units. **Errors:** No Error record; NaN and infinity follow floating-point rules. **Example:** `Answer : constant Ty.Vector := V.Cross (U, W);`

### Norm

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.
**Call:** `V.Norm(A : Vec) return Real`. **Inputs:** `a`: three-part vector with a common unit; no range checks. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. Nonnegative vector length in the input unit for finite inputs. **Errors:** No Error record; NaN and infinity follow floating-point rules. **Example:** `Answer : constant Long_Float := V.Norm (U);`

### To_Text

**In plain words:** Copies a short string to fixed text.
**Call:** `Ricemath_Orbit.To_Text(S : String) return Text`. **Inputs:** S: String; length at most Max_Text (96). **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Text`. Text. **Errors:** Assertion_Error if the length precondition fails with checks on. **Example:** `Answer : constant Ricemath_Orbit.Text := Ricemath_Orbit.To_Text ("e");`

### Image

**In plain words:** Reads fixed text as a string.
**Call:** `Ricemath_Orbit.Image(T : Text) return String`. **Inputs:** T: Text. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `String`. String. **Errors:** None. **Example:** `Answer : constant String := Ricemath_Orbit.Image (Ricemath_Orbit.To_Text ("e"));`

### Invalid_Input_Error

**In plain words:** Makes an error for a bad input.
**Call:** `Ricemath_Orbit.Invalid_Input_Error(Name, Reason : String) return Error`. **Inputs:** Name and Reason: String; each at most 96 characters. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Error`. Error. **Errors:** Assertion_Error for a failed length precondition with checks on. **Example:** `Answer : constant Ricemath_Orbit.Error := Ricemath_Orbit.Invalid_Input_Error ("e", "out of range");`

### No_Value_Error

**In plain words:** Makes an error for an absent finite result.
**Call:** `Ricemath_Orbit.No_Value_Error(Reason : String) return Error`. **Inputs:** Reason: String; at most 96 characters. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Error`. Error. **Errors:** Assertion_Error for a failed length precondition with checks on. **Example:** `Answer : constant Ricemath_Orbit.Error := Ricemath_Orbit.No_Value_Error ("overflow");`

### No_Convergence_Error

**In plain words:** Makes an error for a search step limit.
**Call:** `Ricemath_Orbit.No_Convergence_Error(Reason : String) return Error`. **Inputs:** Reason: String; at most 96 characters. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Error`. Error. **Errors:** Assertion_Error for a failed length precondition with checks on. **Example:** `Answer : constant Ricemath_Orbit.Error := Ricemath_Orbit.No_Convergence_Error ("step limit");`

### Display

**In plain words:** Formats an error for a user.
**Call:** `Ricemath_Orbit.Display(E : Error) return String`. **Inputs:** E: Error. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `String`. String with kind, input name when present, and reason. **Errors:** None. **Example:** `Answer : constant String := Ricemath_Orbit.Display (Ricemath_Orbit.No_Value_Error ("overflow"));`

## Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

<<<<<<< HEAD
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_batch, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, eccentric_from_mean_batch, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, stumpff_c2_batch, true_from_mean_batch
=======
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u
>>>>>>> origin/dev-001

## Release notes

Version 0.1.1 provides native Ada 2022 orbit functions for Float and Long_Float.
It includes conic propagation, orbit coordinates, Lambert transfers, burns and J2 estimates.

## Licence

Use this library under either MIT or Apache-2.0, at your option.

## Two-line element text

[Tle_Checksum](#tle_checksum) | [Parse_Tle](#parse_tle) | [Sgp4_Init](#sgp4_init) | [Sgp4_Propagate](#sgp4_propagate)

The first two functions read mean elements. The last two propagate a near-Earth satellite with SGP4 to a TEME position and velocity. Orbits with a period of 225 minutes or more are refused.

### Tle_Checksum

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

**Call:** `Ricemath_Orbit.Tle.Tle_Checksum ("1 -5-")`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line` | text | none | Text without the stored check digit | Normally 68 characters |

**Units:** Angles in degrees, mean motion in rev/day, bstar in inverse Earth radii.

**Result:** A check digit from 0 to 9.

**Errors:** None for text input.

**Example:**

`Ricemath_Orbit.Tle.Tle_Checksum ("1 -5-")` returns `8`.

**Method:** Adds decimal digits and minus signs modulo ten.

### Parse_Tle

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

**Call:** `Ricemath_Orbit.Tle.Parse_Tle (Line1, Line2)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line1`, `line2` | text | none | The two TLE lines | 69 ASCII characters each, with valid check digits and matching satellite numbers |

**Units:** Angles in degrees, mean motion in rev/day, bstar in inverse Earth radii.

**Result:** A Tle record with satellite number, classification, eight-character designator (blanks kept), epoch year and day, ndot, nddot, bstar, ephemeris type, element number, inclination, node, eccentricity, argument of perigee, mean anomaly, mean motion and revolution number. Angles use degrees, mean motion uses rev/day, and bstar uses inverse Earth radii. Ndot and nddot retain the file divisions by two and six. The two-digit year cutoff is 57.

**Errors:** Invalid input for bad text. The first bad field is named. Trailing CR and LF are removed; other characters are checked as in Rust.

**Example:**

Use these line bodies and append the digit from `Tle_Checksum` to each:

```text
1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473
2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130
```

`Ricemath_Orbit.Tle.Parse_Tle (Line1, Line2)` returns satellite number `5` and epoch year `2000`. Read them as `Result.Value.Satnum` and `Result.Value.Epoch_Year` after checking `Result.Ok`.

**Method:** A native translation of the Rust fixed-column parser.

### Sgp4_Init

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

**Call:** `Ricemath_Orbit.Sgp4.Sgp4_Init (Tle, Constants)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Tle` | Element_Set | file units | The parsed element set | Eccentricity 0 up to but not 1, mean motion above 0, inclination 0 to 180 degrees, all other numbers finite |
| `Constants` | Gravity_Constants | none | `Wgs72` (default) or `Wgs84` | Use `Wgs72` for most published element sets |

**Units:** Angles in degrees, mean motion in rev/day, bstar in inverse Earth radii.

**Result:** An `Init_Result`. When `Ok` is true, `Value` is the model.

**Errors:** `Ok` is false and `Err` names the kind: `Eccentricity_Out_Of_Range`, `Negative_Mean_Motion`, `Invalid_Input_Value` or `Deep_Space_Not_Supported` (period of 225 minutes or more).

**Example:**

With the element set of satellite 5 (`Parse_Tle` of the lines `1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753` and `2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667`), `Sgp4_Init (Tle)` returns `Ok = True`. The same set with mean motion `1.0` gives `Deep_Space_Not_Supported`.

**Method:** Spacetrack Report No. 3 section 6 with the safeguards of AIAA 2006-6753 Rev 3. A native port of the Rust function.

### Sgp4_Propagate

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

**Call:** `Ricemath_Orbit.Sgp4.Sgp4_Propagate (Model, Minutes)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Model` | Model | none | The result of `Sgp4_Init` | None |
| `Minutes` | Long_Float | minutes | Time from the epoch | Finite |

**Units:** Position in km, velocity in km/s, TEME frame of date.

**Result:** A `State_Result`. When `Ok` is true, `Value.R` is the position and `Value.V` is the velocity.

**Errors:** `Ok` is false and `Err` is `Invalid_Input_Value` (time not finite), `Decayed_Satellite`, `Eccentricity_Out_Of_Range` or `No_Convergence_Kind`.

**Example:**

For the model of satellite 5, `Sgp4_Propagate (Model, 360.0)` returns `R = (-7154.031202, -3783.176825, -3536.194123)` km and `V = (4.741887, -4.151818, -2.093935)` km/s. This agrees with the published vector to 1e-8 km.

**Method:** Secular and drag terms, a Kepler solve, then short-period terms. A native port of the Rust function.

## Numbers with an uncertainty

Each anomaly function also accepts a `Measured` record (`Value`, `Std_Dev`) for each input, in the
same argument order. Instantiate `Ricemath_Orbit.Uncertain (Long_Float)` as `U`, then
`Ricemath_Orbit.Measured_Anomaly (Long_Float, A, U)` as `M`. The plain call and the measured call
look like this:

```ada
Plain    : constant A.Result := A.True_From_Eccentric (1.0, 0.1);
Measured : constant U.Propagated := M.True_From_Eccentric ((1.0, 0.01), (0.1, 0.0));
```

The measured call returns the same nominal value and a standard deviation, with the gradient in
`Grad`. A `Std_Dev` of `0.0` marks an exact input. A third argument is the correlation matrix of the
inputs in argument order; when you omit it, the inputs are independent. Each output carries a note.
`U.Image (U.Note_Of (Measured.Item))` shows `near_limit: e` when an interval of two standard
deviations leaves the valid range of an input, and `unavailable: <reason>` when an output has no
correct standard deviation. Reading `Value` or `Std_Dev` of an unavailable output raises
`U.Unavailable_Error`. A negative, infinite or NaN `Std_Dev` gives `Invalid_Input` named `std_dev`;
an invalid nominal value gives the same error as the plain call. Plain calls do not change: their
signatures, results and errors stay as they were.

### Image

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Image (O : Output) return String`. **Inputs:** `o`: a measured output or note. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `String`. Text such as `near_limit: e`. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `Text : constant String := U.Image (U.Note_Of (R.Item));`

### Value

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Value (O : Output) return Real`. **Inputs:** `o`: a measured output. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The nominal value. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `V : constant Long_Float := U.Value (R.Item);`

### Std_Dev

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Std_Dev (O : Output) return Real`. **Inputs:** `o`: a measured output. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The standard deviation. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `S : constant Long_Float := U.Std_Dev (R.Item);`

### Note_Of

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Note_Of (O : Output) return Note`. **Inputs:** `o`: a measured output. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Note`. The kind and the input name or reason. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `N : constant U.Note := U.Note_Of (R.Item);`

### Is_Available

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Is_Available (O : Output) return Boolean`. **Inputs:** `o`: a measured output. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Boolean`. False for an unavailable output. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `Ok : constant Boolean := U.Is_Available (R.Item);`

### Identity

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Identity return Correlation`. **Inputs:** No parameters. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Correlation`. The identity matrix, used when a call omits the correlation. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `C : U.Correlation := U.Identity;`

### Variance_Std_Dev

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Variance_Std_Dev (S : Input_Set; G : Gradient) return Real`. **Inputs:** `s`: the inputs with deviations and correlation; `g`: a gradient. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Real`. The square root of the double sum of gradient, deviation and correlation products. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `D : constant Long_Float := U.Variance_Std_Dev (S, G);`

### Check

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Check (S : Input_Set) return Propagated`. **Inputs:** `s`: the inputs, deviations, ranges and correlation. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Propagated`. An error or a result that holds the range note. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `C : constant U.Propagated := U.Check (S);`

### Make

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Make (Plain : Real; G : Gradient; S : Input_Set; Warn : Note) return Propagated`. **Inputs:** `plain`: the nominal output; `g`: its gradient; `s`: the inputs; `warn`: a note. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Propagated`. The output with its deviation. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `R : constant U.Propagated := U.Make (V, G, S, (others => <>));`

### Make_With_Seams

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Make_With_Seams (Plain : Real; Seams : Seam_Array; Grad_Of : not null Gradient_Function; S : Input_Set; Warn : Note) return Propagated`. **Inputs:** `seams`: nearby branch seams; `grad_of`: the gradient for a choice of sides. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Propagated`. A corner gives near_limit and a larger deviation; a jump gives an unavailable output. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `R : constant U.Propagated := U.Make_With_Seams (V, Seams, F'Access, S, (others => <>));`

### Unavailable_Output

**In plain words:** Part of the measured-number support. Use it to read or build a result with a standard deviation.
**Call:** `U.Unavailable_Output (Reason : String) return Output`. **Inputs:** `reason`: a short text. **Units:** As stated for each input and result; otherwise dimensionless. **Result:** `Output`. An output with NaN value and the unavailable note. **Errors:** No Error record. Reading an unavailable output raises `Unavailable_Error`. **Example:** `O : constant U.Output := U.Unavailable_Output ("jump");`

## Measured calls: orbit and state functions

`Ricemath_Orbit.Measured_Extra` has the same names as the plain calls, with a `Measured` record for each
input and a `Propagated` result (several outputs: one `Propagated` for each output). It covers
`Bielliptic`, `Classical_To_Delaunay`, `Delaunay_To_Classical`, `Classical_To_State`,
`Equinoctial_To_State`, `True_From_Mean`, `Time_Of_Flight`, `True_At_Time`, `Universal_Anomaly` and
`Propagate_J2_Secular`. The value has the same bits as the plain result; the standard deviation uses the
full gradient and the correlation matrix (`Corr`, default identity). The last three anomaly-time forms
and `Propagate_J2_Secular` work for `e < 1`.

```ada
Plain : constant M.Result := K.Time_Of_Flight (1.0, 0.3, 0.2, 1.0, 1.0);
Meas  : constant U.Propagated := X.Time_Of_Flight
  ((1.0, 0.01), (0.3, 0.0), (0.2, 0.0), (1.0, 0.0), (1.0, 0.0));
```

## Technical notes

Ada uses Ada.Numerics.Generic_Elementary_Functions. Its last result bits can differ from Rust libm.
Floating-point units are not proved by SPARK. The root text and error package has SPARK_Mode On.
The tests replay the shared generated reference values at each row's tolerance.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
