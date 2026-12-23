# ricemath-orbit

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#vb)

## In plain words

A satellite moves along a curved path around a planet. This library works out where it is, where it goes next and how to change its path.

### What you can do with it

- Predict where a satellite will be after a time step: [`propagate`](#propagate).
- Find the time a trip along an <abbr title="A path that a body follows around another body because of gravity.">orbit</abbr> takes: [`time_of_flight`](#time_of_flight).
- Plan a path between two points in a set time: [`lambert`](#lambert).
- Plan the engine burns that raise an orbit: [`hohmann`](#hohmann).
- Tilt an orbit to a new plane: [`plane_change`](#plane_change).
- Predict an Earth satellite from a published element set: [`sgp4_init`](#sgp4_init) then [`sgp4_propagate`](#sgp4_propagate).
- Estimate the slow drift caused by a planet's bulge: [`propagate_j2_secular`](#propagate_j2_secular).

### Who uses it

- Mission planners choose burns that move a spacecraft to a new height ([`hohmann`](#hohmann), [`bielliptic`](#bielliptic)).
- Satellite operators predict passes and check that a satellite stays on track ([`propagate`](#propagate)).
- Astronomy students check their hand calculations of [orbital motion](https://en.wikipedia.org/wiki/Orbit) against a program.
- Remote-sensing engineers pick an orbit that crosses each place at the same Sun time ([`propagate_j2_secular`](#propagate_j2_secular)).

### Main topics

- [Orbits](https://en.wikipedia.org/wiki/Orbit): the library models the path of one body around another.
- [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation): it links time to position along a path.
- [Orbital elements](https://en.wikipedia.org/wiki/Orbital_elements): six numbers describe a path, and the library converts between sets of them.
- [Lambert's problem](https://en.wikipedia.org/wiki/Lambert%27s_problem): it finds the path between two points in a set time.
- [Orbital maneuvers](https://en.wikipedia.org/wiki/Orbital_maneuver): burns change a path, and the library gives their size.
- [Orbital perturbation](https://en.wikipedia.org/wiki/Perturbation_(astronomy)): the planet's bulge slowly turns the orbit, which `propagate_j2_secular` estimates.
- [Simplified perturbations models](https://en.wikipedia.org/wiki/Simplified_perturbations_models): SGP4 predicts Earth satellites from [two-line element sets](https://en.wikipedia.org/wiki/Two-line_element_set).

Most calculations use gravity from one central body and ignore air resistance.

### Worked example

Move a satellite from a circular orbit of radius 6678 km to one of radius 42164 km around Earth. Use `mu = 398600.4418` km^3/s^2 and call [`hohmann`](#hohmann) with `r1 = 6678.0`, `r2 = 42164.0` and `mu`.

The call returns `dv1` = 2.4257690283068585 km/s, `dv2` = 1.4668387152844524 km/s and `tof` = 18990.051838481286 s. The test `readme_example_hohmann` in `tests/doc_examples.rs` checks this result. The trip takes about 5.3 hours.

## Words to know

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
- **Float:** a computer number with limited precision, here Rust `f32` or `f64`.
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

## How the parts fit together

- **Function groups:** the sections below group the calls by job. Convert positions on a path, find a position from time, move a state, change coordinates, read local values, plan transfers and burns, read element sets, and estimate bulge effects.
- **Usual call order, from a measured state:** give `state` (`r` and `v`) and `mu` to [`propagate`](#propagate). It returns a new `state`.
- **Usual call order, from orbit shape:** convert with [`classical_to_state`](#classical_to_state) to a `state`. Pass that `state` to `propagate`. Convert back with [`state_to_classical`](#state_to_classical) if you want elements.
- **Usual call order, from time:** pass mean anomaly to [`true_from_mean`](#true_from_mean). It returns the true anomaly. [`eccentric_from_mean`](#eccentric_from_mean) returns the helper angle instead.
- **Usual call order, for transfers:** pass two positions, a time and `mu` to [`lambert`](#lambert). Pass the velocities it returns to the burn functions, such as [`departure_delta_v`](#departure_delta_v).
- **Usual call order, for Earth satellites:** pass a parsed `Tle` to [`sgp4_init`](#sgp4_init). Pass the model and minutes to [`sgp4_propagate`](#sgp4_propagate). It returns a `State<f64>`.
- **Alternatives for transfers:** [`hohmann`](#hohmann) uses two burns. [`bielliptic`](#bielliptic) uses three and can cost less for a large radius ratio. [`lambert_izzo`](#lambert_izzo) solves the same problem as [`lambert`](#lambert) with another method.
- **Alternatives for coordinates:** equinoctial elements avoid the singularity of classical elements for circular or untilted orbits. Use [`classical_to_equinoctial`](#classical_to_equinoctial) to convert.
- **Alternatives for propagation:** `propagate` uses two-body gravity only. [`propagate_j2_secular`](#propagate_j2_secular) adds the average bulge effect.

## Units and shared input types

Choose one length unit `L` and one time unit `t` for a call.
For example, use kilometres and seconds throughout.
Then `mu` uses `L^3/t^2`, velocity uses `L/t`, and angular rates use `rad/t`.
The library does no unit conversion.
All scalar fields in a call use the same float type.

The entries below use these input descriptions:

- **State input:** `state.r` has three finite parts in `L` and must be nonzero; `state.v` has three finite parts in `L/t`.
- **Classical input:** `elements.p` is finite and positive in `L`; `elements.e` is finite and nonnegative, dimensionless; `elements.i` is finite in `[0, pi]` rad; `elements.raan`, `elements.argp`, and `elements.nu` are finite angles in rad.
- **Elliptic classical input:** the classical input rules apply, with `0 <= elements.e < 1`.
- **Equinoctial input:** `elements.p` is finite and positive in `L`; `elements.f`, `elements.g`, `elements.h`, and `elements.k` are finite and dimensionless; `elements.l` is a finite angle in rad.
- **Equinoctial shape:** `f` and `g` describe eccentricity and periapsis direction; `h` and `k` describe plane tilt and node direction.

An inclination bound uses mathematical pi: `f32::PI` is above that bound and is rejected.
Classical results from a state use `i` in `[0, pi]`, `raan` and `argp` in `[0, 2 pi)`, and `nu` in `(-pi, pi]`.
An equatorial state uses `raan = 0`.
A circular state uses `argp = 0`.
An equinoctial result from a state uses `l` in `[0, 2 pi)`.
The `Float` methods and vector helpers return values directly.
The orbit functions return `Ok(value)` on success or an `Error` on failure.
`InvalidInput` identifies a bad input; `NoValue` means no finite answer exists in the calculation; `NoConvergence` means a search reached its step limit.

## Convert positions on a path

### true_from_eccentric

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

**Inputs:**

- `eccentric_anomaly`: eccentric anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** True anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses a half-angle correction that stays accurate near a parabola.

### eccentric_from_true

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

**Inputs:**

- `true_anomaly`: true anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Eccentric anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses the inverse half-angle correction.

### mean_from_eccentric

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

**Inputs:**

- `eccentric_anomaly`: eccentric anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Elliptic mean anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Evaluates Kepler's equation with a series near zero.

### true_from_hyperbolic

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

**Inputs:**

- `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** True anomaly in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses hyperbolic half-angle functions.

### hyperbolic_from_true

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

**Inputs:**

- `true_anomaly`: true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic anomaly.

**It fails when:** An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted.

**Method:** Uses the inverse hyperbolic half-angle relation.

### mean_from_hyperbolic

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

**Inputs:**

- `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic mean anomaly.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

## Find a position from time

### eccentric_from_mean

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

**Inputs:**

- `mean_anomaly`: elliptic mean anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Eccentric anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Solves Kepler's equation with bounded Newton steps.

### hyperbolic_from_mean

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

**Inputs:**

- `mean_anomaly`: dimensionless hyperbolic mean anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic anomaly.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Solves the hyperbolic Kepler equation with bounded Newton steps.

### true_from_parabolic_mean

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

**Inputs:**

- `mean_anomaly`: dimensionless parabolic mean anomaly from Barker's equation; any finite value.

**Result:** True anomaly in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Solves Barker's cubic relation with inverse hyperbolic functions.

### parabolic_mean_from_true

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

**Inputs:**

- `true_anomaly`: true anomaly, with magnitude less than mathematical pi in rad; any finite value.

**Result:** Dimensionless parabolic mean anomaly.

**It fails when:** The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside.

**Method:** Evaluates Barker's equation from the tangent of half the angle.

### true_from_mean

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

**Inputs:**

- `mean_anomaly`: finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola.
- `e`: dimensionless eccentricity; finite and at least zero.

**Result:** True anomaly in rad; full turns are retained for an ellipse.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

### time_of_flight

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu1`: starting true anomaly in rad; any finite value.
- `nu2`: ending true anomaly in rad; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Time in `t`; in `[0, period)` for an ellipse, and signed for an open path.

**It fails when:** An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite.

**Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

### true_at_time

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu0`: starting true anomaly in rad; any finite value.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** True anomaly in `(-pi, pi]` rad.

**It fails when:** An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails.

**Method:** Advances mean anomaly with time and solves for true anomaly.

## Move a state through time

### universal_anomaly

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

**Inputs:**

- `r0`: starting radius in `L`; finite and greater than zero.
- `rv0`: starting position dot velocity in `L^2/t`; any finite value.
- `alpha`: reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Universal anomaly `chi` in `sqrt(L)`.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Solves the universal Kepler equation with a widening interval and bounded Newton steps.

### propagate

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`, in the input frame.

**It fails when:** An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails.

**Method:** Uses the universal anomaly and Lagrange position and velocity coefficients.

### propagate_j2_secular

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

**Inputs:**

- `elements`: elliptic classical input, with the fields and limits above.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value.
- `r_eq`: central body equatorial radius in `L`; finite and greater than zero.

**Result:** Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.

## Describe the same path in other coordinates

### classical_to_state

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

**Inputs:**

- `elements`: classical input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`.

**It fails when:** An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite.

**Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

### state_to_classical

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Classical elements with the units and principal angle ranges above.

**It fails when:** An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite.

**Method:** Uses angular momentum and the eccentricity vector.

### equinoctial_to_state

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

**Inputs:**

- `elements`: equinoctial input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`.

**It fails when:** An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite.

**Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

### state_to_equinoctial

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad.

**It fails when:** An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite.

**Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

### classical_to_equinoctial

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

**Inputs:**

- `elements`: classical input, with the fields and limits above.

**Result:** Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

### equinoctial_to_classical

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

**Inputs:**

- `elements`: equinoctial input, with the fields and limits above.

**Result:** Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

### classical_to_delaunay

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

**Inputs:**

- `elements`: elliptic classical input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

### delaunay_to_classical

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

**Inputs:**

- `d.big_l`: first action in `L^2/t`; finite and positive.
- `d.big_g`: angular momentum action in `L^2/t`; finite in `(0, d.big_l]`.
- `d.big_h`: action along `z` in `L^2/t`; finite in `[-d.big_g, d.big_g]`.
- `d.l`, `d.g`, `d.h`: mean anomaly, periapsis argument, and node longitude in rad; any finite values.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained.

**It fails when:** An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails.

**Method:** Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.

## Find local distance, speed, and direction

### flight_path_angle

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

**Inputs:**

- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.

**Result:** Flight-path angle in rad; positive for motion away from the centre.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

### radius_at_true

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.

**Result:** Radius in `L`, measured from the centre rather than the surface.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Method:** Evaluates the conic radius relation.

### speed_at_true

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Speed in `L/t`.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

### true_at_radius

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `r`: required radius in `L`; finite and greater than zero.

**Result:** Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing.

**It fails when:** An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite.

**Method:** Inverts the conic radius relation with inverse cosine.

## Convert equinoctial longitudes

### mean_longitude_from_true

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `true_longitude`: true longitude in rad; any finite value.

**Result:** Mean longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, or the shape is not elliptic.

**Method:** Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.

### eccentric_longitude_from_mean

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `mean_longitude`: mean longitude in rad; any finite value.

**Result:** Eccentric longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

**Method:** Solves the longitude form of Kepler's equation with bounded Newton steps.

### true_longitude_from_mean

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `mean_longitude`: mean longitude in rad; any finite value.

**Result:** True longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

**Method:** Solves for eccentric longitude and applies a half-angle correction.

## Plan travel between two positions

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

**Method:** Solves the universal-variable time equation in an interval below the first full revolution.

### lambert_multi

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.
- `revs`: number of full revolutions; integer in `[0, 4294967295]`, dimensionless.
- `right_branch`: Boolean; `true` selects the higher universal-variable solution, `false` the lower; ignored when `revs = 0`.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable.

**Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `lambert`.

### lambert_izzo

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite.

**Method:** Izzo's root search on the Lancaster-Blanchard time equation.

### lambert_izzo_multi

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.
- `revs`: number of full revolutions; integer in `[0, 65535]`, dimensionless.
- `right_branch`: Boolean; `true` selects the root with larger `x`, `false` the other; ignored when `revs = 0`. Larger `x` is the low universal-variable branch, so this flag is the opposite of `lambert_multi`.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite. It also fails if `revs` is above 65535 or travel time is below the minimum.

**Method:** Finds the minimum travel time for `revs`, then bisects the selected side; zero revolutions uses `lambert_izzo`.

### lambert_min_energy

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

**Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

### lambert_parabolic_time

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** Parabolic transfer time in `t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

**Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

## Plan burns

### hohmann

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `r2`: ending circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

### bielliptic

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `rb`: intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`.
- `r2`: ending circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

### plane_change

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

**Inputs:**

- `v`: speed before and after the turn in `L/t`; finite and at least zero.
- `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`.

**Result:** Nonnegative delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses the sine of half the turn angle.

### combined_plane_change

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

**Inputs:**

- `v1`: speed before the burn in `L/t`; finite and at least zero.
- `v2`: speed after the burn in `L/t`; finite and at least zero.
- `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`.

**Result:** Nonnegative delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

### departure_delta_v

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

**Inputs:**

- `r`: starting circular radius in `L`; finite and greater than zero.
- `v_inf`: speed remaining far from the central body in `L/t`; finite and at least zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Departure delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

### phasing

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

**Inputs:**

- `r`: circular radius in `L`; finite and greater than zero.
- `phase`: target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period.
- `revs`: temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`.

**It fails when:** An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite.

**Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

### rendezvous_phase_angle

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `r2`: target circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Target lead angle in rad, without wrapping; a negative value means the target is behind.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Compares the target's circular motion during a Hohmann transfer with half a turn.

## Read two-line element sets

These functions exist in Rust only for now. Language pages do not list them.

### sgp4_init

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

**Inputs:** A parsed `Tle` with angles in degrees and mean motion in rev/day, and `GravityConstants::Wgs72` (the default) or `Wgs84`.

**Result:** An immutable `Sgp4` model for TEME position in km and velocity in km/s.

**It fails when:** Eccentricity is outside [0, 1), mean motion is not positive and finite, another used input is invalid, or the recovered period is 225 minutes or more. Deep-space orbits return `Sgp4Error::DeepSpaceNotSupported`.

**Method:** Recovers mean motion and initializes the near-Earth secular gravity, drag and periodic coefficients of SGP4. SDP4 is not supported.

### sgp4_propagate

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

**Inputs:** An initialized `Sgp4` model and a finite time in minutes from the TLE epoch.

**Result:** `State<f64>` in the TEME frame of date, with position in km and velocity in km/s. The supported recovered period is below 225 minutes.

**It fails when:** The time is nonfinite, the propagated eccentricity is invalid, the satellite has decayed, or the numerical solution fails. Errors return no state vector.

**Method:** Applies secular gravity and drag, long-period corrections, a bounded Kepler solve and short-period corrections. Calls are independent of time order. No deep-space/SDP4 propagation is provided.

### tle_checksum

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

**Inputs:**

- `line`: the first 68 characters of the line, as text.

**Result:** A digit from 0 to 9: the sum of all digits plus one for each minus sign, modulo 10. Letters, spaces, periods and plus signs count zero.

**It fails when:** It never fails.

**Method:** Adds the digits and minus signs of the text.

### parse_tle

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

**Inputs:**

- `line1`: line 1, 69 ASCII characters with a correct check digit.
- `line2`: line 2, 69 ASCII characters with a correct check digit and the same satellite number.

**Result:** The fields in the units of the file: angles in degrees, mean motion in rev/day, drag term `bstar` in 1/earth radii, and the epoch as a four-digit year and a day of the year with fraction.

**It fails when:** A line has the wrong length, line number or check digit, or a field is not a number or is outside its limits. The error names the first bad field.

**Method:** Splits each line at fixed columns, checks the digit sum, and converts each decimal field.

## Estimate the effect of a central body bulge

### j2_rates

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Evaluates the first-order secular J2 relations.

### sun_synchronous_inclination

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `raan_dot`: desired node longitude rate in `rad/t`; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Inclination in `[0, pi]` rad.

**It fails when:** An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite.

**Method:** Inverts the first-order J2 node rate with inverse cosine.

### nodal_period

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Node-to-node period in `t`.

**It fails when:** An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite.

**Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.

### apsidal_period

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Periapsis rotation period in `t`, using the magnitude of its rate.

**It fails when:** An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite.

**Method:** Divides a full turn by the magnitude of the periapsis argument rate.

### sun_synchronous_semi_major_axis

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

**Inputs:**

- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `raan_dot`: desired node longitude rate in `rad/t`; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Semi-major axis in `L`.

**It fails when:** An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite.

**Method:** Inverts the first-order J2 node rate with a logarithm and exponential.

## Universal-motion helper functions

### stumpff_c2

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Inputs:**

- `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value.

**Result:** Dimensionless helper value; at zero the value is one half.

**It fails when:** The input is not finite or the result overflows the selected float type.

**Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### stumpff_c3

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Inputs:**

- `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value.

**Result:** Dimensionless helper value; at zero the value is one sixth.

**It fails when:** The input is not finite or the result overflows the selected float type.

**Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

## Vector helpers

### add

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame and unit; no range checks.

**Result:** Three-part sum in the input unit.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Adds matching parts.

### sub

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame and unit; no range checks.

**Result:** Three-part difference in the input unit.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Subtracts matching parts.

### scale

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

**Inputs:**

- `s`: multiplier; any float value, with the unit needed for the calculation.
- `a`: three-part vector; any float parts in a common unit.

**Result:** A vector whose unit is the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Multiplies each vector part by the scalar.

### dot

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame; no range checks.

**Result:** One number with the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Sums the three matching-part products in a fixed order.

### cross

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame; no range checks.

**Result:** A perpendicular vector with the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Uses the three cross-product differences in a fixed order.

### norm

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

**Inputs:**

- `a`: three-part vector with a common unit; no range checks.

**Result:** Nonnegative vector length in the input unit for finite inputs.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Scales by the largest part before calculating the square root.

## Float methods

Call these methods through the public `Float` trait.
They operate on `f32` and `f64` without an orbit input check.
Unless stated otherwise, a result has the same float type as `self`.

### to_f64

**In plain words:** Copies a number into the wider float type. Use it when you need an exact wider copy.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** The same value as `f64`.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Uses the exact float conversion.

### abs

**In plain words:** Gives the size of a signed number. Use it when the sign does not matter.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** The absolute value, in the input unit.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Calls the libm absolute-value function.

### min

**In plain words:** Selects the smaller of two numbers. Use it to apply an upper limit.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.
- `other`: any float value in the same unit as `self`.

**Result:** The smaller value; `other` is returned when comparison is false, including a NaN input.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Compares the two inputs.

### max

**In plain words:** Selects the larger of two numbers. Use it to apply a lower limit.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.
- `other`: any float value in the same unit as `self`.

**Result:** The larger value; `other` is returned when comparison is false, including a NaN input.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Compares the two inputs.

### copysign

**In plain words:** Gives one number the sign of another. Use it to retain a direction after a size calculation.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.
- `sign`: any float value; only its sign is used, so its unit does not matter.

**Result:** The magnitude of `self` with the sign of `sign`, in the unit of `self`.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Calls the libm sign-copy function.

### round

**In plain words:** Finds the nearest whole number. Use it to count full turns in an angle calculation.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** The nearest integer-valued float; halfway values round away from zero.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm rounding function.

### sqrt

**In plain words:** Finds the nonnegative number whose square gives the input. Use it to recover a length from a squared length.

**Inputs:**

- `self`: nonnegative for a real result; any physical unit is accepted, and no input check is made.

**Result:** The square root; its unit is the square root of the input unit.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm square-root function.

### cbrt

**In plain words:** Finds the number whose cube gives the input. Use it to recover a length from a volume.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** The real cube root; its unit is the cube root of the input unit.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm cube-root function.

### hypot

**In plain words:** Finds the length from two perpendicular parts. Use it to combine two components without first squaring large numbers.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.
- `other`: any float value in the same unit as `self`.

**Result:** The nonnegative hypotenuse in the input unit.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm scaled hypotenuse function.

### exp

**In plain words:** Calculates exponential growth from a number. Use it for a mathematical growth factor.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless natural exponential.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm exponential function.

### exp_m1

**In plain words:** Calculates exponential growth minus its starting value. Use it when the change is small.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless natural exponential minus one.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls libm expm1 to retain small differences.

### ln

**In plain words:** Finds the number that gives the input through natural exponential growth. Use it to undo an exponential.

**Inputs:**

- `self`: dimensionless and positive for a finite real result; no input check is made.

**Result:** The dimensionless natural logarithm.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm natural-logarithm function.

### ln_1p

**In plain words:** Finds the logarithm of one plus a change. Use it when that change is small.

**Inputs:**

- `self`: dimensionless and greater than -1 for a finite real result; no input check is made.

**Result:** The dimensionless natural logarithm of one plus the input.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls libm log1p to retain small changes.

### sin

**In plain words:** Finds the sine of an angle. Use it to find a sideways part of a direction.

**Inputs:**

- `self`: angle in rad; finite for a real result; no input check is made.

**Result:** The dimensionless sine.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm sine function.

### cos

**In plain words:** Finds the cosine of an angle. Use it to find the part of a direction along a reference axis.

**Inputs:**

- `self`: angle in rad; finite for a real result; no input check is made.

**Result:** The dimensionless cosine.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm cosine function.

### tan

**In plain words:** Finds the tangent of an angle. Use it to connect a slope to an angle.

**Inputs:**

- `self`: angle in rad; finite and away from odd multiples of pi/2 for a bounded real result; no input check is made.

**Result:** The dimensionless tangent.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm tangent function.

### asin

**In plain words:** Finds an angle from its sine. Use it when a known component ratio gives the direction.

**Inputs:**

- `self`: dimensionless in [-1, 1] for a real result; no input check is made.

**Result:** An angle in [-pi/2, pi/2] rad.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm inverse-sine function.

### acos

**In plain words:** Finds an angle from its cosine. Use it to recover a direction from a known ratio.

**Inputs:**

- `self`: dimensionless in [-1, 1] for a real result; no input check is made.

**Result:** An angle in [0, pi] rad.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm inverse-cosine function.

### atan

**In plain words:** Finds an angle from a slope. Use it when you only need a direction within half a turn.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** An angle in [-pi/2, pi/2] rad.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm inverse-tangent function.

### atan2

**In plain words:** Finds a full direction from two components. Use it to keep the correct quadrant of an angle.

**Inputs:**

- `self`: the y component, in the same unit as `other`; any float value; no input check is made.
- `other`: x component in the same unit as `self`; any float value.

**Result:** An angle in [-pi, pi] rad, including signed-zero rules.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm two-argument inverse-tangent function.

### sinh

**In plain words:** Calculates the hyperbolic sine of a helper coordinate. Use it in an open-path calculation.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless hyperbolic sine.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm hyperbolic-sine function.

### cosh

**In plain words:** Calculates the hyperbolic cosine of a helper coordinate. Use it in an open-path calculation.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless hyperbolic cosine.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm hyperbolic-cosine function.

### tanh

**In plain words:** Calculates the hyperbolic tangent of a helper coordinate. Use it to connect an open-path coordinate to an angle.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless hyperbolic tangent in [-1, 1].

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm hyperbolic-tangent function.

### asinh

**In plain words:** Finds a helper coordinate from its hyperbolic sine. Use it to undo an open-path relation.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless inverse hyperbolic sine.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm inverse-hyperbolic-sine function.

### atanh

**In plain words:** Finds a helper coordinate from its hyperbolic tangent. Use it to undo a bounded open-path relation.

**Inputs:**

- `self`: dimensionless in (-1, 1) for a finite real result; no input check is made.

**Result:** The dimensionless inverse hyperbolic tangent.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm inverse-hyperbolic-tangent function.

### is_nan

**In plain words:** Checks whether a number marks an invalid numerical result. Use it to detect NaN.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** A Boolean, true only for NaN; no physical unit.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Uses the primitive float NaN check.

### is_finite

**In plain words:** Checks whether a number has an ordinary finite value. Use it to reject infinity and NaN.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** A Boolean, true for finite numbers; no physical unit.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Uses the primitive float finiteness check.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
