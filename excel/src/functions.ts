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
