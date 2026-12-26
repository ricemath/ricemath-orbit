import { OrbitError, STATUS } from "../../wasm/js/orbit.js";
import type {
  Vector,
  Classical,
  Equinoctial,
  Delaunay,
  State,
  Matrix6,
  Sgp4Model,
} from "../../wasm/js/orbit.js";
import { call, engine } from "./engine.ts";

/**
 * The true anomaly of an ellipse from the eccentric anomaly, preserving turns.
 * @customfunction TRUE_FROM_ECCENTRIC
 * @param eccentric_anomaly Eccentric anomaly in radians; any finite angle.
 * @param e Dimensionless eccentricity, finite in [0, 1).
 * @returns True anomaly in radians, preserving the input's turns.
 */
export function true_from_eccentric(eccentric_anomaly: number, e: number): number {
  return call(() => engine().f64.trueFromEccentric(eccentric_anomaly, e));
}

/**
 * The eccentric anomaly of an ellipse from the true anomaly, preserving turns.
 * @customfunction ECCENTRIC_FROM_TRUE
 * @param true_anomaly True anomaly in radians; any finite angle.
 * @param e Dimensionless eccentricity, finite in [0, 1).
 * @returns Eccentric anomaly in radians, preserving the input's turns.
 */
export function eccentric_from_true(true_anomaly: number, e: number): number {
  return call(() => engine().f64.eccentricFromTrue(true_anomaly, e));
}

/**
 * The mean anomaly of an ellipse from the eccentric anomaly.
 * @customfunction MEAN_FROM_ECCENTRIC
 * @param eccentric_anomaly Eccentric anomaly in radians; any finite angle.
 * @param e Dimensionless eccentricity, finite in [0, 1).
 * @returns Mean anomaly in radians, without turn reduction.
 */
export function mean_from_eccentric(eccentric_anomaly: number, e: number): number {
  return call(() => engine().f64.meanFromEccentric(eccentric_anomaly, e));
}

/**
 * The true anomaly of a hyperbola from the hyperbolic anomaly.
 * @customfunction TRUE_FROM_HYPERBOLIC
 * @param hyperbolic_anomaly Dimensionless hyperbolic anomaly; any finite value.
 * @param e Dimensionless eccentricity, finite and greater than 1.
 * @returns True anomaly in radians between the asymptotes, subject to endpoint rounding.
 */
export function true_from_hyperbolic(hyperbolic_anomaly: number, e: number): number {
  return call(() => engine().f64.trueFromHyperbolic(hyperbolic_anomaly, e));
}

function vector(range: number[][]): Vector {
  const values = range.flat();
  const [x, y, z] = values;
  if (
    values.length !== 3 ||
    typeof x !== "number" ||
    typeof y !== "number" ||
    typeof z !== "number"
  ) {
    throw new OrbitError(STATUS.BAD_CALL, "bad_call", "", "expected a range of three numbers");
  }
  return [x, y, z];
}
function column(value: Vector): number[][] {
  return value.map((part) => [part]);
}
function row(value: Record<string, number | Vector>): number[][] {
  return [Object.values(value).flatMap((part) => (typeof part === "number" ? [part] : [...part]))];
}
/** Recover hyperbolic anomaly from true anomaly. @customfunction HYPERBOLIC_FROM_TRUE
 * @param true_anomaly Finite radians strictly between -acos(-1/e) and acos(-1/e). @param e Finite dimensionless eccentricity greater than 1.
 * @returns Dimensionless hyperbolic anomaly. */
export function hyperbolic_from_true(true_anomaly: number, e: number): number {
  return call(() => engine().f64.hyperbolicFromTrue(true_anomaly, e));
}
/** Evaluate hyperbolic Kepler mean anomaly. @customfunction MEAN_FROM_HYPERBOLIC
 * @param hyperbolic_anomaly Any finite dimensionless hyperbolic anomaly. @param e Finite dimensionless eccentricity greater than 1.
 * @returns Dimensionless mean anomaly. */
export function mean_from_hyperbolic(hyperbolic_anomaly: number, e: number): number {
  return call(() => engine().f64.meanFromHyperbolic(hyperbolic_anomaly, e));
}
/** Compute first-order J2 secular rates, including mean motion. @customfunction J2_RATES
 * @param a Finite and positive, in L. @param e Finite dimensionless eccentricity in [0, 1). @param i Finite inclination in [0, pi] radians. @param mu Finite and positive, in L^3/t^2. @param j2 Finite dimensionless J2; either sign. @param r_eq Finite and positive, in L.
 * @returns One row: raan_dot, argp_dot, mean_anomaly_dot, all radians/t. */
export function j2_rates(
  a: number,
  e: number,
  i: number,
  mu: number,
  j2: number,
  r_eq: number,
): number[][] {
  return call(() => row(engine().f64.j2Rates(a, e, i, mu, j2, r_eq)));
}
/** Find inclination for a required nodal rate. @customfunction SUN_SYNCHRONOUS_INCLINATION
 * @param a Finite and positive, in L. @param e Finite dimensionless eccentricity in [0, 1). @param raan_dot Finite nodal rate in radians/t; either sign. @param mu Finite and positive, in L^3/t^2. @param j2 Finite dimensionless J2; either sign. @param r_eq Finite and positive, in L.
 * @returns Inclination in [0, pi] radians. */
export function sun_synchronous_inclination(
  a: number,
  e: number,
  raan_dot: number,
  mu: number,
  j2: number,
  r_eq: number,
): number {
  return call(() => engine().f64.sunSynchronousInclination(a, e, raan_dot, mu, j2, r_eq));
}
/** Find the first-order J2 node-to-node period. @customfunction NODAL_PERIOD
 * @param a Finite and positive, in L. @param e Finite dimensionless eccentricity in [0, 1). @param i Finite inclination in [0, pi] radians. @param mu Finite and positive, in L^3/t^2. @param j2 Finite dimensionless J2; either sign. @param r_eq Finite and positive, in L.
 * @returns Period in t. */
