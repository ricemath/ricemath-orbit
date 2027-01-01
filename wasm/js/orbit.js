import { install as installNumberForms } from './number-forms.js';

/** Status kinds shared with the C ABI; argument positions are encoded in status / 256. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2,
  NO_CONVERGENCE: 3, NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 });

/** A module error, with its full numeric C status and textual kind. */
export class OrbitError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ""}: ${reason}`);
    this.name = "OrbitError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Each entry gives the member, module name, positional argument names, and result shape.
// A colon supplies a record/vector shape; unmarked arguments and results are numbers.
const table = [
  ["trueFromEccentric", "true_from_eccentric", "eccentric_anomaly e", ""],
  ["eccentricFromTrue", "eccentric_from_true", "true_anomaly e", ""],
  ["meanFromEccentric", "mean_from_eccentric", "eccentric_anomaly e", ""],
  ["trueFromHyperbolic", "true_from_hyperbolic", "hyperbolic_anomaly e", ""],
  ["hyperbolicFromTrue", "hyperbolic_from_true", "true_anomaly e", ""],
  ["meanFromHyperbolic", "mean_from_hyperbolic", "hyperbolic_anomaly e", ""],
  ["eccentricFromMean", "eccentric_from_mean", "mean_anomaly e", ""],
  ["hyperbolicFromMean", "hyperbolic_from_mean", "mean_anomaly e", ""],
  ["trueFromParabolicMean", "true_from_parabolic_mean", "mean_anomaly", ""],
  ["parabolicMeanFromTrue", "parabolic_mean_from_true", "true_anomaly", ""],
  ["trueFromMean", "true_from_mean", "mean_anomaly e", ""],
  ["stumpffC2", "stumpff_c2", "psi", ""],
  ["stumpffC3", "stumpff_c3", "psi", ""],
  ["classicalToState", "classical_to_state", "elements:Classical mu", "State"],
  ["stateToClassical", "state_to_classical", "state:State mu", "Classical"],
  ["equinoctialToState", "equinoctial_to_state", "elements:Equinoctial mu", "State"],
  ["stateToEquinoctial", "state_to_equinoctial", "state:State mu", "Equinoctial"],
  ["classicalToEquinoctial", "classical_to_equinoctial", "elements:Classical", "Equinoctial"],
  ["equinoctialToClassical", "equinoctial_to_classical", "elements:Equinoctial", "Classical"],
  ["propagate", "propagate", "state:State dt mu", "State"],
  ["j2Rates", "j2_rates", "a e i mu j2 r_eq", "J2Rates"],
  ["hohmann", "hohmann", "r1 r2 mu", "Hohmann"],
  ["bielliptic", "bielliptic", "r1 rb r2 mu", "BiElliptic"],
  ["planeChange", "plane_change", "v angle", ""],
  ["combinedPlaneChange", "combined_plane_change", "v1 v2 angle", ""],
  ["universalAnomaly", "universal_anomaly", "r0 rv0 alpha dt mu", ""],
  ["sunSynchronousInclination", "sun_synchronous_inclination", "a e raan_dot mu j2 r_eq", ""],
  ["lambert", "lambert", "r1:Vector r2:Vector tof mu direction", "Lambert"],
  ["classicalToDelaunay", "classical_to_delaunay", "elements:Classical mu", "Delaunay"],
  ["delaunayToClassical", "delaunay_to_classical", "d:Delaunay mu", "Classical"],
  ["flightPathAngle", "flight_path_angle", "e nu", ""],
  ["radiusAtTrue", "radius_at_true", "p e nu", ""],
  ["speedAtTrue", "speed_at_true", "p e nu mu", ""],
  ["trueAtRadius", "true_at_radius", "p e r", ""],
  ["meanLongitudeFromTrue", "mean_longitude_from_true", "f g true_longitude", ""],
  ["eccentricLongitudeFromMean", "eccentric_longitude_from_mean", "f g mean_longitude", ""],
  ["trueLongitudeFromMean", "true_longitude_from_mean", "f g mean_longitude", ""],
  ["nodalPeriod", "nodal_period", "a e i mu j2 r_eq", ""],
  ["apsidalPeriod", "apsidal_period", "a e i mu j2 r_eq", ""],
  ["sunSynchronousSemiMajorAxis", "sun_synchronous_semi_major_axis", "e i raan_dot mu j2 r_eq", ""],
  ["timeOfFlight", "time_of_flight", "p e nu1 nu2 mu", ""],
  ["trueAtTime", "true_at_time", "p e nu0 dt mu", ""],
  ["lambertMulti", "lambert_multi", "r1:Vector r2:Vector tof mu direction revs right_branch", "Lambert"],
  ["lambertMinEnergy", "lambert_min_energy", "r1:Vector r2:Vector mu direction", "MinEnergy"],
  ["lambertParabolicTime", "lambert_parabolic_time", "r1:Vector r2:Vector mu direction", ""],
  ["departureDeltaV", "departure_delta_v", "r v_inf mu", ""],
  ["phasing", "phasing", "r phase revs mu", "Hohmann"],
  ["rendezvousPhaseAngle", "rendezvous_phase_angle", "r1 r2 mu", ""],
  ["propagateJ2Secular", "propagate_j2_secular", "elements:Classical dt mu j2 r_eq", "Classical"],
  ["add", "add", "a:Vector b:Vector", "Vector"],
  ["sub", "sub", "a:Vector b:Vector", "Vector"],
  ["scale", "scale", "s a:Vector", "Vector"],
  ["dot", "dot", "a:Vector b:Vector", ""],
  ["cross", "cross", "a:Vector b:Vector", "Vector"],
  ["norm", "norm", "a:Vector", ""],
  ["lambertIzzo", "lambert_izzo", "r1:Vector r2:Vector tof mu direction", "Lambert"],
  ["lambertIzzoMulti", "lambert_izzo_multi", "r1:Vector r2:Vector tof mu direction revs right_branch", "Lambert"],
  ["cwStateTransition", "cw_state_transition", "n t", "Matrix6"],
  ["cwPropagate", "cw_propagate", "r0:Vector v0:Vector n t", "State"],
  ["cwTwoImpulse", "cw_two_impulse", "r0:Vector v0:Vector n tof", "TwoImpulse"],
  ["hillDriftPerOrbit", "hill_drift_per_orbit", "da", ""],
  ["hillDriftRate", "hill_drift_rate", "n da", ""],
  ["edelbaumDeltaV", "edelbaum_delta_v", "v0 vf di", ""],
  ["edelbaumStartYaw", "edelbaum_start_yaw", "v0 vf di", ""],
  ["constantAccelerationTime", "constant_acceleration_time", "dv a", ""],
  ["oberthExcessSpeed", "oberth_excess_speed", "v_inf dv rp mu", ""],
  ["groundTrackShift", "ground_track_shift", "period omega", ""],
  ["repeatGroundTrackSemiMajorAxis", "repeat_ground_track_semi_major_axis", "revs days omega mu", ""],
  ["cr3bpMassRatio", "cr3bp_mass_ratio", "m1 m2", ""],
  ["cr3bpAcceleration", "cr3bp_acceleration", "r:Vector v:Vector m", "Vector"],
  ["jacobiConstant", "jacobi_constant", "r:Vector v:Vector m", ""],
  ["lagrangePoints", "lagrange_points", "m", "LagrangePoints"],
  ["cr3bpAngularRate", "cr3bp_angular_rate", "mu_total a", ""],
  ["cr3bpToSi", "cr3bp_to_si", "state:State a n", "State"],
  ["cr3bpFromSi", "cr3bp_from_si", "state:State a n", "State"],
  ["cr3bpTimeToSi", "cr3bp_time_to_si", "t n", ""],
  ["cr3bpTimeFromSi", "cr3bp_time_from_si", "t n", ""],
  ["stateTransitionMatrix", "state_transition_matrix", "state:State dt mu", "Matrix"],
  ["propagateCovariance", "propagate_covariance", "state:State cov:Matrix dt mu", "Matrix"],
  ["propagateCovarianceWithNoise", "propagate_covariance_with_noise", "state:State cov:Matrix noise:Matrix dt mu", "Matrix"],
];
/** @type {Record<string, string>} */
const shapes = { State: "r:Vector v:Vector", Classical: "p e i raan argp nu",
  Equinoctial: "p f g h k l", Delaunay: "big_l big_g big_h l g h",
  Lambert: "v1:Vector v2:Vector", Hohmann: "dv1 dv2 tof", BiElliptic: "dv1 dv2 dv3 tof",
  J2Rates: "raan_dot argp_dot mean_anomaly_dot", MinEnergy: "semi_major_axis tof",
  TwoImpulse: "dv1:Vector dv2:Vector",
  LagrangePoints: "l1:Vector l2:Vector l3:Vector l4:Vector l5:Vector" };
const bad = (/** @type {string} */ reason) => new OrbitError(STATUS.BAD_CALL, "bad_call", "", reason);

/** Flatten a named input; the core validates numerical domains. @returns {number[]} */
function flatten(/** @type {unknown} */ value, /** @type {string} */ shape = "") {
  if (!shape && typeof value === "number") return [value];
  if (shape === "Vector" && Array.isArray(value) && value.length === 3) {
    return value.flatMap(v => flatten(v));
  }
  if (shape === "Matrix" && Array.isArray(value) && value.length === 6 &&
      value.every(row => Array.isArray(row) && row.length === 6)) {
    return value.flatMap(row => row.flatMap((/** @type {unknown} */ v) => flatten(v)));
  }
  if (shapes[shape] && value !== null && typeof value === "object") {
    const record = /** @type {Record<string, unknown>} */ (value);
    return shapes[shape].split(" ").flatMap(field => {
      const [key, kind] = field.split(":");
      return flatten(record[key], kind);
    });
  }
  throw bad("expected a number, vector, or record of the declared shape");
}

/** Module names that also take measured inputs ({ value, stdDev } records). */
const measuredNames = new Set([
  "true_from_eccentric", "eccentric_from_true", "mean_from_eccentric", "true_from_hyperbolic",
  "hyperbolic_from_true", "mean_from_hyperbolic", "eccentric_from_mean", "hyperbolic_from_mean",
  "true_from_parabolic_mean", "parabolic_mean_from_true", "true_from_mean", "time_of_flight",
  "true_at_time", "stumpff_c2", "stumpff_c3", "flight_path_angle",
  "radius_at_true", "speed_at_true", "true_at_radius", "classical_to_state",
  "equinoctial_to_state", "classical_to_equinoctial", "equinoctial_to_classical",
  "classical_to_delaunay", "delaunay_to_classical", "mean_longitude_from_true",
  "eccentric_longitude_from_mean", "true_longitude_from_mean", "j2_rates", "nodal_period",
  "apsidal_period", "sun_synchronous_inclination", "sun_synchronous_semi_major_axis", "hohmann",
  "bielliptic", "plane_change", "combined_plane_change", "departure_delta_v",
  "rendezvous_phase_angle", "universal_anomaly", "propagate_j2_secular", "phasing",
]);
/** Every result of a measured call, so that it is not accepted again as an input. */
const produced = new WeakSet();
const invalid = (/** @type {string} */ input, /** @type {string} */ reason) =>
  new OrbitError(STATUS.INVALID_INPUT, "invalid_input", input, reason);

/** True when a value holds a measured record or an earlier measured result. */
function containsMeasured(/** @type {unknown} */ value) {
  if (value === null || typeof value !== "object") return false;
  if (Array.isArray(value)) return value.some(containsMeasured);
  return "value" in value || "gradient" in value || Object.values(value).some(containsMeasured);
}

/** One real input: a number, or { value, stdDev }. @returns {[number, number]} */
function measuredReal(/** @type {unknown} */ x, /** @type {string} */ name) {
  if (typeof x === "number") return [x, 0];
  if (x !== null && typeof x === "object" && (produced.has(x) || "gradient" in x)) {
    throw invalid(name, "a result of an uncertain call cannot be an input: its correlation with " +
      "the other inputs is lost; pass { value, stdDev } and use the returned gradient");
  }
  if (x === null || typeof x !== "object" || Array.isArray(x)) {
    throw bad("expected a number or { value, stdDev }");
  }
  const record = /** @type {Record<string, unknown>} */ (x);
  const unknown = Object.keys(record).find(k => k !== "value" && k !== "stdDev");
  if (unknown !== undefined || typeof record.value !== "number" || typeof record.stdDev !== "number") {
    throw bad("a measured input has exactly the numbers value and stdDev");
  }
  return [record.value, record.stdDev];
}

/** Split the arguments into exact counts, real values and deviations, and the real names.
 * @returns {{ exact: number[], values: number[], devs: number[], names: string[] }} */
function measuredArguments(/** @type {string} */ spec, /** @type {unknown[]} */ args) {
  /** @type {{ exact: number[], values: number[], devs: number[], names: string[] }} */
  const out = { exact: [], values: [], devs: [], names: [] };
  spec.split(" ").forEach((field, n) => {
    const [key, kind] = field.split(":");
    if (key === "revs") {
      if (typeof args[n] !== "number") throw bad("expected a number for revs");
      out.exact.push(args[n]);
      return;
    }
    const parts = kind ? shapes[kind].split(" ") : [key];
    const record = /** @type {Record<string, unknown>} */ (kind ? args[n] : { [key]: args[n] });
    if (kind && (record === null || typeof record !== "object")) throw bad("expected a record");
    for (const part of parts) {
      const [v, d] = measuredReal(record[part], part);
      out.values.push(v); out.devs.push(d); out.names.push(part);
    }
  });
  return out;
}

/** One output of a measured call, from `value stdDev note gradient...`.
 * @param {number[]} row @param {string} reason @param {string[]} names */
function measuredLeaf(row, reason, names) {
  const [value, stdDev, note, ...gradient] = row;
  if (note === 2) {
    return Object.freeze({ value: null, stdDev: null, gradient: null, warnings: Object.freeze([]),
      unavailable: reason });
  }
  const input = note > 1 ? names[Math.floor(note / 256) - 1] ?? "" : "";
  const warnings = note ? [Object.freeze({ kind: "near_limit", input })] : [];
  for (const w of warnings) console.warn(`${w.kind}: ${w.input}`);
  const leaf = Object.freeze({ value, stdDev, gradient: Object.freeze(gradient),
    warnings: Object.freeze(warnings) });
  produced.add(leaf);
  return leaf;
}

/** Copy a result into immutable JavaScript values. @returns {unknown} */
function result(/** @type {number[]} */ values, /** @type {string} */ shape) {
  if (!shape) return values.shift();
  if (shape === "Vector") return Object.freeze(values.splice(0, 3));
  if (shape === "Matrix6" || shape === "Matrix") {
    return Object.freeze(Array.from({ length: 6 }, () => Object.freeze(values.splice(0, 6))));
  }
  return Object.freeze(Object.fromEntries(shapes[shape].split(" ").map(field => {
    const [key, kind = ""] = field.split(":");
    return [key, result(values, kind)];
  })));
}

/** File name of the module packaged next to this file. */
const packaged = "orbit.wasm";

/**
 * Read the packaged module: node:fs in Node (file: URL), fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(packaged, import.meta.url);
  if (url.protocol === "file:") {
    // Specifiers in variables: the wrapper stays loadable where node: modules do not exist.
    const fsName = "node:fs/promises", urlName = "node:url";
    /** @type {{ readFile: (path: string) => Promise<Uint8Array> }} */
    const fs = await import(fsName);
    /** @type {{ fileURLToPath: (url: URL) => string }} */
    const urls = await import(urlName);
    return fs.readFile(urls.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw bad(`cannot fetch ${packaged}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Copy a view's byte range before compilation, independently of module narrowing.
 * @param {ArrayBufferView} view
 * @returns {Uint8Array<ArrayBuffer>}
 */
