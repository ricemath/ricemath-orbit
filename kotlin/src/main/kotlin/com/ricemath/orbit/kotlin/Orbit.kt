// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.orbit.kotlin

import com.ricemath.orbit.Orbit as JavaOrbit

/**
 * Gives the version text of the C library.
 *
 * @return the version text
 */
fun version(): String = JavaOrbit.version()

/**
 * Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.
 *
 * @param eccentricAnomaly eccentric anomaly in rad; any finite value
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @return True anomaly in rad, with full turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueFromEccentric(eccentricAnomaly: Double, e: Double): Double = JavaOrbit.trueFromEccentric(eccentricAnomaly, e)

/**
 * Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.
 *
 * @param eccentricAnomaly eccentric anomaly in rad; any finite value
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @return True anomaly in rad, with full turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueFromEccentric(eccentricAnomaly: Float, e: Float): Float = JavaOrbit.trueFromEccentric(eccentricAnomaly, e)

/**
 * Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.
 *
 * @param trueAnomaly true anomaly in rad; any finite value
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @return Eccentric anomaly in rad, with full turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun eccentricFromTrue(trueAnomaly: Double, e: Double): Double = JavaOrbit.eccentricFromTrue(trueAnomaly, e)

/**
 * Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.
 *
 * @param trueAnomaly true anomaly in rad; any finite value
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @return Eccentric anomaly in rad, with full turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun eccentricFromTrue(trueAnomaly: Float, e: Float): Float = JavaOrbit.eccentricFromTrue(trueAnomaly, e)

/**
 * Turns an oval path location into a time coordinate. Use it to connect that location to time.
 *
 * @param eccentricAnomaly eccentric anomaly in rad; any finite value
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @return Elliptic mean anomaly in rad, with full turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun meanFromEccentric(eccentricAnomaly: Double, e: Double): Double = JavaOrbit.meanFromEccentric(eccentricAnomaly, e)

/**
 * Turns an oval path location into a time coordinate. Use it to connect that location to time.
 *
 * @param eccentricAnomaly eccentric anomaly in rad; any finite value
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @return Elliptic mean anomaly in rad, with full turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun meanFromEccentric(eccentricAnomaly: Float, e: Float): Float = JavaOrbit.meanFromEccentric(eccentricAnomaly, e)

/**
 * Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.
 *
 * @param hyperbolicAnomaly dimensionless hyperbolic anomaly; any finite value
 * @param e dimensionless eccentricity; finite and greater than one
 * @return True anomaly in rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueFromHyperbolic(hyperbolicAnomaly: Double, e: Double): Double = JavaOrbit.trueFromHyperbolic(hyperbolicAnomaly, e)

/**
 * Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.
 *
 * @param hyperbolicAnomaly dimensionless hyperbolic anomaly; any finite value
 * @param e dimensionless eccentricity; finite and greater than one
 * @return True anomaly in rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueFromHyperbolic(hyperbolicAnomaly: Float, e: Float): Float = JavaOrbit.trueFromHyperbolic(hyperbolicAnomaly, e)

/**
 * Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.
 *
 * @param trueAnomaly true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value
 * @param e dimensionless eccentricity; finite and greater than one
 * @return Dimensionless hyperbolic anomaly
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun hyperbolicFromTrue(trueAnomaly: Double, e: Double): Double = JavaOrbit.hyperbolicFromTrue(trueAnomaly, e)

/**
 * Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.
 *
 * @param trueAnomaly true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value
 * @param e dimensionless eccentricity; finite and greater than one
 * @return Dimensionless hyperbolic anomaly
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun hyperbolicFromTrue(trueAnomaly: Float, e: Float): Float = JavaOrbit.hyperbolicFromTrue(trueAnomaly, e)

/**
 * Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.
 *
 * @param hyperbolicAnomaly dimensionless hyperbolic anomaly; any finite value
 * @param e dimensionless eccentricity; finite and greater than one
 * @return Dimensionless hyperbolic mean anomaly
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun meanFromHyperbolic(hyperbolicAnomaly: Double, e: Double): Double = JavaOrbit.meanFromHyperbolic(hyperbolicAnomaly, e)

/**
 * Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.
 *
 * @param hyperbolicAnomaly dimensionless hyperbolic anomaly; any finite value
 * @param e dimensionless eccentricity; finite and greater than one
 * @return Dimensionless hyperbolic mean anomaly
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun meanFromHyperbolic(hyperbolicAnomaly: Float, e: Float): Float = JavaOrbit.meanFromHyperbolic(hyperbolicAnomaly, e)

/**
 * Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.
 *
 * @param meanAnomaly elliptic mean anomaly in rad; any finite value
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @return Eccentric anomaly in rad, with full turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun eccentricFromMean(meanAnomaly: Double, e: Double): Double = JavaOrbit.eccentricFromMean(meanAnomaly, e)

/**
 * Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.
 *
 * @param meanAnomaly elliptic mean anomaly in rad; any finite value
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @return Eccentric anomaly in rad, with full turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun eccentricFromMean(meanAnomaly: Float, e: Float): Float = JavaOrbit.eccentricFromMean(meanAnomaly, e)

/**
 * Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.
 *
 * @param meanAnomaly dimensionless hyperbolic mean anomaly; any finite value
 * @param e dimensionless eccentricity; finite and greater than one
 * @return Dimensionless hyperbolic anomaly
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun hyperbolicFromMean(meanAnomaly: Double, e: Double): Double = JavaOrbit.hyperbolicFromMean(meanAnomaly, e)

/**
 * Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.
 *
 * @param meanAnomaly dimensionless hyperbolic mean anomaly; any finite value
 * @param e dimensionless eccentricity; finite and greater than one
 * @return Dimensionless hyperbolic anomaly
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun hyperbolicFromMean(meanAnomaly: Float, e: Float): Float = JavaOrbit.hyperbolicFromMean(meanAnomaly, e)

/**
 * Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.
 *
 * @param meanAnomaly dimensionless parabolic mean anomaly from Barker's equation; any finite value
 * @return True anomaly in rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueFromParabolicMean(meanAnomaly: Double): Double = JavaOrbit.trueFromParabolicMean(meanAnomaly)

/**
 * Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.
 *
 * @param meanAnomaly dimensionless parabolic mean anomaly from Barker's equation; any finite value
 * @return True anomaly in rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueFromParabolicMean(meanAnomaly: Float): Float = JavaOrbit.trueFromParabolicMean(meanAnomaly)

/**
 * Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.
 *
 * @param trueAnomaly true anomaly, with magnitude less than mathematical pi in rad; any finite value
 * @return Dimensionless parabolic mean anomaly
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun parabolicMeanFromTrue(trueAnomaly: Double): Double = JavaOrbit.parabolicMeanFromTrue(trueAnomaly)

/**
 * Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.
 *
 * @param trueAnomaly true anomaly, with magnitude less than mathematical pi in rad; any finite value
 * @return Dimensionless parabolic mean anomaly
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun parabolicMeanFromTrue(trueAnomaly: Float): Float = JavaOrbit.parabolicMeanFromTrue(trueAnomaly)

/**
 * Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.
 *
 * @param meanAnomaly finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola
 * @param e dimensionless eccentricity; finite and at least zero
 * @return True anomaly in rad; full turns are retained for an ellipse
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueFromMean(meanAnomaly: Double, e: Double): Double = JavaOrbit.trueFromMean(meanAnomaly, e)

/**
 * Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.
 *
 * @param meanAnomaly finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola
 * @param e dimensionless eccentricity; finite and at least zero
 * @return True anomaly in rad; full turns are retained for an ellipse
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueFromMean(meanAnomaly: Float, e: Float): Float = JavaOrbit.trueFromMean(meanAnomaly, e)

/**
 * Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
 *
 * @param psi dimensionless universal-variable argument `alpha * chi^2`; any finite value
 * @return Dimensionless helper value; at zero the value is one half
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun stumpffC2(psi: Double): Double = JavaOrbit.stumpffC2(psi)

/**
 * Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
 *
 * @param psi dimensionless universal-variable argument `alpha * chi^2`; any finite value
 * @return Dimensionless helper value; at zero the value is one half
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun stumpffC2(psi: Float): Float = JavaOrbit.stumpffC2(psi)

/**
 * Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
 *
 * @param psi dimensionless universal-variable argument `alpha * chi^2`; any finite value
 * @return Dimensionless helper value; at zero the value is one sixth
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun stumpffC3(psi: Double): Double = JavaOrbit.stumpffC3(psi)

/**
 * Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
 *
 * @param psi dimensionless universal-variable argument `alpha * chi^2`; any finite value
 * @return Dimensionless helper value; at zero the value is one sixth
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun stumpffC3(psi: Float): Float = JavaOrbit.stumpffC3(psi)

/**
 * Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.
 *
 * @param elements classical input, with the fields and limits above
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return A state with position in `L` and velocity in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun classicalToState(elements: Classical, mu: Double = EARTH_MU): State = JavaOrbit.classicalToState(elements, mu)

/**
 * Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.
 *
 * @param elements classical input, with the fields and limits above
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return A state with position in `L` and velocity in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun classicalToState(elements: ClassicalF32, mu: Float = EARTH_MU_F32): StateF32 = JavaOrbit.classicalToState(elements, mu)

/**
 * Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.
 *
 * @param state state input, with the fields and limits above
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Classical elements with the units and principal angle ranges above
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun stateToClassical(state: State, mu: Double = EARTH_MU): Classical = JavaOrbit.stateToClassical(state, mu)

/**
 * Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.
 *
 * @param state state input, with the fields and limits above
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Classical elements with the units and principal angle ranges above
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun stateToClassical(state: StateF32, mu: Float = EARTH_MU_F32): ClassicalF32 = JavaOrbit.stateToClassical(state, mu)

/**
 * Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.
 *
 * @param elements equinoctial input, with the fields and limits above
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return A state with position in `L` and velocity in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun equinoctialToState(elements: Equinoctial, mu: Double = EARTH_MU): State = JavaOrbit.equinoctialToState(elements, mu)

/**
 * Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.
 *
 * @param elements equinoctial input, with the fields and limits above
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return A state with position in `L` and velocity in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun equinoctialToState(elements: EquinoctialF32, mu: Float = EARTH_MU_F32): StateF32 = JavaOrbit.equinoctialToState(elements, mu)

/**
 * Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.
 *
 * @param state state input, with the fields and limits above
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun stateToEquinoctial(state: State, mu: Double = EARTH_MU): Equinoctial = JavaOrbit.stateToEquinoctial(state, mu)

/**
 * Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.
 *
 * @param state state input, with the fields and limits above
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun stateToEquinoctial(state: StateF32, mu: Float = EARTH_MU_F32): EquinoctialF32 = JavaOrbit.stateToEquinoctial(state, mu)

/**
 * Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.
 *
 * @param elements classical input, with the fields and limits above
 * @return Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun classicalToEquinoctial(elements: Classical): Equinoctial = JavaOrbit.classicalToEquinoctial(elements)

/**
 * Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.
 *
 * @param elements classical input, with the fields and limits above
 * @return Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun classicalToEquinoctial(elements: ClassicalF32): EquinoctialF32 = JavaOrbit.classicalToEquinoctial(elements)

/**
 * Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.
 *
 * @param elements equinoctial input, with the fields and limits above
 * @return Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun equinoctialToClassical(elements: Equinoctial): Classical = JavaOrbit.equinoctialToClassical(elements)

/**
 * Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.
 *
 * @param elements equinoctial input, with the fields and limits above
 * @return Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun equinoctialToClassical(elements: EquinoctialF32): ClassicalF32 = JavaOrbit.equinoctialToClassical(elements)

/**
 * Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.
 *
 * @param state state input, with the fields and limits above
 * @param dt time step in `t`; finite, with either sign or zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return A state with position in `L` and velocity in `L/t`, in the input frame
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun propagate(state: State, dt: Double, mu: Double = EARTH_MU): State = JavaOrbit.propagate(state, dt, mu)

/**
 * Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.
 *
 * @param state state input, with the fields and limits above
 * @param dt time step in `t`; finite, with either sign or zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return A state with position in `L` and velocity in `L/t`, in the input frame
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun propagate(state: StateF32, dt: Float, mu: Float = EARTH_MU_F32): StateF32 = JavaOrbit.propagate(state, dt, mu)

/**
 * Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.
 *
 * @param a semi-major axis in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
 * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
 * @return `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun j2Rates(a: Double, e: Double, i: Double, mu: Double, j2: Double, rEq: Double): J2RatesResult = JavaOrbit.j2Rates(a, e, i, mu, j2, rEq)

/**
 * Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.
 *
 * @param a semi-major axis in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
 * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
 * @return `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun j2Rates(a: Float, e: Float, i: Float, mu: Float, j2: Float, rEq: Float): J2RatesResultF32 = JavaOrbit.j2Rates(a, e, i, mu, j2, rEq)

/**
 * Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.
 *
 * @param r1 starting circular radius in `L`; finite and greater than zero
 * @param r2 ending circular radius in `L`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun hohmann(r1: Double, r2: Double, mu: Double = EARTH_MU): HohmannResult = JavaOrbit.hohmann(r1, r2, mu)

/**
 * Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.
 *
 * @param r1 starting circular radius in `L`; finite and greater than zero
 * @param r2 ending circular radius in `L`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun hohmann(r1: Float, r2: Float, mu: Float = EARTH_MU_F32): HohmannResultF32 = JavaOrbit.hohmann(r1, r2, mu)

/**
 * Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.
 *
 * @param r1 starting circular radius in `L`; finite and greater than zero
 * @param rb intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`
 * @param r2 ending circular radius in `L`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun bielliptic(r1: Double, rb: Double, r2: Double, mu: Double = EARTH_MU): BiellipticResult = JavaOrbit.bielliptic(r1, rb, r2, mu)

/**
 * Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.
 *
 * @param r1 starting circular radius in `L`; finite and greater than zero
 * @param rb intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`
 * @param r2 ending circular radius in `L`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun bielliptic(r1: Float, rb: Float, r2: Float, mu: Float = EARTH_MU_F32): BiellipticResultF32 = JavaOrbit.bielliptic(r1, rb, r2, mu)

/**
 * Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.
 *
 * @param v speed before and after the turn in `L/t`; finite and at least zero
 * @param angle angle between the old and new velocity directions in rad; finite in `[0, pi]`
 * @return Nonnegative delta-v magnitude in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun planeChange(v: Double, angle: Double): Double = JavaOrbit.planeChange(v, angle)

/**
 * Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.
 *
 * @param v speed before and after the turn in `L/t`; finite and at least zero
 * @param angle angle between the old and new velocity directions in rad; finite in `[0, pi]`
 * @return Nonnegative delta-v magnitude in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun planeChange(v: Float, angle: Float): Float = JavaOrbit.planeChange(v, angle)

/**
 * Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.
 *
 * @param v1 speed before the burn in `L/t`; finite and at least zero
 * @param v2 speed after the burn in `L/t`; finite and at least zero
 * @param angle angle between the old and new velocity directions in rad; finite in `[0, pi]`
 * @return Nonnegative delta-v magnitude in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun combinedPlaneChange(v1: Double, v2: Double, angle: Double): Double = JavaOrbit.combinedPlaneChange(v1, v2, angle)

/**
 * Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.
 *
 * @param v1 speed before the burn in `L/t`; finite and at least zero
 * @param v2 speed after the burn in `L/t`; finite and at least zero
 * @param angle angle between the old and new velocity directions in rad; finite in `[0, pi]`
 * @return Nonnegative delta-v magnitude in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun combinedPlaneChange(v1: Float, v2: Float, angle: Float): Float = JavaOrbit.combinedPlaneChange(v1, v2, angle)

/**
 * Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.
 *
 * @param r0 starting radius in `L`; finite and greater than zero
 * @param rv0 starting position dot velocity in `L^2/t`; any finite value
 * @param alpha reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value
 * @param dt time step in `t`; finite, with either sign or zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Universal anomaly `chi` in `sqrt(L)`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun universalAnomaly(r0: Double, rv0: Double, alpha: Double, dt: Double, mu: Double = EARTH_MU): Double = JavaOrbit.universalAnomaly(r0, rv0, alpha, dt, mu)

/**
 * Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.
 *
 * @param r0 starting radius in `L`; finite and greater than zero
 * @param rv0 starting position dot velocity in `L^2/t`; any finite value
 * @param alpha reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value
 * @param dt time step in `t`; finite, with either sign or zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Universal anomaly `chi` in `sqrt(L)`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun universalAnomaly(r0: Float, rv0: Float, alpha: Float, dt: Float, mu: Float = EARTH_MU_F32): Float = JavaOrbit.universalAnomaly(r0, rv0, alpha, dt, mu)

/**
 * Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.
 *
 * @param a semi-major axis in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @param raanDot desired node longitude rate in `rad/t`; any finite value
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
 * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
 * @return Inclination in `[0, pi]` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun sunSynchronousInclination(a: Double, e: Double, raanDot: Double, mu: Double, j2: Double, rEq: Double): Double = JavaOrbit.sunSynchronousInclination(a, e, raanDot, mu, j2, rEq)

/**
 * Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.
 *
 * @param a semi-major axis in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @param raanDot desired node longitude rate in `rad/t`; any finite value
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
 * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
 * @return Inclination in `[0, pi]` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun sunSynchronousInclination(a: Float, e: Float, raanDot: Float, mu: Float, j2: Float, rEq: Float): Float = JavaOrbit.sunSynchronousInclination(a, e, raanDot, mu, j2, rEq)

/**
 * Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param tof travel time in `t`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambert(r1: DoubleArray, r2: DoubleArray, tof: Double, mu: Double, direction: Direction = Direction.PROGRADE): LambertResult = JavaOrbit.lambert(r1, r2, tof, mu, direction)

/**
 * Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param tof travel time in `t`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambert(r1: FloatArray, r2: FloatArray, tof: Float, mu: Float, direction: Direction = Direction.PROGRADE): LambertResultF32 = JavaOrbit.lambert(r1, r2, tof, mu, direction)

/**
 * Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.
 *
 * @param a semi-major axis in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
 * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
 * @return Node-to-node period in `t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun nodalPeriod(a: Double, e: Double, i: Double, mu: Double, j2: Double, rEq: Double): Double = JavaOrbit.nodalPeriod(a, e, i, mu, j2, rEq)

/**
 * Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.
 *
 * @param a semi-major axis in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
 * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
 * @return Node-to-node period in `t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun nodalPeriod(a: Float, e: Float, i: Float, mu: Float, j2: Float, rEq: Float): Float = JavaOrbit.nodalPeriod(a, e, i, mu, j2, rEq)

/**
 * Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.
 *
 * @param a semi-major axis in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
 * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
 * @return Periapsis rotation period in `t`, using the magnitude of its rate
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun apsidalPeriod(a: Double, e: Double, i: Double, mu: Double, j2: Double, rEq: Double): Double = JavaOrbit.apsidalPeriod(a, e, i, mu, j2, rEq)

/**
 * Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.
 *
 * @param a semi-major axis in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
 * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
 * @return Periapsis rotation period in `t`, using the magnitude of its rate
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun apsidalPeriod(a: Float, e: Float, i: Float, mu: Float, j2: Float, rEq: Float): Float = JavaOrbit.apsidalPeriod(a, e, i, mu, j2, rEq)

/**
 * Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.
 *
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
 * @param raanDot desired node longitude rate in `rad/t`; any finite value
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
 * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
 * @return Semi-major axis in `L`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun sunSynchronousSemiMajorAxis(e: Double, i: Double, raanDot: Double, mu: Double, j2: Double, rEq: Double): Double = JavaOrbit.sunSynchronousSemiMajorAxis(e, i, raanDot, mu, j2, rEq)

/**
 * Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.
 *
 * @param e dimensionless eccentricity; finite in `[0, 1)`
 * @param i inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound
 * @param raanDot desired node longitude rate in `rad/t`; any finite value
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value, including zero and either sign
 * @param rEq equatorial radius of the central body in `L`; finite and greater than zero
 * @return Semi-major axis in `L`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun sunSynchronousSemiMajorAxis(e: Float, i: Float, raanDot: Float, mu: Float, j2: Float, rEq: Float): Float = JavaOrbit.sunSynchronousSemiMajorAxis(e, i, raanDot, mu, j2, rEq)

/**
 * Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.
 *
 * @param p semi-latus rectum in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite and at least zero
 * @param nu1 starting true anomaly in rad; any finite value
 * @param nu2 ending true anomaly in rad; any finite value
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Time in `t`; in `[0, period)` for an ellipse, and signed for an open path
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun timeOfFlight(p: Double, e: Double, nu1: Double, nu2: Double, mu: Double = EARTH_MU): Double = JavaOrbit.timeOfFlight(p, e, nu1, nu2, mu)

/**
 * Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.
 *
 * @param p semi-latus rectum in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite and at least zero
 * @param nu1 starting true anomaly in rad; any finite value
 * @param nu2 ending true anomaly in rad; any finite value
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Time in `t`; in `[0, period)` for an ellipse, and signed for an open path
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun timeOfFlight(p: Float, e: Float, nu1: Float, nu2: Float, mu: Float = EARTH_MU_F32): Float = JavaOrbit.timeOfFlight(p, e, nu1, nu2, mu)

/**
 * Tells you the direction to a body after a time step. Use it when you know its path and starting direction.
 *
 * @param p semi-latus rectum in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite and at least zero
 * @param nu0 starting true anomaly in rad; any finite value
 * @param dt time step in `t`; finite, with either sign or zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return True anomaly in `(-pi, pi]` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueAtTime(p: Double, e: Double, nu0: Double, dt: Double, mu: Double = EARTH_MU): Double = JavaOrbit.trueAtTime(p, e, nu0, dt, mu)

/**
 * Tells you the direction to a body after a time step. Use it when you know its path and starting direction.
 *
 * @param p semi-latus rectum in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite and at least zero
 * @param nu0 starting true anomaly in rad; any finite value
 * @param dt time step in `t`; finite, with either sign or zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return True anomaly in `(-pi, pi]` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueAtTime(p: Float, e: Float, nu0: Float, dt: Float, mu: Float = EARTH_MU_F32): Float = JavaOrbit.trueAtTime(p, e, nu0, dt, mu)

/**
 * Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.
 *
 * @param r starting circular radius in `L`; finite and greater than zero
 * @param vInf speed remaining far from the central body in `L/t`; finite and at least zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Departure delta-v magnitude in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun departureDeltaV(r: Double, vInf: Double, mu: Double = EARTH_MU): Double = JavaOrbit.departureDeltaV(r, vInf, mu)

/**
 * Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.
 *
 * @param r starting circular radius in `L`; finite and greater than zero
 * @param vInf speed remaining far from the central body in `L/t`; finite and at least zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Departure delta-v magnitude in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun departureDeltaV(r: Float, vInf: Float, mu: Float = EARTH_MU_F32): Float = JavaOrbit.departureDeltaV(r, vInf, mu)

/**
 * Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.
 *
 * @param r1 starting circular radius in `L`; finite and greater than zero
 * @param r2 target circular radius in `L`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Target lead angle in rad, without wrapping; a negative value means the target is behind
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun rendezvousPhaseAngle(r1: Double, r2: Double, mu: Double = EARTH_MU): Double = JavaOrbit.rendezvousPhaseAngle(r1, r2, mu)

/**
 * Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.
 *
 * @param r1 starting circular radius in `L`; finite and greater than zero
 * @param r2 target circular radius in `L`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Target lead angle in rad, without wrapping; a negative value means the target is behind
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun rendezvousPhaseAngle(r1: Float, r2: Float, mu: Float = EARTH_MU_F32): Float = JavaOrbit.rendezvousPhaseAngle(r1, r2, mu)

/**
 * Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.
 *
 * @param r circular radius in `L`; finite and greater than zero
 * @param phase target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period
 * @param revs temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun phasing(r: Double, phase: Double, revs: Int, mu: Double = EARTH_MU): HohmannResult = JavaOrbit.phasing(r, phase, revs, mu)

/**
 * Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.
 *
 * @param r circular radius in `L`; finite and greater than zero
 * @param phase target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period
 * @param revs temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun phasing(r: Float, phase: Float, revs: Int, mu: Float = EARTH_MU_F32): HohmannResultF32 = JavaOrbit.phasing(r, phase, revs, mu)

/**
 * Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.
 *
 * @param e dimensionless eccentricity; finite and at least zero
 * @param nu true anomaly in rad; any finite value
 * @return Flight-path angle in rad; positive for motion away from the centre
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun flightPathAngle(e: Double, nu: Double): Double = JavaOrbit.flightPathAngle(e, nu)

/**
 * Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.
 *
 * @param e dimensionless eccentricity; finite and at least zero
 * @param nu true anomaly in rad; any finite value
 * @return Flight-path angle in rad; positive for motion away from the centre
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun flightPathAngle(e: Float, nu: Float): Float = JavaOrbit.flightPathAngle(e, nu)

/**
 * Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.
 *
 * @param p semi-latus rectum in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite and at least zero
 * @param nu true anomaly in rad; any finite value
 * @return Radius in `L`, measured from the centre rather than the surface
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun radiusAtTrue(p: Double, e: Double, nu: Double): Double = JavaOrbit.radiusAtTrue(p, e, nu)

/**
 * Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.
 *
 * @param p semi-latus rectum in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite and at least zero
 * @param nu true anomaly in rad; any finite value
 * @return Radius in `L`, measured from the centre rather than the surface
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun radiusAtTrue(p: Float, e: Float, nu: Float): Float = JavaOrbit.radiusAtTrue(p, e, nu)

/**
 * Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.
 *
 * @param p semi-latus rectum in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite and at least zero
 * @param nu true anomaly in rad; any finite value
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Speed in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun speedAtTrue(p: Double, e: Double, nu: Double, mu: Double = EARTH_MU): Double = JavaOrbit.speedAtTrue(p, e, nu, mu)

/**
 * Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.
 *
 * @param p semi-latus rectum in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite and at least zero
 * @param nu true anomaly in rad; any finite value
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Speed in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun speedAtTrue(p: Float, e: Float, nu: Float, mu: Float = EARTH_MU_F32): Float = JavaOrbit.speedAtTrue(p, e, nu, mu)

/**
 * Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.
 *
 * @param p semi-latus rectum in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite and at least zero
 * @param r required radius in `L`; finite and greater than zero
 * @return Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueAtRadius(p: Double, e: Double, r: Double): Double = JavaOrbit.trueAtRadius(p, e, r)

/**
 * Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.
 *
 * @param p semi-latus rectum in `L`; finite and greater than zero
 * @param e dimensionless eccentricity; finite and at least zero
 * @param r required radius in `L`; finite and greater than zero
 * @return Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueAtRadius(p: Float, e: Float, r: Float): Float = JavaOrbit.trueAtRadius(p, e, r)

/**
 * Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.
 *
 * @param f the argument f
 * @param g the argument g
 * @param trueLongitude true longitude in rad; any finite value
 * @return Mean longitude in `[0, 2 pi)` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun meanLongitudeFromTrue(f: Double, g: Double, trueLongitude: Double): Double = JavaOrbit.meanLongitudeFromTrue(f, g, trueLongitude)

/**
 * Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.
 *
 * @param f the argument f
 * @param g the argument g
 * @param trueLongitude true longitude in rad; any finite value
 * @return Mean longitude in `[0, 2 pi)` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun meanLongitudeFromTrue(f: Float, g: Float, trueLongitude: Float): Float = JavaOrbit.meanLongitudeFromTrue(f, g, trueLongitude)

/**
 * Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.
 *
 * @param f the argument f
 * @param g the argument g
 * @param meanLongitude mean longitude in rad; any finite value
 * @return Eccentric longitude in `[0, 2 pi)` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun eccentricLongitudeFromMean(f: Double, g: Double, meanLongitude: Double): Double = JavaOrbit.eccentricLongitudeFromMean(f, g, meanLongitude)

/**
 * Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.
 *
 * @param f the argument f
 * @param g the argument g
 * @param meanLongitude mean longitude in rad; any finite value
 * @return Eccentric longitude in `[0, 2 pi)` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun eccentricLongitudeFromMean(f: Float, g: Float, meanLongitude: Float): Float = JavaOrbit.eccentricLongitudeFromMean(f, g, meanLongitude)

/**
 * Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.
 *
 * @param f the argument f
 * @param g the argument g
 * @param meanLongitude mean longitude in rad; any finite value
 * @return True longitude in `[0, 2 pi)` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueLongitudeFromMean(f: Double, g: Double, meanLongitude: Double): Double = JavaOrbit.trueLongitudeFromMean(f, g, meanLongitude)

/**
 * Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.
 *
 * @param f the argument f
 * @param g the argument g
 * @param meanLongitude mean longitude in rad; any finite value
 * @return True longitude in `[0, 2 pi)` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun trueLongitudeFromMean(f: Float, g: Float, meanLongitude: Float): Float = JavaOrbit.trueLongitudeFromMean(f, g, meanLongitude)

/**
 * Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.
 *
 * @param elements elliptic classical input, with the fields and limits above
 * @param dt time step in `t`; finite, with either sign or zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value
 * @param rEq central body equatorial radius in `L`; finite and greater than zero
 * @return Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun propagateJ2Secular(elements: Classical, dt: Double, mu: Double, j2: Double, rEq: Double): Classical = JavaOrbit.propagateJ2Secular(elements, dt, mu, j2, rEq)

/**
 * Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.
 *
 * @param elements elliptic classical input, with the fields and limits above
 * @param dt time step in `t`; finite, with either sign or zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param j2 dimensionless bulge coefficient; any finite value
 * @param rEq central body equatorial radius in `L`; finite and greater than zero
 * @return Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun propagateJ2Secular(elements: ClassicalF32, dt: Float, mu: Float, j2: Float, rEq: Float): ClassicalF32 = JavaOrbit.propagateJ2Secular(elements, dt, mu, j2, rEq)

/**
 * Adds two directed amounts. Use it to combine two position changes or two velocity changes.
 *
 * @param a the argument a (an array of 3 numbers)
 * @param b the argument b (an array of 3 numbers)
 * @return Three-part sum in the input unit
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun add(a: DoubleArray, b: DoubleArray): Vector = JavaOrbit.add(a, b)

/**
 * Adds two directed amounts. Use it to combine two position changes or two velocity changes.
 *
 * @param a the argument a (an array of 3 numbers)
 * @param b the argument b (an array of 3 numbers)
 * @return Three-part sum in the input unit
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun add(a: FloatArray, b: FloatArray): VectorF32 = JavaOrbit.add(a, b)

/**
 * Finds the directed change from one amount to another. Use the new vector first and the old vector second.
 *
 * @param a the argument a (an array of 3 numbers)
 * @param b the argument b (an array of 3 numbers)
 * @return Three-part difference in the input unit
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun sub(a: DoubleArray, b: DoubleArray): Vector = JavaOrbit.sub(a, b)

/**
 * Finds the directed change from one amount to another. Use the new vector first and the old vector second.
 *
 * @param a the argument a (an array of 3 numbers)
 * @param b the argument b (an array of 3 numbers)
 * @return Three-part difference in the input unit
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun sub(a: FloatArray, b: FloatArray): VectorF32 = JavaOrbit.sub(a, b)

/**
 * Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.
 *
 * @param s multiplier; any float value, with the unit needed for the calculation
 * @param a three-part vector; any float parts in a common unit. (an array of 3 numbers)
 * @return A vector whose unit is the product of the input units
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun scale(s: Double, a: DoubleArray): Vector = JavaOrbit.scale(s, a)

/**
 * Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.
 *
 * @param s multiplier; any float value, with the unit needed for the calculation
 * @param a three-part vector; any float parts in a common unit. (an array of 3 numbers)
 * @return A vector whose unit is the product of the input units
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun scale(s: Float, a: FloatArray): VectorF32 = JavaOrbit.scale(s, a)

/**
 * Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.
 *
 * @param a the argument a (an array of 3 numbers)
 * @param b the argument b (an array of 3 numbers)
 * @return One number with the product of the input units
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun dot(a: DoubleArray, b: DoubleArray): Double = JavaOrbit.dot(a, b)

/**
 * Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.
 *
 * @param a the argument a (an array of 3 numbers)
 * @param b the argument b (an array of 3 numbers)
 * @return One number with the product of the input units
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun dot(a: FloatArray, b: FloatArray): Float = JavaOrbit.dot(a, b)

/**
 * Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.
 *
 * @param a the argument a (an array of 3 numbers)
 * @param b the argument b (an array of 3 numbers)
 * @return A perpendicular vector with the product of the input units
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun cross(a: DoubleArray, b: DoubleArray): Vector = JavaOrbit.cross(a, b)

/**
 * Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.
 *
 * @param a the argument a (an array of 3 numbers)
 * @param b the argument b (an array of 3 numbers)
 * @return A perpendicular vector with the product of the input units
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun cross(a: FloatArray, b: FloatArray): VectorF32 = JavaOrbit.cross(a, b)

/**
 * Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.
 *
 * @param a three-part vector with a common unit; no range checks. (an array of 3 numbers)
 * @return Nonnegative vector length in the input unit for finite inputs
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun norm(a: DoubleArray): Double = JavaOrbit.norm(a)

/**
 * Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.
 *
 * @param a three-part vector with a common unit; no range checks. (an array of 3 numbers)
 * @return Nonnegative vector length in the input unit for finite inputs
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun norm(a: FloatArray): Float = JavaOrbit.norm(a)

/**
 * Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.
 *
 * @param elements elliptic classical input, with the fields and limits above
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun classicalToDelaunay(elements: Classical, mu: Double = EARTH_MU): Delaunay = JavaOrbit.classicalToDelaunay(elements, mu)

/**
 * Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.
 *
 * @param elements elliptic classical input, with the fields and limits above
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun classicalToDelaunay(elements: ClassicalF32, mu: Float = EARTH_MU_F32): DelaunayF32 = JavaOrbit.classicalToDelaunay(elements, mu)

/**
 * Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.
 *
 * @param d the argument d
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun delaunayToClassical(d: Delaunay, mu: Double = EARTH_MU): Classical = JavaOrbit.delaunayToClassical(d, mu)

/**
 * Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.
 *
 * @param d the argument d
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun delaunayToClassical(d: DelaunayF32, mu: Float = EARTH_MU_F32): ClassicalF32 = JavaOrbit.delaunayToClassical(d, mu)

/**
 * Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param tof travel time in `t`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @param revs number of full revolutions; integer in `[0, 4294967295]`, dimensionless
 * @param rightBranch true for the right branch, false for the left branch
 * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambertMulti(r1: DoubleArray, r2: DoubleArray, tof: Double, mu: Double, direction: Direction = Direction.PROGRADE, revs: Int, rightBranch: Boolean): LambertResult = JavaOrbit.lambertMulti(r1, r2, tof, mu, direction, revs, rightBranch)

/**
 * Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param tof travel time in `t`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @param revs number of full revolutions; integer in `[0, 4294967295]`, dimensionless
 * @param rightBranch true for the right branch, false for the left branch
 * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambertMulti(r1: FloatArray, r2: FloatArray, tof: Float, mu: Float, direction: Direction = Direction.PROGRADE, revs: Int, rightBranch: Boolean): LambertResultF32 = JavaOrbit.lambertMulti(r1, r2, tof, mu, direction, revs, rightBranch)

/**
 * Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param tof travel time in `t`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambertIzzo(r1: DoubleArray, r2: DoubleArray, tof: Double, mu: Double, direction: Direction = Direction.PROGRADE): LambertResult = JavaOrbit.lambertIzzo(r1, r2, tof, mu, direction)

/**
 * Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param tof travel time in `t`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambertIzzo(r1: FloatArray, r2: FloatArray, tof: Float, mu: Float, direction: Direction = Direction.PROGRADE): LambertResultF32 = JavaOrbit.lambertIzzo(r1, r2, tof, mu, direction)

/**
 * Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param tof travel time in `t`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @param revs number of full revolutions; integer in `[0, 65535]`, dimensionless
 * @param rightBranch true for the right branch, false for the left branch
 * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambertIzzoMulti(r1: DoubleArray, r2: DoubleArray, tof: Double, mu: Double, direction: Direction = Direction.PROGRADE, revs: Int, rightBranch: Boolean): LambertResult = JavaOrbit.lambertIzzoMulti(r1, r2, tof, mu, direction, revs, rightBranch)

/**
 * Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param tof travel time in `t`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @param revs number of full revolutions; integer in `[0, 65535]`, dimensionless
 * @param rightBranch true for the right branch, false for the left branch
 * @return `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambertIzzoMulti(r1: FloatArray, r2: FloatArray, tof: Float, mu: Float, direction: Direction = Direction.PROGRADE, revs: Int, rightBranch: Boolean): LambertResultF32 = JavaOrbit.lambertIzzoMulti(r1, r2, tof, mu, direction, revs, rightBranch)

/**
 * Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @return A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambertMinEnergy(r1: DoubleArray, r2: DoubleArray, mu: Double, direction: Direction = Direction.PROGRADE): Pair = JavaOrbit.lambertMinEnergy(r1, r2, mu, direction)

/**
 * Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @return A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambertMinEnergy(r1: FloatArray, r2: FloatArray, mu: Float, direction: Direction = Direction.PROGRADE): PairF32 = JavaOrbit.lambertMinEnergy(r1, r2, mu, direction)

/**
 * Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @return Parabolic transfer time in `t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambertParabolicTime(r1: DoubleArray, r2: DoubleArray, mu: Double, direction: Direction = Direction.PROGRADE): Double = JavaOrbit.lambertParabolicTime(r1, r2, mu, direction)

/**
 * Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.
 *
 * @param r1 starting position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param r2 ending position vector in `L`; three finite parts and a nonzero vector. (an array of 3 numbers)
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @param direction the direction of travel
 * @return Parabolic transfer time in `t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun lambertParabolicTime(r1: FloatArray, r2: FloatArray, mu: Float, direction: Direction = Direction.PROGRADE): Float = JavaOrbit.lambertParabolicTime(r1, r2, mu, direction)

/**
 * Gives the check digit of a two-line element line. Use it to test a line or to finish one you build.
 *
 * @param line the first 68 characters of the line; no end mark needed
 * @return the digit, 0 to 9
 * @throws OrbitException when the C library rejects the input
 */