export function nodal_period(
  a: number,
  e: number,
  i: number,
  mu: number,
  j2: number,
  r_eq: number,
): number {
  return call(() => engine().f64.nodalPeriod(a, e, i, mu, j2, r_eq));
}
/** Find the first-order J2 periapsis rotation period. @customfunction APSIDAL_PERIOD
 * @param a Finite and positive, in L. @param e Finite dimensionless eccentricity in [0, 1). @param i Finite inclination in [0, pi] radians. @param mu Finite and positive, in L^3/t^2. @param j2 Finite dimensionless J2; either sign. @param r_eq Finite and positive, in L.
 * @returns Period in t. */
export function apsidal_period(
  a: number,
  e: number,
  i: number,
  mu: number,
  j2: number,
  r_eq: number,
): number {
  return call(() => engine().f64.apsidalPeriod(a, e, i, mu, j2, r_eq));
}
/** Find semi-major axis for a required nodal rate. @customfunction SUN_SYNCHRONOUS_SEMI_MAJOR_AXIS
 * @param e Finite dimensionless eccentricity in [0, 1). @param i Finite inclination in [0, pi] radians. @param raan_dot Finite nodal rate in radians/t; either sign. @param mu Finite and positive, in L^3/t^2. @param j2 Finite dimensionless J2; either sign. @param r_eq Finite and positive, in L.
 * @returns Semi-major axis in L. */
export function sun_synchronous_semi_major_axis(
  e: number,
  i: number,
  raan_dot: number,
  mu: number,
  j2: number,
  r_eq: number,
): number {
  return call(() => engine().f64.sunSynchronousSemiMajorAxis(e, i, raan_dot, mu, j2, r_eq));
}
/** Solve elliptic Kepler motion, preserving turns. @customfunction ECCENTRIC_FROM_MEAN
 * @param mean_anomaly Any finite mean anomaly in radians. @param e Finite dimensionless eccentricity in [0, 1).
 * @returns Eccentric anomaly in radians, preserving turns. */
export function eccentric_from_mean(mean_anomaly: number, e: number): number {
  return call(() => engine().f64.eccentricFromMean(mean_anomaly, e));
}
/** Solve hyperbolic Kepler motion. @customfunction HYPERBOLIC_FROM_MEAN
 * @param mean_anomaly Any finite dimensionless hyperbolic mean anomaly. @param e Finite dimensionless eccentricity greater than 1.
 * @returns Dimensionless hyperbolic anomaly. */
export function hyperbolic_from_mean(mean_anomaly: number, e: number): number {
  return call(() => engine().f64.hyperbolicFromMean(mean_anomaly, e));
}
/** Solve Barker's equation for a parabola. @customfunction TRUE_FROM_PARABOLIC_MEAN
 * @param mean_anomaly Any finite dimensionless Barker mean anomaly.
 * @returns True anomaly in radians. */
export function true_from_parabolic_mean(mean_anomaly: number): number {
  return call(() => engine().f64.trueFromParabolicMean(mean_anomaly));
}
/** Convert parabolic true anomaly to Barker mean anomaly. @customfunction PARABOLIC_MEAN_FROM_TRUE
 * @param true_anomaly Finite radians with absolute value below mathematical pi.
 * @returns Dimensionless Barker mean anomaly. */
export function parabolic_mean_from_true(true_anomaly: number): number {
  return call(() => engine().f64.parabolicMeanFromTrue(true_anomaly));
}
/** Find true anomaly for any conic. @customfunction TRUE_FROM_MEAN
 * @param mean_anomaly Finite; radians for an ellipse, dimensionless for hyperbola or Barker parabola. @param e Finite nonnegative dimensionless eccentricity.
 * @returns True anomaly in radians; ellipse preserves turns. */
export function true_from_mean(mean_anomaly: number, e: number): number {
  return call(() => engine().f64.trueFromMean(mean_anomaly, e));
}
/** Find forward elliptic or signed open-conic flight time. @customfunction TIME_OF_FLIGHT
 * @param p Finite positive semi-latus rectum in L. @param e Finite nonnegative dimensionless eccentricity. @param nu1 Finite radians; strictly between asymptotes for an open conic. @param nu2 Finite radians; strictly between asymptotes for an open conic. @param mu Finite and positive, in L^3/t^2.
 * @returns Flight time in t; ellipse in [0, period). */
export function time_of_flight(p: number, e: number, nu1: number, nu2: number, mu: number): number {
  return call(() => engine().f64.timeOfFlight(p, e, nu1, nu2, mu));
}
/** Advance true anomaly by a signed time on any conic. @customfunction TRUE_AT_TIME
 * @param p Finite positive semi-latus rectum in L. @param e Finite nonnegative dimensionless eccentricity. @param nu0 Finite radians; strictly between asymptotes for an open conic. @param dt Any finite time step in t, including negative. @param mu Finite and positive, in L^3/t^2.
 * @returns True anomaly in (-pi, pi] radians. */
export function true_at_time(p: number, e: number, nu0: number, dt: number, mu: number): number {
  return call(() => engine().f64.trueAtTime(p, e, nu0, dt, mu));
}
/** Plan a Hohmann transfer between circular orbits. @customfunction HOHMANN
 * @param r1 Finite and positive, in L. @param r2 Finite and positive, in L. @param mu Finite and positive, in L^3/t^2.
 * @returns One row: dv1, dv2 in L/t (signed), tof in t. */
