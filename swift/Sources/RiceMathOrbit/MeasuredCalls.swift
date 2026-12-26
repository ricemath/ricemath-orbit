// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathOrbit

/// Calls `rm_orbit_true_from_eccentric_u`; throws `OrbitError` when the call fails.
public func trueFromEccentricMeasured(eccentricAnomaly: Measured, e: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_true_from_eccentric_u(eccentricAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_true_from_eccentric_f32_u`; throws `OrbitError` when the call fails.
public func trueFromEccentricMeasured(eccentricAnomaly: MeasuredF32, e: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_true_from_eccentric_f32_u(eccentricAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_eccentric_from_true_u`; throws `OrbitError` when the call fails.
public func eccentricFromTrueMeasured(trueAnomaly: Measured, e: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_eccentric_from_true_u(trueAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_eccentric_from_true_f32_u`; throws `OrbitError` when the call fails.
public func eccentricFromTrueMeasured(trueAnomaly: MeasuredF32, e: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_eccentric_from_true_f32_u(trueAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_mean_from_eccentric_u`; throws `OrbitError` when the call fails.
public func meanFromEccentricMeasured(eccentricAnomaly: Measured, e: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_mean_from_eccentric_u(eccentricAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_mean_from_eccentric_f32_u`; throws `OrbitError` when the call fails.
public func meanFromEccentricMeasured(eccentricAnomaly: MeasuredF32, e: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_mean_from_eccentric_f32_u(eccentricAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_true_from_hyperbolic_u`; throws `OrbitError` when the call fails.
public func trueFromHyperbolicMeasured(hyperbolicAnomaly: Measured, e: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_true_from_hyperbolic_u(hyperbolicAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_true_from_hyperbolic_f32_u`; throws `OrbitError` when the call fails.
public func trueFromHyperbolicMeasured(hyperbolicAnomaly: MeasuredF32, e: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_true_from_hyperbolic_f32_u(hyperbolicAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_hyperbolic_from_true_u`; throws `OrbitError` when the call fails.
public func hyperbolicFromTrueMeasured(trueAnomaly: Measured, e: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_hyperbolic_from_true_u(trueAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_hyperbolic_from_true_f32_u`; throws `OrbitError` when the call fails.
public func hyperbolicFromTrueMeasured(trueAnomaly: MeasuredF32, e: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_hyperbolic_from_true_f32_u(trueAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_mean_from_hyperbolic_u`; throws `OrbitError` when the call fails.
public func meanFromHyperbolicMeasured(hyperbolicAnomaly: Measured, e: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_mean_from_hyperbolic_u(hyperbolicAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_mean_from_hyperbolic_f32_u`; throws `OrbitError` when the call fails.
public func meanFromHyperbolicMeasured(hyperbolicAnomaly: MeasuredF32, e: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_mean_from_hyperbolic_f32_u(hyperbolicAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_eccentric_from_mean_u`; throws `OrbitError` when the call fails.
public func eccentricFromMeanMeasured(meanAnomaly: Measured, e: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_eccentric_from_mean_u(meanAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_eccentric_from_mean_f32_u`; throws `OrbitError` when the call fails.
public func eccentricFromMeanMeasured(meanAnomaly: MeasuredF32, e: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_eccentric_from_mean_f32_u(meanAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_hyperbolic_from_mean_u`; throws `OrbitError` when the call fails.
public func hyperbolicFromMeanMeasured(meanAnomaly: Measured, e: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_hyperbolic_from_mean_u(meanAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_hyperbolic_from_mean_f32_u`; throws `OrbitError` when the call fails.
public func hyperbolicFromMeanMeasured(meanAnomaly: MeasuredF32, e: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_hyperbolic_from_mean_f32_u(meanAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_true_from_parabolic_mean_u`; throws `OrbitError` when the call fails.
public func trueFromParabolicMeanMeasured(meanAnomaly: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_true_from_parabolic_mean_u(meanAnomaly.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_true_from_parabolic_mean_f32_u`; throws `OrbitError` when the call fails.
public func trueFromParabolicMeanMeasured(meanAnomaly: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_true_from_parabolic_mean_f32_u(meanAnomaly.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_parabolic_mean_from_true_u`; throws `OrbitError` when the call fails.
public func parabolicMeanFromTrueMeasured(trueAnomaly: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_parabolic_mean_from_true_u(trueAnomaly.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_parabolic_mean_from_true_f32_u`; throws `OrbitError` when the call fails.
public func parabolicMeanFromTrueMeasured(trueAnomaly: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_parabolic_mean_from_true_f32_u(trueAnomaly.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_true_from_mean_u`; throws `OrbitError` when the call fails.
public func trueFromMeanMeasured(meanAnomaly: Measured, e: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_true_from_mean_u(meanAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_true_from_mean_f32_u`; throws `OrbitError` when the call fails.
public func trueFromMeanMeasured(meanAnomaly: MeasuredF32, e: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_true_from_mean_f32_u(meanAnomaly.c, e.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_time_of_flight_u`; throws `OrbitError` when the call fails.
public func timeOfFlightMeasured(p: Measured, e: Measured, nu1: Measured, nu2: Measured, mu: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_time_of_flight_u(p.c, e.c, nu1.c, nu2.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_time_of_flight_f32_u`; throws `OrbitError` when the call fails.
public func timeOfFlightMeasured(p: MeasuredF32, e: MeasuredF32, nu1: MeasuredF32, nu2: MeasuredF32, mu: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_time_of_flight_f32_u(p.c, e.c, nu1.c, nu2.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_true_at_time_u`; throws `OrbitError` when the call fails.
public func trueAtTimeMeasured(p: Measured, e: Measured, nu0: Measured, dt: Measured, mu: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_true_at_time_u(p.c, e.c, nu0.c, dt.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_true_at_time_f32_u`; throws `OrbitError` when the call fails.
public func trueAtTimeMeasured(p: MeasuredF32, e: MeasuredF32, nu0: MeasuredF32, dt: MeasuredF32, mu: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_true_at_time_f32_u(p.c, e.c, nu0.c, dt.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_stumpff_c2_u`; throws `OrbitError` when the call fails.
public func stumpffC2Measured(psi: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_stumpff_c2_u(psi.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_stumpff_c2_f32_u`; throws `OrbitError` when the call fails.
public func stumpffC2Measured(psi: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_stumpff_c2_f32_u(psi.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_stumpff_c3_u`; throws `OrbitError` when the call fails.
public func stumpffC3Measured(psi: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_stumpff_c3_u(psi.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_stumpff_c3_f32_u`; throws `OrbitError` when the call fails.
public func stumpffC3Measured(psi: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_stumpff_c3_f32_u(psi.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_flight_path_angle_u`; throws `OrbitError` when the call fails.
public func flightPathAngleMeasured(e: Measured, nu: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_flight_path_angle_u(e.c, nu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_flight_path_angle_f32_u`; throws `OrbitError` when the call fails.
public func flightPathAngleMeasured(e: MeasuredF32, nu: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_flight_path_angle_f32_u(e.c, nu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_radius_at_true_u`; throws `OrbitError` when the call fails.
public func radiusAtTrueMeasured(p: Measured, e: Measured, nu: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_radius_at_true_u(p.c, e.c, nu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_radius_at_true_f32_u`; throws `OrbitError` when the call fails.
public func radiusAtTrueMeasured(p: MeasuredF32, e: MeasuredF32, nu: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_radius_at_true_f32_u(p.c, e.c, nu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_speed_at_true_u`; throws `OrbitError` when the call fails.
public func speedAtTrueMeasured(p: Measured, e: Measured, nu: Measured, mu: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_speed_at_true_u(p.c, e.c, nu.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_speed_at_true_f32_u`; throws `OrbitError` when the call fails.
public func speedAtTrueMeasured(p: MeasuredF32, e: MeasuredF32, nu: MeasuredF32, mu: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_speed_at_true_f32_u(p.c, e.c, nu.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_true_at_radius_u`; throws `OrbitError` when the call fails.
public func trueAtRadiusMeasured(p: Measured, e: Measured, r: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_true_at_radius_u(p.c, e.c, r.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_true_at_radius_f32_u`; throws `OrbitError` when the call fails.
public func trueAtRadiusMeasured(p: MeasuredF32, e: MeasuredF32, r: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_true_at_radius_f32_u(p.c, e.c, r.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_classical_to_state_u`; throws `OrbitError` when the call fails.
public func classicalToStateMeasured(elements: ClassicalU, mu: Measured) throws -> StateOutU {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state_out_u()
    let status = rm_orbit_classical_to_state_u(&elementsRaw, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return StateOutU(c: out)
}

/// Calls `rm_orbit_classical_to_state_f32_u`; throws `OrbitError` when the call fails.
public func classicalToStateMeasured(elements: ClassicalUF32, mu: MeasuredF32) throws -> StateOutUF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state_out_u_f32()
    let status = rm_orbit_classical_to_state_f32_u(&elementsRaw, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return StateOutUF32(c: out)
}

/// Calls `rm_orbit_equinoctial_to_state_u`; throws `OrbitError` when the call fails.
public func equinoctialToStateMeasured(elements: EquinoctialU, mu: Measured) throws -> StateOutU {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state_out_u()
    let status = rm_orbit_equinoctial_to_state_u(&elementsRaw, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return StateOutU(c: out)
}

/// Calls `rm_orbit_equinoctial_to_state_f32_u`; throws `OrbitError` when the call fails.
public func equinoctialToStateMeasured(elements: EquinoctialUF32, mu: MeasuredF32) throws -> StateOutUF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state_out_u_f32()
    let status = rm_orbit_equinoctial_to_state_f32_u(&elementsRaw, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return StateOutUF32(c: out)
}

/// Calls `rm_orbit_classical_to_delaunay_u`; throws `OrbitError` when the call fails.
public func classicalToDelaunayMeasured(elements: ClassicalU, mu: Measured) throws -> DelaunayOutU {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_delaunay_out_u()
    let status = rm_orbit_classical_to_delaunay_u(&elementsRaw, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return DelaunayOutU(c: out)
}

/// Calls `rm_orbit_classical_to_delaunay_f32_u`; throws `OrbitError` when the call fails.
public func classicalToDelaunayMeasured(elements: ClassicalUF32, mu: MeasuredF32) throws -> DelaunayOutUF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_delaunay_out_u_f32()
    let status = rm_orbit_classical_to_delaunay_f32_u(&elementsRaw, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return DelaunayOutUF32(c: out)
}

/// Calls `rm_orbit_delaunay_to_classical_u`; throws `OrbitError` when the call fails.
public func delaunayToClassicalMeasured(d: DelaunayU, mu: Measured) throws -> ClassicalOutU {
    var dRaw = try d.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical_out_u()
    let status = rm_orbit_delaunay_to_classical_u(&dRaw, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return ClassicalOutU(c: out)
}

/// Calls `rm_orbit_delaunay_to_classical_f32_u`; throws `OrbitError` when the call fails.
public func delaunayToClassicalMeasured(d: DelaunayUF32, mu: MeasuredF32) throws -> ClassicalOutUF32 {
    var dRaw = try d.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical_out_u_f32()
    let status = rm_orbit_delaunay_to_classical_f32_u(&dRaw, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return ClassicalOutUF32(c: out)
}

/// Calls `rm_orbit_classical_to_equinoctial_u`; throws `OrbitError` when the call fails.
public func classicalToEquinoctialMeasured(elements: ClassicalU) throws -> EquinoctialOutU {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_equinoctial_out_u()
    let status = rm_orbit_classical_to_equinoctial_u(&elementsRaw, &out, &detail)
    try checkStatus(status, detail)
    return EquinoctialOutU(c: out)
}

/// Calls `rm_orbit_classical_to_equinoctial_f32_u`; throws `OrbitError` when the call fails.
public func classicalToEquinoctialMeasured(elements: ClassicalUF32) throws -> EquinoctialOutUF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_equinoctial_out_u_f32()
    let status = rm_orbit_classical_to_equinoctial_f32_u(&elementsRaw, &out, &detail)
    try checkStatus(status, detail)
    return EquinoctialOutUF32(c: out)
}

/// Calls `rm_orbit_equinoctial_to_classical_u`; throws `OrbitError` when the call fails.
public func equinoctialToClassicalMeasured(elements: EquinoctialU) throws -> ClassicalOutU {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical_out_u()
    let status = rm_orbit_equinoctial_to_classical_u(&elementsRaw, &out, &detail)
    try checkStatus(status, detail)
    return ClassicalOutU(c: out)
}

/// Calls `rm_orbit_equinoctial_to_classical_f32_u`; throws `OrbitError` when the call fails.
public func equinoctialToClassicalMeasured(elements: EquinoctialUF32) throws -> ClassicalOutUF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical_out_u_f32()
    let status = rm_orbit_equinoctial_to_classical_f32_u(&elementsRaw, &out, &detail)
    try checkStatus(status, detail)
    return ClassicalOutUF32(c: out)
}

/// Calls `rm_orbit_mean_longitude_from_true_u`; throws `OrbitError` when the call fails.
public func meanLongitudeFromTrueMeasured(f: Measured, g: Measured, trueLongitude: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_mean_longitude_from_true_u(f.c, g.c, trueLongitude.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_mean_longitude_from_true_f32_u`; throws `OrbitError` when the call fails.
public func meanLongitudeFromTrueMeasured(f: MeasuredF32, g: MeasuredF32, trueLongitude: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_mean_longitude_from_true_f32_u(f.c, g.c, trueLongitude.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_eccentric_longitude_from_mean_u`; throws `OrbitError` when the call fails.
public func eccentricLongitudeFromMeanMeasured(f: Measured, g: Measured, meanLongitude: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_eccentric_longitude_from_mean_u(f.c, g.c, meanLongitude.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_eccentric_longitude_from_mean_f32_u`; throws `OrbitError` when the call fails.
public func eccentricLongitudeFromMeanMeasured(f: MeasuredF32, g: MeasuredF32, meanLongitude: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_eccentric_longitude_from_mean_f32_u(f.c, g.c, meanLongitude.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_true_longitude_from_mean_u`; throws `OrbitError` when the call fails.
public func trueLongitudeFromMeanMeasured(f: Measured, g: Measured, meanLongitude: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_true_longitude_from_mean_u(f.c, g.c, meanLongitude.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_true_longitude_from_mean_f32_u`; throws `OrbitError` when the call fails.
public func trueLongitudeFromMeanMeasured(f: MeasuredF32, g: MeasuredF32, meanLongitude: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_true_longitude_from_mean_f32_u(f.c, g.c, meanLongitude.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_j2_rates_u`; throws `OrbitError` when the call fails.
public func j2RatesMeasured(a: Measured, e: Measured, i: Measured, mu: Measured, j2: Measured, rEq: Measured) throws -> J2RatesResultU {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_j2_rates_result_u()
    let status = rm_orbit_j2_rates_u(a.c, e.c, i.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return J2RatesResultU(c: out)
}

/// Calls `rm_orbit_j2_rates_f32_u`; throws `OrbitError` when the call fails.
public func j2RatesMeasured(a: MeasuredF32, e: MeasuredF32, i: MeasuredF32, mu: MeasuredF32, j2: MeasuredF32, rEq: MeasuredF32) throws -> J2RatesResultUF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_j2_rates_result_u_f32()
    let status = rm_orbit_j2_rates_f32_u(a.c, e.c, i.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return J2RatesResultUF32(c: out)
}

/// Calls `rm_orbit_nodal_period_u`; throws `OrbitError` when the call fails.
public func nodalPeriodMeasured(a: Measured, e: Measured, i: Measured, mu: Measured, j2: Measured, rEq: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_nodal_period_u(a.c, e.c, i.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_nodal_period_f32_u`; throws `OrbitError` when the call fails.
public func nodalPeriodMeasured(a: MeasuredF32, e: MeasuredF32, i: MeasuredF32, mu: MeasuredF32, j2: MeasuredF32, rEq: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_nodal_period_f32_u(a.c, e.c, i.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_apsidal_period_u`; throws `OrbitError` when the call fails.
public func apsidalPeriodMeasured(a: Measured, e: Measured, i: Measured, mu: Measured, j2: Measured, rEq: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_apsidal_period_u(a.c, e.c, i.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_apsidal_period_f32_u`; throws `OrbitError` when the call fails.
public func apsidalPeriodMeasured(a: MeasuredF32, e: MeasuredF32, i: MeasuredF32, mu: MeasuredF32, j2: MeasuredF32, rEq: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_apsidal_period_f32_u(a.c, e.c, i.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_sun_synchronous_inclination_u`; throws `OrbitError` when the call fails.
public func sunSynchronousInclinationMeasured(a: Measured, e: Measured, raanDot: Measured, mu: Measured, j2: Measured, rEq: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_sun_synchronous_inclination_u(a.c, e.c, raanDot.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_sun_synchronous_inclination_f32_u`; throws `OrbitError` when the call fails.
public func sunSynchronousInclinationMeasured(a: MeasuredF32, e: MeasuredF32, raanDot: MeasuredF32, mu: MeasuredF32, j2: MeasuredF32, rEq: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_sun_synchronous_inclination_f32_u(a.c, e.c, raanDot.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_sun_synchronous_semi_major_axis_u`; throws `OrbitError` when the call fails.
public func sunSynchronousSemiMajorAxisMeasured(e: Measured, i: Measured, raanDot: Measured, mu: Measured, j2: Measured, rEq: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_sun_synchronous_semi_major_axis_u(e.c, i.c, raanDot.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_sun_synchronous_semi_major_axis_f32_u`; throws `OrbitError` when the call fails.
public func sunSynchronousSemiMajorAxisMeasured(e: MeasuredF32, i: MeasuredF32, raanDot: MeasuredF32, mu: MeasuredF32, j2: MeasuredF32, rEq: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_sun_synchronous_semi_major_axis_f32_u(e.c, i.c, raanDot.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_hohmann_u`; throws `OrbitError` when the call fails.
public func hohmannMeasured(r1: Measured, r2: Measured, mu: Measured) throws -> HohmannResultU {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_hohmann_result_u()
    let status = rm_orbit_hohmann_u(r1.c, r2.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return HohmannResultU(c: out)
}

/// Calls `rm_orbit_hohmann_f32_u`; throws `OrbitError` when the call fails.
public func hohmannMeasured(r1: MeasuredF32, r2: MeasuredF32, mu: MeasuredF32) throws -> HohmannResultUF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_hohmann_result_u_f32()
    let status = rm_orbit_hohmann_f32_u(r1.c, r2.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return HohmannResultUF32(c: out)
}

/// Calls `rm_orbit_bielliptic_u`; throws `OrbitError` when the call fails.
public func biellipticMeasured(r1: Measured, rb: Measured, r2: Measured, mu: Measured) throws -> BiellipticResultU {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_bielliptic_result_u()
    let status = rm_orbit_bielliptic_u(r1.c, rb.c, r2.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return BiellipticResultU(c: out)
}

/// Calls `rm_orbit_bielliptic_f32_u`; throws `OrbitError` when the call fails.
public func biellipticMeasured(r1: MeasuredF32, rb: MeasuredF32, r2: MeasuredF32, mu: MeasuredF32) throws -> BiellipticResultUF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_bielliptic_result_u_f32()
    let status = rm_orbit_bielliptic_f32_u(r1.c, rb.c, r2.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return BiellipticResultUF32(c: out)
}

/// Calls `rm_orbit_plane_change_u`; throws `OrbitError` when the call fails.
public func planeChangeMeasured(v: Measured, angle: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_plane_change_u(v.c, angle.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_plane_change_f32_u`; throws `OrbitError` when the call fails.
public func planeChangeMeasured(v: MeasuredF32, angle: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_plane_change_f32_u(v.c, angle.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_combined_plane_change_u`; throws `OrbitError` when the call fails.
public func combinedPlaneChangeMeasured(v1: Measured, v2: Measured, angle: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_combined_plane_change_u(v1.c, v2.c, angle.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_combined_plane_change_f32_u`; throws `OrbitError` when the call fails.
public func combinedPlaneChangeMeasured(v1: MeasuredF32, v2: MeasuredF32, angle: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_combined_plane_change_f32_u(v1.c, v2.c, angle.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_departure_delta_v_u`; throws `OrbitError` when the call fails.
public func departureDeltaVMeasured(r: Measured, vInf: Measured, mu: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_departure_delta_v_u(r.c, vInf.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_departure_delta_v_f32_u`; throws `OrbitError` when the call fails.
public func departureDeltaVMeasured(r: MeasuredF32, vInf: MeasuredF32, mu: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_departure_delta_v_f32_u(r.c, vInf.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_rendezvous_phase_angle_u`; throws `OrbitError` when the call fails.
public func rendezvousPhaseAngleMeasured(r1: Measured, r2: Measured, mu: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_rendezvous_phase_angle_u(r1.c, r2.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_rendezvous_phase_angle_f32_u`; throws `OrbitError` when the call fails.
public func rendezvousPhaseAngleMeasured(r1: MeasuredF32, r2: MeasuredF32, mu: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_rendezvous_phase_angle_f32_u(r1.c, r2.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_universal_anomaly_u`; throws `OrbitError` when the call fails.
public func universalAnomalyMeasured(r0: Measured, rv0: Measured, alpha: Measured, dt: Measured, mu: Measured) throws -> MeasuredOut {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out()
    let status = rm_orbit_universal_anomaly_u(r0.c, rv0.c, alpha.c, dt.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(c: out)
}

/// Calls `rm_orbit_universal_anomaly_f32_u`; throws `OrbitError` when the call fails.
public func universalAnomalyMeasured(r0: MeasuredF32, rv0: MeasuredF32, alpha: MeasuredF32, dt: MeasuredF32, mu: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_orbit_universal_anomaly_f32_u(r0.c, rv0.c, alpha.c, dt.c, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(c: out)
}

/// Calls `rm_orbit_propagate_j2_secular_u`; throws `OrbitError` when the call fails.
public func propagateJ2SecularMeasured(elements: ClassicalU, dt: Measured, mu: Measured, j2: Measured, rEq: Measured) throws -> ClassicalOutU {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical_out_u()
    let status = rm_orbit_propagate_j2_secular_u(&elementsRaw, dt.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return ClassicalOutU(c: out)
}

/// Calls `rm_orbit_propagate_j2_secular_f32_u`; throws `OrbitError` when the call fails.
public func propagateJ2SecularMeasured(elements: ClassicalUF32, dt: MeasuredF32, mu: MeasuredF32, j2: MeasuredF32, rEq: MeasuredF32) throws -> ClassicalOutUF32 {
    var elementsRaw = try elements.toC()
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_classical_out_u_f32()
    let status = rm_orbit_propagate_j2_secular_f32_u(&elementsRaw, dt.c, mu.c, j2.c, rEq.c, &out, &detail)
    try checkStatus(status, detail)
    return ClassicalOutUF32(c: out)
}

/// Calls `rm_orbit_phasing_u`; throws `OrbitError` when the call fails.
public func phasingMeasured(r: Measured, phase: Measured, revs: UInt32, mu: Measured) throws -> HohmannResultU {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_hohmann_result_u()
    let status = rm_orbit_phasing_u(r.c, phase.c, revs, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return HohmannResultU(c: out)
}

/// Calls `rm_orbit_phasing_f32_u`; throws `OrbitError` when the call fails.
public func phasingMeasured(r: MeasuredF32, phase: MeasuredF32, revs: UInt32, mu: MeasuredF32) throws -> HohmannResultUF32 {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_hohmann_result_u_f32()
    let status = rm_orbit_phasing_f32_u(r.c, phase.c, revs, mu.c, &out, &detail)
    try checkStatus(status, detail)
    return HohmannResultUF32(c: out)
}