fun tleChecksum(line: String): Int = JavaOrbit.tleChecksum(line)

/**
 * Reads the two lines of a two-line element set. Angles stay in degrees and the mean motion in revolutions per day.
 *
 * @param line1 first line, 69 ASCII characters
 * @param line2 second line, 69 ASCII characters
 * @return the fields of the element set
 * @throws OrbitException when a line is not a valid element line
 */
fun parseTle(line1: String, line2: String): Tle = JavaOrbit.parseTle(line1, line2)

/**
 * Prepares a near-Earth SGP4 model from an element set. Use it once, then propagate at many times.
 *
 * @param tle the element set; angles in degrees
 * @param gravity `#GRAVITY_WGS72` (default) or `#GRAVITY_WGS84`
 * @return the model
 * @throws OrbitException when an element is out of range or the period is 225 minutes or more
 */
fun sgp4Init(tle: Tle, gravity: Int): Sgp4Model = JavaOrbit.sgp4Init(tle, gravity)

/**
 * Gives the position and velocity of the satellite in the TEME frame at a time from the element epoch.
 *
 * @param model a model from `#sgp4Init`
 * @param minutes minutes from the epoch; any finite value, also negative
 * @return position in km and velocity in km/s
 * @throws OrbitException when the satellite has decayed or the time is not valid
 */