export function hohmann(r1: number, r2: number, mu: number): number[][] {
  return call(() => row(engine().f64.hohmann(r1, r2, mu)));
}
/** Plan a bi-elliptic transfer through an intermediate apoapsis. @customfunction BIELLIPTIC
 * @param r1 Finite and positive, in L. @param rb Finite positive radius in L, at least max(r1, r2). @param r2 Finite and positive, in L. @param mu Finite and positive, in L^3/t^2.
 * @returns One row: dv1, dv2, dv3 in L/t (signed), tof in t. */
export function bielliptic(r1: number, rb: number, r2: number, mu: number): number[][] {
  return call(() => row(engine().f64.bielliptic(r1, rb, r2, mu)));
}
/** Find impulse magnitude for a plane change. @customfunction PLANE_CHANGE
 * @param v Finite nonnegative speed in L/t. @param angle Finite angle in [0, f64 pi] radians.
 * @returns Burn magnitude in L/t. */
export function plane_change(v: number, angle: number): number {
  return call(() => engine().f64.planeChange(v, angle));
}
/** Find impulse magnitude for a speed and plane change. @customfunction COMBINED_PLANE_CHANGE
 * @param v1 Finite nonnegative speed in L/t. @param v2 Finite nonnegative speed in L/t. @param angle Finite angle in [0, f64 pi] radians.
 * @returns Burn magnitude in L/t. */
export function combined_plane_change(v1: number, v2: number, angle: number): number {
  return call(() => engine().f64.combinedPlaneChange(v1, v2, angle));
}
/** Find a circular-orbit departure burn for hyperbolic excess speed. @customfunction DEPARTURE_DELTA_V
 * @param r Finite and positive, in L. @param v_inf Finite nonnegative speed in L/t. @param mu Finite and positive, in L^3/t^2.
 * @returns Burn magnitude in L/t. */
export function departure_delta_v(r: number, v_inf: number, mu: number): number {
  return call(() => engine().f64.departureDeltaV(r, v_inf, mu));
}
/** Plan two equal burn magnitudes for a circular-orbit phasing maneuver. @customfunction PHASING
 * @param r Finite and positive, in L. @param phase Finite target lead in radians, absolute value below 2 pi. @param revs Dimensionless whole revolution count in [1, 4294967295]. @param mu Finite and positive, in L^3/t^2.
 * @returns One row: dv1, dv2 burn magnitudes in L/t, tof in t. */
export function phasing(r: number, phase: number, revs: number, mu: number): number[][] {
  return call(() => {
    if (!Number.isInteger(revs) || revs < 0 || revs > 4294967295) {
      throw new OrbitError(STATUS.BAD_CALL, "bad_call", "revs", "expected a u32 integer");
    }
    return row(engine().f64.phasing(r, phase, revs, mu));
  });
}
/** Find initial target lead for a Hohmann rendezvous. @customfunction RENDEZVOUS_PHASE_ANGLE
 * @param r1 Finite and positive, in L. @param r2 Finite and positive, in L. @param mu Finite and positive, in L^3/t^2.
 * @returns Target lead in radians, without wrapping. */
export function rendezvous_phase_angle(r1: number, r2: number, mu: number): number {
  return call(() => engine().f64.rendezvousPhaseAngle(r1, r2, mu));
}
/** Evaluate the dimensionless Stumpff c2 coefficient. @customfunction STUMPFF_C2
 * @param psi Any finite dimensionless value, including zero.
 * @returns Dimensionless coefficient. */
export function stumpff_c2(psi: number): number {
  return call(() => engine().f64.stumpffC2(psi));
}
/** Evaluate the dimensionless Stumpff c3 coefficient. @customfunction STUMPFF_C3
 * @param psi Any finite dimensionless value, including zero.
 * @returns Dimensionless coefficient. */
export function stumpff_c3(psi: number): number {
  return call(() => engine().f64.stumpffC3(psi));
}
/** Add vectors component by component. @customfunction ADD
 * @param a Range of three numbers, row by row; same units and frame as b; no range check. @param b Range of three numbers, row by row; same units and frame as a; no range check.
 * @returns Column of x, y, z, in the input units. */
export function add(a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.add(vector(a), vector(b))));
}
/** Subtract the second vector from the first. @customfunction SUB
 * @param a Range of three numbers, row by row; same units and frame as b; no range check. @param b Range of three numbers, row by row; same units and frame as a; no range check.
 * @returns Column of x, y, z, in the input units. */
export function sub(a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.sub(vector(a), vector(b))));
}
/** Multiply a vector by a scalar. @customfunction SCALE
 * @param s Scalar in any units; no range check. @param a Range of three numbers, row by row; any units; no range check.
 * @returns Column of x, y, z, in the product of the scalar and vector units. */
export function scale(s: number, a: number[][]): number[][] {
  return call(() => column(engine().f64.scale(s, vector(a))));
}

type Range = number[][];
function six(range: Range): [number, number, number, number, number, number] {
  const values = range.flat();
  if (values.length !== 6) {
    throw new OrbitError(STATUS.BAD_CALL, "bad_call", "", "expected a range of six numbers");
  }
  return [...vector([values.slice(0, 3)]), ...vector([values.slice(3)])];
}
function classical(range: Range): Classical {
  const [p, e, i, raan, argp, nu] = six(range);
  return { p, e, i, raan, argp, nu };
}
function equinoctial(range: Range): Equinoctial {
  const [p, f, g, h, k, l] = six(range);
  return { p, f, g, h, k, l };
}
function delaunay(range: Range): Delaunay {
  const [big_l, big_g, big_h, l, g, h] = six(range);
  return { big_l, big_g, big_h, l, g, h };
}
function readState(range: Range): State {
  const [x, y, z, vx, vy, vz] = six(range);
  return { r: [x, y, z], v: [vx, vy, vz] };
}
function integer(value: number, name: string, max: number): number {
  if (!Number.isInteger(value) || value < 0 || value > max) {
    throw new OrbitError(
      STATUS.BAD_CALL,
      "bad_call",
      name,
      "expected an integer in [0, " + String(max) + "]",
    );
  }
  return value;
}
/** Dot product of two vectors. @customfunction DOT
 * @param a Three numbers, row by row; shared frame; no numerical range check. @param b Three numbers, row by row; shared frame; no numerical range check.
 * @returns Product of the input units. */
