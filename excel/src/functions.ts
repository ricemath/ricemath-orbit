import { OrbitError, STATUS } from "../../wasm/js/orbit.js";
import type { Vector } from "../../wasm/js/orbit.js";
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
function row(value: Record<string, number>): number[][] {
  return [Object.values(value)];
}

/** Recover hyperbolic anomaly from true anomaly.
 * @customfunction HYPERBOLIC_FROM_TRUE
 * @param true_anomaly Finite radians strictly between -acos(-1/e) and acos(-1/e).
 * @param e Finite dimensionless eccentricity greater than 1.
 * @returns Dimensionless hyperbolic anomaly.
 */
export function hyperbolic_from_true(true_anomaly: number, e: number): number {
  return call(() => engine().f64.hyperbolicFromTrue(true_anomaly, e));
}

/** Evaluate hyperbolic Kepler mean anomaly.
 * @customfunction MEAN_FROM_HYPERBOLIC
 * @param hyperbolic_anomaly Any finite dimensionless hyperbolic anomaly.
 * @param e Finite dimensionless eccentricity greater than 1.
 * @returns Dimensionless mean anomaly.
 */
export function mean_from_hyperbolic(hyperbolic_anomaly: number, e: number): number {
  return call(() => engine().f64.meanFromHyperbolic(hyperbolic_anomaly, e));
}

/** Compute first-order J2 secular rates, including mean motion.
 * @customfunction J2_RATES
 * @param a Finite and positive, in L.
 * @param e Finite dimensionless eccentricity in [0, 1).
 * @param i Finite inclination in [0, pi] radians.
 * @param mu Finite and positive, in L^3/t^2.
 * @param j2 Finite dimensionless J2; either sign.
 * @param r_eq Finite and positive, in L.
 * @returns One row: raan_dot, argp_dot, mean_anomaly_dot, all radians/t.
 */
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

/** Find inclination for a required nodal rate.
 * @customfunction SUN_SYNCHRONOUS_INCLINATION
 * @param a Finite and positive, in L.
 * @param e Finite dimensionless eccentricity in [0, 1).
 * @param raan_dot Finite nodal rate in radians/t; either sign.
 * @param mu Finite and positive, in L^3/t^2.
 * @param j2 Finite dimensionless J2; either sign.
 * @param r_eq Finite and positive, in L.
 * @returns Inclination in [0, pi] radians.
 */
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

/** Find the first-order J2 node-to-node period.
 * @customfunction NODAL_PERIOD
 * @param a Finite and positive, in L.
 * @param e Finite dimensionless eccentricity in [0, 1).
 * @param i Finite inclination in [0, pi] radians.
 * @param mu Finite and positive, in L^3/t^2.
 * @param j2 Finite dimensionless J2; either sign.
 * @param r_eq Finite and positive, in L.
 * @returns Period in t.
 */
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

/** Find the first-order J2 periapsis rotation period.
 * @customfunction APSIDAL_PERIOD
 * @param a Finite and positive, in L.
 * @param e Finite dimensionless eccentricity in [0, 1).
 * @param i Finite inclination in [0, pi] radians.
 * @param mu Finite and positive, in L^3/t^2.
 * @param j2 Finite dimensionless J2; either sign.
 * @param r_eq Finite and positive, in L.
 * @returns Period in t.
 */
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

/** Find semi-major axis for a required nodal rate.
 * @customfunction SUN_SYNCHRONOUS_SEMI_MAJOR_AXIS
 * @param e Finite dimensionless eccentricity in [0, 1).
 * @param i Finite inclination in [0, pi] radians.
 * @param raan_dot Finite nodal rate in radians/t; either sign.
 * @param mu Finite and positive, in L^3/t^2.
 * @param j2 Finite dimensionless J2; either sign.
 * @param r_eq Finite and positive, in L.
 * @returns Semi-major axis in L.
 */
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

/** Solve elliptic Kepler motion, preserving turns.
 * @customfunction ECCENTRIC_FROM_MEAN
 * @param mean_anomaly Any finite mean anomaly in radians.
 * @param e Finite dimensionless eccentricity in [0, 1).
 * @returns Eccentric anomaly in radians, preserving turns.
 */
export function eccentric_from_mean(mean_anomaly: number, e: number): number {
  return call(() => engine().f64.eccentricFromMean(mean_anomaly, e));
}

