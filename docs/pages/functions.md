# ricemath-orbit

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

The [Excel XLL function table](../../excel-xll/README.md) includes CR3BP, covariance, state transition and version functions, with cell layouts and the SGP4 model restriction.

## In plain words

A satellite moves along a curved path around a planet. This library works out where it is, where it goes next and how to change its path.

**What you can do with it**

- Predict where a satellite will be after a <abbr title="The time interval by which a state is advanced or moved back.">time step</abbr>: [`propagate`](#propagate).
- Find the time a trip along an <abbr title="A path that a body follows around another body because of gravity.">orbit</abbr> takes: [`time_of_flight`](#time_of_flight).
- Plan a path between two points in a set time: [`lambert`](#lambert).
- Plan the engine <abbr title="Short engine actions treated as instant changes in velocity.">burns</abbr> that raise an orbit: [`hohmann`](#hohmann).
- Tilt an orbit to a new plane: [`plane_change`](#plane_change).
- Predict an Earth satellite from a published <abbr title="Numbers that describe an orbit at a reference time.">element set</abbr>: [`sgp4_init`](#sgp4_init) then [`sgp4_propagate`](#sgp4_propagate).
- Estimate the slow drift caused by a planet's bulge: [`propagate_j2_secular`](#propagate_j2_secular).

**Who uses it**

- Mission planners choose burns that move a spacecraft to a new height ([`hohmann`](#hohmann), [`bielliptic`](#bielliptic)).
- Satellite operators predict passes and check that a satellite stays on track ([`propagate`](#propagate)).
- Astronomy students check their hand calculations of [orbital motion](https://en.wikipedia.org/wiki/Orbit) against a program.
- Remote-sensing engineers pick an orbit that crosses each place at the same Sun time ([`propagate_j2_secular`](#propagate_j2_secular)).

**Main topics**

- [Orbits](https://en.wikipedia.org/wiki/Orbit): the library models the path of one body around another.
- [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation): it links time to position along a path.
- [Orbital elements](https://en.wikipedia.org/wiki/Orbital_elements): six numbers describe a path, and the library converts between sets of them.
- [Lambert's problem](https://en.wikipedia.org/wiki/Lambert%27s_problem): it finds the path between two points in a set time.
- [Orbital maneuvers](https://en.wikipedia.org/wiki/Orbital_maneuver): burns change a path, and the library gives their size.
- [Orbital perturbation](https://en.wikipedia.org/wiki/Perturbation_(astronomy)): the planet's bulge slowly turns the orbit, which `propagate_j2_secular` estimates.
- [Simplified perturbations models](https://en.wikipedia.org/wiki/Simplified_perturbations_models): SGP4 predicts Earth satellites from [two-line element sets](https://en.wikipedia.org/wiki/Two-line_element_set).

Most calculations use gravity from one central body and ignore air resistance.

**Worked example**

Move a satellite from a circular orbit of <abbr title="The distance from the centre of the central body.">radius</abbr> 6678 km to one of radius 42164 km around Earth. Use `mu = 398600.4418` km^3/s^2 and call [`hohmann`](#hohmann) with `r1 = 6678.0`, `r2 = 42164.0` and `mu`.

The call returns `dv1` = 2.4257690283068585 km/s, `dv2` = 1.4668387152844524 km/s and `tof` = 18990.051838481286 s. The test `readme_example_hohmann` in `tests/doc_examples.rs` checks this result. The trip takes about 5.3 hours.

## Words to know

- **Orbit:** the path of one body under the pull of another body. [Read more](https://en.wikipedia.org/wiki/Orbit).
- **Two-body model:** a calculation that includes the gravity between two bodies only. [Read more](https://en.wikipedia.org/wiki/Two-body_problem).
- **Central body:** the planet, star, or other body that supplies the gravity in the calculation. [Read more](https://en.wikipedia.org/wiki/Primary_(astronomy)).
- **Frame:** the coordinate axes from which you measure position and motion. [Read more](https://en.wikipedia.org/wiki/Frame_of_reference).
- **Inertial frame:** a frame whose axes do not turn with the central body. [Read more](https://en.wikipedia.org/wiki/Inertial_frame_of_reference).
- **Vector:** three numbers that give an amount and a direction along the frame's axes. [Read more](https://en.wikipedia.org/wiki/Euclidean_vector).
- **Position:** the vector from the centre of the central body to the moving body. [Read more](https://en.wikipedia.org/wiki/Position_(geometry)).
- **Velocity:** the vector that gives speed and direction of motion. [Read more](https://en.wikipedia.org/wiki/Velocity).
- **State:** a position vector `r` and a velocity vector `v` in the same inertial frame. [Read more](https://en.wikipedia.org/wiki/Orbital_state_vectors).
- **Radius:** the distance from the centre of the central body. [Read more](https://en.wikipedia.org/wiki/Radius).
- **Radian (rad):** an angle unit in which one full turn is `2 pi`. [Read more](https://en.wikipedia.org/wiki/Radian).
- **Pi:** the circle constant, about 3.14159. [Read more](https://en.wikipedia.org/wiki/Pi).
- **Dimensionless:** a number with no physical unit. [Read more](https://en.wikipedia.org/wiki/Dimensionless_quantity).
- **Finite:** a number that is neither infinite nor the special value `NaN` (not a number). [Read more](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
- **Float:** a computer number with limited precision, here Rust `f32` or `f64`. [Read more](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
- **Overflow:** a calculation whose size exceeds what the selected number type can hold. [Read more](https://en.wikipedia.org/wiki/Arithmetic_overflow).
- **Conic:** a circle, ellipse, parabola, or hyperbola that can describe a two-body path. [Read more](https://en.wikipedia.org/wiki/Conic_section).
- **Ellipse:** a closed, oval path, which includes a circle as a special case. [Read more](https://en.wikipedia.org/wiki/Ellipse).
- **Parabola:** the open path at the boundary between a bound orbit and escape. [Read more](https://en.wikipedia.org/wiki/Parabolic_trajectory).
- **Hyperbola:** an open escape or approach path with more energy than a parabola. [Read more](https://en.wikipedia.org/wiki/Hyperbolic_trajectory).
- **Eccentricity (`e`):** the shape number, with `0` for a circle, less than `1` for an ellipse, `1` for a parabola, and greater than `1` for a hyperbola. [Read more](https://en.wikipedia.org/wiki/Orbital_eccentricity).
- **Periapsis:** the point on a path nearest the central body. [Read more](https://en.wikipedia.org/wiki/Apsis).
- **Apoapsis:** the point on a closed path farthest from the central body. [Read more](https://en.wikipedia.org/wiki/Apsis).
- **Asymptote:** a limiting direction that an open path approaches but does not reach at a finite distance. [Read more](https://en.wikipedia.org/wiki/Asymptote).
- **True anomaly (`nu`):** the angle from periapsis to the body's position in the orbit plane. [Read more](https://en.wikipedia.org/wiki/True_anomaly).
- **Eccentric anomaly (`E`):** an angle on a helper circle used to locate a point on an ellipse. [Read more](https://en.wikipedia.org/wiki/Eccentric_anomaly).
- **Hyperbolic anomaly (`H`):** a dimensionless coordinate used to locate a point on a hyperbola. [Read more](https://en.wikipedia.org/wiki/Hyperbolic_trajectory).
- **Mean anomaly (`M`):** a coordinate that advances at a constant rate with time in two-body motion. [Read more](https://en.wikipedia.org/wiki/Mean_anomaly).
- **Parabolic mean anomaly:** Barker's dimensionless time coordinate for a parabola. [Read more](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation).
- **Kepler's equation:** the relation between mean anomaly and eccentric or hyperbolic anomaly. [Read more](https://en.wikipedia.org/wiki/Kepler%27s_equation).
- **Barker's equation:** the relation between parabolic mean anomaly and true anomaly. [Read more](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation).
- **Mean motion:** the constant rate of the mean anomaly in two-body motion. [Read more](https://en.wikipedia.org/wiki/Mean_motion).
- **Semi-major axis (`a`):** half the longest width of an ellipse. [Read more](https://en.wikipedia.org/wiki/Semi-major_and_semi-minor_axes).
- **Semi-latus rectum (`p`):** an orbit size measured as the radius at a right angle from periapsis. [Read more](https://en.wikipedia.org/wiki/Conic_section#Conic_parameters).
- **Inclination (`i`):** the tilt of the orbit plane from the reference plane. [Read more](https://en.wikipedia.org/wiki/Orbital_inclination).
- **Ascending node:** the point where the body crosses the reference plane toward positive `z`. [Read more](https://en.wikipedia.org/wiki/Orbital_node).
- **Node longitude (`raan`):** the angle in the reference plane from positive `x` to the ascending node. [Read more](https://en.wikipedia.org/wiki/Longitude_of_the_ascending_node).
- **Periapsis argument (`argp`):** the angle in the orbit plane from the ascending node to periapsis. [Read more](https://en.wikipedia.org/wiki/Argument_of_periapsis).
- **Classical elements:** the six orbit coordinates `p`, `e`, `i`, `raan`, `argp`, and `nu`. [Read more](https://en.wikipedia.org/wiki/Orbital_elements).
- **Modified equinoctial elements:** the six orbit coordinates `p`, `f`, `g`, `h`, `k`, and `l`, which work smoothly for circular or untilted orbits. [Read more](https://en.wikipedia.org/wiki/Orbital_elements#Equinoctial_elements).
- **True longitude (`l`):** the sum of node longitude, periapsis argument, and true anomaly. [Read more](https://en.wikipedia.org/wiki/True_longitude).
- **Mean longitude:** the sum of node longitude, periapsis argument, and mean anomaly. [Read more](https://en.wikipedia.org/wiki/Mean_longitude).
- **Eccentric longitude:** the sum of node longitude, periapsis argument, and eccentric anomaly. [Read more](https://en.wikipedia.org/wiki/Eccentric_anomaly).
- **Delaunay coordinates:** three orbit size and tilt coordinates called actions, plus three angles, for an ellipse. [Read more](https://en.wikipedia.org/wiki/Orbital_elements#Delaunay_variables).
- **Gravitational parameter (`mu`):** the gravity strength used for the central body in the two-body model. [Read more](https://en.wikipedia.org/wiki/Standard_gravitational_parameter).
- **Angular momentum:** the vector that describes the size and direction of orbital motion about the centre. [Read more](https://en.wikipedia.org/wiki/Specific_relative_angular_momentum).
- **Universal anomaly (`chi`):** a helper coordinate that lets one time calculation handle every conic. [Read more](https://en.wikipedia.org/wiki/Universal_variable_formulation).
- **Stumpff functions:** two helper functions, `c2` and `c3`, used in universal-anomaly calculations. [Read more](https://en.wikipedia.org/wiki/Stumpff_function).
- **Propagation:** calculation of a later or earlier state from a known state. [Read more](https://en.wikipedia.org/wiki/Orbit_modeling).
- **Lambert transfer:** a path between two positions with a specified travel time. [Read more](https://en.wikipedia.org/wiki/Lambert%27s_problem).
- **Prograde / retrograde:** Lambert motion with respectively nonnegative / nonpositive `z` angular momentum. [Read more](https://en.wikipedia.org/wiki/Retrograde_and_prograde_motion).
- **Revolution:** one full trip around the central body. [Read more](https://en.wikipedia.org/wiki/Orbital_period).
- **Burn:** a short engine action treated as an instant change in velocity. [Read more](https://en.wikipedia.org/wiki/Orbital_maneuver).
- **Delta-v:** the change in velocity needed for a burn. [Read more](https://en.wikipedia.org/wiki/Delta-v).
- **Hohmann transfer:** a two-burn path between two circular orbits in the same plane. [Read more](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit).
- **Bi-elliptic transfer:** a three-burn path through two ellipses and an intermediate high point. [Read more](https://en.wikipedia.org/wiki/Bi-elliptic_transfer).
- **Phasing:** a temporary change of orbit period to change where a body meets another body. [Read more](https://en.wikipedia.org/wiki/Orbit_phasing).
- **J2:** a dimensionless gravity coefficient that describes the main effect of the central body's bulge. [Read more](https://en.wikipedia.org/wiki/Nodal_precession).
- **Secular rate:** an average change per unit time, without the changes within each orbit. [Read more](https://en.wikipedia.org/wiki/Secular_variation).
- **Sun-synchronous orbit:** an orbit whose plane turns at a rate chosen to follow the Sun's apparent motion. [Read more](https://en.wikipedia.org/wiki/Sun-synchronous_orbit).
- **Singularity:** a case where a chosen set of coordinates cannot describe a unique orientation. [Read more](https://en.wikipedia.org/wiki/Coordinate_singularity).
- **Newton steps:** repeated corrections used to solve an equation, with bounds here to keep the search safe. [Read more](https://en.wikipedia.org/wiki/Newton%27s_method).
- **Bisection:** a search that repeatedly divides an interval to keep the part that contains the answer. [Read more](https://en.wikipedia.org/wiki/Bisection_method).
- **Series:** a sum of terms used to calculate a function near a point. [Read more](https://en.wikipedia.org/wiki/Power_series).
- **Dot product:** multiplication of matching vector parts followed by their sum. [Read more](https://en.wikipedia.org/wiki/Dot_product).
- **Cross product:** a vector product that is perpendicular to both input vectors. [Read more](https://en.wikipedia.org/wiki/Cross_product).
- **Hyperbolic sine, cosine, and tangent:** mathematical functions used for open paths, with inverse functions that recover their arguments. [Read more](https://en.wikipedia.org/wiki/Hyperbolic_functions).
- **Natural logarithm:** the inverse of the exponential function with base about 2.71828. [Read more](https://en.wikipedia.org/wiki/Natural_logarithm).

- **Coordinate:** a number that describes a location, direction, or path property. [Read more](https://en.wikipedia.org/wiki/Coordinate_system).
- **Reference plane:** the plane from which orbit tilt and crossing angles are measured. [Read more](https://en.wikipedia.org/wiki/Plane_of_reference).
- **Equatorial:** in the central body's equator plane, here the reference plane. [Read more](https://en.wikipedia.org/wiki/Equatorial_orbit).
- **Mean elements:** orbit coordinates that describe average motion rather than changes within an orbit. [Read more](https://en.wikipedia.org/wiki/Orbital_elements).
- **Energy:** a measure of motion and gravity that helps distinguish a bound path from escape. [Read more](https://en.wikipedia.org/wiki/Specific_orbital_energy).
- **Lagrange coefficients:** helper numbers that combine the initial position and velocity into a later state. [Read more](https://en.wikipedia.org/wiki/Universal_variable_formulation).
- **Trigonometric functions:** functions such as sine and cosine that connect angles to direction components. [Read more](https://en.wikipedia.org/wiki/Trigonometric_functions).
- **Hypotenuse:** the longest side of a right triangle, calculated here from its two perpendicular sides. [Read more](https://en.wikipedia.org/wiki/Hypotenuse).
- **Quadrant:** one of four parts of a plane separated by its two axes. [Read more](https://en.wikipedia.org/wiki/Quadrant_(plane_geometry)).
- **Scalar:** a single number rather than a vector. [Read more](https://en.wikipedia.org/wiki/Scalar_(mathematics)).
- **Boolean:** a value that is either `true` or `false`. [Read more](https://en.wikipedia.org/wiki/Boolean_data_type).
- **Denominator:** the number below the division line in a fraction. [Read more](https://en.wikipedia.org/wiki/Fraction).
- **Reciprocal:** one divided by a number. [Read more](https://en.wikipedia.org/wiki/Multiplicative_inverse).
- **Pole:** an input location where a mathematical function grows without bound. [Read more](https://en.wikipedia.org/wiki/Pole_(complex_analysis)).

- **Cancellation:** loss of significant digits when nearly equal rounded values are subtracted. [Read more](https://en.wikipedia.org/wiki/Catastrophic_cancellation).
- **Underflow:** rounding of a very small result toward a subnormal value or zero. [Read more](https://en.wikipedia.org/wiki/Arithmetic_underflow).
- **Residual:** the difference between the two sides of the equation at a trial answer. [Read more](https://en.wikipedia.org/wiki/Errors_and_residuals).
- **Bracket:** an interval that contains a root, usually identified by opposite residual signs at its ends. [Read more](https://en.wikipedia.org/wiki/Root-finding_algorithms).
- **Root:** an input that makes an equation's residual zero. [Read more](https://en.wikipedia.org/wiki/Zero_of_a_function).
- **Epoch:** the reference time to which an element set belongs. [Read more](https://en.wikipedia.org/wiki/Epoch_(astronomy)).
- **TEME:** the true equator, mean equinox coordinate frame used for SGP4 position and velocity. [Read more](https://en.wikipedia.org/wiki/Earth-centered_inertial).
- **SGP4:** the simplified general perturbations model used here for near-Earth satellite predictions. [Read more](https://en.wikipedia.org/wiki/Simplified_perturbations_models).
- **SDP4:** the deep-space simplified perturbations model, which these calls do not implement. [Read more](https://en.wikipedia.org/wiki/Simplified_perturbations_models).
- **TLE:** a two-line element set containing satellite mean elements and their reference epoch. [Read more](https://en.wikipedia.org/wiki/Two-line_element_set).
- **Drag:** the slowing force associated with motion through the atmosphere. [Read more](https://en.wikipedia.org/wiki/Atmospheric_drag).
- **Chord:** the straight line between two positions on a path. [Read more](https://en.wikipedia.org/wiki/Chord_(geometry)).
- **Vis-viva relation:** the two-body equation connecting speed, radius, and semi-major axis. [Read more](https://en.wikipedia.org/wiki/Vis-viva_equation).
- **Golden-section search:** an interval search that locates a minimum by retaining the more promising subinterval. [Read more](https://en.wikipedia.org/wiki/Golden-section_search).
- **Izzo method and Lancaster-Blanchard time equation:** a formulation of Lambert's transfer problem that solves for a dimensionless path variable. [Read more](https://en.wikipedia.org/wiki/Lambert%27s_problem).
- **Rationalized difference:** an equivalent quotient used here to avoid subtracting nearly equal square roots. [Read more](https://en.wikipedia.org/wiki/Rationalisation_(mathematics)).
- **Inverse trigonometric functions:** operations that recover an angle from a sine, cosine, or tangent value, using a specified output interval. [Read more](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions).
- **Period:** the time for one complete orbit. [Read more](https://en.wikipedia.org/wiki/Orbital_period).
- **Subnormal value:** a float smaller in magnitude than the smallest normal positive value, with reduced relative precision. [Read more](https://en.wikipedia.org/wiki/Subnormal_number).
- **ASCII:** the character encoding used for the fixed-column satellite element text. [Read more](https://en.wikipedia.org/wiki/ASCII).
- **Checksum:** a short calculated value used to detect some text errors. [Read more](https://en.wikipedia.org/wiki/Checksum).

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


![Three left-to-right workflows: classical elements through state propagation, mean anomaly through ellipse position, and two-line elements through near-Earth prediction.](../images/function-call-map.svg)

**Drawing in words:** Each row shows values passed between calls, rather than internal calls made by the library. Other required inputs are omitted from the drawing; each function section lists them.

- From classical elements, [`classical_to_state`](#classical_to_state) returns a state. Pass it to [`propagate`](#propagate) with a time step and `mu`, then pass the returned state to [`state_to_classical`](#state_to_classical) with `mu` to recover elements.
- For an ellipse, [`eccentric_from_mean`](#eccentric_from_mean) converts mean anomaly to eccentric anomaly. [`true_from_eccentric`](#true_from_eccentric) converts that result to true anomaly; [`radius_at_true`](#radius_at_true) uses it with `p` and `e` to find the radius. Use the same eccentricity in these calls.
- For a near-Earth satellite, [`parse_tle`](#parse_tle) reads the two text lines. Pass its `Tle` to [`sgp4_init`](#sgp4_init) with gravity constants, then pass the model to [`sgp4_propagate`](#sgp4_propagate) with minutes from the element set's epoch. The result is a TEME state, with position in km and velocity in km/s; the model supports recovered periods below 225 minutes.

## Number types

- `name` takes `f64`.
- `name_f32` takes `f32` and rounds one time, at the result.
- `name_u` takes measured numbers: a value and a `std_dev` for each input.
- `name_ratio` takes integers and exact ratios. The result is exact when the inputs are exact ratios; the result is `f64` otherwise. A 64-bit integer that `f64` cannot hold is an error, not a rounded value.

The list of the forms of every function is in `docs/number-forms.tsv`.

Example, the plain form (`f64`) and the `f32` form of `eccentric_from_mean`:

```rust
use ricemath_orbit::kepler::eccentric_from_mean;

println!("{:?}", eccentric_from_mean(1.0_f64, 0.5));      // Ok(1.4987011335178484)
println!("{:?}", eccentric_from_mean(1.0_f32, 0.5_f32));  // Ok(1.4987011)
```

Example, the ratio form, where `(1, 2)` is the ratio 1/2:

```rust
use ricemath_orbit::kepler::eccentric_from_mean_ratio;

println!("{:?}", eccentric_from_mean_ratio((1_i64, 2_i64), (1_i64, 2_i64))); // Ok(0.887862211570866)
```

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

## Use the functions from Fortran

The Fortran module `ricemath_orbit` gives each function above a Fortran name that starts with `orbit_`, for example `orbit_true_from_eccentric`.
Each call asks the C library for the answer, so the numbers are the same as in the other languages.
The last arguments are an integer `status` and an optional `detail`.
A `status` of zero means success; any other value names the kind of error and the position of the bad argument.

```fortran
use ricemath_orbit
real(dp) :: nu
integer :: status
call orbit_true_from_eccentric(1.0_dp, 0.1_dp, nu, status)
```

The full example is `fortran/example/orbit_example.f90`. The page `fortran/README.md` explains how to build it.

**Fortran calls with a standard deviation for each input.**

The module `ricemath_orbit_measured` adds calls with the same names. Pass an `orbit_measured` value (a `value` and a `std_dev`, in the unit of the input; for a temperature, a difference) in place of each plain number, in the same order. The result is an `orbit_measured_out` with `value`, `std_dev` and a `note`. The optional `corr` is a correlation matrix (identity when you omit it). The optional `grad` receives the gradient of each output with respect to each input.

```fortran
use ricemath_orbit
use ricemath_orbit_measured
real(dp) :: nu
type(orbit_measured_out) :: out
integer :: status
! Plain call.
call orbit_true_from_eccentric(0.5_dp, 0.3_dp, nu, status)
! Same call with a standard deviation for each input.
call orbit_true_from_eccentric(orbit_measured(0.5_dp, 0.01_dp), orbit_measured(0.3_dp, 0.01_dp), out, status)
```

Read the note with `orbit_note_kind(out%note)` (`orbit_note_none`, `orbit_note_near_limit` or `orbit_note_unavailable`), `orbit_note_position(out%note)` (the input it names) and `orbit_note_text(out%note)` (a sentence). A `near_limit` note still returns a full result. When an output is unavailable, its note says why; the call returns an error only when no output is available. An invalid standard deviation returns an error that names `std_dev`.

Plain calls do not change: their results, result bits and errors are the same as before.

**COBOL: new test and calls.** Every function of the C library is a `CALL STATIC "rm_orbit_<name>"` in COBOL. These 29 now have a test against the reference files: `apsidal_period`, `classical_to_delaunay`, `cross`, `delaunay_to_classical`, `departure_delta_v`, `eccentric_longitude_from_mean`, `flight_path_angle`, `lambert_izzo`, `lambert_izzo_multi`, `lambert_min_energy`, `lambert_multi`, `lambert_parabolic_time`, `mean_longitude_from_true`, `nodal_period`, `norm`, `parse_tle`, `phasing`, `propagate_j2_secular`, `radius_at_true`, `rendezvous_phase_angle`, `sgp4_init`, `speed_at_true`, `sub`, `sun_synchronous_semi_major_axis`, `time_of_flight`, `tle_checksum`, `true_at_radius`, `true_at_time` and `true_longitude_from_mean`. Units and errors are the ones in the sections below. Example with `hohmann`, in `cobol/example/EXAMPLE.cob`: radii 7000 and 42164 km with `mu` 398600.4418 give a first burn of 2.336795 km/s, a second burn of 1.433931 km/s and a flight time of 19178.154205 s; a radius of -7000 gives kind 1 (`invalid_input`) and the field `r1`.

## Use the functions from COBOL

COBOL programs call the C library with `CALL STATIC "rm_orbit_<name>"`. Copy `RMORBIT-STATUS` and `RMORBIT-STRUCTS` from `cobol/copybooks`; pass numbers `BY VALUE` and result areas `BY REFERENCE`, and finish with the error-detail area. The returned status is zero on success.

```cobol
CALL STATIC "rm_orbit_true_from_eccentric" USING BY VALUE
   ANOMALY ECC BY REFERENCE PLAIN-OUT RM-ORBIT-ERROR-DETAIL
   RETURNING PLAIN-ST
```

**COBOL calls with a standard deviation for each input.**

The copybook `RMORBIT-U-CALLS` adds one paragraph for each function, named like the function with `-U` at the end, for example `TRUE-FROM-ECCENTRIC-U`. It calls the C `_propagate` function with arrays passed by reference. Put the values in `U-VALUE(1)`, `U-STD-DEV(1)` and so on, in the same order as the plain arguments (the data items are in `RMORBIT-U-DATA`). Set `U-USE-CORR` to 1 and fill `U-CORR` (row by row) to give a correlation; with 0 the inputs are independent. The results are `U-OUT-VALUE`, `U-OUT-STD-DEV`, `U-OUT-NOTE` for each output and `U-OUT-GRAD` (one row for each output), and `U-STATUS`.

```cobol
*> Plain call.
CALL STATIC "rm_orbit_true_from_eccentric" USING BY VALUE
   ANOMALY ECC BY REFERENCE PLAIN-OUT RM-ORBIT-ERROR-DETAIL
   RETURNING PLAIN-ST
*> Same call with a standard deviation for each input.
MOVE 0.5 TO U-VALUE(1)
MOVE 0.3 TO U-VALUE(2)
MOVE 0.01 TO U-STD-DEV(1) U-STD-DEV(2)
MOVE 0 TO U-USE-CORR
PERFORM TRUE-FROM-ECCENTRIC-U
```

Read the note of an output with `MOVE U-OUT-NOTE(1) TO U-NOTE-ARG` and `PERFORM RM-NOTE-TEXT-U`. Then `U-NOTE-KIND` is `U-NOTE-NEAR-LIMIT` or `U-NOTE-UNAVAILABLE`, `U-NOTE-POSITION` is the input it names (counted from one) and `U-NOTE-TEXT` is the text. A `near_limit` note still returns a full result with a zero status. The full example is `cobol/example/UEXAMPLE.cob`; `cobol/README.md` explains how to build it.

Plain calls do not change: their results, result bits and errors are the same as before.

## Convert positions on a path

### true_from_eccentric

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

**More detail:** The helper-circle angle and true anomaly locate the same point on an ellipse, but measure it from different centres. A [half-angle correction](https://en.wikipedia.org/wiki/Trigonometric_identities#Half-angle_formulae) converts between them without losing full turns or subtracting nearly equal terms near a parabola.

**How it fits:** Use [`eccentric_from_mean`](#eccentric_from_mean) first when the starting information is time, or [`eccentric_from_true`](#eccentric_from_true) to reverse this conversion.

**Inputs:**

- `eccentric_anomaly`: eccentric anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** True anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses a half-angle correction that stays accurate near a parabola.

**Uncertain form:** `true_from_eccentric_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite angle; 0 <= e < 1; turns retained. Corners and jumps: No internal branch; smooth including e=0. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [true_from_eccentric method](../methods/anomaly.md#true_from_eccentric); complete.

### eccentric_from_true

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

**More detail:** The result locates the same point on the helper circle used to describe an ellipse. The inverse [half-angle correction](https://en.wikipedia.org/wiki/Trigonometric_identities#Half-angle_formulae) keeps full turns and avoids cancellation as eccentricity approaches the parabolic boundary.

**How it fits:** Pass the result to [`mean_from_eccentric`](#mean_from_eccentric) for a time coordinate, or use [`true_from_eccentric`](#true_from_eccentric) to reverse the conversion.

**Inputs:**

- `true_anomaly`: true anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Eccentric anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses the inverse half-angle correction.

**Uncertain form:** `eccentric_from_true_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite angle; 0 <= e < 1; turns retained. Corners and jumps: No internal branch; smooth including e=0. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [eccentric_from_true method](../methods/anomaly.md#eccentric_from_true); complete.

### mean_from_eccentric

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

**More detail:** The result is the time coordinate obtained by subtracting eccentricity times the sine of the helper angle from that angle. This is [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation); a series evaluates the small difference accurately near zero and the parabolic boundary.

**How it fits:** Start with [`eccentric_from_true`](#eccentric_from_true) if you know true anomaly; [`eccentric_from_mean`](#eccentric_from_mean) solves the inverse problem.

**Inputs:**

- `eccentric_anomaly`: eccentric anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Elliptic mean anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Evaluates [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) with a series near zero.

**Uncertain form:** `mean_from_eccentric_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite E; 0 <= e < 1. Corners and jumps: A: E=±1, ten-term residual series. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [mean_from_eccentric method](../methods/anomaly.md#mean_from_eccentric); complete.

### true_from_hyperbolic

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

**More detail:** The result measures direction from periapsis on the physical branch of a hyperbola. Hyperbolic half-angle functions map the helper coordinate toward the asymptotes, where rounding can limit the angular distinction between very distant points.

**How it fits:** Use [`hyperbolic_from_mean`](#hyperbolic_from_mean) first to start from time, or [`hyperbolic_from_true`](#hyperbolic_from_true) to reverse this conversion.

**Inputs:**

- `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** True anomaly in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses hyperbolic half-angle functions.

**Uncertain form:** `true_from_hyperbolic_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite H; e > 1. Corners and jumps: No internal branch; asymptote approached only at infinite H. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [true_from_hyperbolic method](../methods/anomaly.md#true_from_hyperbolic); complete.

### hyperbolic_from_true

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

**More detail:** The result is the helper coordinate used to measure progress along a hyperbola. The inverse half-angle relation requires a direction strictly between the asymptotes; at an asymptote there is no finite helper coordinate.

**How it fits:** Pass the result to [`mean_from_hyperbolic`](#mean_from_hyperbolic) for a time coordinate; [`true_from_hyperbolic`](#true_from_hyperbolic) reverses this conversion.

**Inputs:**

- `true_anomaly`: true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic anomaly.

**It fails when:** An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted.

**Method:** Uses the inverse hyperbolic half-angle relation.

**Uncertain form:** `hyperbolic_from_true_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite nu; e > 1; abs(nu) < pi and abs(sqrt((e-1)/(e+1))*tan(nu/2)) < 1. Corners and jumps: D: hyperbolic asymptote; domain edge. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [hyperbolic_from_true method](../methods/anomaly.md#hyperbolic_from_true); complete.

### mean_from_hyperbolic

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

**More detail:** The result is eccentricity times the hyperbolic sine of the helper coordinate, minus that coordinate. This hyperbolic form of [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) uses a series near zero to avoid cancellation; large helper coordinates can overflow.

**How it fits:** Use [`hyperbolic_from_true`](#hyperbolic_from_true) first if you know direction, or [`hyperbolic_from_mean`](#hyperbolic_from_mean) for the inverse calculation.

**Inputs:**

- `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic mean anomaly.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

**Uncertain form:** `mean_from_hyperbolic_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite H; e > 1. Corners and jumps: A: H=±1, ten-term residual series. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [mean_from_hyperbolic method](../methods/anomaly.md#mean_from_hyperbolic); complete.

## Find a position from time

### eccentric_from_mean

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

**More detail:** The result is the helper-circle angle whose [Kepler equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) matches the supplied mean anomaly. Bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) solve the equation with a stable residual and preserve complete turns for elliptic motion.

**How it fits:** Pass the result to [`true_from_eccentric`](#true_from_eccentric), or use [`true_from_mean`](#true_from_mean) to combine both operations.

**Inputs:**

- `mean_anomaly`: elliptic mean anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Eccentric anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Solves [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) with bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method).

**Uncertain form:** `eccentric_from_mean_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite M; 0 <= e < 1; finite output. Corners and jumps: I: e=0, reduced M=0 and ±pi, turn reduction, cubic bracket and safeguarded Newton; inherits A. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [eccentric_from_mean method](../methods/kepler.md#eccentric_from_mean); complete.

### hyperbolic_from_mean

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

**More detail:** The result is the hyperbolic helper coordinate whose [Kepler equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) matches the supplied mean anomaly. Bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) use a stable residual, with opposite mean anomalies giving opposite helper coordinates.

**How it fits:** Pass the result to [`true_from_hyperbolic`](#true_from_hyperbolic), or use [`true_from_mean`](#true_from_mean) to obtain direction directly.

**Inputs:**

- `mean_anomaly`: dimensionless hyperbolic mean anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic anomaly.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Solves the hyperbolic [Kepler equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) with bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method).

**Uncertain form:** `hyperbolic_from_mean_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite M; e > 1; finite output. Corners and jumps: I: M=0, minimum of linear/cubic/asinh brackets and safeguarded Newton; inherits A. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [hyperbolic_from_mean method](../methods/kepler.md#hyperbolic_from_mean); complete.

### true_from_parabolic_mean

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

**More detail:** The result is the direction corresponding to the dimensionless time coordinate in [Barker's equation](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation). Inverse hyperbolic functions solve its cubic for the tangent of half the direction angle, without an iterative root search.

**How it fits:** Use [`parabolic_mean_from_true`](#parabolic_mean_from_true) to reverse the conversion, or [`true_from_mean`](#true_from_mean) when eccentricity selects the path shape.

**Inputs:**

- `mean_anomaly`: dimensionless parabolic mean anomaly from Barker's equation; any finite value.

**Result:** True anomaly in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Solves [Barker](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation)'s cubic relation with inverse hyperbolic functions.

**Uncertain form:** `true_from_parabolic_mean_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite M; finite intermediate 3*M/2 and output. Corners and jumps: No internal branch; smooth at M=0. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [true_from_parabolic_mean method](../methods/kepler.md#true_from_parabolic_mean); complete.

### parabolic_mean_from_true

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

**More detail:** The result is the tangent of half the direction angle plus one third of its cube, as in [Barker's equation](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation). Directions must stay inside the parabolic asymptote, and the time coordinate can overflow as the direction approaches it.

**How it fits:** Use [`true_from_parabolic_mean`](#true_from_parabolic_mean) for the inverse, or [`time_of_flight`](#time_of_flight) to convert two directions into elapsed time.

**Inputs:**

- `true_anomaly`: true anomaly, with magnitude less than mathematical pi in rad; any finite value.

**Result:** Dimensionless parabolic mean anomaly.

**It fails when:** The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside.

**Method:** Evaluates [Barker's equation](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation) from the tangent of half the angle.

**Uncertain form:** `parabolic_mean_from_true_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite nu; abs(nu) < real pi; finite output; f64 PI inside, f32 PI outside. Corners and jumps: D: ±pi domain edges; absolute value/sign restoration is smooth at zero. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [parabolic_mean_from_true method](../methods/kepler.md#parabolic_mean_from_true); complete.

### true_from_mean

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

**More detail:** Eccentricity selects the elliptic, parabolic, or hyperbolic time relation, then the result gives direction from periapsis. [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) handles ellipses and hyperbolas, while [Barker's equation](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation) supplies the distinct parabolic time coordinate.

**How it fits:** Use [`true_at_time`](#true_at_time) when the input is elapsed time rather than mean anomaly, or [`eccentric_from_mean`](#eccentric_from_mean) when you need the elliptic helper angle.

**Inputs:**

- `mean_anomaly`: finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola.
- `e`: dimensionless eccentricity; finite and at least zero.

**Result:** True anomaly in rad; full turns are retained for an ellipse.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

**Uncertain form:** `true_from_mean_u` and `true_from_mean_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite M; e >= 0; conic-specific M convention. Corners and jumps: E: e=1 regime changes; inherits I and A. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [true_from_mean method](../methods/kepler.md#true_from_mean); complete.

### time_of_flight

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

**More detail:** The result divides the difference between endpoint mean anomalies by the rate at which that coordinate advances. Elliptic motion returns the next forward passage within one period, while open paths retain the sign of the travel time.

**How it fits:** Use [`true_at_time`](#true_at_time) for the inverse question, or [`propagate`](#propagate) when you need position and velocity together.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu1`: starting true anomaly in rad; any finite value.
- `nu2`: ending true anomaly in rad; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Time in `t`; in `[0, period)` for an ellipse, and signed for an open path.

**It fails when:** An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite.

**Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

**Uncertain form:** `time_of_flight_u` and `time_of_flight_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: p,mu > 0; e >= 0; finite nu1,nu2; open-conic angles within asymptotes. Corners and jumps: T: e=1; abs(1-e)=1/64; abs((1-e)/(1+e))*tan(nu/2)^2=1/16; ellipse time wraps at each period; inherits A and I. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [time_of_flight method](../methods/kepler.md#time_of_flight); complete.

### true_at_time

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

**More detail:** The calculation advances the initial mean anomaly by mean motion times elapsed time, then solves [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) or [Barker's equation](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation). Negative time moves backward, and the returned direction is wrapped to the stated angle interval.

**How it fits:** Use [`time_of_flight`](#time_of_flight) to find elapsed time from two directions, or [`radius_at_true`](#radius_at_true) to find the resulting distance.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu0`: starting true anomaly in rad; any finite value.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** True anomaly in `(-pi, pi]` rad.

**It fails when:** An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails.

**Method:** Advances mean anomaly with time and solves for true anomaly.

**Uncertain form:** `true_at_time_u` and `true_at_time_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: p,mu > 0; e >= 0; finite nu0,dt; open-conic initial angle within asymptotes. Corners and jumps: W: output ±pi; T: e=1 (continuous physical time); inherits A, I and E with rescaled mean. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [true_at_time method](../methods/kepler.md#true_at_time); complete.

## Move a state through time

### universal_anomaly

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

**More detail:** The result is the shared path coordinate used by the [universal variable formulation](https://en.wikipedia.org/wiki/Universal_variable_formulation) for every conic. The solver widens a bracket around the time-equation root and bounds its [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method); zero elapsed time gives zero anomaly.

**How it fits:** Use [`propagate`](#propagate) for a complete state calculation, or evaluate [`stumpff_c2`](#stumpff_c2) and [`stumpff_c3`](#stumpff_c3) when assembling the coefficients yourself.

**Inputs:**

- `r0`: starting radius in `L`; finite and greater than zero.
- `rv0`: starting position dot velocity in `L^2/t`; any finite value.
- `alpha`: reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Universal anomaly `chi` in `sqrt(L)`.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Solves the universal [Kepler equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) with a widening interval and bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method).

**Uncertain form:** `universal_anomaly_u` and `universal_anomaly_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: r0,mu > 0; finite rv0,alpha,dt; bracket/residual representable. Corners and jumps: U: dt=0; doubling bracket, safeguarded Newton, 2-epsilon step/bracket and 256-epsilon cycle stops; inherits S,L. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [universal_anomaly method](../methods/propagate.md#universal_anomaly); complete.

### propagate

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

**More detail:** The result combines the initial position and velocity with [Lagrange coefficients](https://en.wikipedia.org/wiki/Universal_variable_formulation) from the universal anomaly. This two-body calculation handles every conic and signed time steps; a zero step preserves the input bits, and the stable time coefficient avoids a subtractive loss of accuracy.

**How it fits:** Use [`classical_to_state`](#classical_to_state) first when starting from elements, then [`state_to_classical`](#state_to_classical) to interpret the result; [`propagate_j2_secular`](#propagate_j2_secular) estimates average bulge effects.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`, in the input frame.

**It fails when:** An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails.

**Method:** Uses the universal anomaly and [Lagrange position and velocity coefficients](https://en.wikipedia.org/wiki/Orbit_determination).

**Uncertain form:** none. This function takes plain numbers only (array fields in State input).

**Sources:** [propagate method](../methods/propagate.md#propagate); complete.

### propagate_j2_secular

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

**More detail:** The result advances node, periapsis, and mean anomaly using first-order [J2 precession](https://en.wikipedia.org/wiki/Nodal_precession), then solves [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation). It keeps orbit size, shape, and tilt fixed, so it describes elliptic mean elements and omits changes within each orbit.

**How it fits:** Use [`j2_rates`](#j2_rates) to inspect the rates alone, or [`propagate`](#propagate) for an unperturbed state calculation.

**Inputs:**

- `elements`: elliptic classical input, with the fields and limits above.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value.
- `r_eq`: central body equatorial radius in `L`; finite and greater than zero.

**Result:** Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation).

**Uncertain form:** `propagate_j2_secular_u` and `propagate_j2_secular_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite Classical fields,dt,j2; p,mu,r_eq > 0; 0 <= e < 1; 0 <= i <= f64 pi. Corners and jumps: W: raan,argp [0,2pi), nu (-pi,pi]; H: angle reduction changes at abs(angle)>1/epsilon; inherits A,I. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [propagate_j2_secular method](../methods/propagate.md#propagate_j2_secular); complete.

## Describe the same path in other coordinates

### classical_to_state

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

**More detail:** The calculation builds radial and sideways motion in the orbit plane, then rotates both into the reference frame. Using the semi-latus rectum for size keeps parabolic inputs valid as well as elliptic and hyperbolic ones, provided the chosen direction has a positive radius denominator.

**How it fits:** Use [`state_to_classical`](#state_to_classical) for the reverse conversion, or pass the state to [`propagate`](#propagate) to advance it in time.

**Inputs:**

- `elements`: classical input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`.

**It fails when:** An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite.

**Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

**Uncertain form:** `classical_to_state_u` and `classical_to_state_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite Classical fields; p,mu > 0; e >= 0; 0 <= i <= f64 pi; 1+e*cos(nu)>0; open-conic abs(nu)<pi. Corners and jumps: No internal branch; D: physical conic boundary. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [classical_to_state method](../methods/classical.md#classical_to_state); complete.

### state_to_classical

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

**More detail:** Angular momentum sets the orbit plane, while the eccentricity vector sets its shape and periapsis direction. The calculation uses a two-argument arctangent for tilt, which avoids the loss of accuracy of inverse cosine near an equatorial plane; circular and equatorial cases use the stated angle conventions.

**How it fits:** Use [`classical_to_state`](#classical_to_state) to rebuild a state, or [`state_to_equinoctial`](#state_to_equinoctial) to avoid ambiguous classical orientation angles.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Classical elements with the units and principal angle ranges above.

**It fails when:** An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite.

**Method:** Uses angular momentum and the eccentricity vector.

**Uncertain form:** none. This function takes plain numbers only (array fields in State input).

**Sources:** [state_to_classical method](../methods/classical.md#state_to_classical); complete.

### equinoctial_to_state

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

**More detail:** The calculation builds two axes in the equinoctial orbit plane and combines their position and velocity components. Shape and tilt coordinate pairs avoid separate periapsis and node angles, while a nonpositive radius denominator still has no physical state.

**How it fits:** Use [`state_to_equinoctial`](#state_to_equinoctial) for the reverse map, then [`propagate`](#propagate) when you need to move the resulting state.

**Inputs:**

- `elements`: equinoctial input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`.

**It fails when:** An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite.

**Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

**Uncertain form:** `equinoctial_to_state_u` and `equinoctial_to_state_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite fields; p,mu > 0; 1+f*cos(l)+g*sin(l)>0. Corners and jumps: No internal branch; D: zero radial denominator. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [equinoctial_to_state method](../methods/equinoctial.md#equinoctial_to_state); complete.

### state_to_equinoctial

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

**More detail:** Angular momentum defines an equinoctial frame, and projections into that frame recover shape and true longitude. The coordinates remain useful at zero eccentricity and zero inclination, but the exactly retrograde equatorial plane is singular.

**How it fits:** Use [`equinoctial_to_state`](#equinoctial_to_state) to rebuild a state, or [`state_to_classical`](#state_to_classical) when you need familiar orientation angles.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad.

**It fails when:** An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite.

**Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

**Uncertain form:** none. This function takes plain numbers only (array fields in State input).

**Sources:** [state_to_equinoctial method](../methods/equinoctial.md#state_to_equinoctial); complete.

### classical_to_equinoctial

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

**More detail:** The result stores eccentricity as a pair of components directed by the combined periapsis and node angle. A second pair uses the tangent of half the inclination, so exactly retrograde inclination is excluded even though circular and untilted orbits remain usable.

**How it fits:** Use [`equinoctial_to_classical`](#equinoctial_to_classical) for the inverse, or [`equinoctial_to_state`](#equinoctial_to_state) for position and velocity.

**Inputs:**

- `elements`: classical input, with the fields and limits above.

**Result:** Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

**Uncertain form:** `classical_to_equinoctial_u` and `classical_to_equinoctial_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite fields; p > 0; e >= 0; 0 <= i <= f64 pi; finite converted fields. Corners and jumps: W: true longitude [0,2pi); D: retrograde i=pi singularity. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [classical_to_equinoctial method](../methods/equinoctial.md#classical_to_equinoctial); complete.

### equinoctial_to_classical

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

**More detail:** Lengths of the shape and tilt pairs recover eccentricity and inclination, while their directions recover the orientation angles. Circular and untilted cases use fixed conventions because some of those angles have no unique physical meaning.

**How it fits:** Use [`classical_to_equinoctial`](#classical_to_equinoctial) for the reverse map, or [`classical_to_state`](#classical_to_state) to build a state.

**Inputs:**

- `elements`: equinoctial input, with the fields and limits above.

**Result:** Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

**Uncertain form:** `equinoctial_to_classical_u` and `equinoctial_to_classical_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite fields; p > 0; finite hypot(f,g),hypot(h,k). Corners and jumps: V: e=0 sets periapsis longitude=0; h=k=0 sets raan=0; W: angles wrap; no unique derivative at circular/equatorial origin. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [equinoctial_to_classical method](../methods/equinoctial.md#equinoctial_to_classical); complete.

### classical_to_delaunay

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

**More detail:** The result contains [Delaunay actions and angles](https://en.wikipedia.org/wiki/Orbital_elements#Delaunay_variables), with actions formed from orbit size, angular momentum, and its reference-axis component. Only elliptic inputs are supported, and the supplied orientation angles remain present even in circular or equatorial cases.

**How it fits:** Use [`delaunay_to_classical`](#delaunay_to_classical) to return to the classical description, or [`classical_to_state`](#classical_to_state) when a state is needed instead.

**Inputs:**

- `elements`: elliptic classical input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

**Uncertain form:** `classical_to_delaunay_u` and `classical_to_delaunay_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite Classical fields; p,mu > 0; 0 <= e < 1; 0 <= i <= f64 pi. Corners and jumps: No angle wrap; inherits A through eccentric anomaly. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [classical_to_delaunay method](../methods/classical.md#classical_to_delaunay); complete.

### delaunay_to_classical

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

**More detail:** Ratios of the [Delaunay actions](https://en.wikipedia.org/wiki/Orbital_elements#Delaunay_variables) recover eccentricity and inclination, and [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) converts mean anomaly into direction. The action ordering enforces an ellipse and bounds the reference-axis angular momentum by the total angular momentum.

**How it fits:** Use [`classical_to_delaunay`](#classical_to_delaunay) for the inverse, then [`classical_to_state`](#classical_to_state) if you need position and velocity.

**Inputs:**

- `d.big_l`: first action in `L^2/t`; finite and positive.
- `d.big_g`: angular momentum action in `L^2/t`; finite in `(0, d.big_l]`.
- `d.big_h`: action along `z` in `L^2/t`; finite in `[-d.big_g, d.big_g]`.
- `d.l`, `d.g`, `d.h`: mean anomaly, periapsis argument, and node longitude in rad; any finite values.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained.

**It fails when:** An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails.

**Method:** Recovers eccentricity and inclination from action ratios, then solves [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation).

**Uncertain form:** `delaunay_to_classical_u` and `delaunay_to_classical_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite fields; L > 0; 0 < G <= L; abs(H) <= G; mu > 0; computed e<1,p>0. Corners and jumps: D: action boundaries; abs(H) factorization agrees across H=0; inherits I. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [delaunay_to_classical method](../methods/classical.md#delaunay_to_classical); complete.

## Find local distance, speed, and direction

### flight_path_angle

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

**More detail:** The result is the angle between the velocity and the local direction perpendicular to the radius in the orbit plane. A two-argument arctangent compares radial and sideways velocity factors, keeping the sign of inward or outward motion on the physical branch.

**How it fits:** Use [`speed_at_true`](#speed_at_true) for the velocity magnitude, or [`radius_at_true`](#radius_at_true) for the distance at the same direction.

**Inputs:**

- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.

**Result:** Flight-path angle in rad; positive for motion away from the centre.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

**Uncertain form:** `flight_path_angle_u` and `flight_path_angle_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: e >= 0; finite nu; 1+e*cos(nu) > 0. Corners and jumps: No internal branch; D: conic asymptote domain edge. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [flight_path_angle method](../methods/classical.md#flight_path_angle); complete.

### radius_at_true

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

**More detail:** The result is the semi-latus rectum divided by one plus eccentricity times the cosine of true anomaly. This conic relation needs a positive denominator, which excludes locations at or beyond an open path's asymptote.

**How it fits:** Use [`true_at_radius`](#true_at_radius) to find a direction for a chosen radius, or [`speed_at_true`](#speed_at_true) to add speed at that location.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.

**Result:** Radius in `L`, measured from the centre rather than the surface.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Method:** Evaluates the conic radius relation.

**Uncertain form:** `radius_at_true_u` and `radius_at_true_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: p > 0; e >= 0; finite nu; 1+e*cos(nu) > 0. Corners and jumps: No internal branch; D: conic asymptote domain edge. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [radius_at_true method](../methods/classical.md#radius_at_true); complete.

### speed_at_true

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

**More detail:** Radial and sideways velocity factors determine speed at the chosen direction on the conic. A scaled hypotenuse combines those factors without first squaring large components, although the final speed must still fit the selected type.

**How it fits:** Use [`flight_path_angle`](#flight_path_angle) for the motion direction relative to the local sideways direction, or [`classical_to_state`](#classical_to_state) for the full velocity vector.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Speed in `L/t`.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

**Uncertain form:** `speed_at_true_u` and `speed_at_true_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: p,mu > 0; e >= 0; finite nu; 1+e*cos(nu) > 0. Corners and jumps: No internal branch; D: conic asymptote domain edge. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [speed_at_true method](../methods/classical.md#speed_at_true); complete.

### true_at_radius

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

**More detail:** The result inverts the conic radius relation with inverse cosine and selects its nonnegative, outward branch. A circle cannot supply a unique crossing angle, and a radius outside the reachable part of the path has no result.

**How it fits:** Use [`radius_at_true`](#radius_at_true) to check the returned crossing, or [`time_of_flight`](#time_of_flight) to schedule travel to it.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `r`: required radius in `L`; finite and greater than zero.

**Result:** Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing.

**It fails when:** An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite.

**Method:** Inverts the conic radius relation with inverse cosine.

**Uncertain form:** `true_at_radius_u` and `true_at_radius_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: p,r > 0; e >= 0; abs((p/r-1)/e) <= 1 when e > 0; e=0 requires r=p. Corners and jumps: R: e=0 circular convention; acos endpoints are domain edges. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [true_at_radius method](../methods/classical.md#true_at_radius); complete.

## Convert equinoctial longitudes

### mean_longitude_from_true

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

**More detail:** The calculation first recovers eccentric longitude, then subtracts the shape-dependent sine and cosine correction in the longitude form of [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation). Elliptic shape components avoid a separate periapsis angle, and full turns remain in the result.

**How it fits:** Use [`true_longitude_from_mean`](#true_longitude_from_mean) for the inverse, or [`eccentric_longitude_from_mean`](#eccentric_longitude_from_mean) when you need the intermediate longitude.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `true_longitude`: true longitude in rad; any finite value.

**Result:** Mean longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, or the shape is not elliptic.

**Method:** Converts true to eccentric longitude and evaluates the longitude form of [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation).

**Uncertain form:** `mean_longitude_from_true_u` and `mean_longitude_from_true_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite f,g,longitude; hypot(f,g) < 1. Corners and jumps: Q: circular e=0 shortcut, W: [0,2pi) input/output wraps. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [mean_longitude_from_true method](../methods/equinoctial.md#mean_longitude_from_true); complete.

### eccentric_longitude_from_mean

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

**More detail:** The result is the helper-circle longitude that satisfies the equinoctial form of [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation). Bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) solve for elliptic shape components and retain full turns from the mean longitude.

**How it fits:** Use [`true_longitude_from_mean`](#true_longitude_from_mean) for the final position direction, or [`mean_longitude_from_true`](#mean_longitude_from_true) to return from true longitude to time.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `mean_longitude`: mean longitude in rad; any finite value.

**Result:** Eccentric longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

**Method:** Solves the longitude form of [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) with bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method).

**Uncertain form:** `eccentric_longitude_from_mean_u` and `eccentric_longitude_from_mean_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite f,g,longitude; hypot(f,g) < 1. Corners and jumps: Q: circular shortcut; W: [0,2pi) wraps; I: safeguarded Newton with 2-epsilon step and 100 iterations. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [eccentric_longitude_from_mean method](../methods/equinoctial.md#eccentric_longitude_from_mean); complete.

### true_longitude_from_mean

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

**More detail:** The calculation solves for eccentric longitude, then applies a half-angle correction to recover the actual position direction. This keeps full turns and handles circular ellipses without assigning a separate periapsis direction.

**How it fits:** Use [`eccentric_longitude_from_mean`](#eccentric_longitude_from_mean) for the intermediate answer, or [`mean_longitude_from_true`](#mean_longitude_from_true) for the reverse map.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `mean_longitude`: mean longitude in rad; any finite value.

**Result:** True longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

**Method:** Solves for eccentric longitude and applies a half-angle correction.

**Uncertain form:** `true_longitude_from_mean_u` and `true_longitude_from_mean_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite f,g,longitude; hypot(f,g) < 1. Corners and jumps: Q: circular shortcut; W: [0,2pi) wrap; inherits I. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [true_longitude_from_mean method](../methods/equinoctial.md#true_longitude_from_mean); complete.

## Plan travel between two positions

### lambert

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

**More detail:** The result gives the two endpoint velocities for [Lambert's problem](https://en.wikipedia.org/wiki/Lambert%27s_problem), rather than an engine burn magnitude. A universal-variable time equation selects a transfer with no full revolution; collinear endpoints cannot define the required transfer plane.

**How it fits:** Use [`propagate`](#propagate) to follow the departure state, or [`lambert_multi`](#lambert_multi) for complete revolutions and [`lambert_izzo`](#lambert_izzo) for an alternative solver.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish.

**Method:** Solves the universal-variable time equation in an interval below the first full revolution.

**Uncertain form:** none. This function takes plain numbers only (array inputs; transfer solver).

**Sources:** [lambert method](../methods/lambert.md#lambert); gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.

### lambert_multi

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

**More detail:** For a chosen revolution count, [bisection](https://en.wikipedia.org/wiki/Bisection_method) locates the minimum of the universal-variable travel-time curve and then the requested root. The two branches meet at the minimum time, and a shorter requested time has no solution in that revolution interval.

**How it fits:** Use [`lambert`](#lambert) for zero revolutions, or [`lambert_izzo_multi`](#lambert_izzo_multi) for an alternative time equation.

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

**Uncertain form:** none. This function takes plain numbers only (array inputs; transfer solver).

**Sources:** [lambert_multi method](../methods/lambert.md#lambert_multi); gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.

### lambert_izzo

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

**More detail:** The [Izzo method for Lambert's problem](https://en.wikipedia.org/wiki/Lambert%27s_problem) solves the Lancaster-Blanchard time equation for a dimensionless path variable, then reconstructs radial and sideways endpoint velocities. A bracketed root search selects a zero-revolution transfer, with reduced accuracy near the parabolic case where elliptic time terms cancel.

**How it fits:** Compare with [`lambert`](#lambert) for the universal-variable formulation, or use [`lambert_izzo_multi`](#lambert_izzo_multi) for full revolutions.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite.

**Method:** Izzo's root search on the [Lancaster-Blanchard](https://en.wikipedia.org/wiki/Lambert%27s_problem) time equation.

**Uncertain form:** none. This function takes plain numbers only (array inputs; transfer solver).

**Sources:** [lambert_izzo method](../methods/lambert_izzo.md#lambert_izzo); gap: no source was read: the paper is named with locator missing.

### lambert_izzo_multi

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

**More detail:** The [Izzo method for Lambert's problem](https://en.wikipedia.org/wiki/Lambert%27s_problem) uses a [golden-section search](https://en.wikipedia.org/wiki/Golden-section_search) to find the minimum travel time, then [bisection](https://en.wikipedia.org/wiki/Bisection_method) selects the requested side. Both branches meet at that minimum, and zero revolutions delegate to the single-transfer solver.

**How it fits:** Use [`lambert_izzo`](#lambert_izzo) for no full revolution, or [`lambert_multi`](#lambert_multi) to compare the universal-variable solver.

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

**Uncertain form:** none. This function takes plain numbers only (array inputs; transfer solver).

**Sources:** [lambert_izzo_multi method](../methods/lambert_izzo.md#lambert_izzo_multi); gap: no source was read: the paper is named with locator missing.

### lambert_min_energy

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

**More detail:** Endpoint radii and chord length set the smallest semi-major axis of an ellipse connecting the positions. The result pairs that axis with its travel time for the selected direction; it minimizes orbital energy rather than the sum of engine burns.

**How it fits:** Pass a chosen flight time to [`lambert`](#lambert) to obtain velocities, or compare with [`lambert_parabolic_time`](#lambert_parabolic_time) at the escape boundary.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

**Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

**Uncertain form:** none. This function takes plain numbers only (array inputs; transfer solver).

**Sources:** [lambert_min_energy method](../methods/lambert.md#lambert_min_energy); complete.

### lambert_parabolic_time

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

**More detail:** The result is the travel time for a parabolic transfer with the selected endpoint geometry and direction. Factoring the difference of cubes in the endpoint relation avoids subtracting nearly equal cube terms.

**How it fits:** Compare with [`lambert_min_energy`](#lambert_min_energy), or supply the time to [`lambert`](#lambert) when you need endpoint velocities.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** Parabolic transfer time in `t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

**Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

**Uncertain form:** none. This function takes plain numbers only (array inputs; transfer solver).

**Sources:** [lambert_parabolic_time method](../methods/lambert.md#lambert_parabolic_time); complete.

## Plan burns

### hohmann

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

**More detail:** The [Hohmann transfer](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) joins the circular radii with half an ellipse and returns two signed speed changes plus the travel time. Quotient forms preserve small burn differences when the radii are close; add burn magnitudes when estimating the total velocity budget.

**How it fits:** Compare with [`bielliptic`](#bielliptic) for a three-burn route, or use [`rendezvous_phase_angle`](#rendezvous_phase_angle) to time a meeting with a target.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `r2`: ending circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

**Uncertain form:** `hohmann_u` and `hohmann_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: r1,r2,mu > 0; finite results. Corners and jumps: No internal branch; signed burns cross zero smoothly at r1=r2. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [hohmann method](../methods/maneuver.md#hohmann); complete.

### bielliptic

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

**More detail:** The [bi-elliptic transfer](https://en.wikipedia.org/wiki/Bi-elliptic_transfer) uses two half-ellipses that meet at a chosen high point. It returns three signed speed changes and their combined travel time, with the intermediate radius at least as large as both endpoint radii.

**How it fits:** Compare burn magnitudes and flight time with [`hohmann`](#hohmann), or use [`combined_plane_change`](#combined_plane_change) to assess an additional plane turn.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `rb`: intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`.
- `r2`: ending circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

**Uncertain form:** `bielliptic_u` and `bielliptic_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: r1,rb,r2,mu > 0; rb >= max(r1,r2); finite results. Corners and jumps: D: rb=max(r1,r2) domain edge; signed burns remain smooth. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [bielliptic method](../methods/maneuver.md#bielliptic); complete.

### plane_change

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

**More detail:** The result is twice the unchanged speed times the sine of half the turn angle, the chord length between the velocity vectors. This half-angle form retains small turn costs without subtracting nearly equal squared speeds.

**How it fits:** Use [`combined_plane_change`](#combined_plane_change) when the speed changes too, or [`speed_at_true`](#speed_at_true) to obtain the local orbital speed.

**Inputs:**

- `v`: speed before and after the turn in `L/t`; finite and at least zero.
- `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`.

**Result:** Nonnegative delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses the sine of half the turn angle.

**Uncertain form:** `plane_change_u` and `plane_change_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: v >= 0; 0 <= angle <= f64 pi; finite results. Corners and jumps: No internal branch; angle=0,pi and v=0 are domain edges. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [plane_change method](../methods/maneuver.md#plane_change); complete.

### combined_plane_change

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

**More detail:** The result combines a speed difference with a half-angle turn term using a scaled hypotenuse. This form of the [law of cosines](https://en.wikipedia.org/wiki/Law_of_cosines) avoids cancellation for nearly equal speeds and a small turn angle.

**How it fits:** Use [`plane_change`](#plane_change) when both speeds are the same, or [`hohmann`](#hohmann) to estimate the speeds and burns of a coplanar transfer.

**Inputs:**

- `v1`: speed before the burn in `L/t`; finite and at least zero.
- `v2`: speed after the burn in `L/t`; finite and at least zero.
- `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`.

**Result:** Nonnegative delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

**Uncertain form:** `combined_plane_change_u` and `combined_plane_change_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: v1,v2 >= 0; 0 <= angle <= f64 pi; finite results. Corners and jumps: C: angle=0 and v1=v2 gives absolute speed-difference corner. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [combined_plane_change method](../methods/maneuver.md#combined_plane_change); complete.

### departure_delta_v

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

**More detail:** The result is hyperbolic periapsis speed minus the initial circular speed at the same radius, using the [vis-viva relation](https://en.wikipedia.org/wiki/Vis-viva_equation). A rationalized difference and scaled products avoid squaring a large excess speed directly.

**How it fits:** Use [`lambert`](#lambert) to plan a transfer between endpoint positions, or [`hohmann`](#hohmann) when the destination is another circular orbit.

**Inputs:**

- `r`: starting circular radius in `L`; finite and greater than zero.
- `v_inf`: speed remaining far from the central body in `L/t`; finite and at least zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Departure delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

**Uncertain form:** `departure_delta_v_u` and `departure_delta_v_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: r,mu > 0; v_inf >= 0; finite results. Corners and jumps: No internal branch; hypot/rationalized difference smooth at v_inf=0. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [departure_delta_v method](../methods/maneuver.md#departure_delta_v); complete.

### phasing

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

**More detail:** A temporary ellipse changes the time at which the chaser returns to the shared circular radius, closing the specified target lead over the chosen revolutions. The [vis-viva relation](https://en.wikipedia.org/wiki/Vis-viva_equation) gives two equal burn magnitudes, and logarithmic forms retain small phase changes without subtracting nearly equal speeds.

**How it fits:** Use [`rendezvous_phase_angle`](#rendezvous_phase_angle) for a meeting between different circular radii, or [`hohmann`](#hohmann) for that transfer itself.

**Inputs:**

- `r`: circular radius in `L`; finite and greater than zero.
- `phase`: target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period.
- `revs`: temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`.

**It fails when:** An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite.

**Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

**Uncertain form:** `phasing_u` and `phasing_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: r,mu > 0; abs(phase) < f64 tau; integer revs > 0; fraction=-phase/(tau*revs) > -1; gap < 1. Corners and jumps: P: phase=0 absolute-value burn corner; fraction=-1 and gap=1 domain edges; revs is exact, never differentiated. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [phasing method](../methods/maneuver.md#phasing); complete.

### rendezvous_phase_angle

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

**More detail:** The result subtracts the target's angular travel during half a transfer ellipse from a half-turn. A logarithmic form preserves small leads for nearly equal radii, and the angle is independent of the checked gravitational parameter.

**How it fits:** Use [`hohmann`](#hohmann) for the matching burns and flight time, or [`phasing`](#phasing) to close a gap on a shared circular orbit.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `r2`: target circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Target lead angle in rad, without wrapping; a negative value means the target is behind.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Compares the target's circular motion during a [Hohmann transfer](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) with half a turn.

**Uncertain form:** `rendezvous_phase_angle_u` and `rendezvous_phase_angle_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: r1,r2,mu > 0; finite output. Corners and jumps: No internal branch; zero at r1=r2 is smooth. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [rendezvous_phase_angle method](../methods/maneuver.md#rendezvous_phase_angle); complete.

## Plan a close approach and a slow transfer

These functions describe a chaser that flies near a target on a circular orbit, a slow transfer with a small engine, and a ground track that repeats. Mission planners use them for the last part of a rendezvous, for electric-propulsion orbit raising and for survey orbits.

The units are a length `L`, a time `t` and rad. The functions give the same numbers for `f32` and `f64` inputs within the accuracy of the type.

### cw_state_transition

**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

**More detail:** The 6 by 6 matrix acts on the state `x, y, z, vx, vy, vz` (radial, along the track, normal). Its determinant is 1, and two steps in a row equal one step of the summed time.

**How it fits:** Use [`cw_propagate`](#cw_propagate) to apply it to one state.

**Inputs:**

- `n`: mean motion of the target in rad/s; finite and greater than zero.
- `t`: elapsed time in s; finite, may be negative.

**Result:** A 6 by 6 matrix of numbers, row by row.

**It fails when:** `n` or `t` breaks the limits above, or an entry is not finite.

**Method:** Writes the closed-form Clohessy-Wiltshire solution as matrix rows.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [cw_state_transition method](../methods/relative.md#cw_state_transition); complete.

### cw_propagate

**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

**More detail:** The target is on a circle; the frame has `x` pointing away from the planet, `y` along the track and `z` normal to the orbit. The solution is exact for the linear equations of motion and holds for small distances.

**How it fits:** Use [`cw_two_impulse`](#cw_two_impulse) to find the burns that end at the target.

**Inputs:**

- `r0`: start position in `L`; three finite numbers.
- `v0`: start velocity in `L/t`; three finite numbers.
- `n`: mean motion of the target in rad/s; finite and greater than zero.
- `t`: elapsed time in s; finite, may be negative.

**Result:** The position in `L` and the velocity in `L/t` at time `t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Multiplies the transition matrix with the start state.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [cw_propagate method](../methods/relative.md#cw_propagate); complete.

### cw_two_impulse

**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

**More detail:** The first burn sets the start velocity so that the position reaches the target at the flight time. The second burn cancels the arrival velocity. At some flight times no start velocity exists: a multiple of half an orbit for the normal direction, and the roots of the in-plane determinant, which include a whole orbit.

**How it fits:** Use [`cw_propagate`](#cw_propagate) to check the path, and [`hill_drift_per_orbit`](#hill_drift_per_orbit) for the drift of a coasting chaser.

**Inputs:**

- `r0`: start position in `L`; three finite numbers.
- `v0`: start velocity in `L/t`; three finite numbers.
- `n`: mean motion of the target in rad/s; finite and greater than zero.
- `tof`: flight time in s; finite and greater than zero.

**Result:** Two burns, each three numbers in `L/t`: the first at the start and the second at arrival.

**It fails when:** An input breaks the limits above, the flight time is at a singular time (the function returns an error, not a very large number), or a calculated value is not finite.

**Method:** Solves the position block of the transition matrix for the start velocity.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [cw_two_impulse method](../methods/relative.md#cw_two_impulse); complete.

### hill_drift_per_orbit

**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

**More detail:** A chaser on a higher orbit moves slower and falls behind. The drift per orbit is `-3 pi da` for a difference `da` in semi-major axis.

**How it fits:** Use [`hill_drift_rate`](#hill_drift_rate) for the drift in each second.

**Inputs:**

- `da`: difference in semi-major axis in `L`; finite.

**Result:** The along-track drift per orbit in `L`; negative means the chaser falls behind.

**It fails when:** `da` is not finite, or the result is not finite.

**Method:** Multiplies the difference by `-3 pi`.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [hill_drift_per_orbit method](../methods/relative.md#hill_drift_per_orbit); complete.

### hill_drift_rate

**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

**More detail:** The rate is `-(3/2) n da`; one orbit takes `2 pi / n`, which gives [`hill_drift_per_orbit`](#hill_drift_per_orbit). A chaser on a higher orbit falls behind, so the rate is negative.

**How it fits:** Use [`hill_drift_per_orbit`](#hill_drift_per_orbit) for one whole orbit.

**Inputs:**

- `n`: mean motion of the target in rad/s; finite and greater than zero.
- `da`: difference in semi-major axis in `L`; finite.

**Result:** The along-track speed in `L/t`.

**It fails when:** An input breaks the limits above, or the result is not finite.

**Method:** Multiplies the difference by `-(3/2) n`.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [hill_drift_rate method](../methods/relative.md#hill_drift_rate); complete.

### edelbaum_delta_v

**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

**More detail:** The formula is `sqrt(v0^2 - 2 v0 vf cos(pi di / 2) + vf^2)`. The code uses an equal form without cancellation.

**How it fits:** Use [`constant_acceleration_time`](#constant_acceleration_time) for the duration and [`edelbaum_start_yaw`](#edelbaum_start_yaw) for the first steering angle.

**Inputs:**

- `v0`: speed on the start circular orbit in `L/t`; finite and greater than zero.
- `vf`: speed on the final circular orbit in `L/t`; finite and greater than zero.
- `di`: inclination change in rad; finite, from 0 to 2.

**Result:** The total speed change in `L/t`.

**It fails when:** An input breaks the limits above, or the result is not finite.

**Method:** Writes the law of cosines as the length of a hypotenuse.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [edelbaum_delta_v method](../methods/low_thrust.md#edelbaum_delta_v); complete.

### edelbaum_start_yaw

**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

**More detail:** The angle `b0` has `tan b0 = sin(pi di / 2) / (v0/vf - cos(pi di / 2))` and is found with a two-argument arctangent. The angle is the direction of the first push relative to the track.

**How it fits:** Use [`edelbaum_delta_v`](#edelbaum_delta_v) for the total speed change.

**Inputs:**

- `v0`: speed on the start circular orbit in `L/t`; finite and greater than zero.
- `vf`: speed on the final circular orbit in `L/t`; finite and greater than zero.
- `di`: inclination change in rad; finite, from 0 to 2.

**Result:** The yaw angle in rad.

**It fails when:** An input breaks the limits above, or the result is not finite.

**Method:** Evaluates the tangent formula with `atan2`.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [edelbaum_start_yaw method](../methods/low_thrust.md#edelbaum_start_yaw); complete.

### constant_acceleration_time

**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

**More detail:** The time is the speed change divided by the acceleration. Use it only when the push is steady during the whole transfer.

**How it fits:** Use [`edelbaum_delta_v`](#edelbaum_delta_v) to get the speed change of a slow transfer.

**Inputs:**

- `dv`: speed change in `L/t`; finite and at least zero.
- `a`: acceleration in `L/t^2`; finite and greater than zero.

**Result:** The time in s when `dv` is in `L/s`.

**It fails when:** An input breaks the limits above, or the result is not finite.

**Method:** Divides the speed change by the acceleration.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [constant_acceleration_time method](../methods/low_thrust.md#constant_acceleration_time); complete.

### oberth_excess_speed

**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

**More detail:** With `q = 2 mu / rp`, the result is `sqrt((sqrt(v_inf^2 + q) + dv)^2 - q)`. A braking burn that leaves the path closed has no such speed. To find the burn that starts from a circular orbit, use [`departure_delta_v`](#departure_delta_v).

**How it fits:** Use [`departure_delta_v`](#departure_delta_v) for the burn from a circular orbit.

**Inputs:**

- `v_inf`: speed far away before the burn in `L/t`; finite and at least zero.
- `dv`: burn along the velocity in `L/t`; finite, negative for a braking burn.
- `rp`: radius of the lowest point in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** The speed far away after the burn in `L/t`.

**It fails when:** An input breaks the limits above, the path stays closed after the burn, or the result is not finite.

**Method:** Uses the energy at the lowest point, written without cancellation.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [oberth_excess_speed method](../methods/low_thrust.md#oberth_excess_speed); complete.

### ground_track_shift

**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

**More detail:** The planet turns by `omega` times the orbit period while the satellite goes round. West is negative.

**How it fits:** Use [`repeat_ground_track_semi_major_axis`](#repeat_ground_track_semi_major_axis) to choose an orbit that repeats its track.

**Inputs:**

- `period`: orbit period in s; finite and greater than zero.
- `omega`: rotation rate of the planet in rad/s; finite.

**Result:** The shift in rad; west is negative.

**It fails when:** An input breaks the limits above, or the result is not finite.

**Method:** Multiplies the rotation rate by the period and changes the sign.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [ground_track_shift method](../methods/low_thrust.md#ground_track_shift); complete.

### repeat_ground_track_semi_major_axis

**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

**More detail:** The satellite makes `revs` orbits while the planet makes `days` turns. The result does not include the bulge of the planet (J2). The bulge changes the period of the node, so the true orbit has another size; use [`nodal_period`](#nodal_period) to find the period of a trial orbit and correct the result.

**How it fits:** Use [`ground_track_shift`](#ground_track_shift) for the shift in each orbit, and [`nodal_period`](#nodal_period) for the bulge.

**Inputs:**

- `revs`: orbits in one repeat cycle; integer in `[1, 4294967295]`.
- `days`: planet turns in one repeat cycle; integer in `[1, 4294967295]`.
- `omega`: rotation rate of the planet in rad/s; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** The semi-major axis in `L`.

**It fails when:** An input breaks the limits above, or the result is not finite.

**Method:** Finds the period from `days` and `revs`, then uses the third law of Kepler.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**When not to use this:** The close-approach functions assume a circular target, small distances from it and no drag. For an elliptic target, a large distance from the target, drag or precise ephemerides, use a numerical propagator such as [Orekit](https://www.orekit.org/).

**Sources:** [repeat_ground_track_semi_major_axis method](../methods/low_thrust.md#repeat_ground_track_semi_major_axis); complete.

## Find Lagrange points and carry an uncertainty forward

These functions find the rest points of a small body near two large bodies, give the Jacobi constant of a path, and carry the uncertainty of a two-body orbit state forward in time. Mission planners use them for Earth-Moon and Sun-Earth points and for the first look at how a tracking error grows.

The three-body functions use units where the distance between the bodies, the total mass and the angular rate are 1. The covariance functions use a length `L` and a time `t`. The functions give the same numbers for `f32` and `f64` inputs within the accuracy of the type.

### cr3bp_mass_ratio

**In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

**More detail:** The ratio is the smaller mass divided by the sum. It is at most 1/2, so body 1 is the larger body.

**How it fits:** Use [`lagrange_points`](#lagrange_points) with the result.

**Inputs:**

- `m1`: mass of the larger body in any one unit; finite and greater than zero.
- `m2`: mass of the smaller body in the same unit; finite, greater than zero and at most `m1`.

**Result:** The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`.

**It fails when:** `m1` or `m2` breaks the limits above.

**Method:** Divides the smaller mass by the total mass.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [cr3bp_mass_ratio method](../methods/three_body.md#cr3bp_mass_ratio); complete.

### cr3bp_acceleration

**In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

**More detail:** The units are the distance between the bodies, the total mass and the angular rate, all equal to 1. Body 1 is at `(-m, 0, 0)` and body 2 at `(1-m, 0, 0)`.

**How it fits:** Use [`jacobi_constant`](#jacobi_constant) to check an integration.

**Inputs:**

- `r`: position in distance units; three finite numbers, not at a body.
- `v`: velocity in the rotating frame; three finite numbers.
- `m`: mass ratio; finite, greater than zero and at most 1/2.

**Result:** The acceleration `[ax, ay, az]` in the same units.

**It fails when:** An input breaks the limits above, or a value is not finite.

**Method:** Adds the two gravity terms, the centrifugal term and the Coriolis term.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [cr3bp_acceleration method](../methods/three_body.md#cr3bp_acceleration); complete.

### jacobi_constant

**In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

**More detail:** The constant is `x^2 + y^2 + 2(1-m)/r1 + 2m/r2 - v^2`. Some books add `m(1-m)`; this value does not.

**How it fits:** Use [`cr3bp_acceleration`](#cr3bp_acceleration) for the force.

**Inputs:**

- `r`: position in distance units; three finite numbers, not at a body.
- `v`: velocity in the rotating frame; three finite numbers.
- `m`: mass ratio; finite, greater than zero and at most 1/2.

**Result:** The Jacobi constant, a number without unit.

**It fails when:** An input breaks the limits above, or a value is not finite.

**Method:** Evaluates the closed form of the constant.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [jacobi_constant method](../methods/three_body.md#jacobi_constant); complete.

### lagrange_points

**In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

**More detail:** L4 and L5 are known in closed form. L1, L2 and L3 are on the line of the bodies; each is found by a bracketed Newton method in the distance from the near body, so a very small mass ratio keeps its digits.

**How it fits:** Use [`jacobi_constant`](#jacobi_constant) to rank the points by energy.

**Inputs:**

- `m`: mass ratio; finite, greater than zero and at most 1/2.

**Result:** The five points `l1` to `l5`, each as `[x, y, z]` in distance units.

**It fails when:** `m` breaks the limits above, or the search does not converge in 200 steps.

**Method:** Solves the x-axis acceleration for the three line points with Newton steps kept in a bracket.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [lagrange_points method](../methods/three_body.md#lagrange_points); complete.

### cr3bp_angular_rate

**In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

**More detail:** The rate is the square root of the summed gravity strength divided by the cube of the distance. It is the unit of time in the three-body units.

**How it fits:** Use [`cr3bp_to_si`](#cr3bp_to_si) with the result.

**Inputs:**

- `mu_total`: summed gravity strength in `m^3/s^2`; finite and greater than zero.
- `a`: distance between the bodies in m; finite and greater than zero.

**Result:** The angular rate in rad/s.

**It fails when:** An input breaks the limits above, or the result is not finite.

**Method:** Takes the square root of `mu_total / a^3`.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [cr3bp_angular_rate method](../methods/three_body.md#cr3bp_angular_rate); complete.

### cr3bp_to_si

**In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

**More detail:** Positions are multiplied by the distance `a`. Velocities are multiplied by `a n`.

**How it fits:** Use [`cr3bp_from_si`](#cr3bp_from_si) for the other direction.

**Inputs:**

- `state`: position and velocity in three-body units; finite numbers.
- `a`: distance between the bodies in m; finite and greater than zero.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The state in m and m/s.

**It fails when:** An input breaks the limits above, or a value is not finite.

**Method:** Multiplies each part by its unit factor.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [cr3bp_to_si method](../methods/three_body.md#cr3bp_to_si); complete.

### cr3bp_from_si

**In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

**More detail:** Positions are divided by the distance `a`. Velocities are divided by `a n`.

**How it fits:** Use [`cr3bp_to_si`](#cr3bp_to_si) for the other direction.

**Inputs:**

- `state`: position in m and velocity in m/s; finite numbers.
- `a`: distance between the bodies in m; finite and greater than zero.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The state in three-body units.

**It fails when:** An input breaks the limits above, or a value is not finite.

**Method:** Divides each part by its unit factor.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [cr3bp_from_si method](../methods/three_body.md#cr3bp_from_si); complete.

### cr3bp_time_to_si

**In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

**More detail:** The time unit is the inverse of the angular rate. Both directions use the same rate.

**How it fits:** Use [`cr3bp_time_from_si`](#cr3bp_time_from_si) for the other direction.

**Inputs:**

- `t`: time in three-body units; finite.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The time in s.

**It fails when:** An input breaks the limits above, or the result is not finite.

**Method:** Divides the time by the angular rate.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [cr3bp_time_to_si method](../methods/three_body.md#cr3bp_time_to_si); complete.

### cr3bp_time_from_si

**In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

**More detail:** The time unit is the inverse of the angular rate. Both directions use the same rate.

**How it fits:** Use [`cr3bp_time_to_si`](#cr3bp_time_to_si) for the other direction.

**Inputs:**

- `t`: time in s; finite.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The time in three-body units.

**It fails when:** An input breaks the limits above, or the result is not finite.

**Method:** Multiplies the time by the angular rate.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [cr3bp_time_from_si method](../methods/three_body.md#cr3bp_time_from_si); complete.

### state_transition_matrix

**In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

**More detail:** The 6 by 6 matrix is the derivative of [`propagate`](#propagate) with respect to the start state, in the order `x, y, z, vx, vy, vz`. Its determinant is 1, and the matrix for `-dt` from the end state is its inverse.

**How it fits:** Use [`propagate_covariance`](#propagate_covariance) to apply it to a covariance.

**Inputs:**

- `state`: position in `L` and velocity in `L/t`; finite, position not zero.
- `dt`: time step in `t`; finite, may be negative.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A 6 by 6 matrix of numbers, row by row.

**It fails when:** An input breaks the limits above, or the propagation or an entry is not finite.

**Method:** Takes forward derivatives of the universal-variable step with the implicit derivative of the Kepler equation.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [state_transition_matrix method](../methods/covariance.md#state_transition_matrix); complete.

### propagate_covariance

**In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

**More detail:** The result is `M P M^T` with `M` from [`state_transition_matrix`](#state_transition_matrix). It is first order and holds while the uncertainty is small against the curvature of the orbit; the along-track error grows with the number of orbits. The tests compare it with a Monte Carlo sample for 1 orbit and for 10 orbits.

**How it fits:** Use [`propagate_covariance_with_noise`](#propagate_covariance_with_noise) to add process noise.

**Inputs:**

- `state`: position in `L` and velocity in `L/t`; finite, position not zero.
- `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.
- `dt`: time step in `t`; finite, may be negative.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit.

**It fails when:** An input breaks the limits above, or an entry is not finite.

**Method:** Multiplies the matrix, the covariance and the transposed matrix.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**Sources:** [propagate_covariance method](../methods/covariance.md#propagate_covariance); complete.

### propagate_covariance_with_noise

**In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

**More detail:** The result is `M P M^T + Q`. The same first-order limit applies as for [`propagate_covariance`](#propagate_covariance).

**How it fits:** Use [`propagate_covariance`](#propagate_covariance) when there is no process noise.

**Inputs:**

- `state`: position in `L` and velocity in `L/t`; finite, position not zero.
- `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.
- `noise`: 6 by 6 process noise to add; finite, symmetric, no negative diagonal.
- `dt`: time step in `t`; finite, may be negative.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit.

**It fails when:** An input breaks the limits above, or an entry is not finite.

**Method:** Adds the noise matrix to `M P M^T`.

**Uncertain form:** There is no form with an uncertainty for this function yet.

**When not to use this:** These functions do not design halo orbits, give planet ephemerides, model Earth orientation or use high-order gravity. For those use [Orekit](https://www.orekit.org/), Brahe or SatKit.

**Sources:** [propagate_covariance_with_noise method](../methods/covariance.md#propagate_covariance_with_noise); complete.

## Read two-line element sets

These functions exist in Rust only for now. Language pages do not list them.

Uncertainty: the SGP4 functions have no form with standard deviations in the C library, so Excel and Excel XLL do not offer one (no `SGP4_U` function). The reason is that the C library has no such form.

### sgp4_init

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

**More detail:** The [SGP4 model](https://en.wikipedia.org/wiki/Simplified_perturbations_models) recovers mean motion and prepares secular, drag, and periodic coefficients from the element set. Initialization supports only recovered periods below 225 minutes and rejects deep-space cases rather than applying SDP4.

**How it fits:** Use [`parse_tle`](#parse_tle) to obtain the input, then pass the initialized model to [`sgp4_propagate`](#sgp4_propagate).

**Inputs:** A parsed `Tle` with angles in degrees and mean motion in rev/day, and `GravityConstants::Wgs72` (the default) or `Wgs84`.

**Result:** An immutable `Sgp4` model for TEME position in km and velocity in km/s.

**It fails when:** Eccentricity is outside [0, 1), mean motion is not positive and finite, another used input is invalid, or the recovered period is 225 minutes or more. Deep-space orbits return `Sgp4Error::DeepSpaceNotSupported`.

**Method:** Recovers mean motion and initializes the near-Earth secular gravity, drag and periodic coefficients of SGP4. SDP4 is not supported.

**Uncertain form:** none. This function takes plain numbers only (initialization/model helper with non-real structured input).

**Sources:** [sgp4_init method](../methods/sgp4.md#sgp4_init); complete.

### sgp4_propagate

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

**More detail:** The [SGP4 model](https://en.wikipedia.org/wiki/Simplified_perturbations_models) applies secular gravity and drag, long-period corrections, a bounded [Kepler solve](https://en.wikipedia.org/wiki/Kepler%27s_equation), and short-period corrections. It returns TEME position and velocity for signed minutes from epoch, and independent calls give the same results regardless of time order.

**How it fits:** Call [`sgp4_init`](#sgp4_init) first; use [`propagate`](#propagate) instead when starting from a two-body state rather than a satellite element set.

**Inputs:** An initialized `Sgp4` model and a finite time in minutes from the TLE epoch.

**Result:** `State<f64>` in the TEME frame of date, with position in km and velocity in km/s. The supported recovered period is below 225 minutes.

**It fails when:** The time is nonfinite, the propagated eccentricity is invalid, the satellite has decayed, or the numerical solution fails. Errors return no state vector.

**Method:** Applies secular gravity and drag, long-period corrections, a bounded [Kepler solve](https://en.wikipedia.org/wiki/Kepler%27s_equation) and short-period corrections. Calls are independent of time order. No deep-space/SDP4 propagation is provided.

**Uncertain form:** none. This function takes plain numbers only (initialization/model helper with non-real structured input).

**Sources:** [sgp4_propagate method](../methods/sgp4.md#sgp4_propagate); complete.

### tle_checksum

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

**More detail:** The result is the remainder after dividing the digit sum by ten, with each minus sign contributing one. Only the first 68 characters belong in this calculation; the stored final check digit is compared separately.

**How it fits:** Use [`parse_tle`](#parse_tle) for complete layout, checksum, and field validation before [`sgp4_init`](#sgp4_init).

**Inputs:**

- `line`: the first 68 characters of the line, as text.

**Result:** A digit from 0 to 9: the sum of all digits plus one for each minus sign, modulo 10. Letters, spaces, periods and plus signs count zero.

**It fails when:** It never fails.

**Method:** Adds the digits and minus signs of the text.

**Uncertain form:** none. This function takes plain numbers only (text parsing or exact integer checksum).

**Sources:** [tle_checksum method](../methods/tle.md#tle_checksum); complete.

### parse_tle

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

**More detail:** The result names the fields stored at fixed columns in the two-line text, after checking its layout and digit sums. Decimal conversion retains the TLE units, including degrees and revolutions per day, so these fields differ from the radian inputs of most orbit calls.

**How it fits:** Use [`tle_checksum`](#tle_checksum) to inspect an individual check digit, then [`sgp4_init`](#sgp4_init) to prepare a parsed element set for prediction.

**Inputs:**

- `line1`: line 1, 69 ASCII characters with a correct check digit.
- `line2`: line 2, 69 ASCII characters with a correct check digit and the same satellite number.

**Result:** The fields in the units of the file: angles in degrees, mean motion in rev/day, drag term `bstar` in 1/earth radii, and the epoch as a four-digit year and a day of the year with fraction.

**It fails when:** A line has the wrong length, line number or check digit, or a field is not a number or is outside its limits. The error names the first bad field.

**Method:** Splits each line at fixed columns, checks the digit sum, and converts each decimal field.

**Uncertain form:** none. This function takes plain numbers only (text parsing or exact integer checksum).

**Sources:** [parse_tle method](../methods/tle.md#parse_tle); complete.

## Estimate the effect of a central body bulge

### j2_rates

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

**More detail:** First-order [J2 precession](https://en.wikipedia.org/wiki/Nodal_precession) gives average rates for node, periapsis, and mean anomaly of an ellipse. The rates omit variations within an orbit and depend on orbit size, eccentricity, inclination, the gravity coefficient, and the central body's equatorial radius.

**How it fits:** Pass the same orbit and gravity data to [`propagate_j2_secular`](#propagate_j2_secular) for later elements, or use [`sun_synchronous_inclination`](#sun_synchronous_inclination) to solve for a chosen node rate.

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

**Uncertain form:** `j2_rates_u` and `j2_rates_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: a,mu,r_eq > 0; 0 <= e < 1; 0 <= i <= f64 pi; finite j2. Corners and jumps: No internal branch; critical inclinations and j2=0 are smooth. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [j2_rates method](../methods/j2.md#j2_rates); complete.

### sun_synchronous_inclination

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

**More detail:** The result inverts the cosine dependence of first-order [J2 node precession](https://en.wikipedia.org/wiki/Nodal_precession). A requested rate outside the cosine range has no inclination solution, so not every rate can be achieved at a given size and eccentricity.

**How it fits:** Check the resulting rate with [`j2_rates`](#j2_rates), or use [`sun_synchronous_semi_major_axis`](#sun_synchronous_semi_major_axis) when inclination is fixed instead.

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

**Uncertain form:** `sun_synchronous_inclination_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: a,mu,r_eq > 0; 0 <= e < 1; finite rate,j2; K != 0; abs(-rate/K) <= 1. Corners and jumps: D: K=0, acos endpoints; no clamp. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [sun_synchronous_inclination method](../methods/j2.md#sun_synchronous_inclination); complete.

### nodal_period

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

**More detail:** The result divides a full turn by the sum of mean-anomaly and periapsis rates in the first-order J2 model. This gives an average crossing interval rather than a prediction of the individual within-orbit variations.

**How it fits:** Use [`j2_rates`](#j2_rates) for the underlying rates, or [`apsidal_period`](#apsidal_period) for the slower turning of periapsis itself.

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

**Uncertain form:** `nodal_period_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: j2_rates limits; mean_anomaly_dot+argp_dot > 0. Corners and jumps: D: rate=0 pole, nonpositive rate returns error. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [nodal_period method](../methods/j2.md#nodal_period); complete.

### apsidal_period

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

**More detail:** The result divides a full turn by the magnitude of the periapsis argument rate in the first-order J2 model. A zero periapsis rate has no finite turning period, even when the orbital period remains finite.

**How it fits:** Use [`j2_rates`](#j2_rates) to retain the rate's sign, or [`nodal_period`](#nodal_period) for the average node-crossing interval.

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

**Uncertain form:** `apsidal_period_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: j2_rates limits; abs(argp_dot) > 0. Corners and jumps: D: argp_dot=0 pole (including critical inclinations) and absolute-value regimes. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [apsidal_period method](../methods/j2.md#apsidal_period); complete.

### sun_synchronous_semi_major_axis

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

**More detail:** The result inverts the size dependence of first-order [J2 node precession](https://en.wikipedia.org/wiki/Nodal_precession) for a fixed shape and tilt. Logarithms and an exponential evaluate the required power, while incompatible rate and tilt signs have no positive size solution.

**How it fits:** Use [`j2_rates`](#j2_rates) to check the resulting node rate, or [`sun_synchronous_inclination`](#sun_synchronous_inclination) when size is fixed instead.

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

**Uncertain form:** `sun_synchronous_semi_major_axis_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: 0 <= e < 1; 0 <= i <= f64 pi; mu,r_eq > 0; finite rate,j2; rate != 0; -j2*cos(i)/rate > 0. Corners and jumps: D: rate=0 or base<=0; no clamp. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [sun_synchronous_semi_major_axis method](../methods/j2.md#sun_synchronous_semi_major_axis); complete.

## Universal-motion helper functions

### stumpff_c2

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**More detail:** This [Stumpff function](https://en.wikipedia.org/wiki/Stumpff_function) supplies a dimensionless coefficient in universal-variable position calculations, with a limit of one half at zero. A series avoids cancellation near zero, and trigonometric or hyperbolic forms handle other arguments; large negative arguments can overflow the selected type.

**How it fits:** Use it with [`stumpff_c3`](#stumpff_c3) when building coefficients, or call [`propagate`](#propagate) for the complete state calculation.

**Inputs:**

- `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value.

**Result:** Dimensionless helper value; at zero the value is one half.

**It fails when:** The input is not finite or the result overflows the selected float type.

**Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

**Uncertain form:** `stumpff_c2_u` and `stumpff_c2_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite psi; finite output; negative overflow about -5.24e5 f64, -9.7e3 f32. Corners and jumps: S: psi=±1; no seam at zero. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [stumpff_c2 method](../methods/stumpff.md#stumpff_c2); complete.

### stumpff_c3

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**More detail:** This [Stumpff function](https://en.wikipedia.org/wiki/Stumpff_function) supplies a dimensionless coefficient in universal-variable time calculations, with a limit of one sixth at zero. A series avoids cancellation near zero, and trigonometric or hyperbolic forms handle other arguments; large negative arguments can overflow the selected type.

**How it fits:** Use it with [`stumpff_c2`](#stumpff_c2) when building coefficients, or call [`propagate`](#propagate) for the complete state calculation.

**Inputs:**

- `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value.

**Result:** Dimensionless helper value; at zero the value is one sixth.

**It fails when:** The input is not finite or the result overflows the selected float type.

**Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

**Uncertain form:** `stumpff_c3_u` and `stumpff_c3_propagate` in Rust, and the same name in the other languages as described in [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md). Give one measured number (value and `std_dev`) for each input, in the order above. A warning (`near_limit`) is given when an input is within 2 `std_dev` of its limit: finite psi; finite output; negative overflow about -5.33e5 f64, -1.07e4 f32. Corners and jumps: S: psi=±1; L: sinh overflow fallback. At a jump, the affected output is unavailable and the reason is given.

**Sources:** [stumpff_c3 method](../methods/stumpff.md#stumpff_c3); complete.

## Vector helpers

### add

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

**More detail:** Each output component is the sum of the matching input components in the same frame. The operation uses ordinary float arithmetic without range checks, so the input units must agree and overflow can give infinity.

**How it fits:** Use [`scale`](#scale) first to turn velocity times time into a displacement, or [`sub`](#sub) to find a directed difference.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame and unit; no range checks.

**Result:** Three-part sum in the input unit.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Adds matching parts.

**Uncertain form:** none. This function takes plain numbers only (array input/output; vector operation).

**Sources:** [add method](../methods/vector.md#add); complete.

### sub

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

**More detail:** Each output component is the first input component minus the second, preserving direction through its sign. Subtraction can lose relative accuracy when corresponding components are nearly equal, so the selected float precision matters.

**How it fits:** Pass the difference to [`norm`](#norm) for distance or velocity-change magnitude, or use [`add`](#add) to combine changes.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame and unit; no range checks.

**Result:** Three-part difference in the input unit.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Subtracts matching parts.

**Uncertain form:** none. This function takes plain numbers only (array input/output; vector operation).

**Sources:** [sub method](../methods/vector.md#sub); complete.

### scale

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

**More detail:** Each output component is the scalar times the matching vector component. The result carries the product of their units, and an oversized product becomes infinite under ordinary float arithmetic.

**How it fits:** Use [`add`](#add) to combine the scaled vector with another, or [`norm`](#norm) to check its length.

**Inputs:**

- `s`: multiplier; any float value, with the unit needed for the calculation.
- `a`: three-part vector; any float parts in a common unit.

**Result:** A vector whose unit is the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Multiplies each vector part by the scalar.

**Uncertain form:** none. This function takes plain numbers only (array input/output; vector operation).

**Sources:** [scale method](../methods/vector.md#scale); complete.

### dot

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

**More detail:** The [dot product](https://en.wikipedia.org/wiki/Dot_product) adds the three matching-component products in a fixed order and returns a scalar. The products are not scaled against overflow or underflow, and the result is a cosine only after division by both vector lengths.

**How it fits:** Use [`norm`](#norm) for a scaled length calculation, or [`cross`](#cross) for a vector normal to the input plane.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame; no range checks.

**Result:** One number with the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Sums the three matching-part products in a fixed order.

**Uncertain form:** none. This function takes plain numbers only (array input/output; vector operation).

**Sources:** [dot method](../methods/vector.md#dot); complete.

### cross

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

**More detail:** The [cross product](https://en.wikipedia.org/wiki/Cross_product) forms three differences of component products to return a vector perpendicular to both inputs. Its direction reverses when the arguments are swapped, and nearly parallel inputs can lose relative accuracy.

**How it fits:** Use [`norm`](#norm) for the result's magnitude, or [`dot`](#dot) to measure alignment instead.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame; no range checks.

**Result:** A perpendicular vector with the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Uses the three cross-product differences in a fixed order.

**Uncertain form:** none. This function takes plain numbers only (array input/output; vector operation).

**Sources:** [cross method](../methods/vector.md#cross); complete.

### norm

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

**More detail:** The [Euclidean norm](https://en.wikipedia.org/wiki/Euclidean_space#Distance) is the square root of the sum of squared components. Scaling by the largest component avoids overflow or underflow in those squares when the final length is representable; a NaN component still makes the result NaN.

**How it fits:** Use [`sub`](#sub) first for the distance between points, or [`scale`](#scale) with a nonzero reciprocal length to form a unit vector.

**Inputs:**

- `a`: three-part vector with a common unit; no range checks.

**Result:** Nonnegative vector length in the input unit for finite inputs.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Scales by the largest part before calculating the square root.

**Uncertain form:** none. This function takes plain numbers only (array input/output; vector operation).

**Sources:** [norm method](../methods/vector.md#norm); complete.

## Float methods

Call these methods through the public `Float` trait.
They operate on `f32` and `f64` without an orbit input check.
Unless stated otherwise, a result has the same float type as `self`.

### to_f64

**In plain words:** Copies a number into the wider float type. Use it when you need an exact wider copy.

**More detail:** The result expresses the same stored value in the wider float type, without adding information lost in earlier arithmetic. Every finite input value is represented exactly by the conversion, while an existing f64 value keeps its type.

**How it fits:** Use [`is_finite`](#is_finite) to check the value before interpreting it as a physical quantity.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** The same value as `f64`.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Uses the exact float conversion.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### abs

**In plain words:** Gives the size of a signed number. Use it when the sign does not matter.

**More detail:** The result keeps the magnitude and removes the negative sign using the libm absolute-value operation. It returns a float directly, so NaN and infinity remain special float values rather than errors.

**How it fits:** Use [`copysign`](#copysign) when the magnitude should take a chosen sign, or [`norm`](#norm) for vector magnitude.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** The absolute value, in the input unit.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Calls the libm absolute-value function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### min

**In plain words:** Selects the smaller of two numbers. Use it to apply an upper limit.

**More detail:** A comparison selects the smaller input, without performing an orbit-domain check. If the first input is NaN, the implementation selects the other input rather than producing a separate error.

**How it fits:** Use [`max`](#max) for a lower limit, or [`is_nan`](#is_nan) when invalid numbers need explicit handling.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.
- `other`: any float value in the same unit as `self`.

**Result:** The smaller value; `other` is returned when comparison is false, including a NaN input.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Compares the two inputs.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### max

**In plain words:** Selects the larger of two numbers. Use it to apply a lower limit.

**More detail:** A comparison selects the larger input, without performing an orbit-domain check. If the first input is NaN, the implementation selects the other input rather than producing a separate error.

**How it fits:** Use [`min`](#min) for an upper limit, or [`is_nan`](#is_nan) when invalid numbers need explicit handling.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.
- `other`: any float value in the same unit as `self`.

**Result:** The larger value; `other` is returned when comparison is false, including a NaN input.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Compares the two inputs.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### copysign

**In plain words:** Gives one number the sign of another. Use it to retain a direction after a size calculation.

**More detail:** The libm operation combines the magnitude of the first input with the sign of the second. This also preserves the distinction between positive and negative zero without a conditional negation.

**How it fits:** Use [`abs`](#abs) to discard a sign, or [`scale`](#scale) to apply a signed factor to a vector.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.
- `sign`: any float value; only its sign is used, so its unit does not matter.

**Result:** The magnitude of `self` with the sign of `sign`, in the unit of `self`.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Calls the libm sign-copy function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### round

**In plain words:** Finds the nearest whole number. Use it to count full turns in an angle calculation.

**More detail:** The result is the nearest integer-valued float, with exact halfway cases rounded away from zero. It stays in the same float type rather than converting to an integer type.

**How it fits:** Use [`abs`](#abs) for the magnitude of a rounded turn count, or [`to_f64`](#to_f64) to widen the result exactly.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** The nearest integer-valued float; halfway values round away from zero.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm rounding function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### sqrt

**In plain words:** Finds the nonnegative number whose square gives the input. Use it to recover a length from a squared length.

**More detail:** The result is the nonnegative square root supplied by libm. Negative real inputs have no real square root and give NaN rather than a library error.

**How it fits:** Use [`hypot`](#hypot) for the length of two components without squaring them first, or [`cbrt`](#cbrt) for a cube root.

**Inputs:**

- `self`: nonnegative for a real result; any physical unit is accepted, and no input check is made.

**Result:** The square root; its unit is the square root of the input unit.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm square-root function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### cbrt

**In plain words:** Finds the number whose cube gives the input. Use it to recover a length from a volume.

**More detail:** The result is the real cube root supplied by libm, so negative inputs have negative roots. It avoids expressing a cube root as a fractional power, which would complicate the sign of negative inputs.

**How it fits:** Use [`sqrt`](#sqrt) for a square root, or [`copysign`](#copysign) when another calculation supplies a magnitude and sign separately.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** The real cube root; its unit is the cube root of the input unit.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm cube-root function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### hypot

**In plain words:** Finds the length from two perpendicular parts. Use it to combine two components without first squaring large numbers.

**More detail:** The result is the square root of the sum of two squares, evaluated by libm with scaling. This avoids overflow or underflow of the intermediate squares, although the final length can still exceed the float range.

**How it fits:** Use [`norm`](#norm) for three vector components, or [`combined_plane_change`](#combined_plane_change) for a burn calculation that uses this idea.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.
- `other`: any float value in the same unit as `self`.

**Result:** The nonnegative hypotenuse in the input unit.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm scaled hypotenuse function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### exp

**In plain words:** Calculates exponential growth from a number. Use it for a mathematical growth factor.

**More detail:** The result raises the natural exponential base to the input power using libm. Large positive inputs can overflow and very negative inputs can underflow, with float values returned directly.

**How it fits:** Use [`ln`](#ln) to reverse the operation, or [`exp_m1`](#exp_m1) when you need the small change from one.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless natural exponential.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm exponential function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### exp_m1

**In plain words:** Calculates exponential growth minus its starting value. Use it when the change is small.

**More detail:** The result is the exponential of the input minus one, evaluated as a single libm operation. It retains small changes that would be lost by first rounding an exponential close to one and then subtracting one.

**How it fits:** Use [`ln_1p`](#ln_1p) for the inverse change calculation, or [`exp`](#exp) when you need the complete exponential factor.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless natural exponential minus one.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls libm expm1 to retain small differences.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### ln

**In plain words:** Finds the number that gives the input through natural exponential growth. Use it to undo an exponential.

**More detail:** The result is the power of the natural exponential base that gives the input. Libm returns negative infinity at zero and NaN for negative real inputs rather than a library error.

**How it fits:** Use [`exp`](#exp) to reverse the operation, or [`ln_1p`](#ln_1p) for an input expressed as a small change from one.

**Inputs:**

- `self`: dimensionless and positive for a finite real result; no input check is made.

**Result:** The dimensionless natural logarithm.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm natural-logarithm function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### ln_1p

**In plain words:** Finds the logarithm of one plus a change. Use it when that change is small.

**More detail:** The result is the natural logarithm of one plus the supplied change. The libm operation retains small changes without first rounding their sum with one; the real domain requires a change greater than negative one.

**How it fits:** Use [`exp_m1`](#exp_m1) for the inverse change calculation, or [`ln`](#ln) when the full input is already available.

**Inputs:**

- `self`: dimensionless and greater than -1 for a finite real result; no input check is made.

**Result:** The dimensionless natural logarithm of one plus the input.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls libm log1p to retain small changes.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### sin

**In plain words:** Finds the sine of an angle. Use it to find a sideways part of a direction.

**More detail:** The result is the sine of the angle, evaluated by libm. The input is in radians, and the direct float result can be NaN for nonfinite angles.

**How it fits:** Use [`asin`](#asin) for the principal inverse, or [`atan2`](#atan2) to recover a direction from two components.

**Inputs:**

- `self`: angle in rad; finite for a real result; no input check is made.

**Result:** The dimensionless sine.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm sine function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### cos

**In plain words:** Finds the cosine of an angle. Use it to find the part of a direction along a reference axis.

**More detail:** The result is the cosine of the angle, evaluated by libm. The input is in radians, and the direct float result can be NaN for nonfinite angles.

**How it fits:** Use [`acos`](#acos) for the principal inverse, or [`atan2`](#atan2) to recover a direction from two components.

**Inputs:**

- `self`: angle in rad; finite for a real result; no input check is made.

**Result:** The dimensionless cosine.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm cosine function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### tan

**In plain words:** Finds the tangent of an angle. Use it to connect a slope to an angle.

**More detail:** The result is the tangent of the angle, evaluated by libm. The input is in radians, and values near an odd quarter-turn can have very large magnitude.

**How it fits:** Use [`atan`](#atan) for the principal inverse, or [`atan2`](#atan2) to recover a direction from two components.

**Inputs:**

- `self`: angle in rad; finite and away from odd multiples of pi/2 for a bounded real result; no input check is made.

**Result:** The dimensionless tangent.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm tangent function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### asin

**In plain words:** Finds an angle from its sine. Use it when a known component ratio gives the direction.

**More detail:** The result is the principal angle whose sine equals the input ratio, evaluated by libm. The real input domain runs from negative one to one; a ratio outside it gives NaN.

**How it fits:** Use [`sin`](#sin) for the forward operation, or [`atan2`](#atan2) when both direction components are available.

**Inputs:**

- `self`: dimensionless in [-1, 1] for a real result; no input check is made.

**Result:** An angle in [-pi/2, pi/2] rad.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm inverse-sine function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### acos

**In plain words:** Finds an angle from its cosine. Use it to recover a direction from a known ratio.

**More detail:** The result is the principal angle whose cosine equals the input ratio, evaluated by libm. The real input domain runs from negative one to one; the function alone cannot distinguish a positive angle from its negative.

**How it fits:** Use [`cos`](#cos) for the forward operation, or [`atan2`](#atan2) to retain quadrant information.

**Inputs:**

- `self`: dimensionless in [-1, 1] for a real result; no input check is made.

**Result:** An angle in [0, pi] rad.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm inverse-cosine function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### atan

**In plain words:** Finds an angle from a slope. Use it when you only need a direction within half a turn.

**More detail:** The result is the principal angle whose tangent equals the input slope, evaluated by libm. A slope alone loses the original signs of the two components, so the result cannot distinguish opposite directions.

**How it fits:** Use [`tan`](#tan) for the forward operation, or [`atan2`](#atan2) when you need the full direction.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** An angle in [-pi/2, pi/2] rad.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm inverse-tangent function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### atan2

**In plain words:** Finds a full direction from two components. Use it to keep the correct quadrant of an angle.

**More detail:** The result is the angle of the component pair with the first argument on the vertical axis and the second on the horizontal axis. Libm uses both signs to choose the quadrant and avoids an explicit division by the horizontal component.

**How it fits:** Use [`atan`](#atan) when only a slope is known, or [`hypot`](#hypot) to recover the length of the same component pair.

**Inputs:**

- `self`: the y component, in the same unit as `other`; any float value; no input check is made.
- `other`: x component in the same unit as `self`; any float value.

**Result:** An angle in [-pi, pi] rad, including signed-zero rules.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm two-argument inverse-tangent function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### sinh

**In plain words:** Calculates the hyperbolic sine of a helper coordinate. Use it in an open-path calculation.

**More detail:** The hyperbolic sine is half the difference between the positive and negative exponentials of the input. Libm evaluates it directly, but large magnitudes can still overflow the float range.

**How it fits:** Use [`asinh`](#asinh) for the inverse, or [`mean_from_hyperbolic`](#mean_from_hyperbolic) for the orbital time relation.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless hyperbolic sine.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm hyperbolic-sine function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### cosh

**In plain words:** Calculates the hyperbolic cosine of a helper coordinate. Use it in an open-path calculation.

**More detail:** The hyperbolic cosine is half the sum of the positive and negative exponentials of the input. It is even in the input, and large magnitudes can overflow the float range.

**How it fits:** Use [`sinh`](#sinh) for the corresponding odd function, or [`tanh`](#tanh) for their bounded ratio.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless hyperbolic cosine.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm hyperbolic-cosine function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### tanh

**In plain words:** Calculates the hyperbolic tangent of a helper coordinate. Use it to connect an open-path coordinate to an angle.

**More detail:** The hyperbolic tangent is the ratio of hyperbolic sine to hyperbolic cosine, evaluated directly by libm. Its magnitude approaches one for large finite inputs, where rounding may make the limiting value indistinguishable from one.

**How it fits:** Use [`atanh`](#atanh) for the inverse, or [`true_from_hyperbolic`](#true_from_hyperbolic) to turn a hyperbolic helper coordinate into direction.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless hyperbolic tangent in [-1, 1].

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm hyperbolic-tangent function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### asinh

**In plain words:** Finds a helper coordinate from its hyperbolic sine. Use it to undo an open-path relation.

**More detail:** The result is the real coordinate whose hyperbolic sine equals the input. Libm supports either sign, so this inverse does not need the restricted input interval of inverse hyperbolic tangent.

**How it fits:** Use [`sinh`](#sinh) for the forward operation, or [`true_from_parabolic_mean`](#true_from_parabolic_mean) for the parabolic solver that uses this inverse.

**Inputs:**

- `self`: dimensionless; any float value; no input check is made.

**Result:** The dimensionless inverse hyperbolic sine.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm inverse-hyperbolic-sine function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### atanh

**In plain words:** Finds a helper coordinate from its hyperbolic tangent. Use it to undo a bounded open-path relation.

**More detail:** The result is the real coordinate whose hyperbolic tangent equals the input. A finite real answer requires an input strictly between negative one and one; reaching an endpoint gives an infinite result.

**How it fits:** Use [`tanh`](#tanh) for the forward operation, or [`hyperbolic_from_true`](#hyperbolic_from_true) for an orbital conversion with physical range checks.

**Inputs:**

- `self`: dimensionless in (-1, 1) for a finite real result; no input check is made.

**Result:** The dimensionless inverse hyperbolic tangent.

**It fails when:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

**Method:** Calls the libm inverse-hyperbolic-tangent function.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### is_nan

**In plain words:** Checks whether a number marks an invalid numerical result. Use it to detect NaN.

**More detail:** The result is a Boolean that identifies the special not-a-number float value. A NaN compares unequal even to itself, so the primitive classification operation supplies an explicit check.

**How it fits:** Use [`is_finite`](#is_finite) to reject infinities as well as NaN before a physical calculation.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** A Boolean, true only for NaN; no physical unit.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Uses the primitive float NaN check.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

### eccentric_from_mean_batch

**In plain words:** Finds the helper-circle angles for a table of mean anomalies.

**More detail:** Each row calls the scalar function with the same inputs and preserves its result bits. A failed row receives NaN, and the remaining rows are still evaluated.

**How it fits:** Use [`eccentric_from_mean`](#eccentric_from_mean) for one row, or this call for equally sized columns.

**Inputs:** Columns of `mean_anomaly` in radians and dimensionless `e` in `[0, 1)`, plus an equally sized mutable f64 output slice. Each row has the scalar function's units and limits.

**Result:** Writes one scalar result per row; returns `Ok(())` on success. Empty columns succeed.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written.

**Method:** Calls `eccentric_from_mean` once per row, without changing arithmetic order or using fused multiply-add.

**Sources:** [eccentric_from_mean_batch method](../methods/batch.md#batch-calls); complete.

### true_from_mean_batch

**In plain words:** Finds the direction angles for a table of mean anomalies.

**More detail:** Each row calls the scalar function with the same inputs and preserves its result bits. A failed row receives NaN, and the remaining rows are still evaluated.

**How it fits:** Use [`true_from_mean`](#true_from_mean) for one row, or this call for equally sized columns.

**Inputs:** Columns of `mean_anomaly` in radians and dimensionless nonnegative `e`, plus an equally sized mutable f64 output slice. Each row has the scalar function's units and limits.

**Result:** Writes one scalar result per row; returns `Ok(())` on success. Empty columns succeed.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written.

**Method:** Calls `true_from_mean` once per row, without changing arithmetic order or using fused multiply-add.

**Sources:** [true_from_mean_batch method](../methods/batch.md#batch-calls); complete.

### stumpff_c2_batch

**In plain words:** Finds the Stumpff c2 coefficients for a table of universal variables.

**More detail:** Each row calls the scalar function with the same inputs and preserves its result bits. A failed row receives NaN, and the remaining rows are still evaluated.

**How it fits:** Use [`stumpff_c2`](#stumpff_c2) for one row, or this call for equally sized columns.

**Inputs:** Columns of dimensionless `psi`, plus an equally sized mutable f64 output slice. Each row has the scalar function's units and limits.

**Result:** Writes one scalar result per row; returns `Ok(())` on success. Empty columns succeed.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written.

**Method:** Calls `stumpff_c2` once per row, without changing arithmetic order or using fused multiply-add.

**Sources:** [stumpff_c2_batch method](../methods/batch.md#batch-calls); complete.

### cr3bp_angular_rate_batch

**In plain words:** Finds the angular rates for a table of gravitational scales.

**More detail:** Each row calls the scalar function with the same inputs and preserves its result bits. A failed row receives NaN, and the remaining rows are still evaluated.

**How it fits:** Use [`cr3bp_angular_rate`](#cr3bp_angular_rate) for one row, or this call for equally sized columns.

**Inputs:** Columns of positive `mu_total` in L^3/t^2 and positive separation `a` in L, plus an equally sized mutable f64 output slice. Each row has the scalar function's units and limits.

**Result:** Writes one scalar result per row; returns `Ok(())` on success. Empty columns succeed.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written.

**Method:** Calls `cr3bp_angular_rate` once per row, without changing arithmetic order or using fused multiply-add.

**Sources:** [cr3bp_angular_rate_batch method](../methods/batch.md#batch-calls); complete.

### is_finite

**In plain words:** Checks whether a number has an ordinary finite value. Use it to reject infinity and NaN.

**More detail:** The result is a Boolean that is true only for a value that is neither infinite nor NaN. This primitive check classifies the stored number without testing whether it satisfies an orbit-specific range.

**How it fits:** Use [`is_nan`](#is_nan) when you need to distinguish NaN from other invalid physical inputs.

**Inputs:**

- `self`: any float value; any physical unit is accepted, and no input check is made.

**Result:** A Boolean, true for finite numbers; no physical unit.

**It fails when:** It returns no error; all float values are accepted, including infinity and NaN.

**Method:** Uses the primitive float finiteness check.

**Uncertain form:** none. This function takes plain numbers only (floating-point helper; uncertainty plumbing is separate).

## More forms with uncertainty

### edelbaum_delta_v_u

**In plain words:** Estimates the uncertainty in `edelbaum_delta_v` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`edelbaum_delta_v`](#edelbaum_delta_v) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`edelbaum_delta_v`](#edelbaum_delta_v) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::edelbaum_delta_v_u`. See the runnable Rust API example for this form.

### edelbaum_start_yaw_u

**In plain words:** Estimates the uncertainty in `edelbaum_start_yaw` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`edelbaum_start_yaw`](#edelbaum_start_yaw) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`edelbaum_start_yaw`](#edelbaum_start_yaw) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::edelbaum_start_yaw_u`. See the runnable Rust API example for this form.

### constant_acceleration_time_u

**In plain words:** Estimates the uncertainty in `constant_acceleration_time` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`constant_acceleration_time`](#constant_acceleration_time) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`constant_acceleration_time`](#constant_acceleration_time) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::constant_acceleration_time_u`. See the runnable Rust API example for this form.

### oberth_excess_speed_u

**In plain words:** Estimates the uncertainty in `oberth_excess_speed` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`oberth_excess_speed`](#oberth_excess_speed) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`oberth_excess_speed`](#oberth_excess_speed) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::oberth_excess_speed_u`. See the runnable Rust API example for this form.

### ground_track_shift_u

**In plain words:** Estimates the uncertainty in `ground_track_shift` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`ground_track_shift`](#ground_track_shift) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`ground_track_shift`](#ground_track_shift) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::ground_track_shift_u`. See the runnable Rust API example for this form.

### repeat_ground_track_semi_major_axis_u

**In plain words:** Estimates the uncertainty in `repeat_ground_track_semi_major_axis` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`repeat_ground_track_semi_major_axis`](#repeat_ground_track_semi_major_axis) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`repeat_ground_track_semi_major_axis`](#repeat_ground_track_semi_major_axis) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::repeat_ground_track_semi_major_axis_u`. See the runnable Rust API example for this form.

### hill_drift_per_orbit_u

**In plain words:** Estimates the uncertainty in `hill_drift_per_orbit` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`hill_drift_per_orbit`](#hill_drift_per_orbit) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`hill_drift_per_orbit`](#hill_drift_per_orbit) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::hill_drift_per_orbit_u`. See the runnable Rust API example for this form.

### hill_drift_rate_u

**In plain words:** Estimates the uncertainty in `hill_drift_rate` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`hill_drift_rate`](#hill_drift_rate) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`hill_drift_rate`](#hill_drift_rate) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::hill_drift_rate_u`. See the runnable Rust API example for this form.

### cr3bp_mass_ratio_u

**In plain words:** Estimates the uncertainty in `cr3bp_mass_ratio` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`cr3bp_mass_ratio`](#cr3bp_mass_ratio) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`cr3bp_mass_ratio`](#cr3bp_mass_ratio) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::cr3bp_mass_ratio_u`. See the runnable Rust API example for this form.

### cr3bp_angular_rate_u

**In plain words:** Estimates the uncertainty in `cr3bp_angular_rate` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`cr3bp_angular_rate`](#cr3bp_angular_rate) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`cr3bp_angular_rate`](#cr3bp_angular_rate) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::cr3bp_angular_rate_u`. See the runnable Rust API example for this form.

### cr3bp_time_to_si_u

**In plain words:** Estimates the uncertainty in `cr3bp_time_to_si` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`cr3bp_time_to_si`](#cr3bp_time_to_si) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`cr3bp_time_to_si`](#cr3bp_time_to_si) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::cr3bp_time_to_si_u`. See the runnable Rust API example for this form.

### cr3bp_time_from_si_u

**In plain words:** Estimates the uncertainty in `cr3bp_time_from_si` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`cr3bp_time_from_si`](#cr3bp_time_from_si) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`cr3bp_time_from_si`](#cr3bp_time_from_si) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_rest::cr3bp_time_from_si_u`. See the runnable Rust API example for this form.

### add_u
**In plain words:** Estimates the uncertainty in `add` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; correlations between output components are not returned.
**How it fits:** Use [`add`](#add) for the value without uncertainty.
**Inputs:** A measured value and nonnegative standard deviation for each component of both vectors, in the units and frame of [`add`](#add).
**Result:** Three marginal results with the plain value and its standard deviation in the same units.
**It fails when:** A result or standard deviation is not finite.
**Method:** Analytic derivatives of the elementary vector identity, accumulated with `libm::hypot` for independent inputs.
**Precision:** Values match the plain call bit for bit. Standard deviations are local first-order approximations; use a full covariance calculation when correlations matter.
**Rust:** `ricemath_orbit::uncertain_vectors::add_u`.
**Call:**
```rust
pub fn add_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:** See the runnable example in the Rust API documentation for `uncertain_vectors::add_u`.

**Sources:** [add_u method](../methods/vector.md#add_u); complete.

### sub_u
**In plain words:** Estimates the uncertainty in `sub` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; correlations between output components are not returned.
**How it fits:** Use [`sub`](#sub) for the value without uncertainty.
**Inputs:** A measured value and nonnegative standard deviation for each component of both vectors, in the units and frame of [`sub`](#sub).
**Result:** Three marginal results with the plain value and its standard deviation in the same units.
**It fails when:** A result or standard deviation is not finite.
**Method:** Analytic derivatives of the elementary vector identity, accumulated with `libm::hypot` for independent inputs.
**Precision:** Values match the plain call bit for bit. Standard deviations are local first-order approximations; use a full covariance calculation when correlations matter.
**Rust:** `ricemath_orbit::uncertain_vectors::sub_u`.
**Call:**
```rust
pub fn sub_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:** See the runnable example in the Rust API documentation for `uncertain_vectors::sub_u`.

**Sources:** [sub_u method](../methods/vector.md#sub_u); complete.

### dot_u
**In plain words:** Estimates the uncertainty in `dot` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; correlations between output components are not returned.
**How it fits:** Use [`dot`](#dot) for the value without uncertainty.
**Inputs:** A measured value and nonnegative standard deviation for each component of both vectors, in the units and frame of [`dot`](#dot).
**Result:** One result with the plain value and its standard deviation in the same units.
**It fails when:** A result or standard deviation is not finite.
**Method:** Analytic derivatives of the elementary vector identity, accumulated with `libm::hypot` for independent inputs.
**Precision:** Values match the plain call bit for bit. Standard deviations are local first-order approximations; use a full covariance calculation when correlations matter.
**Rust:** `ricemath_orbit::uncertain_vectors::dot_u`.
**Call:**
```rust
pub fn dot_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:** See the runnable example in the Rust API documentation for `uncertain_vectors::dot_u`.

**Sources:** [dot_u method](../methods/vector.md#dot_u); complete.

### cross_u
**In plain words:** Estimates the uncertainty in `cross` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; correlations between output components are not returned.
**How it fits:** Use [`cross`](#cross) for the value without uncertainty.
**Inputs:** A measured value and nonnegative standard deviation for each component of both vectors, in the units and frame of [`cross`](#cross).
**Result:** Three marginal results with the plain value and its standard deviation in the same units.
**It fails when:** A result or standard deviation is not finite.
**Method:** Analytic derivatives of the elementary vector identity, accumulated with `libm::hypot` for independent inputs.
**Precision:** Values match the plain call bit for bit. Standard deviations are local first-order approximations; use a full covariance calculation when correlations matter.
**Rust:** `ricemath_orbit::uncertain_vectors::cross_u`.
**Call:**
```rust
pub fn cross_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:** See the runnable example in the Rust API documentation for `uncertain_vectors::cross_u`.

**Sources:** [cross_u method](../methods/vector.md#cross_u); complete.

### norm_u
**In plain words:** Estimates the uncertainty in `norm` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; correlations between output components are not returned.
**How it fits:** Use [`norm`](#norm) for the value without uncertainty.
**Inputs:** A measured value and nonnegative standard deviation for each component of the vector, in the units and frame of [`norm`](#norm).
**Result:** One result with the plain value and its standard deviation in the same units.
**It fails when:** A result or standard deviation is not finite. At zero norm, any uncertain component has no single derivative.
**Method:** Analytic derivatives of the elementary vector identity, accumulated with `libm::hypot` for independent inputs.
**Precision:** Values match the plain call bit for bit. Standard deviations are local first-order approximations; use a full covariance calculation when correlations matter.
**Rust:** `ricemath_orbit::uncertain_vectors::norm_u`.
**Call:**
```rust
pub fn norm_u(
    a: [Measured<f64>; 3],
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:** See the runnable example in the Rust API documentation for `uncertain_vectors::norm_u`.

**Sources:** [norm_u method](../methods/vector.md#norm_u); complete.

### scale_u

**In plain words:** Estimates the uncertainty in `scale` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`scale`](#scale) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`scale`](#scale) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_vectors::scale_u`. See the runnable Rust API example for this form.

**Sources:** [scale_u method](../methods/vector.md#scale); complete.

### jacobi_constant_u

**In plain words:** Estimates the uncertainty in `jacobi_constant` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`jacobi_constant`](#jacobi_constant) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`jacobi_constant`](#jacobi_constant) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_vectors::jacobi_constant_u`. See the runnable Rust API example for this form.

**Sources:** [jacobi_constant_u method](../methods/three_body.md#jacobi_constant); complete.

### cr3bp_acceleration_u

**In plain words:** Estimates the uncertainty in `cr3bp_acceleration` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`cr3bp_acceleration`](#cr3bp_acceleration) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`cr3bp_acceleration`](#cr3bp_acceleration) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_vectors::cr3bp_acceleration_u`. See the runnable Rust API example for this form.

**Sources:** [cr3bp_acceleration_u method](../methods/three_body.md#cr3bp_acceleration); complete.

### cw_propagate_u

**In plain words:** Estimates the uncertainty in `cw_propagate` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`cw_propagate`](#cw_propagate) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`cw_propagate`](#cw_propagate) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_vectors::cw_propagate_u`. See the runnable Rust API example for this form.

**Sources:** [cw_propagate_u method](../methods/relative.md#cw_propagate); complete.

### cw_two_impulse_u

**In plain words:** Estimates the uncertainty in `cw_two_impulse` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`cw_two_impulse`](#cw_two_impulse) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`cw_two_impulse`](#cw_two_impulse) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_vectors::cw_two_impulse_u`. See the runnable Rust API example for this form.

**Sources:** [cw_two_impulse_u method](../methods/relative.md#cw_two_impulse); complete.

### lambert_parabolic_time_u

**In plain words:** Estimates the uncertainty in `lambert_parabolic_time` from independent measured inputs.

**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.

**How it fits:** Use [`lambert_parabolic_time`](#lambert_parabolic_time) when inputs are exact or when you propagate a full covariance separately.

**Inputs:** The real inputs of [`lambert_parabolic_time`](#lambert_parabolic_time) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.

**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.

**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.

**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.

**Rust:** `ricemath_orbit::uncertain_vectors::lambert_parabolic_time_u`. See the runnable Rust API example for this form.

**Sources:** [lambert_parabolic_time_u method](../methods/lambert.md#lambert_parabolic_time); complete.

## Technical notes

The uncertainty forms assume independent inputs and return local first-order estimates.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