export function dot(a: Range, b: Range): number {
  return call(() => engine().f64.dot(vector(a), vector(b)));
}
/** Cross product of two vectors. @customfunction CROSS
 * @param a Three numbers, row by row; shared frame; no numerical range check. @param b Three numbers, row by row; shared frame; no numerical range check.
 * @returns Column x, y, z in the product of input units. */
export function cross(a: Range, b: Range): Range {
  return call(() => column(engine().f64.cross(vector(a), vector(b))));
}
/** Euclidean vector length. @customfunction NORM
 * @param a Three numbers, row by row; shared frame; no numerical range check.
 * @returns Length in the input units. */
export function norm(a: Range): number {
  return call(() => engine().f64.norm(vector(a)));
}
/** Convert classical elements to a Cartesian state. @customfunction CLASSICAL_TO_STATE
 * @param elements Six numbers, row by row: p positive in L, e nonnegative dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns One row: rx, ry, rz in L, vx, vy, vz in L/t. */
export function classical_to_state(elements: Range, mu: number): Range {
  return call(() => row(engine().f64.classicalToState(classical(elements), mu)));
}
/** Recover classical elements from a state. @customfunction STATE_TO_CLASSICAL
 * @param state Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns One row: p in L, e dimensionless, i in [0, pi], raan and argp in [0, 2 pi), nu in (-pi, pi], radians. */
export function state_to_classical(state: Range, mu: number): Range {
  return call(() => row(engine().f64.stateToClassical(readState(state), mu)));
}
/** Convert elliptic elements to Delaunay coordinates. @customfunction CLASSICAL_TO_DELAUNAY
 * @param elements Six numbers, row by row: p positive in L, e in [0, 1) dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns One row: big_l, big_g, big_h in L^2/t, l, g, h in radians. */
export function classical_to_delaunay(elements: Range, mu: number): Range {
  return call(() => row(engine().f64.classicalToDelaunay(classical(elements), mu)));
}
/** Recover classical elliptic elements from Delaunay coordinates. @customfunction DELAUNAY_TO_CLASSICAL
 * @param d Six finite numbers, row by row: big_l > 0, 0 < big_g <= big_l, abs(big_h) <= big_g in L^2/t; l, g, h in radians. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns One row: p in L, e dimensionless, i, raan, argp, nu in radians. */
export function delaunay_to_classical(d: Range, mu: number): Range {
  return call(() => row(engine().f64.delaunayToClassical(delaunay(d), mu)));
}
/** Find the signed flight-path angle. @customfunction FLIGHT_PATH_ANGLE
 * @param e Finite nonnegative dimensionless eccentricity. @param nu Finite true anomaly in radians; inside asymptotes.
 * @returns Flight-path angle in radians. */
export function flight_path_angle(e: number, nu: number): number {
  return call(() => engine().f64.flightPathAngle(e, nu));
}
/** Find radius at a true anomaly. @customfunction RADIUS_AT_TRUE
 * @param p Finite positive length in L. @param e Finite nonnegative dimensionless eccentricity. @param nu Finite true anomaly in radians; inside asymptotes.
 * @returns Radius in L. */
export function radius_at_true(p: number, e: number, nu: number): number {
  return call(() => engine().f64.radiusAtTrue(p, e, nu));
}
/** Find speed at a true anomaly. @customfunction SPEED_AT_TRUE
 * @param p Finite positive length in L. @param e Finite nonnegative dimensionless eccentricity. @param nu Finite true anomaly in radians; inside asymptotes. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns Speed in L/t. */
export function speed_at_true(p: number, e: number, nu: number, mu: number): number {
  return call(() => engine().f64.speedAtTrue(p, e, nu, mu));
}
/** Find the nonnegative true anomaly at a radius. @customfunction TRUE_AT_RADIUS
 * @param p Finite positive length in L. @param e Finite nonnegative dimensionless eccentricity. @param r Finite positive length in L.
 * @returns True anomaly in [0, pi] radians; circle or unreachable radius gives an error. */
export function true_at_radius(p: number, e: number, r: number): number {
  return call(() => engine().f64.trueAtRadius(p, e, r));
}
/** Convert modified equinoctial elements to a state. @customfunction EQUINOCTIAL_TO_STATE
 * @param elements Six finite numbers, row by row: p positive in L, f, g, h, k dimensionless, l in radians. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns One row: rx, ry, rz in L, vx, vy, vz in L/t. */
export function equinoctial_to_state(elements: Range, mu: number): Range {
  return call(() => row(engine().f64.equinoctialToState(equinoctial(elements), mu)));
}
/** Recover modified equinoctial elements from a state. @customfunction STATE_TO_EQUINOCTIAL
 * @param state Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns One row: p in L, f, g, h, k dimensionless, l in [0, 2 pi) radians. */
export function state_to_equinoctial(state: Range, mu: number): Range {
  return call(() => row(engine().f64.stateToEquinoctial(readState(state), mu)));
}
/** Convert classical to modified equinoctial elements. @customfunction CLASSICAL_TO_EQUINOCTIAL
 * @param elements Six numbers, row by row: p positive in L, e nonnegative dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite.
 * @returns One row: p in L, f, g, h, k dimensionless, l in radians without reduction. */
export function classical_to_equinoctial(elements: Range): Range {
  return call(() => row(engine().f64.classicalToEquinoctial(classical(elements))));
}
/** Convert modified equinoctial to classical elements. @customfunction EQUINOCTIAL_TO_CLASSICAL
 * @param elements Six finite numbers, row by row: p positive in L, f, g, h, k dimensionless, l in radians.
 * @returns One row: p in L, e dimensionless, i in [0, pi], raan and argp in [0, 2 pi), nu in (-pi, pi], radians. */
