import type { NumberForms } from './number-forms.js';
export type { Ratio, RatioInput, RatioShape } from './number-forms.js';

/** All vectors and records returned by the wrapper are frozen copies. */
export type Vector = readonly [number, number, number];
export type State = Readonly<{ r: Vector; v: Vector }>;
export type Classical = Readonly<{ p: number; e: number; i: number; raan: number; argp: number; nu: number }>;
export type Equinoctial = Readonly<{ p: number; f: number; g: number; h: number; k: number; l: number }>;
export type Delaunay = Readonly<{ big_l: number; big_g: number; big_h: number; l: number; g: number; h: number }>;
export type Lambert = Readonly<{ v1: Vector; v2: Vector }>;
export type Hohmann = Readonly<{ dv1: number; dv2: number; tof: number }>;
export type BiElliptic = Readonly<{ dv1: number; dv2: number; dv3: number; tof: number }>;
export type J2Rates = Readonly<{ raan_dot: number; argp_dot: number; mean_anomaly_dot: number }>;
export type LagrangePoints = Readonly<{ l1: Vector; l2: Vector; l3: Vector; l4: Vector; l5: Vector }>;
/** A 6 by 6 matrix of rows, in the order x y z vx vy vz. */
export type Matrix6 = readonly (readonly [number, number, number, number, number, number])[];
export type TwoImpulse = Readonly<{ dv1: Vector; dv2: Vector }>;
export type MinEnergy = Readonly<{ semi_major_axis: number; tof: number }>;

/** A real input with a standard deviation, in the units of the plain argument. */
export type Measured = Readonly<{ value: number; stdDev: number }>;
/** A plain number (exact) or a measured record. */
export type Input = number | Measured;
export type MeasuredClassical = Readonly<{ [K in keyof Classical]: Input }>;
export type MeasuredEquinoctial = Readonly<{ [K in keyof Equinoctial]: Input }>;
export type MeasuredDelaunay = Readonly<{ [K in keyof Delaunay]: Input }>;
/** A warning on a complete result: the nominal value plus or minus two deviations leaves the range of `input`. */
export type Warning = Readonly<{ kind: "near_limit"; input: string }>;
/** One output: value, standard deviation and the gradient over the real inputs in argument order. */
export type Uncertain = Readonly<{ value: number; stdDev: number; gradient: readonly number[]; warnings: readonly Warning[] }>;
/** An output with no correct standard deviation, with the reason. */
export type Unavailable = Readonly<{ value: null; stdDev: null; gradient: null; warnings: readonly []; unavailable: string }>;
export type Output = Uncertain | Unavailable;
export type MeasuredState = Readonly<{ r: readonly [Output, Output, Output]; v: readonly [Output, Output, Output] }>;
export type Outputs<R> = Readonly<{ [K in keyof R]: Output }>;

export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3;
  NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100 }>;
export class OrbitError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
/** Numerical inputs and direction/count/branch selectors have the module ABI semantics. */
export type Tle = Readonly<{ satnum: number; classification: string; designator: string;
  epoch_year: number; epoch_day: number; ndot: number; nddot: number; bstar: number;
  ephemeris_type: number; element_number: number; inclination: number; raan: number;
  eccentricity: number; arg_perigee: number; mean_anomaly: number; mean_motion: number;
  rev_number: number }>;