fun sgp4Propagate(model: Sgp4Model, minutes: Double): State = JavaOrbit.sgp4Propagate(model, minutes)

/**
 * Propagates the uncertainty of `trueFromEccentric`; inputs are independent.
 *
 * @param eccentricAnomaly the measured input eccentric_anomaly
 * @param e the measured input e
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueFromEccentric(eccentricAnomaly: Measured, e: Measured): UncertainResult = JavaOrbit.trueFromEccentric(eccentricAnomaly, e)

/**
 * Propagates the uncertainty of `trueFromEccentric` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs true_from_eccentric
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueFromEccentricPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.trueFromEccentricPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `eccentricFromTrue`; inputs are independent.
 *
 * @param trueAnomaly the measured input true_anomaly
 * @param e the measured input e
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun eccentricFromTrue(trueAnomaly: Measured, e: Measured): UncertainResult = JavaOrbit.eccentricFromTrue(trueAnomaly, e)

/**
 * Propagates the uncertainty of `eccentricFromTrue` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs eccentric_from_true
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun eccentricFromTruePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.eccentricFromTruePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `meanFromEccentric`; inputs are independent.
 *
 * @param eccentricAnomaly the measured input eccentric_anomaly
 * @param e the measured input e
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun meanFromEccentric(eccentricAnomaly: Measured, e: Measured): UncertainResult = JavaOrbit.meanFromEccentric(eccentricAnomaly, e)

/**
 * Propagates the uncertainty of `meanFromEccentric` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs mean_from_eccentric
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun meanFromEccentricPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.meanFromEccentricPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `trueFromHyperbolic`; inputs are independent.
 *
 * @param hyperbolicAnomaly the measured input hyperbolic_anomaly
 * @param e the measured input e
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueFromHyperbolic(hyperbolicAnomaly: Measured, e: Measured): UncertainResult = JavaOrbit.trueFromHyperbolic(hyperbolicAnomaly, e)

/**
 * Propagates the uncertainty of `trueFromHyperbolic` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs true_from_hyperbolic
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueFromHyperbolicPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.trueFromHyperbolicPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `hyperbolicFromTrue`; inputs are independent.
 *
 * @param trueAnomaly the measured input true_anomaly
 * @param e the measured input e
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun hyperbolicFromTrue(trueAnomaly: Measured, e: Measured): UncertainResult = JavaOrbit.hyperbolicFromTrue(trueAnomaly, e)

/**
 * Propagates the uncertainty of `hyperbolicFromTrue` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs hyperbolic_from_true
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun hyperbolicFromTruePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.hyperbolicFromTruePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `meanFromHyperbolic`; inputs are independent.
 *
 * @param hyperbolicAnomaly the measured input hyperbolic_anomaly
 * @param e the measured input e
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun meanFromHyperbolic(hyperbolicAnomaly: Measured, e: Measured): UncertainResult = JavaOrbit.meanFromHyperbolic(hyperbolicAnomaly, e)

/**
 * Propagates the uncertainty of `meanFromHyperbolic` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs mean_from_hyperbolic
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun meanFromHyperbolicPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.meanFromHyperbolicPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `eccentricFromMean`; inputs are independent.
 *
 * @param meanAnomaly the measured input mean_anomaly
 * @param e the measured input e
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun eccentricFromMean(meanAnomaly: Measured, e: Measured): UncertainResult = JavaOrbit.eccentricFromMean(meanAnomaly, e)

/**
 * Propagates the uncertainty of `eccentricFromMean` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs eccentric_from_mean
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun eccentricFromMeanPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.eccentricFromMeanPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `hyperbolicFromMean`; inputs are independent.
 *
 * @param meanAnomaly the measured input mean_anomaly
 * @param e the measured input e
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun hyperbolicFromMean(meanAnomaly: Measured, e: Measured): UncertainResult = JavaOrbit.hyperbolicFromMean(meanAnomaly, e)

/**
 * Propagates the uncertainty of `hyperbolicFromMean` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs hyperbolic_from_mean
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun hyperbolicFromMeanPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.hyperbolicFromMeanPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `trueFromParabolicMean`; inputs are independent.
 *
 * @param meanAnomaly the measured input mean_anomaly
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueFromParabolicMean(meanAnomaly: Measured): UncertainResult = JavaOrbit.trueFromParabolicMean(meanAnomaly)

/**
 * Propagates the uncertainty of `trueFromParabolicMean` from arrays, with a correlation matrix.
 *
 * @param values the 1 nominal values in plain argument order
 * @param stdDevs the 1 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs true_from_parabolic_mean
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueFromParabolicMeanPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.trueFromParabolicMeanPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `parabolicMeanFromTrue`; inputs are independent.
 *
 * @param trueAnomaly the measured input true_anomaly
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun parabolicMeanFromTrue(trueAnomaly: Measured): UncertainResult = JavaOrbit.parabolicMeanFromTrue(trueAnomaly)

/**
 * Propagates the uncertainty of `parabolicMeanFromTrue` from arrays, with a correlation matrix.
 *
 * @param values the 1 nominal values in plain argument order
 * @param stdDevs the 1 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs parabolic_mean_from_true
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun parabolicMeanFromTruePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.parabolicMeanFromTruePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `trueFromMean`; inputs are independent.
 *
 * @param meanAnomaly the measured input mean_anomaly
 * @param e the measured input e
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueFromMean(meanAnomaly: Measured, e: Measured): UncertainResult = JavaOrbit.trueFromMean(meanAnomaly, e)

/**
 * Propagates the uncertainty of `trueFromMean` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs true_from_mean
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueFromMeanPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.trueFromMeanPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `timeOfFlight`; inputs are independent.
 *
 * @param p the measured input p
 * @param e the measured input e
 * @param nu1 the measured input nu1
 * @param nu2 the measured input nu2
 * @param mu the measured input mu
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun timeOfFlight(p: Measured, e: Measured, nu1: Measured, nu2: Measured, mu: Measured = EARTH_MU_F32): UncertainResult = JavaOrbit.timeOfFlight(p, e, nu1, nu2, mu)

/**
 * Propagates the uncertainty of `timeOfFlight` from arrays, with a correlation matrix.
 *
 * @param values the 5 nominal values in plain argument order
 * @param stdDevs the 5 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs time_of_flight
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun timeOfFlightPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.timeOfFlightPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `trueAtTime`; inputs are independent.
 *
 * @param p the measured input p
 * @param e the measured input e
 * @param nu0 the measured input nu0
 * @param dt the measured input dt
 * @param mu the measured input mu
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueAtTime(p: Measured, e: Measured, nu0: Measured, dt: Measured, mu: Measured = EARTH_MU_F32): UncertainResult = JavaOrbit.trueAtTime(p, e, nu0, dt, mu)

/**
 * Propagates the uncertainty of `trueAtTime` from arrays, with a correlation matrix.
 *
 * @param values the 5 nominal values in plain argument order
 * @param stdDevs the 5 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs true_at_time
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueAtTimePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.trueAtTimePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `stumpffC2`; inputs are independent.
 *
 * @param psi the measured input psi
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun stumpffC2(psi: Measured): UncertainResult = JavaOrbit.stumpffC2(psi)

/**
 * Propagates the uncertainty of `stumpffC2` from arrays, with a correlation matrix.
 *
 * @param values the 1 nominal values in plain argument order
 * @param stdDevs the 1 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs stumpff_c2
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun stumpffC2Propagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.stumpffC2Propagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `stumpffC3`; inputs are independent.
 *
 * @param psi the measured input psi
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun stumpffC3(psi: Measured): UncertainResult = JavaOrbit.stumpffC3(psi)

/**
 * Propagates the uncertainty of `stumpffC3` from arrays, with a correlation matrix.
 *
 * @param values the 1 nominal values in plain argument order
 * @param stdDevs the 1 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs stumpff_c3
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun stumpffC3Propagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.stumpffC3Propagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `flightPathAngle`; inputs are independent.
 *
 * @param e the measured input e
 * @param nu the measured input nu
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun flightPathAngle(e: Measured, nu: Measured): UncertainResult = JavaOrbit.flightPathAngle(e, nu)

/**
 * Propagates the uncertainty of `flightPathAngle` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs flight_path_angle
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun flightPathAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.flightPathAnglePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `radiusAtTrue`; inputs are independent.
 *
 * @param p the measured input p
 * @param e the measured input e
 * @param nu the measured input nu
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun radiusAtTrue(p: Measured, e: Measured, nu: Measured): UncertainResult = JavaOrbit.radiusAtTrue(p, e, nu)

/**
 * Propagates the uncertainty of `radiusAtTrue` from arrays, with a correlation matrix.
 *
 * @param values the 3 nominal values in plain argument order
 * @param stdDevs the 3 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs radius_at_true
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun radiusAtTruePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.radiusAtTruePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `speedAtTrue`; inputs are independent.
 *
 * @param p the measured input p
 * @param e the measured input e
 * @param nu the measured input nu
 * @param mu the measured input mu
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun speedAtTrue(p: Measured, e: Measured, nu: Measured, mu: Measured = EARTH_MU_F32): UncertainResult = JavaOrbit.speedAtTrue(p, e, nu, mu)

/**
 * Propagates the uncertainty of `speedAtTrue` from arrays, with a correlation matrix.
 *
 * @param values the 4 nominal values in plain argument order
 * @param stdDevs the 4 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs speed_at_true
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun speedAtTruePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.speedAtTruePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `trueAtRadius`; inputs are independent.
 *
 * @param p the measured input p
 * @param e the measured input e
 * @param r the measured input r
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueAtRadius(p: Measured, e: Measured, r: Measured): UncertainResult = JavaOrbit.trueAtRadius(p, e, r)

/**
 * Propagates the uncertainty of `trueAtRadius` from arrays, with a correlation matrix.
 *
 * @param values the 3 nominal values in plain argument order
 * @param stdDevs the 3 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs true_at_radius
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueAtRadiusPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.trueAtRadiusPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `classicalToState`; inputs are independent.
 *
 * @param p the measured input p
 * @param e the measured input e
 * @param i the measured input i
 * @param raan the measured input raan
 * @param argp the measured input argp
 * @param nu the measured input nu
 * @param mu the measured input mu
 * @return the outputs rx, ry, rz, vx, vy, vz
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun classicalToState(p: Measured, e: Measured, i: Measured, raan: Measured, argp: Measured, nu: Measured, mu: Measured = EARTH_MU_F32): Array<UncertainResult> = JavaOrbit.classicalToState(p, e, i, raan, argp, nu, mu)

/**
 * Propagates the uncertainty of `classicalToState` from arrays, with a correlation matrix.
 *
 * @param values the 7 nominal values in plain argument order
 * @param stdDevs the 7 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs rx, ry, rz, vx, vy, vz
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun classicalToStatePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.classicalToStatePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `equinoctialToState`; inputs are independent.
 *
 * @param p the measured input p
 * @param f the measured input f
 * @param g the measured input g
 * @param h the measured input h
 * @param k the measured input k
 * @param l the measured input l
 * @param mu the measured input mu
 * @return the outputs rx, ry, rz, vx, vy, vz
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun equinoctialToState(p: Measured, f: Measured, g: Measured, h: Measured, k: Measured, l: Measured, mu: Measured = EARTH_MU_F32): Array<UncertainResult> = JavaOrbit.equinoctialToState(p, f, g, h, k, l, mu)

/**
 * Propagates the uncertainty of `equinoctialToState` from arrays, with a correlation matrix.
 *
 * @param values the 7 nominal values in plain argument order
 * @param stdDevs the 7 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs rx, ry, rz, vx, vy, vz
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun equinoctialToStatePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.equinoctialToStatePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `classicalToEquinoctial`; inputs are independent.
 *
 * @param p the measured input p
 * @param e the measured input e
 * @param i the measured input i
 * @param raan the measured input raan
 * @param argp the measured input argp
 * @param nu the measured input nu
 * @return the outputs p, f, g, h, k, l
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun classicalToEquinoctial(p: Measured, e: Measured, i: Measured, raan: Measured, argp: Measured, nu: Measured): Array<UncertainResult> = JavaOrbit.classicalToEquinoctial(p, e, i, raan, argp, nu)

/**
 * Propagates the uncertainty of `classicalToEquinoctial` from arrays, with a correlation matrix.
 *
 * @param values the 6 nominal values in plain argument order
 * @param stdDevs the 6 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs p, f, g, h, k, l
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun classicalToEquinoctialPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.classicalToEquinoctialPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `equinoctialToClassical`; inputs are independent.
 *
 * @param p the measured input p
 * @param f the measured input f
 * @param g the measured input g
 * @param h the measured input h
 * @param k the measured input k
 * @param l the measured input l
 * @return the outputs p, e, i, raan, argp, nu
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun equinoctialToClassical(p: Measured, f: Measured, g: Measured, h: Measured, k: Measured, l: Measured): Array<UncertainResult> = JavaOrbit.equinoctialToClassical(p, f, g, h, k, l)

/**
 * Propagates the uncertainty of `equinoctialToClassical` from arrays, with a correlation matrix.
 *
 * @param values the 6 nominal values in plain argument order
 * @param stdDevs the 6 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs p, e, i, raan, argp, nu
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun equinoctialToClassicalPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.equinoctialToClassicalPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `classicalToDelaunay`; inputs are independent.
 *
 * @param p the measured input p
 * @param e the measured input e
 * @param i the measured input i
 * @param raan the measured input raan
 * @param argp the measured input argp
 * @param nu the measured input nu
 * @param mu the measured input mu
 * @return the outputs big_l, big_g, big_h, l, g, h
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun classicalToDelaunay(p: Measured, e: Measured, i: Measured, raan: Measured, argp: Measured, nu: Measured, mu: Measured = EARTH_MU_F32): Array<UncertainResult> = JavaOrbit.classicalToDelaunay(p, e, i, raan, argp, nu, mu)

/**
 * Propagates the uncertainty of `classicalToDelaunay` from arrays, with a correlation matrix.
 *
 * @param values the 7 nominal values in plain argument order
 * @param stdDevs the 7 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs big_l, big_g, big_h, l, g, h
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun classicalToDelaunayPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.classicalToDelaunayPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `delaunayToClassical`; inputs are independent.
 *
 * @param bigL the measured input big_l
 * @param bigG the measured input big_g
 * @param bigH the measured input big_h
 * @param l the measured input l
 * @param g the measured input g
 * @param h the measured input h
 * @param mu the measured input mu
 * @return the outputs p, e, i, raan, argp, nu
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun delaunayToClassical(bigL: Measured, bigG: Measured, bigH: Measured, l: Measured, g: Measured, h: Measured, mu: Measured = EARTH_MU_F32): Array<UncertainResult> = JavaOrbit.delaunayToClassical(bigL, bigG, bigH, l, g, h, mu)

/**
 * Propagates the uncertainty of `delaunayToClassical` from arrays, with a correlation matrix.
 *
 * @param values the 7 nominal values in plain argument order
 * @param stdDevs the 7 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs p, e, i, raan, argp, nu
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun delaunayToClassicalPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.delaunayToClassicalPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `meanLongitudeFromTrue`; inputs are independent.
 *
 * @param f the measured input f
 * @param g the measured input g
 * @param trueLongitude the measured input true_longitude
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun meanLongitudeFromTrue(f: Measured, g: Measured, trueLongitude: Measured): UncertainResult = JavaOrbit.meanLongitudeFromTrue(f, g, trueLongitude)

/**
 * Propagates the uncertainty of `meanLongitudeFromTrue` from arrays, with a correlation matrix.
 *
 * @param values the 3 nominal values in plain argument order
 * @param stdDevs the 3 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs mean_longitude_from_true
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun meanLongitudeFromTruePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.meanLongitudeFromTruePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `eccentricLongitudeFromMean`; inputs are independent.
 *
 * @param f the measured input f
 * @param g the measured input g
 * @param meanLongitude the measured input mean_longitude
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun eccentricLongitudeFromMean(f: Measured, g: Measured, meanLongitude: Measured): UncertainResult = JavaOrbit.eccentricLongitudeFromMean(f, g, meanLongitude)

/**
 * Propagates the uncertainty of `eccentricLongitudeFromMean` from arrays, with a correlation matrix.
 *
 * @param values the 3 nominal values in plain argument order
 * @param stdDevs the 3 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs eccentric_longitude_from_mean
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun eccentricLongitudeFromMeanPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.eccentricLongitudeFromMeanPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `trueLongitudeFromMean`; inputs are independent.
 *
 * @param f the measured input f
 * @param g the measured input g
 * @param meanLongitude the measured input mean_longitude
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueLongitudeFromMean(f: Measured, g: Measured, meanLongitude: Measured): UncertainResult = JavaOrbit.trueLongitudeFromMean(f, g, meanLongitude)

/**
 * Propagates the uncertainty of `trueLongitudeFromMean` from arrays, with a correlation matrix.
 *
 * @param values the 3 nominal values in plain argument order
 * @param stdDevs the 3 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs true_longitude_from_mean
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun trueLongitudeFromMeanPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.trueLongitudeFromMeanPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `j2Rates`; inputs are independent.
 *
 * @param a the measured input a
 * @param e the measured input e
 * @param i the measured input i
 * @param mu the measured input mu
 * @param j2 the measured input j2
 * @param rEq the measured input r_eq
 * @return the outputs raan_dot, argp_dot, mean_anomaly_dot
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun j2Rates(a: Measured, e: Measured, i: Measured, mu: Measured, j2: Measured, rEq: Measured): Array<UncertainResult> = JavaOrbit.j2Rates(a, e, i, mu, j2, rEq)

/**
 * Propagates the uncertainty of `j2Rates` from arrays, with a correlation matrix.
 *
 * @param values the 6 nominal values in plain argument order
 * @param stdDevs the 6 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs raan_dot, argp_dot, mean_anomaly_dot
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun j2RatesPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.j2RatesPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `nodalPeriod`; inputs are independent.
 *
 * @param a the measured input a
 * @param e the measured input e
 * @param i the measured input i
 * @param mu the measured input mu
 * @param j2 the measured input j2
 * @param rEq the measured input r_eq
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun nodalPeriod(a: Measured, e: Measured, i: Measured, mu: Measured, j2: Measured, rEq: Measured): UncertainResult = JavaOrbit.nodalPeriod(a, e, i, mu, j2, rEq)

/**
 * Propagates the uncertainty of `nodalPeriod` from arrays, with a correlation matrix.
 *
 * @param values the 6 nominal values in plain argument order
 * @param stdDevs the 6 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs nodal_period
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun nodalPeriodPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.nodalPeriodPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `apsidalPeriod`; inputs are independent.
 *
 * @param a the measured input a
 * @param e the measured input e
 * @param i the measured input i
 * @param mu the measured input mu
 * @param j2 the measured input j2
 * @param rEq the measured input r_eq
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun apsidalPeriod(a: Measured, e: Measured, i: Measured, mu: Measured, j2: Measured, rEq: Measured): UncertainResult = JavaOrbit.apsidalPeriod(a, e, i, mu, j2, rEq)

/**
 * Propagates the uncertainty of `apsidalPeriod` from arrays, with a correlation matrix.
 *
 * @param values the 6 nominal values in plain argument order
 * @param stdDevs the 6 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs apsidal_period
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun apsidalPeriodPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.apsidalPeriodPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `sunSynchronousInclination`; inputs are independent.
 *
 * @param a the measured input a
 * @param e the measured input e
 * @param raanDot the measured input raan_dot
 * @param mu the measured input mu
 * @param j2 the measured input j2
 * @param rEq the measured input r_eq
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun sunSynchronousInclination(a: Measured, e: Measured, raanDot: Measured, mu: Measured, j2: Measured, rEq: Measured): UncertainResult = JavaOrbit.sunSynchronousInclination(a, e, raanDot, mu, j2, rEq)

/**
 * Propagates the uncertainty of `sunSynchronousInclination` from arrays, with a correlation matrix.
 *
 * @param values the 6 nominal values in plain argument order
 * @param stdDevs the 6 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs sun_synchronous_inclination
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun sunSynchronousInclinationPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.sunSynchronousInclinationPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `sunSynchronousSemiMajorAxis`; inputs are independent.
 *
 * @param e the measured input e
 * @param i the measured input i
 * @param raanDot the measured input raan_dot
 * @param mu the measured input mu
 * @param j2 the measured input j2
 * @param rEq the measured input r_eq
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun sunSynchronousSemiMajorAxis(e: Measured, i: Measured, raanDot: Measured, mu: Measured, j2: Measured, rEq: Measured): UncertainResult = JavaOrbit.sunSynchronousSemiMajorAxis(e, i, raanDot, mu, j2, rEq)

/**
 * Propagates the uncertainty of `sunSynchronousSemiMajorAxis` from arrays, with a correlation matrix.
 *
 * @param values the 6 nominal values in plain argument order
 * @param stdDevs the 6 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs sun_synchronous_semi_major_axis
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun sunSynchronousSemiMajorAxisPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.sunSynchronousSemiMajorAxisPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `hohmann`; inputs are independent.
 *
 * @param r1 the measured input r1
 * @param r2 the measured input r2
 * @param mu the measured input mu
 * @return the outputs dv1, dv2, tof
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun hohmann(r1: Measured, r2: Measured, mu: Measured = EARTH_MU_F32): Array<UncertainResult> = JavaOrbit.hohmann(r1, r2, mu)

/**
 * Propagates the uncertainty of `hohmann` from arrays, with a correlation matrix.
 *
 * @param values the 3 nominal values in plain argument order
 * @param stdDevs the 3 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs dv1, dv2, tof
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun hohmannPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.hohmannPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `bielliptic`; inputs are independent.
 *
 * @param r1 the measured input r1
 * @param rb the measured input rb
 * @param r2 the measured input r2
 * @param mu the measured input mu
 * @return the outputs dv1, dv2, dv3, tof
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun bielliptic(r1: Measured, rb: Measured, r2: Measured, mu: Measured = EARTH_MU_F32): Array<UncertainResult> = JavaOrbit.bielliptic(r1, rb, r2, mu)

/**
 * Propagates the uncertainty of `bielliptic` from arrays, with a correlation matrix.
 *
 * @param values the 4 nominal values in plain argument order
 * @param stdDevs the 4 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs dv1, dv2, dv3, tof
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun biellipticPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.biellipticPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `planeChange`; inputs are independent.
 *
 * @param v the measured input v
 * @param angle the measured input angle
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun planeChange(v: Measured, angle: Measured): UncertainResult = JavaOrbit.planeChange(v, angle)

/**
 * Propagates the uncertainty of `planeChange` from arrays, with a correlation matrix.
 *
 * @param values the 2 nominal values in plain argument order
 * @param stdDevs the 2 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs plane_change
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun planeChangePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.planeChangePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `combinedPlaneChange`; inputs are independent.
 *
 * @param v1 the measured input v1
 * @param v2 the measured input v2
 * @param angle the measured input angle
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun combinedPlaneChange(v1: Measured, v2: Measured, angle: Measured): UncertainResult = JavaOrbit.combinedPlaneChange(v1, v2, angle)

/**
 * Propagates the uncertainty of `combinedPlaneChange` from arrays, with a correlation matrix.
 *
 * @param values the 3 nominal values in plain argument order
 * @param stdDevs the 3 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs combined_plane_change
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun combinedPlaneChangePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.combinedPlaneChangePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `departureDeltaV`; inputs are independent.
 *
 * @param r the measured input r
 * @param vInf the measured input v_inf
 * @param mu the measured input mu
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun departureDeltaV(r: Measured, vInf: Measured, mu: Measured = EARTH_MU_F32): UncertainResult = JavaOrbit.departureDeltaV(r, vInf, mu)

/**
 * Propagates the uncertainty of `departureDeltaV` from arrays, with a correlation matrix.
 *
 * @param values the 3 nominal values in plain argument order
 * @param stdDevs the 3 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs departure_delta_v
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun departureDeltaVPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.departureDeltaVPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `rendezvousPhaseAngle`; inputs are independent.
 *
 * @param r1 the measured input r1
 * @param r2 the measured input r2
 * @param mu the measured input mu
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun rendezvousPhaseAngle(r1: Measured, r2: Measured, mu: Measured = EARTH_MU_F32): UncertainResult = JavaOrbit.rendezvousPhaseAngle(r1, r2, mu)

/**
 * Propagates the uncertainty of `rendezvousPhaseAngle` from arrays, with a correlation matrix.
 *
 * @param values the 3 nominal values in plain argument order
 * @param stdDevs the 3 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs rendezvous_phase_angle
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun rendezvousPhaseAnglePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.rendezvousPhaseAnglePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `universalAnomaly`; inputs are independent.
 *
 * @param r0 the measured input r0
 * @param rv0 the measured input rv0
 * @param alpha the measured input alpha
 * @param dt the measured input dt
 * @param mu the measured input mu
 * @return the output
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun universalAnomaly(r0: Measured, rv0: Measured, alpha: Measured, dt: Measured, mu: Measured = EARTH_MU_F32): UncertainResult = JavaOrbit.universalAnomaly(r0, rv0, alpha, dt, mu)

/**
 * Propagates the uncertainty of `universalAnomaly` from arrays, with a correlation matrix.
 *
 * @param values the 5 nominal values in plain argument order
 * @param stdDevs the 5 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs universal_anomaly
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun universalAnomalyPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.universalAnomalyPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `propagateJ2Secular`; inputs are independent.
 *
 * @param p the measured input p
 * @param e the measured input e
 * @param i the measured input i
 * @param raan the measured input raan
 * @param argp the measured input argp
 * @param nu the measured input nu
 * @param dt the measured input dt
 * @param mu the measured input mu
 * @param j2 the measured input j2
 * @param rEq the measured input r_eq
 * @return the outputs p, e, i, raan, argp, nu
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun propagateJ2Secular(p: Measured, e: Measured, i: Measured, raan: Measured, argp: Measured, nu: Measured, dt: Measured, mu: Measured, j2: Measured, rEq: Measured): Array<UncertainResult> = JavaOrbit.propagateJ2Secular(p, e, i, raan, argp, nu, dt, mu, j2, rEq)

/**
 * Propagates the uncertainty of `propagateJ2Secular` from arrays, with a correlation matrix.
 *
 * @param values the 10 nominal values in plain argument order
 * @param stdDevs the 10 standard deviations
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs p, e, i, raan, argp, nu
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun propagateJ2SecularPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.propagateJ2SecularPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of `phasing`; inputs are independent.
 *
 * @param r the measured input r
 * @param phase the measured input phase
 * @param revs the exact number of revolutions, not measured
 * @param mu the measured input mu
 * @return the outputs dv1, dv2, tof
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun phasing(r: Measured, phase: Measured, revs: Int, mu: Measured = EARTH_MU_F32): Array<UncertainResult> = JavaOrbit.phasing(r, phase, revs, mu)

/**
 * Propagates the uncertainty of `phasing` from arrays, with a correlation matrix.
 *
 * @param values the 3 nominal values in plain argument order
 * @param stdDevs the 3 standard deviations
 * @param revs the exact number of revolutions
 * @param correlation the correlation matrix, or null for the identity
 * @return the outputs dv1, dv2, tof
 * @throws OrbitException when the C library rejects an input or every output is unavailable
 */