export function equinoctial_to_classical(elements: Range): Range {
  return call(() => row(engine().f64.equinoctialToClassical(equinoctial(elements))));
}
/** Convert true to mean longitude. @customfunction MEAN_LONGITUDE_FROM_TRUE
 * @param f Finite dimensionless e cos(argp + raan); hypot(f, g) < 1. @param g Finite dimensionless e sin(argp + raan); hypot(f, g) < 1. @param true_longitude Finite true longitude in radians.
 * @returns Mean longitude in [0, 2 pi) radians. */
export function mean_longitude_from_true(f: number, g: number, true_longitude: number): number {
  return call(() => engine().f64.meanLongitudeFromTrue(f, g, true_longitude));
}
/** Solve for eccentric longitude. @customfunction ECCENTRIC_LONGITUDE_FROM_MEAN
 * @param f Finite dimensionless component; hypot(f, g) < 1. @param g Finite dimensionless component; hypot(f, g) < 1. @param mean_longitude Finite mean longitude in radians.
 * @returns Eccentric longitude in [0, 2 pi) radians. */
export function eccentric_longitude_from_mean(
  f: number,
  g: number,
  mean_longitude: number,
): number {
  return call(() => engine().f64.eccentricLongitudeFromMean(f, g, mean_longitude));
}
/** Solve for true longitude. @customfunction TRUE_LONGITUDE_FROM_MEAN
 * @param f Finite dimensionless component; hypot(f, g) < 1. @param g Finite dimensionless component; hypot(f, g) < 1. @param mean_longitude Finite mean longitude in radians.
 * @returns True longitude in [0, 2 pi) radians. */
export function true_longitude_from_mean(f: number, g: number, mean_longitude: number): number {
  return call(() => engine().f64.trueLongitudeFromMean(f, g, mean_longitude));
}
/** Solve a zero-revolution Lambert transfer. @customfunction LAMBERT
 * @param r1 Three finite positions in L, row by row; nonzero. @param r2 Three finite positions in L, row by row; nonzero. @param tof Finite positive flight time in t. @param mu Finite positive gravitational parameter in L^3/t^2. @param direction Dimensionless selector: 0 prograde, 1 retrograde.
 * @returns One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. */
export function lambert(r1: Range, r2: Range, tof: number, mu: number, direction: number): Range {
  return call(() =>
    row(engine().f64.lambert(vector(r1), vector(r2), tof, mu, integer(direction, "direction", 1))),
  );
}
/** Solve a Lambert transfer with complete revolutions. @customfunction LAMBERT_MULTI
 * @param r1 Three finite positions in L, row by row; nonzero. @param r2 Three finite positions in L, row by row; nonzero. @param tof Finite positive flight time in t. @param mu Finite positive gravitational parameter in L^3/t^2. @param direction Dimensionless selector: 0 prograde, 1 retrograde. @param revs Dimensionless whole revolution count in [0, 4294967295]. @param right_branch Dimensionless selector: 0 smaller root, 1 larger root; either for zero revolutions.
 * @returns One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. */
export function lambert_multi(
  r1: Range,
  r2: Range,
  tof: number,
  mu: number,
  direction: number,
  revs: number,
  right_branch: number,
): Range {
  return call(() =>
    row(
      engine().f64.lambertMulti(
        vector(r1),
        vector(r2),
        tof,
        mu,
        integer(direction, "direction", 1),
        integer(revs, "revs", 4294967295),
        integer(right_branch, "right_branch", 1),
      ),
    ),
  );
}
/** Solve a zero-revolution Lambert transfer with the Izzo method. @customfunction LAMBERT_IZZO
 * @param r1 Three finite positions in L, row by row; nonzero. @param r2 Three finite positions in L, row by row; nonzero. @param tof Finite positive flight time in t. @param mu Finite positive gravitational parameter in L^3/t^2. @param direction Dimensionless selector: 0 prograde, 1 retrograde.
 * @returns One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. */
export function lambert_izzo(
  r1: Range,
  r2: Range,
  tof: number,
  mu: number,
  direction: number,
): Range {
  return call(() =>
    row(
      engine().f64.lambertIzzo(vector(r1), vector(r2), tof, mu, integer(direction, "direction", 1)),
    ),
  );
}
/** Solve a Lambert transfer with complete revolutions with the Izzo method. @customfunction LAMBERT_IZZO_MULTI
 * @param r1 Three finite positions in L, row by row; nonzero. @param r2 Three finite positions in L, row by row; nonzero. @param tof Finite positive flight time in t. @param mu Finite positive gravitational parameter in L^3/t^2. @param direction Dimensionless selector: 0 prograde, 1 retrograde. @param revs Dimensionless whole revolution count in [0, 65535]. @param right_branch Dimensionless selector: 0 smaller root, 1 larger root; the opposite flag of lambert_multi.
 * @returns One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. */
export function lambert_izzo_multi(
  r1: Range,
  r2: Range,
  tof: number,
  mu: number,
  direction: number,
  revs: number,
  right_branch: number,
): Range {
  return call(() =>
    row(
      engine().f64.lambertIzzoMulti(
        vector(r1),
        vector(r2),
        tof,
        mu,
        integer(direction, "direction", 1),
        integer(revs, "revs", 65535),
        integer(right_branch, "right_branch", 1),
      ),
    ),
  );
}
/** Find the minimum-energy Lambert transfer. @customfunction LAMBERT_MIN_ENERGY
 * @param r1 Three finite positions in L, row by row; nonzero. @param r2 Three finite positions in L, row by row; nonzero. @param mu Finite positive gravitational parameter in L^3/t^2. @param direction Dimensionless selector: 0 prograde, 1 retrograde.
 * @returns One row: semi_major_axis in L, tof in t. */