function copyBytes(view) {
  const copy = new Uint8Array(view.byteLength);
  copy.set(new Uint8Array(view.buffer, view.byteOffset, view.byteLength));
  return copy;
}

/**
 * Instantiate supplied bytes or a compiled module, without imports. With no argument,
 * load the module packaged next to this file (orbit.wasm).
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [given]
 * @returns {Promise<import('./orbit.js').Orbit>}
 */
export async function load(given) {
  /** @type {ArrayBuffer | ArrayBufferView | WebAssembly.Module} */
  const source = given ?? await packagedBytes();
  const module = source instanceof WebAssembly.Module ? source : await WebAssembly.compile(
    ArrayBuffer.isView(source) ? copyBytes(source) : source);
  const instance = await WebAssembly.instantiate(module, {});
  const exports = /** @type {import('./orbit.js').OrbitExports} */ (instance.exports);
  const memory = exports.memory;
  // Never retain a view across an export: any export may grow memory.
  const text = (/** @type {number} */ ptr, limit = Infinity) => {
    const bytes = new Uint8Array(memory.buffer);
    let end = ptr;
    while (end < bytes.length && end - ptr < limit && bytes[end] !== 0) end++;
    return new TextDecoder().decode(bytes.subarray(ptr, end));
  };
  const count = exports.rm_orbit_wasm_function_count();
  const functionNames = Object.freeze(Array.from({ length: count }, (_, n) =>
    text(exports.rm_orbit_wasm_function_name(n))));
  const version = text(exports.rm_orbit_wasm_version());
  const precision = (/** @type {(n: number) => number} */ invoke,
    /** @type {(n: number) => number} */ invokeMeasured) => {
    /** @param {string} name @param {readonly number[]} args @param {(n: number) => number} [run] */
    const call = (name, args, run = invoke) => {
      const number = functionNames.indexOf(name);
      if (number < 0) throw bad(`unknown function: ${name}`);
      if (args.length > 16777216 || !Array.from(args).every(v => typeof v === "number")) {
        throw bad("expected at most 16777216 numeric arguments");
      }
      const ptr = exports.rm_orbit_wasm_args(args.length);
      if (!ptr) throw bad("argument allocation failed");
      new Float64Array(memory.buffer, ptr, args.length).set(args);
      const status = run(number);
      if (status !== STATUS.OK) {
        const detail = exports.rm_orbit_wasm_error_ptr();
        const input = text(detail + 48, 32), reason = text(detail + 80, 128);
        throw new OrbitError(status, text(exports.rm_orbit_wasm_status_name(status)), input, reason);
      }
      const length = exports.rm_orbit_wasm_result_len();
      const output = exports.rm_orbit_wasm_result_ptr();
      return Object.freeze(Array.from(new Float64Array(memory.buffer, output, length)));
    };
    const members = Object.fromEntries(table.map(([member, name, arguments_, shape]) =>
      [member, (/** @type {unknown[]} */ ...args) => {
        const fields = arguments_.split(" ");
        if (args.length !== fields.length) throw bad("wrong argument count");
        /** @type {number[]} */
        let flat;
        try {
          flat = fields.flatMap((field, n) => flatten(args[n], field.split(":")[1]));
        } catch (error) {
          // Records are inspected only after numeric validation fails.
          if (!measuredNames.has(name) || !args.some(containsMeasured)) throw error;
          const m = measuredArguments(arguments_, args);
          const row = call(name, [...m.exact, ...m.values, ...m.devs], invokeMeasured);
          const width = 3 + m.names.length;
          const leaves = Array.from({ length: row.length / width }, (_, k) =>
            measuredLeaf(row.slice(k * width, (k + 1) * width),
              text(exports.rm_orbit_wasm_reason_ptr(k)), m.names));
          return result(/** @type {any} */ (leaves), shape);
        }
        return result([...call(name, flat)], shape);
      }]));
    const bytes = (/** @type {unknown} */ value) => {
      if (typeof value !== "string") throw bad("expected text");
      return Array.from(new TextEncoder().encode(value));
    };
    members.tleChecksum = (/** @type {unknown} */ line) => call("tle_checksum", bytes(line))[0];
    members.parseTle = (/** @type {unknown} */ line1, /** @type {unknown} */ line2) => {
      const a = bytes(line1), b = bytes(line2);
      const v = call("parse_tle", [a.length, ...a, ...b]);
      return Object.freeze({ satnum: v[0], classification: String.fromCharCode(v[1]),
        designator: String.fromCharCode(...v.slice(2, 10)), epoch_year: v[10],
        epoch_day: v[11], ndot: v[12], nddot: v[13], bstar: v[14], ephemeris_type: v[15],
        element_number: v[16], inclination: v[17], raan: v[18], eccentricity: v[19],
        arg_perigee: v[20], mean_anomaly: v[21], mean_motion: v[22], rev_number: v[23] });
    };
    // An SGP4 model is a handle to a model kept in the module; free it with sgp4Free.
    const live = new WeakSet();
    const handleOf = (/** @type {unknown} */ model) => {
      if (!live.has(/** @type {object} */ (model))) throw bad("expected a live SGP4 model");
      return /** @type {{ handle: number }} */ (model).handle;
    };
    members.sgp4Init = (/** @type {unknown} */ line1, /** @type {unknown} */ line2, /** @type {unknown} */ gravity = 0) => {
      const a = bytes(line1), b = bytes(line2);
      const model = Object.freeze({ handle: call("sgp4_init", [/** @type {number} */ (gravity), a.length, ...a, ...b])[0] });
      live.add(model);
      return model;
    };
    members.sgp4Propagate = (/** @type {unknown} */ model, /** @type {unknown} */ minutes) => {
      const v = call("sgp4_propagate", [handleOf(model), /** @type {number} */ (minutes)]);
      return Object.freeze({ r: Object.freeze(v.slice(0, 3)), v: Object.freeze(v.slice(3, 6)) });
    };
    members.sgp4Free = (/** @type {unknown} */ model) => {
      call("sgp4_free", [handleOf(model)]);
      live.delete(/** @type {object} */ (model));
    };
    installNumberForms(members, (name, args, shape, single) => {
      const entry = table.find(row => row[1] === name);
      if (!entry) throw bad(`unknown function: ${name}`);
      const flat = entry[2].split(' ').flatMap((field, n) => flatten(args[n], field.split(':')[1]));
      return result([...call(name, flat, single ? exports.rm_orbit_wasm_call_f32 : exports.rm_orbit_wasm_call)], shape);
    }, shapes);
    return /** @type {import('./orbit.js').Functions} */ (Object.freeze({ call, ...members }));
  };
  return { version, exports, functionNames,
    f64: precision(exports.rm_orbit_wasm_call, exports.rm_orbit_wasm_call_u),
    f32: precision(exports.rm_orbit_wasm_call_f32, exports.rm_orbit_wasm_call_f32_u) };
}