fun phasingPropagate(values: DoubleArray, stdDevs: DoubleArray, revs: Int, correlation: Array<DoubleArray>): Array<UncertainResult> = JavaOrbit.phasingPropagate(values, stdDevs, revs, correlation)

/**
 * Gives the mass ratio of a two-body system for the three-body problem.
 *
 * @param m1 mass of the larger body in any one unit; finite and greater than zero
 * @param m2 mass of the smaller body in the same unit; finite, greater than zero and at most m1
 * @return the mass ratio m2 / (m1 + m2) in (0, 1/2]
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpMassRatio(m1: Double, m2: Double): Double = JavaOrbit.cr3bpMassRatio(m1, m2)

/**
 * Single-precision form of `#cr3bpMassRatio(double, double)`.
 *
 * @param m1 mass of the larger body in any one unit; finite and greater than zero
 * @param m2 mass of the smaller body in the same unit; finite, greater than zero and at most m1
 * @return the mass ratio m2 / (m1 + m2) in (0, 1/2]
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpMassRatio(m1: Float, m2: Float): Float = JavaOrbit.cr3bpMassRatio(m1, m2)

/**
 * Gives the angular rate of two bodies on a circular orbit around each other.
 *
 * @param muTotal summed gravity strength in m^3/s^2; finite and greater than zero
 * @param a distance between the bodies in m; finite and greater than zero
 * @return the angular rate in rad/s
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpAngularRate(muTotal: Double, a: Double): Double = JavaOrbit.cr3bpAngularRate(muTotal, a)

/**
 * Single-precision form of `#cr3bpAngularRate(double, double)`.
 *
 * @param muTotal summed gravity strength in m^3/s^2; finite and greater than zero
 * @param a distance between the bodies in m; finite and greater than zero
 * @return the angular rate in rad/s
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpAngularRate(muTotal: Float, a: Float): Float = JavaOrbit.cr3bpAngularRate(muTotal, a)

/**
 * Changes a time from three-body units to seconds.
 *
 * @param t time in three-body units; finite
 * @param n angular rate in rad/s; finite and greater than zero
 * @return the time in seconds
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpTimeToSi(t: Double, n: Double): Double = JavaOrbit.cr3bpTimeToSi(t, n)

/**
 * Single-precision form of `#cr3bpTimeToSi(double, double)`.
 *
 * @param t time in three-body units; finite
 * @param n angular rate in rad/s; finite and greater than zero
 * @return the time in seconds
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpTimeToSi(t: Float, n: Float): Float = JavaOrbit.cr3bpTimeToSi(t, n)

/**
 * Changes a time from seconds to three-body units.
 *
 * @param t time in seconds; finite
 * @param n angular rate in rad/s; finite and greater than zero
 * @return the time in three-body units
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpTimeFromSi(t: Double, n: Double): Double = JavaOrbit.cr3bpTimeFromSi(t, n)

/**
 * Single-precision form of `#cr3bpTimeFromSi(double, double)`.
 *
 * @param t time in seconds; finite
 * @param n angular rate in rad/s; finite and greater than zero
 * @return the time in three-body units
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpTimeFromSi(t: Float, n: Float): Float = JavaOrbit.cr3bpTimeFromSi(t, n)

/**
 * Changes a state from three-body units to metres and metres per second.
 *
 * @param state position and velocity in three-body units; finite numbers
 * @param a distance between the bodies in m; finite and greater than zero
 * @param n angular rate in rad/s; finite and greater than zero
 * @return the state in m and m/s
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpToSi(state: State, a: Double, n: Double): State = JavaOrbit.cr3bpToSi(state, a, n)

/**
 * Single-precision form of `#cr3bpToSi(State, double, double)`.
 *
 * @param state position and velocity in three-body units; finite numbers
 * @param a distance between the bodies in m; finite and greater than zero
 * @param n angular rate in rad/s; finite and greater than zero
 * @return the state in m and m/s
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpToSi(state: StateF32, a: Float, n: Float): StateF32 = JavaOrbit.cr3bpToSi(state, a, n)

/**
 * Changes a state from metres and metres per second to three-body units.
 *
 * @param state position in m and velocity in m/s; finite numbers
 * @param a distance between the bodies in m; finite and greater than zero
 * @param n angular rate in rad/s; finite and greater than zero
 * @return the state in three-body units
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpFromSi(state: State, a: Double, n: Double): State = JavaOrbit.cr3bpFromSi(state, a, n)

/**
 * Single-precision form of `#cr3bpFromSi(State, double, double)`.
 *
 * @param state position in m and velocity in m/s; finite numbers
 * @param a distance between the bodies in m; finite and greater than zero
 * @param n angular rate in rad/s; finite and greater than zero
 * @return the state in three-body units
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpFromSi(state: StateF32, a: Float, n: Float): StateF32 = JavaOrbit.cr3bpFromSi(state, a, n)

/**
 * Gives the acceleration of a small body in the rotating frame of two large bodies.
 *
 * @param r position in distance units; three finite numbers, not at a body
 * @param v velocity in the rotating frame; three finite numbers
 * @param m mass ratio; finite, greater than zero and at most 1/2
 * @return the acceleration vector in the same units
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpAcceleration(r: DoubleArray, v: DoubleArray, m: Double): Vector = JavaOrbit.cr3bpAcceleration(r, v, m)

/**
 * Single-precision form of `#cr3bpAcceleration(double[], double[], double)`.
 *
 * @param r position in distance units; three finite numbers, not at a body
 * @param v velocity in the rotating frame; three finite numbers
 * @param m mass ratio; finite, greater than zero and at most 1/2
 * @return the acceleration vector in the same units
 * @throws OrbitException when the C library rejects the input
 */