export function lambert_min_energy(r1: Range, r2: Range, mu: number, direction: number): Range {
  return call(() =>
    row(
      engine().f64.lambertMinEnergy(vector(r1), vector(r2), mu, integer(direction, "direction", 1)),
    ),
  );
}
/** Find the parabolic Lambert time threshold. @customfunction LAMBERT_PARABOLIC_TIME
 * @param r1 Three finite positions in L, row by row; nonzero. @param r2 Three finite positions in L, row by row; nonzero. @param mu Finite positive gravitational parameter in L^3/t^2. @param direction Dimensionless selector: 0 prograde, 1 retrograde.
 * @returns Flight time in t. */
export function lambert_parabolic_time(
  r1: Range,
  r2: Range,
  mu: number,
  direction: number,
): number {
  return call(() =>
    engine().f64.lambertParabolicTime(
      vector(r1),
      vector(r2),
      mu,
      integer(direction, "direction", 1),
    ),
  );
}
/** Solve the universal Kepler equation. @customfunction UNIVERSAL_ANOMALY
 * @param r0 Finite positive length in L. @param rv0 Finite position dot velocity in L^2/t. @param alpha Finite reciprocal semi-major axis in 1/L. @param dt Finite signed time step in t. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns Universal anomaly in sqrt(L). */
export function universal_anomaly(
  r0: number,
  rv0: number,
  alpha: number,
  dt: number,
  mu: number,
): number {
  return call(() => engine().f64.universalAnomaly(r0, rv0, alpha, dt, mu));
}
/** Advance a Cartesian state by a signed time step. @customfunction PROPAGATE
 * @param state Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t. @param dt Finite signed time step in t. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns One row: rx, ry, rz in L, vx, vy, vz in L/t. */
export function propagate(state: Range, dt: number, mu: number): Range {
  return call(() => row(engine().f64.propagate(readState(state), dt, mu)));
}
function matrix6(range: Range): Matrix6 {
  if (range.length !== 6 || range.some((values) => values.length !== 6)) {
    throw new OrbitError(STATUS.BAD_CALL, "bad_call", "", "expected a range of 6 by 6 numbers");
  }
  return range.map(
    (values) => values.slice(0, 6) as [number, number, number, number, number, number],
  );
}
function matrixOut(value: readonly (readonly number[])[]): number[][] {
  return value.map((values) => [...values]);
}
/** The mass ratio of a two-body system for the three-body problem. @customfunction CR3BP_MASS_RATIO
 * @param m1 Finite mass of the larger body in any one unit, greater than zero. @param m2 Finite mass of the smaller body in the same unit, greater than zero and at most m1.
 * @returns Dimensionless ratio m2/(m1+m2) in (0, 1/2]. */
export function cr3bp_mass_ratio(m1: number, m2: number): number {
  return call(() => engine().f64.cr3bpMassRatio(m1, m2));
}
/** The acceleration of a small body in the rotating frame of two large bodies. @customfunction CR3BP_ACCELERATION
 * @param state Six finite numbers, row by row: rx, ry, rz position (not at a body) and vx, vy, vz rotating-frame velocity, in three-body units. @param m Finite dimensionless mass ratio in (0, 1/2].
 * @returns One row: ax, ay, az in three-body units. */
export function cr3bp_acceleration(state: Range, m: number): Range {
  return call(() => {
    const { r, v } = readState(state);
    return [[...engine().f64.cr3bpAcceleration(r, v, m)]];
  });
}
/** The Jacobi constant of a small body near two large bodies. @customfunction JACOBI_CONSTANT
 * @param state Six finite numbers, row by row: rx, ry, rz position (not at a body) and vx, vy, vz rotating-frame velocity, in three-body units. @param m Finite dimensionless mass ratio in (0, 1/2].
 * @returns Dimensionless Jacobi constant. */
export function jacobi_constant(state: Range, m: number): number {
  return call(() => {
    const { r, v } = readState(state);
    return engine().f64.jacobiConstant(r, v, m);
  });
}
/** The five Lagrange points of two large bodies. @customfunction LAGRANGE_POINTS
 * @param m Finite dimensionless mass ratio in (0, 1/2].
 * @returns Five rows, L1 to L5, each x, y, z in three-body units. */
export function lagrange_points(m: number): Range {
  return call(() => {
    const points = engine().f64.lagrangePoints(m);
    return [[...points.l1], [...points.l2], [...points.l3], [...points.l4], [...points.l5]];
  });
}
/** The angular rate of two bodies on a circular orbit around each other. @customfunction CR3BP_ANGULAR_RATE
 * @param mu_total Finite summed gravity strength greater than zero, in L^3/t^2. @param a Finite distance between the bodies greater than zero, in L.
 * @returns Angular rate in radians/t. */
export function cr3bp_angular_rate(mu_total: number, a: number): number {
  return call(() => engine().f64.cr3bpAngularRate(mu_total, a));
}
/** Change a state from three-body units to length and time units. @customfunction CR3BP_TO_SI
 * @param state Six finite numbers, row by row: position and velocity in three-body units. @param a Finite distance between the bodies greater than zero, in L. @param n Finite angular rate greater than zero, in radians/t.
 * @returns One row: rx, ry, rz in L, vx, vy, vz in L/t. */
export function cr3bp_to_si(state: Range, a: number, n: number): Range {
  return call(() => row(engine().f64.cr3bpToSi(readState(state), a, n)));
}
/** Change a state from length and time units to three-body units. @customfunction CR3BP_FROM_SI
 * @param state Six finite numbers, row by row: rx, ry, rz in L and vx, vy, vz in L/t. @param a Finite distance between the bodies greater than zero, in L. @param n Finite angular rate greater than zero, in radians/t.
 * @returns One row: position and velocity in three-body units. */