/** An initialized SGP4 model: an opaque handle made by sgp4Init and released by sgp4Free. */
/** Position r (km) and velocity v (km/s) in the TEME frame. */
export type Sgp4Vectors = Readonly<{ r: readonly number[]; v: readonly number[] }>;
export type Sgp4Model = Readonly<{ handle: number }>;
export interface Functions extends NumberForms {
  tleChecksum(line: string): number;
  parseTle(line1: string, line2: string): Tle;
  sgp4Init(line1: string, line2: string, gravity?: number): Sgp4Model;
  sgp4Propagate(model: Sgp4Model, minutes: number): Sgp4Vectors;
  sgp4Free(model: Sgp4Model): void;
  call(name: string, args: readonly number[]): readonly number[];
  trueFromEccentric(eccentric_anomaly: number, e: number): number;
  trueFromEccentric(eccentric_anomaly: Input, e: Input): Output;
  eccentricFromTrue(true_anomaly: number, e: number): number;
  eccentricFromTrue(true_anomaly: Input, e: Input): Output;
  meanFromEccentric(eccentric_anomaly: number, e: number): number;
  meanFromEccentric(eccentric_anomaly: Input, e: Input): Output;
  trueFromHyperbolic(hyperbolic_anomaly: number, e: number): number;
  trueFromHyperbolic(hyperbolic_anomaly: Input, e: Input): Output;
  hyperbolicFromTrue(true_anomaly: number, e: number): number;
  hyperbolicFromTrue(true_anomaly: Input, e: Input): Output;
  meanFromHyperbolic(hyperbolic_anomaly: number, e: number): number;
  meanFromHyperbolic(hyperbolic_anomaly: Input, e: Input): Output;
  eccentricFromMean(mean_anomaly: number, e: number): number;
  eccentricFromMean(mean_anomaly: Input, e: Input): Output;
  hyperbolicFromMean(mean_anomaly: number, e: number): number;
  hyperbolicFromMean(mean_anomaly: Input, e: Input): Output;
  trueFromParabolicMean(mean_anomaly: number): number;
  trueFromParabolicMean(mean_anomaly: Input): Output;
  parabolicMeanFromTrue(true_anomaly: number): number;
  parabolicMeanFromTrue(true_anomaly: Input): Output;
  trueFromMean(mean_anomaly: number, e: number): number;
  trueFromMean(mean_anomaly: Input, e: Input): Output;
  stumpffC2(psi: number): number;
  stumpffC2(psi: Input): Output;
  stumpffC3(psi: number): number;
  stumpffC3(psi: Input): Output;
  classicalToState(elements: Classical, mu: number): State;
  classicalToState(elements: MeasuredClassical, mu: Input): MeasuredState;
  stateToClassical(state: State, mu: number): Classical;
  equinoctialToState(elements: Equinoctial, mu: number): State;
  equinoctialToState(elements: MeasuredEquinoctial, mu: Input): MeasuredState;
  stateToEquinoctial(state: State, mu: number): Equinoctial;
  classicalToEquinoctial(elements: Classical): Equinoctial;
  equinoctialToClassical(elements: Equinoctial): Classical;
  propagate(state: State, dt: number, mu: number): State;
  j2Rates(a: number, e: number, i: number, mu: number, j2: number, r_eq: number): J2Rates;
  j2Rates(a: Input, e: Input, i: Input, mu: Input, j2: Input, r_eq: Input): Outputs<J2Rates>;
  hohmann(r1: number, r2: number, mu: number): Hohmann;
  hohmann(r1: Input, r2: Input, mu: Input): Outputs<Hohmann>;
  bielliptic(r1: number, rb: number, r2: number, mu: number): BiElliptic;
  bielliptic(r1: Input, rb: Input, r2: Input, mu: Input): Outputs<BiElliptic>;
  planeChange(v: number, angle: number): number;
  planeChange(v: Input, angle: Input): Output;
  combinedPlaneChange(v1: number, v2: number, angle: number): number;
  combinedPlaneChange(v1: Input, v2: Input, angle: Input): Output;
  universalAnomaly(r0: number, rv0: number, alpha: number, dt: number, mu: number): number;
  universalAnomaly(r0: Input, rv0: Input, alpha: Input, dt: Input, mu: Input): Output;
  sunSynchronousInclination(a: number, e: number, raan_dot: number, mu: number, j2: number, r_eq: number): number;
  sunSynchronousInclination(a: Input, e: Input, raan_dot: Input, mu: Input, j2: Input, r_eq: Input): Output;
  lambert(r1: Vector, r2: Vector, tof: number, mu: number, direction: number): Lambert;
  classicalToDelaunay(elements: Classical, mu: number): Delaunay;
  classicalToDelaunay(elements: MeasuredClassical, mu: Input): Outputs<Delaunay>;
  delaunayToClassical(d: Delaunay, mu: number): Classical;
  delaunayToClassical(d: MeasuredDelaunay, mu: Input): Outputs<Classical>;
  flightPathAngle(e: number, nu: number): number;
  flightPathAngle(e: Input, nu: Input): Output;
  radiusAtTrue(p: number, e: number, nu: number): number;
  radiusAtTrue(p: Input, e: Input, nu: Input): Output;
  speedAtTrue(p: number, e: number, nu: number, mu: number): number;
  speedAtTrue(p: Input, e: Input, nu: Input, mu: Input): Output;
  trueAtRadius(p: number, e: number, r: number): number;
  trueAtRadius(p: Input, e: Input, r: Input): Output;
  meanLongitudeFromTrue(f: number, g: number, true_longitude: number): number;
  meanLongitudeFromTrue(f: Input, g: Input, true_longitude: Input): Output;
  eccentricLongitudeFromMean(f: number, g: number, mean_longitude: number): number;
  eccentricLongitudeFromMean(f: Input, g: Input, mean_longitude: Input): Output;
  trueLongitudeFromMean(f: number, g: number, mean_longitude: number): number;
  trueLongitudeFromMean(f: Input, g: Input, mean_longitude: Input): Output;
  cr3bpMassRatio(m1: number, m2: number): number;
  cr3bpAcceleration(r: Vector, v: Vector, m: number): Vector;
  jacobiConstant(r: Vector, v: Vector, m: number): number;
  lagrangePoints(m: number): LagrangePoints;
  cr3bpAngularRate(mu_total: number, a: number): number;
  cr3bpToSi(state: State, a: number, n: number): State;
  cr3bpFromSi(state: State, a: number, n: number): State;
  cr3bpTimeToSi(t: number, n: number): number;
  cr3bpTimeFromSi(t: number, n: number): number;
  stateTransitionMatrix(state: State, dt: number, mu: number): Matrix6;
  propagateCovariance(state: State, cov: Matrix6, dt: number, mu: number): Matrix6;
  propagateCovarianceWithNoise(state: State, cov: Matrix6, noise: Matrix6, dt: number, mu: number): Matrix6;
  nodalPeriod(a: number, e: number, i: number, mu: number, j2: number, r_eq: number): number;
  nodalPeriod(a: Input, e: Input, i: Input, mu: Input, j2: Input, r_eq: Input): Output;
  apsidalPeriod(a: number, e: number, i: number, mu: number, j2: number, r_eq: number): number;
  apsidalPeriod(a: Input, e: Input, i: Input, mu: Input, j2: Input, r_eq: Input): Output;
  sunSynchronousSemiMajorAxis(e: number, i: number, raan_dot: number, mu: number, j2: number, r_eq: number): number;
  sunSynchronousSemiMajorAxis(e: Input, i: Input, raan_dot: Input, mu: Input, j2: Input, r_eq: Input): Output;
  timeOfFlight(p: number, e: number, nu1: number, nu2: number, mu: number): number;
  timeOfFlight(p: Input, e: Input, nu1: Input, nu2: Input, mu: Input): Output;
  trueAtTime(p: number, e: number, nu0: number, dt: number, mu: number): number;
  trueAtTime(p: Input, e: Input, nu0: Input, dt: Input, mu: Input): Output;
  lambertMulti(r1: Vector, r2: Vector, tof: number, mu: number, direction: number, revs: number, right_branch: number): Lambert;
  lambertMinEnergy(r1: Vector, r2: Vector, mu: number, direction: number): MinEnergy;
  lambertParabolicTime(r1: Vector, r2: Vector, mu: number, direction: number): number;
  departureDeltaV(r: number, v_inf: number, mu: number): number;
  departureDeltaV(r: Input, v_inf: Input, mu: Input): Output;
  phasing(r: number, phase: number, revs: number, mu: number): Hohmann;
  phasing(r: Input, phase: Input, revs: number, mu: Input): Outputs<Hohmann>;
  rendezvousPhaseAngle(r1: number, r2: number, mu: number): number;
  rendezvousPhaseAngle(r1: Input, r2: Input, mu: Input): Output;
  propagateJ2Secular(elements: Classical, dt: number, mu: number, j2: number, r_eq: number): Classical;
  propagateJ2Secular(elements: MeasuredClassical, dt: Input, mu: Input, j2: Input, r_eq: Input): Outputs<Classical>;
  add(a: Vector, b: Vector): Vector;
  sub(a: Vector, b: Vector): Vector;
  scale(s: number, a: Vector): Vector;
  dot(a: Vector, b: Vector): number;
  cross(a: Vector, b: Vector): Vector;
  norm(a: Vector): number;
  lambertIzzo(r1: Vector, r2: Vector, tof: number, mu: number, direction: number): Lambert;
  lambertIzzoMulti(r1: Vector, r2: Vector, tof: number, mu: number, direction: number, revs: number, right_branch: number): Lambert;
  cwStateTransition(n: number, t: number): Matrix6;
  cwPropagate(r0: Vector, v0: Vector, n: number, t: number): State;
  cwTwoImpulse(r0: Vector, v0: Vector, n: number, tof: number): TwoImpulse;
  hillDriftPerOrbit(da: number): number;
  hillDriftRate(n: number, da: number): number;
  edelbaumDeltaV(v0: number, vf: number, di: number): number;
  edelbaumStartYaw(v0: number, vf: number, di: number): number;
  constantAccelerationTime(dv: number, a: number): number;
  oberthExcessSpeed(v_inf: number, dv: number, rp: number, mu: number): number;
  groundTrackShift(period: number, omega: number): number;
  repeatGroundTrackSemiMajorAxis(revs: number, days: number, omega: number, mu: number): number;
}
/** Raw exports; calls share argument/result storage within this instance. */
export interface OrbitExports extends WebAssembly.Exports {
  memory: WebAssembly.Memory;
  rm_orbit_wasm_args(count: number): number;
  rm_orbit_wasm_call(function_: number): number;
  rm_orbit_wasm_call_f32(function_: number): number;
  rm_orbit_wasm_call_u(function_: number): number;
  rm_orbit_wasm_call_f32_u(function_: number): number;
  rm_orbit_wasm_reason_ptr(k: number): number;
  rm_orbit_wasm_result_ptr(): number;
  rm_orbit_wasm_result_len(): number;
  rm_orbit_wasm_error_ptr(): number;
  rm_orbit_wasm_function_count(): number;
  rm_orbit_wasm_function_name(function_: number): number;
  rm_orbit_wasm_status_name(status: number): number;
  rm_orbit_wasm_version(): number;
}
export interface Orbit {
  version: string;
  exports: OrbitExports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, load the orbit.wasm file packaged next to orbit.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Orbit>;