fun cr3bpAcceleration(r: FloatArray, v: FloatArray, m: Float): VectorF32 = JavaOrbit.cr3bpAcceleration(r, v, m)

/**
 * Gives the Jacobi constant of a small body near two large bodies.
 *
 * @param r position in distance units; three finite numbers, not at a body
 * @param v velocity in the rotating frame; three finite numbers
 * @param m mass ratio; finite, greater than zero and at most 1/2
 * @return the Jacobi constant
 * @throws OrbitException when the C library rejects the input
 */
fun jacobiConstant(r: DoubleArray, v: DoubleArray, m: Double): Double = JavaOrbit.jacobiConstant(r, v, m)

/**
 * Single-precision form of `#jacobiConstant(double[], double[], double)`.
 *
 * @param r position in distance units; three finite numbers, not at a body
 * @param v velocity in the rotating frame; three finite numbers
 * @param m mass ratio; finite, greater than zero and at most 1/2
 * @return the Jacobi constant
 * @throws OrbitException when the C library rejects the input
 */
fun jacobiConstant(r: FloatArray, v: FloatArray, m: Float): Float = JavaOrbit.jacobiConstant(r, v, m)

/**
 * Finds the five Lagrange points of two large bodies.
 *
 * @param m mass ratio; finite, greater than zero and at most 1/2
 * @return the five Lagrange points L1 to L5
 * @throws OrbitException when the C library rejects the input or does not converge
 */