/** Solve hyperbolic Kepler motion.
 * @customfunction HYPERBOLIC_FROM_MEAN
 * @param mean_anomaly Any finite dimensionless hyperbolic mean anomaly.
 * @param e Finite dimensionless eccentricity greater than 1.
 * @returns Dimensionless hyperbolic anomaly.
 */
export function hyperbolic_from_mean(mean_anomaly: number, e: number): number {
  return call(() => engine().f64.hyperbolicFromMean(mean_anomaly, e));
}

/** Solve Barker's equation for a parabola.
 * @customfunction TRUE_FROM_PARABOLIC_MEAN
 * @param mean_anomaly Any finite dimensionless Barker mean anomaly.
 * @returns True anomaly in radians.
 */
export function true_from_parabolic_mean(mean_anomaly: number): number {
  return call(() => engine().f64.trueFromParabolicMean(mean_anomaly));
}

/** Convert parabolic true anomaly to Barker mean anomaly.
 * @customfunction PARABOLIC_MEAN_FROM_TRUE
 * @param true_anomaly Finite radians with absolute value below mathematical pi.
 * @returns Dimensionless Barker mean anomaly.
 */
export function parabolic_mean_from_true(true_anomaly: number): number {
  return call(() => engine().f64.parabolicMeanFromTrue(true_anomaly));
}

/** Find true anomaly for any conic.
 * @customfunction TRUE_FROM_MEAN
 * @param mean_anomaly Finite; radians for an ellipse, dimensionless for hyperbola or Barker parabola.
 * @param e Finite nonnegative dimensionless eccentricity.
 * @returns True anomaly in radians; ellipse preserves turns.
 */
export function true_from_mean(mean_anomaly: number, e: number): number {
  return call(() => engine().f64.trueFromMean(mean_anomaly, e));
}

/** Find forward elliptic or signed open-conic flight time.
 * @customfunction TIME_OF_FLIGHT
 * @param p Finite positive semi-latus rectum in L.
 * @param e Finite nonnegative dimensionless eccentricity.
 * @param nu1 Finite radians; strictly between asymptotes for an open conic.
 * @param nu2 Finite radians; strictly between asymptotes for an open conic.
 * @param mu Finite and positive, in L^3/t^2.
 * @returns Flight time in t; ellipse in [0, period).
 */
export function time_of_flight(p: number, e: number, nu1: number, nu2: number, mu: number): number {
  return call(() => engine().f64.timeOfFlight(p, e, nu1, nu2, mu));
}

/** Advance true anomaly by a signed time on any conic.
 * @customfunction TRUE_AT_TIME
 * @param p Finite positive semi-latus rectum in L.
 * @param e Finite nonnegative dimensionless eccentricity.
 * @param nu0 Finite radians; strictly between asymptotes for an open conic.
 * @param dt Any finite time step in t, including negative.
 * @param mu Finite and positive, in L^3/t^2.
 * @returns True anomaly in (-pi, pi] radians.
 */
export function true_at_time(p: number, e: number, nu0: number, dt: number, mu: number): number {
  return call(() => engine().f64.trueAtTime(p, e, nu0, dt, mu));
}

/** Plan a Hohmann transfer between circular orbits.
 * @customfunction HOHMANN
 * @param r1 Finite and positive, in L.
 * @param r2 Finite and positive, in L.
 * @param mu Finite and positive, in L^3/t^2.
 * @returns One row: dv1, dv2 in L/t (signed), tof in t.
 */
export function hohmann(r1: number, r2: number, mu: number): number[][] {
  return call(() => row(engine().f64.hohmann(r1, r2, mu)));
}

/** Plan a bi-elliptic transfer through an intermediate apoapsis.
 * @customfunction BIELLIPTIC
 * @param r1 Finite and positive, in L.
 * @param rb Finite positive radius in L, at least max(r1, r2).
 * @param r2 Finite and positive, in L.
 * @param mu Finite and positive, in L^3/t^2.
 * @returns One row: dv1, dv2, dv3 in L/t (signed), tof in t.
 */
export function bielliptic(r1: number, rb: number, r2: number, mu: number): number[][] {
  return call(() => row(engine().f64.bielliptic(r1, rb, r2, mu)));
}

/** Find impulse magnitude for a plane change.
 * @customfunction PLANE_CHANGE
 * @param v Finite nonnegative speed in L/t.
 * @param angle Finite angle in [0, f64 pi] radians.
 * @returns Burn magnitude in L/t.
 */