export function cr3bp_from_si(state: Range, a: number, n: number): Range {
  return call(() => row(engine().f64.cr3bpFromSi(readState(state), a, n)));
}
/** Change a time from three-body units to time units. @customfunction CR3BP_TIME_TO_SI
 * @param t Finite time in three-body units. @param n Finite angular rate greater than zero, in radians/t.
 * @returns Time in t. */
export function cr3bp_time_to_si(t: number, n: number): number {
  return call(() => engine().f64.cr3bpTimeToSi(t, n));
}
/** Change a time from time units to three-body units. @customfunction CR3BP_TIME_FROM_SI
 * @param t Finite time in t. @param n Finite angular rate greater than zero, in radians/t.
 * @returns Time in three-body units. */
export function cr3bp_time_from_si(t: number, n: number): number {
  return call(() => engine().f64.cr3bpTimeFromSi(t, n));
}
/** The matrix that carries a small change of a two-body state forward in time. @customfunction STATE_TRANSITION_MATRIX
 * @param state Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t. @param dt Finite signed time step in t. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns Six rows of six numbers; order rx, ry, rz, vx, vy, vz. */
export function state_transition_matrix(state: Range, dt: number, mu: number): Range {
  return call(() => matrixOut(engine().f64.stateTransitionMatrix(readState(state), dt, mu)));
}
/** Carry a state covariance forward in time with the first-order rule. @customfunction PROPAGATE_COVARIANCE
 * @param state Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t. @param cov Six rows of six finite numbers, symmetric; order rx, ry, rz, vx, vy, vz. @param dt Finite signed time step in t. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns Six rows of six numbers, the covariance after the step. */
export function propagate_covariance(state: Range, cov: Range, dt: number, mu: number): Range {
  return call(() =>
    matrixOut(engine().f64.propagateCovariance(readState(state), matrix6(cov), dt, mu)),
  );
}
/** Carry a state covariance forward in time and add process noise. @customfunction PROPAGATE_COVARIANCE_WITH_NOISE
 * @param state Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t. @param cov Six rows of six finite numbers, symmetric; order rx, ry, rz, vx, vy, vz. @param noise Six rows of six finite numbers, symmetric, added after the step. @param dt Finite signed time step in t. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns Six rows of six numbers, the covariance after the step with the noise added. */
export function propagate_covariance_with_noise(
  state: Range,
  cov: Range,
  noise: Range,
  dt: number,
  mu: number,
): Range {
  return call(() =>
    matrixOut(
      engine().f64.propagateCovarianceWithNoise(
        readState(state),
        matrix6(cov),
        matrix6(noise),
        dt,
        mu,
      ),
    ),
  );
}
/** Advance elliptic mean elements with secular J2 rates. @customfunction PROPAGATE_J2_SECULAR
 * @param elements Six numbers, row by row: p positive in L, e in [0, 1) dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite. @param dt Finite signed time step in t. @param mu Finite positive gravitational parameter in L^3/t^2. @param j2 Finite dimensionless J2 of either sign. @param r_eq Finite positive length in L.
 * @returns One row: p in L, e dimensionless, i, raan, argp, nu in radians; node/periapsis in [0, 2 pi), nu in (-pi, pi]. */
export function propagate_j2_secular(
  elements: Range,
  dt: number,
  mu: number,
  j2: number,
  r_eq: number,
): Range {
  return call(() => row(engine().f64.propagateJ2Secular(classical(elements), dt, mu, j2, r_eq)));
}

/** Sum the digits and minus signs of TLE text, modulo ten.
 * @customfunction TLE_CHECKSUM
 * @param line Text without the stored check digit, normally 68 characters.
 * @returns Check digit from 0 to 9. */
export function tle_checksum(line: string): number {
  return call(() => engine().f64.tleChecksum(line));
}

export type TleRange = (string | number)[][];

/** Read two TLE lines into a row of fields in the order of the Tle record.
 * @customfunction PARSE_TLE
 * @param line1 First line, 69 ASCII characters with a valid check digit.
 * @param line2 Second line, 69 ASCII characters with a valid check digit.
 * @returns One row: satnum, classification, designator, epoch_year, epoch_day, ndot, nddot, bstar, ephemeris_type, element_number, inclination, raan, eccentricity, arg_perigee, mean_anomaly, mean_motion, rev_number. */
export function parse_tle(line1: string, line2: string): TleRange {
  return call(() => [Object.values(engine().f64.parseTle(line1, line2))]);
}

const models = new Map<string, number>();
const handles = new Map<number, Sgp4Model>();

/** Prepare an SGP4 model from two TLE lines and give its handle.
 * The same lines and gravity give the same handle, so a recalculation does not make a new model.
 * @customfunction SGP4_INIT
 * @param line1 First line, 69 ASCII characters with a valid check digit.
 * @param line2 Second line, 69 ASCII characters with a valid check digit.
 * @param gravity 0 for WGS-72 (the default for published TLEs) or 1 for WGS-84.
 * @returns The model handle, a whole number, for SGP4_PROPAGATE. */
export function sgp4_init(line1: string, line2: string, gravity: number): number {
  return call(() => {
    const key = [gravity, line1, line2].join("\n");
    const known = models.get(key);
    if (known !== undefined) return known;
    const model = engine().f64.sgp4Init(line1, line2, gravity);
    models.set(key, model.handle);
    handles.set(model.handle, model);
    return model.handle;
  });
}

/** Position and velocity in TEME at a time from the TLE epoch.
 * @customfunction SGP4_PROPAGATE
 * @param model The handle from SGP4_INIT.
 * @param minutes Finite time from the TLE epoch in minutes, of either sign.
 * @returns One row: x, y, z in km, then vx, vy, vz in km/s. */