fun lagrangePoints(m: Double): Lagrange = JavaOrbit.lagrangePoints(m)

/**
 * Single-precision form of `#lagrangePoints(double)`.
 *
 * @param m mass ratio; finite, greater than zero and at most 1/2
 * @return the five Lagrange points L1 to L5
 * @throws OrbitException when the C library rejects the input or does not converge
 */
fun lagrangePoints(m: Float): LagrangeF32 = JavaOrbit.lagrangePoints(m)

/**
 * Gives the two-body state transition matrix after a time step.
 *
 * @param state position in L and velocity in L/t; finite, position not zero
 * @param dt time step in t; finite, may be negative
 * @param mu gravity strength in L^3/t^2; finite and greater than zero
 * @return a 36-element row-major 6 by 6 matrix
 * @throws OrbitException when the C library rejects the input
 */
fun stateTransitionMatrix(state: State, dt: Double, mu: Double = EARTH_MU): DoubleArray = JavaOrbit.stateTransitionMatrix(state, dt, mu)

/**
 * Single-precision form of `#stateTransitionMatrix(State, double, double)`.
 *
 * @param state position in L and velocity in L/t; finite, position not zero
 * @param dt time step in t; finite, may be negative
 * @param mu gravity strength in L^3/t^2; finite and greater than zero
 * @return a 36-element row-major 6 by 6 matrix
 * @throws OrbitException when the C library rejects the input
 */