export function plane_change(v: number, angle: number): number {
  return call(() => engine().f64.planeChange(v, angle));
}

/** Find impulse magnitude for a speed and plane change.
 * @customfunction COMBINED_PLANE_CHANGE
 * @param v1 Finite nonnegative speed in L/t.
 * @param v2 Finite nonnegative speed in L/t.
 * @param angle Finite angle in [0, f64 pi] radians.
 * @returns Burn magnitude in L/t.
 */
export function combined_plane_change(v1: number, v2: number, angle: number): number {
  return call(() => engine().f64.combinedPlaneChange(v1, v2, angle));
}

/** Find a circular-orbit departure burn for hyperbolic excess speed.
 * @customfunction DEPARTURE_DELTA_V
 * @param r Finite and positive, in L.
 * @param v_inf Finite nonnegative speed in L/t.
 * @param mu Finite and positive, in L^3/t^2.
 * @returns Burn magnitude in L/t.
 */
export function departure_delta_v(r: number, v_inf: number, mu: number): number {
  return call(() => engine().f64.departureDeltaV(r, v_inf, mu));
}

/** Plan two equal burn magnitudes for a circular-orbit phasing maneuver.
 * @customfunction PHASING
 * @param r Finite and positive, in L.
 * @param phase Finite target lead in radians, absolute value below 2 pi.
 * @param revs Dimensionless whole revolution count in [1, 4294967295].
 * @param mu Finite and positive, in L^3/t^2.
 * @returns One row: dv1, dv2 burn magnitudes in L/t, tof in t.
 */
export function phasing(r: number, phase: number, revs: number, mu: number): number[][] {
  return call(() => {
    if (!Number.isInteger(revs) || revs < 0 || revs > 4294967295) {
      throw new OrbitError(STATUS.BAD_CALL, "bad_call", "revs", "expected a u32 integer");
    }
    return row(engine().f64.phasing(r, phase, revs, mu));
  });
}

/** Find initial target lead for a Hohmann rendezvous.
 * @customfunction RENDEZVOUS_PHASE_ANGLE
 * @param r1 Finite and positive, in L.
 * @param r2 Finite and positive, in L.
 * @param mu Finite and positive, in L^3/t^2.
 * @returns Target lead in radians, without wrapping.
 */
export function rendezvous_phase_angle(r1: number, r2: number, mu: number): number {
  return call(() => engine().f64.rendezvousPhaseAngle(r1, r2, mu));
}

/** Evaluate the dimensionless Stumpff c2 coefficient.
 * @customfunction STUMPFF_C2
 * @param psi Any finite dimensionless value, including zero.
 * @returns Dimensionless coefficient.
 */
export function stumpff_c2(psi: number): number {
  return call(() => engine().f64.stumpffC2(psi));
}

/** Evaluate the dimensionless Stumpff c3 coefficient.
 * @customfunction STUMPFF_C3
 * @param psi Any finite dimensionless value, including zero.
 * @returns Dimensionless coefficient.
 */
export function stumpff_c3(psi: number): number {
  return call(() => engine().f64.stumpffC3(psi));
}

/** Add vectors component by component.
 * @customfunction ADD
 * @param a Range of three numbers, row by row; same units and frame as b; no range check.
 * @param b Range of three numbers, row by row; same units and frame as a; no range check.
 * @returns Column of x, y, z, in the input units.
 */
export function add(a: number[][], b: number[][]): number[][] {
  return call(() =>
    engine()
      .f64.add(vector(a), vector(b))
      .map((value) => [value]),
  );
}

/** Subtract the second vector from the first.
 * @customfunction SUB
 * @param a Range of three numbers, row by row; same units and frame as b; no range check.
 * @param b Range of three numbers, row by row; same units and frame as a; no range check.
 * @returns Column of x, y, z, in the input units.
 */
export function sub(a: number[][], b: number[][]): number[][] {
  return call(() =>
    engine()
      .f64.sub(vector(a), vector(b))
      .map((value) => [value]),
  );
}

/** Multiply a vector by a scalar.
 * @customfunction SCALE
 * @param s Scalar in any units; no range check.
 * @param a Range of three numbers, row by row; any units; no range check.
 * @returns Column of x, y, z, in the product of the scalar and vector units.
 */
export function scale(s: number, a: number[][]): number[][] {
  return call(() =>
    engine()
      .f64.scale(s, vector(a))
      .map((value) => [value]),
  );
}