export function sgp4_propagate(model: number, minutes: number): Range {
  return call(() => {
    const found = handles.get(model);
    if (found === undefined) throw new Error("#VALUE!: unknown SGP4 model handle");
    const state = engine().f64.sgp4Propagate(found, minutes);
    return [[...state.r, ...state.v]];
  });
}

/** Give the 6 by 6 Clohessy-Wiltshire state transition matrix for a target on a circle.
 * @customfunction CW_STATE_TRANSITION
 * @param n Finite positive mean motion of the target in radians/t. @param t Finite time in t; either sign.
 * @returns Six rows of six numbers; the state order is x, y, z, vx, vy, vz. */
export function cw_state_transition(n: number, t: number): Range {
  return call(() =>
    engine()
      .f64.cwStateTransition(n, t)
      .map((line) => [...line]),
  );
}

/** Advance a relative position and velocity with the Clohessy-Wiltshire equations.
 * @customfunction CW_PROPAGATE
 * @param r0 Three numbers: x radial, y along the track, z normal, in L. @param v0 Three numbers: vx, vy, vz in L/t. @param n Finite positive mean motion in radians/t. @param t Finite time in t; either sign.
 * @returns One row: x, y, z in L, then vx, vy, vz in L/t. */
export function cw_propagate(r0: Range, v0: Range, n: number, t: number): Range {
  return call(() => row(engine().f64.cwPropagate(vector(r0), vector(v0), n, t)));
}

/** Give the two velocity changes that bring a chaser to the target in a given time.
 * @customfunction CW_TWO_IMPULSE
 * @param r0 Three numbers: x, y, z in L. @param v0 Three numbers: vx, vy, vz in L/t. @param n Finite positive mean motion in radians/t. @param tof Finite positive transfer time in t.
 * @returns One row: dv1 x, y, z (at the start), then dv2 x, y, z (at the end), in L/t. */
export function cw_two_impulse(r0: Range, v0: Range, n: number, tof: number): Range {
  return call(() => row(engine().f64.cwTwoImpulse(vector(r0), vector(v0), n, tof)));
}

/** Give the along-track drift of a chaser in one orbit for a difference in semi-major axis.
 * @customfunction HILL_DRIFT_PER_ORBIT
 * @param da Finite difference of the semi-major axis (chaser minus target) in L.
 * @returns Drift per orbit in L; negative for a larger orbit. */
export function hill_drift_per_orbit(da: number): number {
  return call(() => engine().f64.hillDriftPerOrbit(da));
}

/** Give the along-track drift rate for a difference in semi-major axis.
 * @customfunction HILL_DRIFT_RATE
 * @param n Finite positive mean motion in radians/t. @param da Finite difference of the semi-major axis in L.
 * @returns Drift rate in L/t. */
export function hill_drift_rate(n: number, da: number): number {
  return call(() => engine().f64.hillDriftRate(n, da));
}

/** Give the Edelbaum velocity change for a low-thrust change of circular orbit and inclination.
 * @customfunction EDELBAUM_DELTA_V
 * @param v0 Finite positive start circular speed in L/t. @param vf Finite positive end circular speed in L/t. @param di Finite inclination change in radians.
 * @returns Velocity change in L/t. */
export function edelbaum_delta_v(v0: number, vf: number, di: number): number {
  return call(() => engine().f64.edelbaumDeltaV(v0, vf, di));
}

/** Give the thrust yaw angle at the start of an Edelbaum transfer.
 * @customfunction EDELBAUM_START_YAW
 * @param v0 Finite positive start circular speed in L/t. @param vf Finite positive end circular speed in L/t. @param di Finite inclination change in radians.
 * @returns Yaw angle in radians. */
export function edelbaum_start_yaw(v0: number, vf: number, di: number): number {
  return call(() => engine().f64.edelbaumStartYaw(v0, vf, di));
}

/** Give the burn time of a constant acceleration for a velocity change.
 * @customfunction CONSTANT_ACCELERATION_TIME
 * @param dv Finite velocity change in L/t. @param a Finite positive acceleration in L/t^2.
 * @returns Time in t. */
export function constant_acceleration_time(dv: number, a: number): number {
  return call(() => engine().f64.constantAccelerationTime(dv, a));
}

/** Give the excess speed after a burn at the periapsis of a hyperbola (Oberth effect).
 * @customfunction OBERTH_EXCESS_SPEED
 * @param v_inf Finite non-negative excess speed before the burn in L/t. @param dv Finite velocity change at periapsis in L/t. @param rp Finite positive periapsis radius in L. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns Excess speed after the burn in L/t. */
export function oberth_excess_speed(v_inf: number, dv: number, rp: number, mu: number): number {
  return call(() => engine().f64.oberthExcessSpeed(v_inf, dv, rp, mu));
}

/** Give the shift of the ground track in longitude after one orbit.
 * @customfunction GROUND_TRACK_SHIFT
 * @param period Finite positive orbital period in t. @param omega Finite rotation rate of the planet in radians/t.
 * @returns Shift in radians. */
export function ground_track_shift(period: number, omega: number): number {
  return call(() => engine().f64.groundTrackShift(period, omega));
}

/** Give the semi-major axis of an orbit whose ground track repeats.
 * @customfunction REPEAT_GROUND_TRACK_SEMI_MAJOR_AXIS
 * @param revs Whole number of orbits, at least 1. @param days Whole number of days, at least 1. @param omega Finite positive rotation rate of the planet in radians/t. @param mu Finite positive gravitational parameter in L^3/t^2.
 * @returns Semi-major axis in L, without J2. */
export function repeat_ground_track_semi_major_axis(
  revs: number,
  days: number,
  omega: number,
  mu: number,
): number {
  return call(() => engine().f64.repeatGroundTrackSemiMajorAxis(revs, days, omega, mu));
}