fun stateTransitionMatrix(state: StateF32, dt: Float, mu: Float = EARTH_MU_F32): FloatArray = JavaOrbit.stateTransitionMatrix(state, dt, mu)

/**
 * Gives the covariance of an orbit state after a time step.
 *
 * @param state position in L and velocity in L/t; finite, position not zero
 * @param cov 36-element row-major 6 by 6 covariance matrix; finite, symmetric, no negative diagonal
 * @param dt time step in t; finite, may be negative
 * @param mu gravity strength in L^3/t^2; finite and greater than zero
 * @return a 36-element row-major 6 by 6 covariance matrix after dt
 * @throws OrbitException when the C library rejects the input
 */
fun propagateCovariance(state: State, cov: DoubleArray, dt: Double, mu: Double = EARTH_MU): DoubleArray = JavaOrbit.propagateCovariance(state, cov, dt, mu)

/**
 * Single-precision form of `#propagateCovariance(State, double[], double, double)`.
 *
 * @param state position in L and velocity in L/t; finite, position not zero
 * @param cov 36-element row-major 6 by 6 covariance matrix; finite, symmetric, no negative diagonal
 * @param dt time step in t; finite, may be negative
 * @param mu gravity strength in L^3/t^2; finite and greater than zero
 * @return a 36-element row-major 6 by 6 covariance matrix after dt
 * @throws OrbitException when the C library rejects the input
 */
