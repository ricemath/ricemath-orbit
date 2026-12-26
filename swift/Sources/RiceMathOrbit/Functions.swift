// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathOrbit

/// Calls `rm_orbit_true_from_eccentric`; throws `OrbitError` when the call fails.
public func trueFromEccentric(eccentricAnomaly: Double, e: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_true_from_eccentric(eccentricAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_from_eccentric_f32`; throws `OrbitError` when the call fails.
public func trueFromEccentric(eccentricAnomaly: Float, e: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_true_from_eccentric_f32(eccentricAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_eccentric_from_true`; throws `OrbitError` when the call fails.
public func eccentricFromTrue(trueAnomaly: Double, e: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_eccentric_from_true(trueAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_eccentric_from_true_f32`; throws `OrbitError` when the call fails.
public func eccentricFromTrue(trueAnomaly: Float, e: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_eccentric_from_true_f32(trueAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_mean_from_eccentric`; throws `OrbitError` when the call fails.
public func meanFromEccentric(eccentricAnomaly: Double, e: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_mean_from_eccentric(eccentricAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_mean_from_eccentric_f32`; throws `OrbitError` when the call fails.
public func meanFromEccentric(eccentricAnomaly: Float, e: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_mean_from_eccentric_f32(eccentricAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_from_hyperbolic`; throws `OrbitError` when the call fails.
public func trueFromHyperbolic(hyperbolicAnomaly: Double, e: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_true_from_hyperbolic(hyperbolicAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_from_hyperbolic_f32`; throws `OrbitError` when the call fails.
public func trueFromHyperbolic(hyperbolicAnomaly: Float, e: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_true_from_hyperbolic_f32(hyperbolicAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_hyperbolic_from_true`; throws `OrbitError` when the call fails.
public func hyperbolicFromTrue(trueAnomaly: Double, e: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_hyperbolic_from_true(trueAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_hyperbolic_from_true_f32`; throws `OrbitError` when the call fails.
public func hyperbolicFromTrue(trueAnomaly: Float, e: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_hyperbolic_from_true_f32(trueAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_mean_from_hyperbolic`; throws `OrbitError` when the call fails.
public func meanFromHyperbolic(hyperbolicAnomaly: Double, e: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_mean_from_hyperbolic(hyperbolicAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_mean_from_hyperbolic_f32`; throws `OrbitError` when the call fails.
public func meanFromHyperbolic(hyperbolicAnomaly: Float, e: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_mean_from_hyperbolic_f32(hyperbolicAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_eccentric_from_mean`; throws `OrbitError` when the call fails.
public func eccentricFromMean(meanAnomaly: Double, e: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_eccentric_from_mean(meanAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_eccentric_from_mean_f32`; throws `OrbitError` when the call fails.
public func eccentricFromMean(meanAnomaly: Float, e: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_eccentric_from_mean_f32(meanAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_hyperbolic_from_mean`; throws `OrbitError` when the call fails.
public func hyperbolicFromMean(meanAnomaly: Double, e: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_hyperbolic_from_mean(meanAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_hyperbolic_from_mean_f32`; throws `OrbitError` when the call fails.
public func hyperbolicFromMean(meanAnomaly: Float, e: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_hyperbolic_from_mean_f32(meanAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_from_parabolic_mean`; throws `OrbitError` when the call fails.
public func trueFromParabolicMean(meanAnomaly: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_true_from_parabolic_mean(meanAnomaly, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_from_parabolic_mean_f32`; throws `OrbitError` when the call fails.
public func trueFromParabolicMean(meanAnomaly: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_true_from_parabolic_mean_f32(meanAnomaly, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_parabolic_mean_from_true`; throws `OrbitError` when the call fails.
public func parabolicMeanFromTrue(trueAnomaly: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_parabolic_mean_from_true(trueAnomaly, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_parabolic_mean_from_true_f32`; throws `OrbitError` when the call fails.
public func parabolicMeanFromTrue(trueAnomaly: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_parabolic_mean_from_true_f32(trueAnomaly, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_from_mean`; throws `OrbitError` when the call fails.
public func trueFromMean(meanAnomaly: Double, e: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_true_from_mean(meanAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_from_mean_f32`; throws `OrbitError` when the call fails.
public func trueFromMean(meanAnomaly: Float, e: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_true_from_mean_f32(meanAnomaly, e, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_stumpff_c2`; throws `OrbitError` when the call fails.
public func stumpffC2(psi: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_stumpff_c2(psi, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_stumpff_c2_f32`; throws `OrbitError` when the call fails.
public func stumpffC2(psi: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_stumpff_c2_f32(psi, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_stumpff_c3`; throws `OrbitError` when the call fails.
public func stumpffC3(psi: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_stumpff_c3(psi, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_stumpff_c3_f32`; throws `OrbitError` when the call fails.
public func stumpffC3(psi: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_stumpff_c3_f32(psi, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_classical_to_state`; throws `OrbitError` when the call fails.
public func classicalToState(elements: Classical, mu: Double) throws -> State {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state()
    let status = rm_orbit_classical_to_state(&elementsRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return State(c: out)
}

/// Calls `rm_orbit_classical_to_state_f32`; throws `OrbitError` when the call fails.
public func classicalToState(elements: ClassicalF32, mu: Float) throws -> StateF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state_f32()
    let status = rm_orbit_classical_to_state_f32(&elementsRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return StateF32(c: out)
}

/// Calls `rm_orbit_state_to_classical`; throws `OrbitError` when the call fails.
public func stateToClassical(state: State, mu: Double) throws -> Classical {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical()
    let status = rm_orbit_state_to_classical(&stateRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return Classical(c: out)
}

/// Calls `rm_orbit_state_to_classical_f32`; throws `OrbitError` when the call fails.
public func stateToClassical(state: StateF32, mu: Float) throws -> ClassicalF32 {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical_f32()
    let status = rm_orbit_state_to_classical_f32(&stateRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return ClassicalF32(c: out)
}

/// Calls `rm_orbit_equinoctial_to_state`; throws `OrbitError` when the call fails.
public func equinoctialToState(elements: Equinoctial, mu: Double) throws -> State {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state()
    let status = rm_orbit_equinoctial_to_state(&elementsRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return State(c: out)
}

/// Calls `rm_orbit_equinoctial_to_state_f32`; throws `OrbitError` when the call fails.
public func equinoctialToState(elements: EquinoctialF32, mu: Float) throws -> StateF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state_f32()
    let status = rm_orbit_equinoctial_to_state_f32(&elementsRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return StateF32(c: out)
}

/// Calls `rm_orbit_state_to_equinoctial`; throws `OrbitError` when the call fails.
public func stateToEquinoctial(state: State, mu: Double) throws -> Equinoctial {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_equinoctial()
    let status = rm_orbit_state_to_equinoctial(&stateRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return Equinoctial(c: out)
}

/// Calls `rm_orbit_state_to_equinoctial_f32`; throws `OrbitError` when the call fails.
public func stateToEquinoctial(state: StateF32, mu: Float) throws -> EquinoctialF32 {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_equinoctial_f32()
    let status = rm_orbit_state_to_equinoctial_f32(&stateRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return EquinoctialF32(c: out)
}

/// Calls `rm_orbit_classical_to_equinoctial`; throws `OrbitError` when the call fails.
public func classicalToEquinoctial(elements: Classical) throws -> Equinoctial {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_equinoctial()
    let status = rm_orbit_classical_to_equinoctial(&elementsRaw, &out, &detail)
    try checkStatus(status, detail)
    return Equinoctial(c: out)
}

/// Calls `rm_orbit_classical_to_equinoctial_f32`; throws `OrbitError` when the call fails.
public func classicalToEquinoctial(elements: ClassicalF32) throws -> EquinoctialF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_equinoctial_f32()
    let status = rm_orbit_classical_to_equinoctial_f32(&elementsRaw, &out, &detail)
    try checkStatus(status, detail)
    return EquinoctialF32(c: out)
}

/// Calls `rm_orbit_equinoctial_to_classical`; throws `OrbitError` when the call fails.
public func equinoctialToClassical(elements: Equinoctial) throws -> Classical {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical()
    let status = rm_orbit_equinoctial_to_classical(&elementsRaw, &out, &detail)
    try checkStatus(status, detail)
    return Classical(c: out)
}

/// Calls `rm_orbit_equinoctial_to_classical_f32`; throws `OrbitError` when the call fails.
public func equinoctialToClassical(elements: EquinoctialF32) throws -> ClassicalF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical_f32()
    let status = rm_orbit_equinoctial_to_classical_f32(&elementsRaw, &out, &detail)
    try checkStatus(status, detail)
    return ClassicalF32(c: out)
}

/// Calls `rm_orbit_propagate`; throws `OrbitError` when the call fails.
public func propagate(state: State, dt: Double, mu: Double) throws -> State {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state()
    let status = rm_orbit_propagate(&stateRaw, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return State(c: out)
}

/// Calls `rm_orbit_propagate_f32`; throws `OrbitError` when the call fails.
public func propagate(state: StateF32, dt: Float, mu: Float) throws -> StateF32 {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state_f32()
    let status = rm_orbit_propagate_f32(&stateRaw, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return StateF32(c: out)
}

/// Calls `rm_orbit_j2_rates`; throws `OrbitError` when the call fails.
public func j2Rates(a: Double, e: Double, i: Double, mu: Double, j2: Double, rEq: Double) throws -> J2RatesResult {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_j2_rates_result()
    let status = rm_orbit_j2_rates(a, e, i, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return J2RatesResult(c: out)
}

/// Calls `rm_orbit_j2_rates_f32`; throws `OrbitError` when the call fails.
public func j2Rates(a: Float, e: Float, i: Float, mu: Float, j2: Float, rEq: Float) throws -> J2RatesResultF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_j2_rates_result_f32()
    let status = rm_orbit_j2_rates_f32(a, e, i, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return J2RatesResultF32(c: out)
}

/// Calls `rm_orbit_hohmann`; throws `OrbitError` when the call fails.
public func hohmann(r1: Double, r2: Double, mu: Double) throws -> HohmannResult {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_hohmann_result()
    let status = rm_orbit_hohmann(r1, r2, mu, &out, &detail)
    try checkStatus(status, detail)
    return HohmannResult(c: out)
}

/// Calls `rm_orbit_hohmann_f32`; throws `OrbitError` when the call fails.
public func hohmann(r1: Float, r2: Float, mu: Float) throws -> HohmannResultF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_hohmann_result_f32()
    let status = rm_orbit_hohmann_f32(r1, r2, mu, &out, &detail)
    try checkStatus(status, detail)
    return HohmannResultF32(c: out)
}

/// Calls `rm_orbit_bielliptic`; throws `OrbitError` when the call fails.
public func bielliptic(r1: Double, rb: Double, r2: Double, mu: Double) throws -> BiellipticResult {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_bielliptic_result()
    let status = rm_orbit_bielliptic(r1, rb, r2, mu, &out, &detail)
    try checkStatus(status, detail)
    return BiellipticResult(c: out)
}

/// Calls `rm_orbit_bielliptic_f32`; throws `OrbitError` when the call fails.
public func bielliptic(r1: Float, rb: Float, r2: Float, mu: Float) throws -> BiellipticResultF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_bielliptic_result_f32()
    let status = rm_orbit_bielliptic_f32(r1, rb, r2, mu, &out, &detail)
    try checkStatus(status, detail)
    return BiellipticResultF32(c: out)
}

/// Calls `rm_orbit_plane_change`; throws `OrbitError` when the call fails.
public func planeChange(v: Double, angle: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_plane_change(v, angle, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_plane_change_f32`; throws `OrbitError` when the call fails.
public func planeChange(v: Float, angle: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_plane_change_f32(v, angle, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_combined_plane_change`; throws `OrbitError` when the call fails.
public func combinedPlaneChange(v1: Double, v2: Double, angle: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_combined_plane_change(v1, v2, angle, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_combined_plane_change_f32`; throws `OrbitError` when the call fails.
public func combinedPlaneChange(v1: Float, v2: Float, angle: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_combined_plane_change_f32(v1, v2, angle, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_universal_anomaly`; throws `OrbitError` when the call fails.
public func universalAnomaly(r0: Double, rv0: Double, alpha: Double, dt: Double, mu: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_universal_anomaly(r0, rv0, alpha, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_universal_anomaly_f32`; throws `OrbitError` when the call fails.
public func universalAnomaly(r0: Float, rv0: Float, alpha: Float, dt: Float, mu: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_universal_anomaly_f32(r0, rv0, alpha, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_sun_synchronous_inclination`; throws `OrbitError` when the call fails.
public func sunSynchronousInclination(a: Double, e: Double, raanDot: Double, mu: Double, j2: Double, rEq: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_sun_synchronous_inclination(a, e, raanDot, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_sun_synchronous_inclination_f32`; throws `OrbitError` when the call fails.
public func sunSynchronousInclination(a: Float, e: Float, raanDot: Float, mu: Float, j2: Float, rEq: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_sun_synchronous_inclination_f32(a, e, raanDot, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cr3bp_mass_ratio`; throws `OrbitError` when the call fails.
public func cr3bpMassRatio(m1: Double, m2: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_cr3bp_mass_ratio(m1, m2, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cr3bp_mass_ratio_f32`; throws `OrbitError` when the call fails.
public func cr3bpMassRatio(m1: Float, m2: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_cr3bp_mass_ratio_f32(m1, m2, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cr3bp_angular_rate`; throws `OrbitError` when the call fails.
public func cr3bpAngularRate(muTotal: Double, a: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_cr3bp_angular_rate(muTotal, a, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cr3bp_angular_rate_f32`; throws `OrbitError` when the call fails.
public func cr3bpAngularRate(muTotal: Float, a: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_cr3bp_angular_rate_f32(muTotal, a, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cr3bp_time_to_si`; throws `OrbitError` when the call fails.
public func cr3bpTimeToSi(t: Double, n: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_cr3bp_time_to_si(t, n, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cr3bp_time_to_si_f32`; throws `OrbitError` when the call fails.
public func cr3bpTimeToSi(t: Float, n: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_cr3bp_time_to_si_f32(t, n, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cr3bp_time_from_si`; throws `OrbitError` when the call fails.
public func cr3bpTimeFromSi(t: Double, n: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_cr3bp_time_from_si(t, n, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cr3bp_time_from_si_f32`; throws `OrbitError` when the call fails.
public func cr3bpTimeFromSi(t: Float, n: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_cr3bp_time_from_si_f32(t, n, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_lagrange_points`; throws `OrbitError` when the call fails.
public func lagrangePoints(m: Double) throws -> Lagrange {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lagrange()
    let status = rm_orbit_lagrange_points(m, &out, &detail)
    try checkStatus(status, detail)
    return Lagrange(c: out)
}

/// Calls `rm_orbit_lagrange_points_f32`; throws `OrbitError` when the call fails.
public func lagrangePoints(m: Float) throws -> LagrangeF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lagrange_f32()
    let status = rm_orbit_lagrange_points_f32(m, &out, &detail)
    try checkStatus(status, detail)
    return LagrangeF32(c: out)
}

/// Calls `rm_orbit_cr3bp_to_si`; throws `OrbitError` when the call fails.
public func cr3bpToSi(state: State, a: Double, n: Double) throws -> State {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state()
    let status = rm_orbit_cr3bp_to_si(&stateRaw, a, n, &out, &detail)
    try checkStatus(status, detail)
    return State(c: out)
}

/// Calls `rm_orbit_cr3bp_to_si_f32`; throws `OrbitError` when the call fails.
public func cr3bpToSi(state: StateF32, a: Float, n: Float) throws -> StateF32 {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state_f32()
    let status = rm_orbit_cr3bp_to_si_f32(&stateRaw, a, n, &out, &detail)
    try checkStatus(status, detail)
    return StateF32(c: out)
}

/// Calls `rm_orbit_cr3bp_from_si`; throws `OrbitError` when the call fails.
public func cr3bpFromSi(state: State, a: Double, n: Double) throws -> State {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state()
    let status = rm_orbit_cr3bp_from_si(&stateRaw, a, n, &out, &detail)
    try checkStatus(status, detail)
    return State(c: out)
}

/// Calls `rm_orbit_cr3bp_from_si_f32`; throws `OrbitError` when the call fails.
public func cr3bpFromSi(state: StateF32, a: Float, n: Float) throws -> StateF32 {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state_f32()
    let status = rm_orbit_cr3bp_from_si_f32(&stateRaw, a, n, &out, &detail)
    try checkStatus(status, detail)
    return StateF32(c: out)
}

/// Calls `rm_orbit_state_transition_matrix`; throws `OrbitError` when the call fails.
public func stateTransitionMatrix(state: State, dt: Double, mu: Double) throws -> Matrix6 {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_matrix6()
    let status = rm_orbit_state_transition_matrix(&stateRaw, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return Matrix6(c: out)
}

/// Calls `rm_orbit_state_transition_matrix_f32`; throws `OrbitError` when the call fails.
public func stateTransitionMatrix(state: StateF32, dt: Float, mu: Float) throws -> Matrix6F32 {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_matrix6_f32()
    let status = rm_orbit_state_transition_matrix_f32(&stateRaw, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return Matrix6F32(c: out)
}

/// Calls `rm_orbit_propagate_covariance`; throws `OrbitError` when the call fails.
public func propagateCovariance(state: State, cov: Matrix6, dt: Double, mu: Double) throws -> Matrix6 {
    var stateRaw = try state.toC()
    var covRaw = try cov.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_matrix6()
    let status = rm_orbit_propagate_covariance(&stateRaw, &covRaw, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return Matrix6(c: out)
}

/// Calls `rm_orbit_propagate_covariance_f32`; throws `OrbitError` when the call fails.
public func propagateCovariance(state: StateF32, cov: Matrix6F32, dt: Float, mu: Float) throws -> Matrix6F32 {
    var stateRaw = try state.toC()
    var covRaw = try cov.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_matrix6_f32()
    let status = rm_orbit_propagate_covariance_f32(&stateRaw, &covRaw, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return Matrix6F32(c: out)
}

/// Calls `rm_orbit_propagate_covariance_with_noise`; throws `OrbitError` when the call fails.
public func propagateCovarianceWithNoise(state: State, cov: Matrix6, noise: Matrix6, dt: Double, mu: Double) throws -> Matrix6 {
    var stateRaw = try state.toC()
    var covRaw = try cov.toC()
    var noiseRaw = try noise.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_matrix6()
    let status = rm_orbit_propagate_covariance_with_noise(&stateRaw, &covRaw, &noiseRaw, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return Matrix6(c: out)
}

/// Calls `rm_orbit_propagate_covariance_with_noise_f32`; throws `OrbitError` when the call fails.
public func propagateCovarianceWithNoise(state: StateF32, cov: Matrix6F32, noise: Matrix6F32, dt: Float, mu: Float) throws -> Matrix6F32 {
    var stateRaw = try state.toC()
    var covRaw = try cov.toC()
    var noiseRaw = try noise.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_matrix6_f32()
    let status = rm_orbit_propagate_covariance_with_noise_f32(&stateRaw, &covRaw, &noiseRaw, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return Matrix6F32(c: out)
}

/// Calls `rm_orbit_cr3bp_acceleration`; throws `OrbitError` when the call fails.
public func cr3bpAcceleration(r: [Double], v: [Double], m: Double) throws -> Vector {
    try requireCount(r, 3, "r")
    try requireCount(v, 3, "v")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_vector()
    let status = rm_orbit_cr3bp_acceleration(r, v, m, &out, &detail)
    try checkStatus(status, detail)
    return Vector(c: out)
}

/// Calls `rm_orbit_jacobi_constant`; throws `OrbitError` when the call fails.
public func jacobiConstant(r: [Double], v: [Double], m: Double) throws -> Double {
    try requireCount(r, 3, "r")
    try requireCount(v, 3, "v")
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_jacobi_constant(r, v, m, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cr3bp_acceleration_f32`; throws `OrbitError` when the call fails.
public func cr3bpAcceleration(r: [Float], v: [Float], m: Float) throws -> VectorF32 {
    try requireCount(r, 3, "r")
    try requireCount(v, 3, "v")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_vector_f32()
    let status = rm_orbit_cr3bp_acceleration_f32(r, v, m, &out, &detail)
    try checkStatus(status, detail)
    return VectorF32(c: out)
}

/// Calls `rm_orbit_jacobi_constant_f32`; throws `OrbitError` when the call fails.
public func jacobiConstant(r: [Float], v: [Float], m: Float) throws -> Float {
    try requireCount(r, 3, "r")
    try requireCount(v, 3, "v")
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_jacobi_constant_f32(r, v, m, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_lambert`; throws `OrbitError` when the call fails.
public func lambert(r1: [Double], r2: [Double], tof: Double, mu: Double, direction: Direction) throws -> LambertResult {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lambert_result()
    let status = rm_orbit_lambert(r1, r2, tof, mu, direction.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return LambertResult(c: out)
}

/// Calls `rm_orbit_lambert_f32`; throws `OrbitError` when the call fails.
public func lambert(r1: [Float], r2: [Float], tof: Float, mu: Float, direction: Direction) throws -> LambertResultF32 {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lambert_result_f32()
    let status = rm_orbit_lambert_f32(r1, r2, tof, mu, direction.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return LambertResultF32(c: out)
}

/// Calls `rm_orbit_nodal_period`; throws `OrbitError` when the call fails.
public func nodalPeriod(a: Double, e: Double, i: Double, mu: Double, j2: Double, rEq: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_nodal_period(a, e, i, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_nodal_period_f32`; throws `OrbitError` when the call fails.
public func nodalPeriod(a: Float, e: Float, i: Float, mu: Float, j2: Float, rEq: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_nodal_period_f32(a, e, i, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_apsidal_period`; throws `OrbitError` when the call fails.
public func apsidalPeriod(a: Double, e: Double, i: Double, mu: Double, j2: Double, rEq: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_apsidal_period(a, e, i, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_apsidal_period_f32`; throws `OrbitError` when the call fails.
public func apsidalPeriod(a: Float, e: Float, i: Float, mu: Float, j2: Float, rEq: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_apsidal_period_f32(a, e, i, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_sun_synchronous_semi_major_axis`; throws `OrbitError` when the call fails.
public func sunSynchronousSemiMajorAxis(e: Double, i: Double, raanDot: Double, mu: Double, j2: Double, rEq: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_sun_synchronous_semi_major_axis(e, i, raanDot, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_sun_synchronous_semi_major_axis_f32`; throws `OrbitError` when the call fails.
public func sunSynchronousSemiMajorAxis(e: Float, i: Float, raanDot: Float, mu: Float, j2: Float, rEq: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_sun_synchronous_semi_major_axis_f32(e, i, raanDot, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_time_of_flight`; throws `OrbitError` when the call fails.
public func timeOfFlight(p: Double, e: Double, nu1: Double, nu2: Double, mu: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_time_of_flight(p, e, nu1, nu2, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_time_of_flight_f32`; throws `OrbitError` when the call fails.
public func timeOfFlight(p: Float, e: Float, nu1: Float, nu2: Float, mu: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_time_of_flight_f32(p, e, nu1, nu2, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_at_time`; throws `OrbitError` when the call fails.
public func trueAtTime(p: Double, e: Double, nu0: Double, dt: Double, mu: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_true_at_time(p, e, nu0, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_at_time_f32`; throws `OrbitError` when the call fails.
public func trueAtTime(p: Float, e: Float, nu0: Float, dt: Float, mu: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_true_at_time_f32(p, e, nu0, dt, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_departure_delta_v`; throws `OrbitError` when the call fails.
public func departureDeltaV(r: Double, vInf: Double, mu: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_departure_delta_v(r, vInf, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_departure_delta_v_f32`; throws `OrbitError` when the call fails.
public func departureDeltaV(r: Float, vInf: Float, mu: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_departure_delta_v_f32(r, vInf, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_rendezvous_phase_angle`; throws `OrbitError` when the call fails.
public func rendezvousPhaseAngle(r1: Double, r2: Double, mu: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_rendezvous_phase_angle(r1, r2, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_rendezvous_phase_angle_f32`; throws `OrbitError` when the call fails.
public func rendezvousPhaseAngle(r1: Float, r2: Float, mu: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_rendezvous_phase_angle_f32(r1, r2, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_phasing`; throws `OrbitError` when the call fails.
public func phasing(r: Double, phase: Double, revs: UInt32, mu: Double) throws -> HohmannResult {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_hohmann_result()
    let status = rm_orbit_phasing(r, phase, revs, mu, &out, &detail)
    try checkStatus(status, detail)
    return HohmannResult(c: out)
}

/// Calls `rm_orbit_phasing_f32`; throws `OrbitError` when the call fails.
public func phasing(r: Float, phase: Float, revs: UInt32, mu: Float) throws -> HohmannResultF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_hohmann_result_f32()
    let status = rm_orbit_phasing_f32(r, phase, revs, mu, &out, &detail)
    try checkStatus(status, detail)
    return HohmannResultF32(c: out)
}

/// Calls `rm_orbit_hill_drift_per_orbit`; throws `OrbitError` when the call fails.
public func hillDriftPerOrbit(da: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_hill_drift_per_orbit(da, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_hill_drift_per_orbit_f32`; throws `OrbitError` when the call fails.
public func hillDriftPerOrbit(da: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_hill_drift_per_orbit_f32(da, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_hill_drift_rate`; throws `OrbitError` when the call fails.
public func hillDriftRate(n: Double, da: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_hill_drift_rate(n, da, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_hill_drift_rate_f32`; throws `OrbitError` when the call fails.
public func hillDriftRate(n: Float, da: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_hill_drift_rate_f32(n, da, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_edelbaum_delta_v`; throws `OrbitError` when the call fails.
public func edelbaumDeltaV(v0: Double, vf: Double, di: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_edelbaum_delta_v(v0, vf, di, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_edelbaum_delta_v_f32`; throws `OrbitError` when the call fails.
public func edelbaumDeltaV(v0: Float, vf: Float, di: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_edelbaum_delta_v_f32(v0, vf, di, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_edelbaum_start_yaw`; throws `OrbitError` when the call fails.
public func edelbaumStartYaw(v0: Double, vf: Double, di: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_edelbaum_start_yaw(v0, vf, di, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_edelbaum_start_yaw_f32`; throws `OrbitError` when the call fails.
public func edelbaumStartYaw(v0: Float, vf: Float, di: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_edelbaum_start_yaw_f32(v0, vf, di, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_constant_acceleration_time`; throws `OrbitError` when the call fails.
public func constantAccelerationTime(dv: Double, a: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_constant_acceleration_time(dv, a, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_constant_acceleration_time_f32`; throws `OrbitError` when the call fails.
public func constantAccelerationTime(dv: Float, a: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_constant_acceleration_time_f32(dv, a, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_oberth_excess_speed`; throws `OrbitError` when the call fails.
public func oberthExcessSpeed(vInf: Double, dv: Double, rp: Double, mu: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_oberth_excess_speed(vInf, dv, rp, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_oberth_excess_speed_f32`; throws `OrbitError` when the call fails.
public func oberthExcessSpeed(vInf: Float, dv: Float, rp: Float, mu: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_oberth_excess_speed_f32(vInf, dv, rp, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_ground_track_shift`; throws `OrbitError` when the call fails.
public func groundTrackShift(period: Double, omega: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_ground_track_shift(period, omega, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_ground_track_shift_f32`; throws `OrbitError` when the call fails.
public func groundTrackShift(period: Float, omega: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_ground_track_shift_f32(period, omega, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cw_state_transition`; throws `OrbitError` when the call fails.
public func cwStateTransition(n: Double, t: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_cw_state_transition(n, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cw_propagate`; throws `OrbitError` when the call fails.
public func cwPropagate(state: State, n: Double, t: Double) throws -> State {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state()
    let status = rm_orbit_cw_propagate(&stateRaw, n, t, &out, &detail)
    try checkStatus(status, detail)
    return State(c: out)
}

/// Calls `rm_orbit_cw_two_impulse`; throws `OrbitError` when the call fails.
public func cwTwoImpulse(state: State, n: Double, tof: Double) throws -> LambertResult {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lambert_result()
    let status = rm_orbit_cw_two_impulse(&stateRaw, n, tof, &out, &detail)
    try checkStatus(status, detail)
    return LambertResult(c: out)
}

/// Calls `rm_orbit_repeat_ground_track_semi_major_axis`; throws `OrbitError` when the call fails.
public func repeatGroundTrackSemiMajorAxis(revs: UInt32, days: UInt32, omega: Double, mu: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_repeat_ground_track_semi_major_axis(revs, days, omega, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cw_state_transition_f32`; throws `OrbitError` when the call fails.
public func cwStateTransition(n: Float, t: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_cw_state_transition_f32(n, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cw_propagate_f32`; throws `OrbitError` when the call fails.
public func cwPropagate(state: StateF32, n: Float, t: Float) throws -> StateF32 {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state_f32()
    let status = rm_orbit_cw_propagate_f32(&stateRaw, n, t, &out, &detail)
    try checkStatus(status, detail)
    return StateF32(c: out)
}

/// Calls `rm_orbit_cw_two_impulse_f32`; throws `OrbitError` when the call fails.
public func cwTwoImpulse(state: StateF32, n: Float, tof: Float) throws -> LambertResultF32 {
    var stateRaw = try state.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lambert_result_f32()
    let status = rm_orbit_cw_two_impulse_f32(&stateRaw, n, tof, &out, &detail)
    try checkStatus(status, detail)
    return LambertResultF32(c: out)
}

/// Calls `rm_orbit_repeat_ground_track_semi_major_axis_f32`; throws `OrbitError` when the call fails.
public func repeatGroundTrackSemiMajorAxis(revs: UInt32, days: UInt32, omega: Float, mu: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_repeat_ground_track_semi_major_axis_f32(revs, days, omega, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_flight_path_angle`; throws `OrbitError` when the call fails.
public func flightPathAngle(e: Double, nu: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_flight_path_angle(e, nu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_flight_path_angle_f32`; throws `OrbitError` when the call fails.
public func flightPathAngle(e: Float, nu: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_flight_path_angle_f32(e, nu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_radius_at_true`; throws `OrbitError` when the call fails.
public func radiusAtTrue(p: Double, e: Double, nu: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_radius_at_true(p, e, nu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_radius_at_true_f32`; throws `OrbitError` when the call fails.
public func radiusAtTrue(p: Float, e: Float, nu: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_radius_at_true_f32(p, e, nu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_speed_at_true`; throws `OrbitError` when the call fails.
public func speedAtTrue(p: Double, e: Double, nu: Double, mu: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_speed_at_true(p, e, nu, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_speed_at_true_f32`; throws `OrbitError` when the call fails.
public func speedAtTrue(p: Float, e: Float, nu: Float, mu: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_speed_at_true_f32(p, e, nu, mu, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_at_radius`; throws `OrbitError` when the call fails.
public func trueAtRadius(p: Double, e: Double, r: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_true_at_radius(p, e, r, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_at_radius_f32`; throws `OrbitError` when the call fails.
public func trueAtRadius(p: Float, e: Float, r: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_true_at_radius_f32(p, e, r, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_mean_longitude_from_true`; throws `OrbitError` when the call fails.
public func meanLongitudeFromTrue(f: Double, g: Double, trueLongitude: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_mean_longitude_from_true(f, g, trueLongitude, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_mean_longitude_from_true_f32`; throws `OrbitError` when the call fails.
public func meanLongitudeFromTrue(f: Float, g: Float, trueLongitude: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_mean_longitude_from_true_f32(f, g, trueLongitude, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_eccentric_longitude_from_mean`; throws `OrbitError` when the call fails.
public func eccentricLongitudeFromMean(f: Double, g: Double, meanLongitude: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_eccentric_longitude_from_mean(f, g, meanLongitude, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_eccentric_longitude_from_mean_f32`; throws `OrbitError` when the call fails.
public func eccentricLongitudeFromMean(f: Float, g: Float, meanLongitude: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_eccentric_longitude_from_mean_f32(f, g, meanLongitude, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_longitude_from_mean`; throws `OrbitError` when the call fails.
public func trueLongitudeFromMean(f: Double, g: Double, meanLongitude: Double) throws -> Double {
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_true_longitude_from_mean(f, g, meanLongitude, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_true_longitude_from_mean_f32`; throws `OrbitError` when the call fails.
public func trueLongitudeFromMean(f: Float, g: Float, meanLongitude: Float) throws -> Float {
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_true_longitude_from_mean_f32(f, g, meanLongitude, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_propagate_j2_secular`; throws `OrbitError` when the call fails.
public func propagateJ2Secular(elements: Classical, dt: Double, mu: Double, j2: Double, rEq: Double) throws -> Classical {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical()
    let status = rm_orbit_propagate_j2_secular(&elementsRaw, dt, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return Classical(c: out)
}

/// Calls `rm_orbit_propagate_j2_secular_f32`; throws `OrbitError` when the call fails.
public func propagateJ2Secular(elements: ClassicalF32, dt: Float, mu: Float, j2: Float, rEq: Float) throws -> ClassicalF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical_f32()
    let status = rm_orbit_propagate_j2_secular_f32(&elementsRaw, dt, mu, j2, rEq, &out, &detail)
    try checkStatus(status, detail)
    return ClassicalF32(c: out)
}

/// Calls `rm_orbit_add`; throws `OrbitError` when the call fails.
public func add(a: [Double], b: [Double]) throws -> Vector {
    try requireCount(a, 3, "a")
    try requireCount(b, 3, "b")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_vector()
    let status = rm_orbit_add(a, b, &out, &detail)
    try checkStatus(status, detail)
    return Vector(c: out)
}

/// Calls `rm_orbit_add_f32`; throws `OrbitError` when the call fails.
public func add(a: [Float], b: [Float]) throws -> VectorF32 {
    try requireCount(a, 3, "a")
    try requireCount(b, 3, "b")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_vector_f32()
    let status = rm_orbit_add_f32(a, b, &out, &detail)
    try checkStatus(status, detail)
    return VectorF32(c: out)
}

/// Calls `rm_orbit_sub`; throws `OrbitError` when the call fails.
public func sub(a: [Double], b: [Double]) throws -> Vector {
    try requireCount(a, 3, "a")
    try requireCount(b, 3, "b")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_vector()
    let status = rm_orbit_sub(a, b, &out, &detail)
    try checkStatus(status, detail)
    return Vector(c: out)
}

/// Calls `rm_orbit_sub_f32`; throws `OrbitError` when the call fails.
public func sub(a: [Float], b: [Float]) throws -> VectorF32 {
    try requireCount(a, 3, "a")
    try requireCount(b, 3, "b")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_vector_f32()
    let status = rm_orbit_sub_f32(a, b, &out, &detail)
    try checkStatus(status, detail)
    return VectorF32(c: out)
}

/// Calls `rm_orbit_scale`; throws `OrbitError` when the call fails.
public func scale(s: Double, a: [Double]) throws -> Vector {
    try requireCount(a, 3, "a")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_vector()
    let status = rm_orbit_scale(s, a, &out, &detail)
    try checkStatus(status, detail)
    return Vector(c: out)
}

/// Calls `rm_orbit_scale_f32`; throws `OrbitError` when the call fails.
public func scale(s: Float, a: [Float]) throws -> VectorF32 {
    try requireCount(a, 3, "a")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_vector_f32()
    let status = rm_orbit_scale_f32(s, a, &out, &detail)
    try checkStatus(status, detail)
    return VectorF32(c: out)
}

/// Calls `rm_orbit_dot`; throws `OrbitError` when the call fails.
public func dot(a: [Double], b: [Double]) throws -> Double {
    try requireCount(a, 3, "a")
    try requireCount(b, 3, "b")
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_dot(a, b, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_dot_f32`; throws `OrbitError` when the call fails.
public func dot(a: [Float], b: [Float]) throws -> Float {
    try requireCount(a, 3, "a")
    try requireCount(b, 3, "b")
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_dot_f32(a, b, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_cross`; throws `OrbitError` when the call fails.
public func cross(a: [Double], b: [Double]) throws -> Vector {
    try requireCount(a, 3, "a")
    try requireCount(b, 3, "b")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_vector()
    let status = rm_orbit_cross(a, b, &out, &detail)
    try checkStatus(status, detail)
    return Vector(c: out)
}

/// Calls `rm_orbit_cross_f32`; throws `OrbitError` when the call fails.
public func cross(a: [Float], b: [Float]) throws -> VectorF32 {
    try requireCount(a, 3, "a")
    try requireCount(b, 3, "b")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_vector_f32()
    let status = rm_orbit_cross_f32(a, b, &out, &detail)
    try checkStatus(status, detail)
    return VectorF32(c: out)
}

/// Calls `rm_orbit_norm`; throws `OrbitError` when the call fails.
public func norm(a: [Double]) throws -> Double {
    try requireCount(a, 3, "a")
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_norm(a, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_norm_f32`; throws `OrbitError` when the call fails.
public func norm(a: [Float]) throws -> Float {
    try requireCount(a, 3, "a")
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_norm_f32(a, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_classical_to_delaunay`; throws `OrbitError` when the call fails.
public func classicalToDelaunay(elements: Classical, mu: Double) throws -> Delaunay {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_delaunay()
    let status = rm_orbit_classical_to_delaunay(&elementsRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return Delaunay(c: out)
}

/// Calls `rm_orbit_classical_to_delaunay_f32`; throws `OrbitError` when the call fails.
public func classicalToDelaunay(elements: ClassicalF32, mu: Float) throws -> DelaunayF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_delaunay_f32()
    let status = rm_orbit_classical_to_delaunay_f32(&elementsRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return DelaunayF32(c: out)
}

/// Calls `rm_orbit_delaunay_to_classical`; throws `OrbitError` when the call fails.
public func delaunayToClassical(d: Delaunay, mu: Double) throws -> Classical {
    var dRaw = try d.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical()
    let status = rm_orbit_delaunay_to_classical(&dRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return Classical(c: out)
}

/// Calls `rm_orbit_delaunay_to_classical_f32`; throws `OrbitError` when the call fails.
public func delaunayToClassical(d: DelaunayF32, mu: Float) throws -> ClassicalF32 {
    var dRaw = try d.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical_f32()
    let status = rm_orbit_delaunay_to_classical_f32(&dRaw, mu, &out, &detail)
    try checkStatus(status, detail)
    return ClassicalF32(c: out)
}

/// Calls `rm_orbit_lambert_multi`; throws `OrbitError` when the call fails.
public func lambertMulti(r1: [Double], r2: [Double], tof: Double, mu: Double, direction: Direction, revs: UInt32, rightBranch: Bool) throws -> LambertResult {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lambert_result()
    let status = rm_orbit_lambert_multi(r1, r2, tof, mu, direction.rawValue, revs, (rightBranch ? 1 : 0), &out, &detail)
    try checkStatus(status, detail)
    return LambertResult(c: out)
}

/// Calls `rm_orbit_lambert_multi_f32`; throws `OrbitError` when the call fails.
public func lambertMulti(r1: [Float], r2: [Float], tof: Float, mu: Float, direction: Direction, revs: UInt32, rightBranch: Bool) throws -> LambertResultF32 {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lambert_result_f32()
    let status = rm_orbit_lambert_multi_f32(r1, r2, tof, mu, direction.rawValue, revs, (rightBranch ? 1 : 0), &out, &detail)
    try checkStatus(status, detail)
    return LambertResultF32(c: out)
}

/// Calls `rm_orbit_lambert_izzo`; throws `OrbitError` when the call fails.
public func lambertIzzo(r1: [Double], r2: [Double], tof: Double, mu: Double, direction: Direction) throws -> LambertResult {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lambert_result()
    let status = rm_orbit_lambert_izzo(r1, r2, tof, mu, direction.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return LambertResult(c: out)
}

/// Calls `rm_orbit_lambert_izzo_f32`; throws `OrbitError` when the call fails.
public func lambertIzzo(r1: [Float], r2: [Float], tof: Float, mu: Float, direction: Direction) throws -> LambertResultF32 {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lambert_result_f32()
    let status = rm_orbit_lambert_izzo_f32(r1, r2, tof, mu, direction.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return LambertResultF32(c: out)
}

/// Calls `rm_orbit_lambert_izzo_multi`; throws `OrbitError` when the call fails.
public func lambertIzzoMulti(r1: [Double], r2: [Double], tof: Double, mu: Double, direction: Direction, revs: UInt32, rightBranch: Bool) throws -> LambertResult {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lambert_result()
    let status = rm_orbit_lambert_izzo_multi(r1, r2, tof, mu, direction.rawValue, revs, (rightBranch ? 1 : 0), &out, &detail)
    try checkStatus(status, detail)
    return LambertResult(c: out)
}

/// Calls `rm_orbit_lambert_izzo_multi_f32`; throws `OrbitError` when the call fails.
public func lambertIzzoMulti(r1: [Float], r2: [Float], tof: Float, mu: Float, direction: Direction, revs: UInt32, rightBranch: Bool) throws -> LambertResultF32 {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_lambert_result_f32()
    let status = rm_orbit_lambert_izzo_multi_f32(r1, r2, tof, mu, direction.rawValue, revs, (rightBranch ? 1 : 0), &out, &detail)
    try checkStatus(status, detail)
    return LambertResultF32(c: out)
}

/// Calls `rm_orbit_lambert_min_energy`; throws `OrbitError` when the call fails.
public func lambertMinEnergy(r1: [Double], r2: [Double], mu: Double, direction: Direction) throws -> Pair {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_pair()
    let status = rm_orbit_lambert_min_energy(r1, r2, mu, direction.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return Pair(c: out)
}

/// Calls `rm_orbit_lambert_min_energy_f32`; throws `OrbitError` when the call fails.
public func lambertMinEnergy(r1: [Float], r2: [Float], mu: Float, direction: Direction) throws -> PairF32 {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_pair_f32()
    let status = rm_orbit_lambert_min_energy_f32(r1, r2, mu, direction.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return PairF32(c: out)
}

/// Calls `rm_orbit_lambert_parabolic_time`; throws `OrbitError` when the call fails.
public func lambertParabolicTime(r1: [Double], r2: [Double], mu: Double, direction: Direction) throws -> Double {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out: Double = 0
    let status = rm_orbit_lambert_parabolic_time(r1, r2, mu, direction.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_orbit_lambert_parabolic_time_f32`; throws `OrbitError` when the call fails.
public func lambertParabolicTime(r1: [Float], r2: [Float], mu: Float, direction: Direction) throws -> Float {
    try requireCount(r1, 3, "r1")
    try requireCount(r2, 3, "r2")
    var detail = rm_orbit_error_detail()
    var out: Float = 0
    let status = rm_orbit_lambert_parabolic_time_f32(r1, r2, mu, direction.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}