fun propagateCovariance(state: StateF32, cov: FloatArray, dt: Float, mu: Float = EARTH_MU_F32): FloatArray = JavaOrbit.propagateCovariance(state, cov, dt, mu)

/**
 * Gives the covariance of an orbit state after a time step with process noise added.
 *
 * @param state position in L and velocity in L/t; finite, position not zero
 * @param cov 36-element row-major 6 by 6 covariance matrix; finite, symmetric, no negative diagonal
 * @param noise 36-element row-major 6 by 6 process noise matrix; finite, symmetric, no negative diagonal
 * @param dt time step in t; finite, may be negative
 * @param mu gravity strength in L^3/t^2; finite and greater than zero
 * @return a 36-element row-major 6 by 6 covariance matrix after dt
 * @throws OrbitException when the C library rejects the input
 */
fun propagateCovarianceWithNoise(state: State, cov: DoubleArray, noise: DoubleArray, dt: Double, mu: Double = EARTH_MU): DoubleArray = JavaOrbit.propagateCovarianceWithNoise(state, cov, noise, dt, mu)

/**
 * Single-precision form of `#propagateCovarianceWithNoise(State, double[], double[], double, double)`.
 *
 * @param state position in L and velocity in L/t; finite, position not zero
 * @param cov 36-element row-major 6 by 6 covariance matrix; finite, symmetric, no negative diagonal
 * @param noise 36-element row-major 6 by 6 process noise matrix; finite, symmetric, no negative diagonal
 * @param dt time step in t; finite, may be negative
 * @param mu gravity strength in L^3/t^2; finite and greater than zero
 * @return a 36-element row-major 6 by 6 covariance matrix after dt
 * @throws OrbitException when the C library rejects the input
 */
fun propagateCovarianceWithNoise(state: StateF32, cov: FloatArray, noise: FloatArray, dt: Float, mu: Float = EARTH_MU_F32): FloatArray = JavaOrbit.propagateCovarianceWithNoise(state, cov, noise, dt, mu)

/**
 * Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.
 *
 * @param n mean motion of the target in rad/t; finite and greater than zero
 * @param t time in `t`; finite and not negative
 * @return A numeric vector of 36 numbers, row by row
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun cwStateTransition(n: Double, t: Double): Array<DoubleArray> = JavaOrbit.cwStateTransition(n, t)

/**
 * Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.
 *
 * @param n mean motion of the target in rad/t; finite and greater than zero
 * @param t time in `t`; finite and not negative
 * @return A numeric vector of 36 numbers, row by row
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun cwStateTransition(n: Float, t: Float): Array<FloatArray> = JavaOrbit.cwStateTransition(n, t)

/**
 * Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.
 *
 * @param state start position `r` in `L` and velocity `v` in `L/t` in the frame of the target
 * @param n mean motion of the target in rad/t; finite and greater than zero
 * @param t time in `t`; finite and not negative
 * @return A list with `r` and `v`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun cwPropagate(state: State, n: Double, t: Double): State = JavaOrbit.cwPropagate(state, n, t)

/**
 * Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.
 *
 * @param state start position `r` in `L` and velocity `v` in `L/t` in the frame of the target
 * @param n mean motion of the target in rad/t; finite and greater than zero
 * @param t time in `t`; finite and not negative
 * @return A list with `r` and `v`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun cwPropagate(state: StateF32, n: Float, t: Float): StateF32 = JavaOrbit.cwPropagate(state, n, t)

/**
 * Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.
 *
 * @param state start position `r` in `L` and velocity `v` in `L/t` in the frame of the target
 * @param n mean motion of the target in rad/t; finite and greater than zero
 * @param tof flight time in `t`; finite and greater than zero. A value near a multiple of half an orbit gives `RM_ORBIT_NO_VALUE`
 * @return A list with `r` and `v`: the first burn `r` and the second burn `v`, in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun cwTwoImpulse(state: State, n: Double, tof: Double): LambertResult = JavaOrbit.cwTwoImpulse(state, n, tof)

/**
 * Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.
 *
 * @param state start position `r` in `L` and velocity `v` in `L/t` in the frame of the target
 * @param n mean motion of the target in rad/t; finite and greater than zero
 * @param tof flight time in `t`; finite and greater than zero. A value near a multiple of half an orbit gives `RM_ORBIT_NO_VALUE`
 * @return A list with `r` and `v`: the first burn `r` and the second burn `v`, in `L/t`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun cwTwoImpulse(state: StateF32, n: Float, tof: Float): LambertResultF32 = JavaOrbit.cwTwoImpulse(state, n, tof)

/**
 * Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.
 *
 * @param da difference of semi-major axis, chaser minus target, in `L`; finite and not zero is allowed
 * @return Along-track drift per orbit in L (negative when the chaser is lower)
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun hillDriftPerOrbit(da: Double): Double = JavaOrbit.hillDriftPerOrbit(da)

/**
 * Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.
 *
 * @param da difference of semi-major axis, chaser minus target, in `L`; finite and not zero is allowed
 * @return Along-track drift per orbit in L (negative when the chaser is lower)
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun hillDriftPerOrbit(da: Float): Float = JavaOrbit.hillDriftPerOrbit(da)

/**
 * Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.
 *
 * @param n mean motion of the target in rad/t; finite and greater than zero
 * @param da difference of semi-major axis, chaser minus target, in `L`; finite
 * @return Along-track drift speed in L/t
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun hillDriftRate(n: Double, da: Double): Double = JavaOrbit.hillDriftRate(n, da)

/**
 * Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.
 *
 * @param n mean motion of the target in rad/t; finite and greater than zero
 * @param da difference of semi-major axis, chaser minus target, in `L`; finite
 * @return Along-track drift speed in L/t
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun hillDriftRate(n: Float, da: Float): Float = JavaOrbit.hillDriftRate(n, da)

/**
 * Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.
 *
 * @param v0 start circular speed in `L/t`; finite and greater than zero
 * @param vf end circular speed in `L/t`; finite and greater than zero
 * @param di change of inclination in rad; finite
 * @return Total speed change in L/t
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun edelbaumDeltaV(v0: Double, vf: Double, di: Double): Double = JavaOrbit.edelbaumDeltaV(v0, vf, di)

/**
 * Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.
 *
 * @param v0 start circular speed in `L/t`; finite and greater than zero
 * @param vf end circular speed in `L/t`; finite and greater than zero
 * @param di change of inclination in rad; finite
 * @return Total speed change in L/t
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun edelbaumDeltaV(v0: Float, vf: Float, di: Float): Float = JavaOrbit.edelbaumDeltaV(v0, vf, di)

/**
 * Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.
 *
 * @param v0 start circular speed in `L/t`; finite and greater than zero
 * @param vf end circular speed in `L/t`; finite and greater than zero
 * @param di change of inclination in rad; finite
 * @return Start yaw angle in rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun edelbaumStartYaw(v0: Double, vf: Double, di: Double): Double = JavaOrbit.edelbaumStartYaw(v0, vf, di)

/**
 * Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.
 *
 * @param v0 start circular speed in `L/t`; finite and greater than zero
 * @param vf end circular speed in `L/t`; finite and greater than zero
 * @param di change of inclination in rad; finite
 * @return Start yaw angle in rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun edelbaumStartYaw(v0: Float, vf: Float, di: Float): Float = JavaOrbit.edelbaumStartYaw(v0, vf, di)

/**
 * Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.
 *
 * @param dv speed change in `L/t`; finite and greater than zero
 * @param a acceleration in `L/t^2`; finite and greater than zero
 * @return Time in t
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun constantAccelerationTime(dv: Double, a: Double): Double = JavaOrbit.constantAccelerationTime(dv, a)

/**
 * Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.
 *
 * @param dv speed change in `L/t`; finite and greater than zero
 * @param a acceleration in `L/t^2`; finite and greater than zero
 * @return Time in t
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun constantAccelerationTime(dv: Float, a: Float): Float = JavaOrbit.constantAccelerationTime(dv, a)

/**
 * Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.
 *
 * @param vInf excess speed before the burn in `L/t`; finite and not negative
 * @param dv speed change of the burn in `L/t`; finite
 * @param rp distance of the closest point in `L`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Excess speed after the burn in L/t. A burn that leaves a bound orbit gives `RM_ORBIT_NO_VALUE`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun oberthExcessSpeed(vInf: Double, dv: Double, rp: Double, mu: Double = EARTH_MU): Double = JavaOrbit.oberthExcessSpeed(vInf, dv, rp, mu)

/**
 * Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.
 *
 * @param vInf excess speed before the burn in `L/t`; finite and not negative
 * @param dv speed change of the burn in `L/t`; finite
 * @param rp distance of the closest point in `L`; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Excess speed after the burn in L/t. A burn that leaves a bound orbit gives `RM_ORBIT_NO_VALUE`
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun oberthExcessSpeed(vInf: Float, dv: Float, rp: Float, mu: Float = EARTH_MU_F32): Float = JavaOrbit.oberthExcessSpeed(vInf, dv, rp, mu)

/**
 * Gives how far west the ground track moves in one orbit. Use it to see how passes line up.
 *
 * @param period orbit period in `t`; finite and greater than zero
 * @param omega rotation rate of the central body in rad/t; finite
 * @return Shift of the track per orbit in rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun groundTrackShift(period: Double, omega: Double): Double = JavaOrbit.groundTrackShift(period, omega)

/**
 * Gives how far west the ground track moves in one orbit. Use it to see how passes line up.
 *
 * @param period orbit period in `t`; finite and greater than zero
 * @param omega rotation rate of the central body in rad/t; finite
 * @return Shift of the track per orbit in rad
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun groundTrackShift(period: Float, omega: Float): Float = JavaOrbit.groundTrackShift(period, omega)

/**
 * Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.
 *
 * @param revs number of revolutions; greater than zero
 * @param days number of days; greater than zero
 * @param omega rotation rate of the central body in rad/t; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Semi-major axis in L
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun repeatGroundTrackSemiMajorAxis(revs: Int, days: Int, omega: Double, mu: Double = EARTH_MU): Double = JavaOrbit.repeatGroundTrackSemiMajorAxis(revs, days, omega, mu)

/**
 * Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.
 *
 * @param revs number of revolutions; greater than zero
 * @param days number of days; greater than zero
 * @param omega rotation rate of the central body in rad/t; finite and greater than zero
 * @param mu gravity strength in `L^3/t^2`; finite and greater than zero
 * @return Semi-major axis in L
 * @throws OrbitException when the C library rejects the input or finds no value
 */
fun repeatGroundTrackSemiMajorAxis(revs: Int, days: Int, omega: Float, mu: Float = EARTH_MU_F32): Float = JavaOrbit.repeatGroundTrackSemiMajorAxis(revs, days, omega, mu)
