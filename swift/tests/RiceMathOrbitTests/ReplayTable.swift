// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

@testable import RiceMathOrbit

func replayCall64(_ function: String, _ variant: String, _ a: [Double]) throws
    -> [String: [Double]]? {
    switch function {
    case "true_from_eccentric":
        return ["": [Double(try trueFromEccentric(eccentricAnomaly: a[0], e: a[1]))]]
    case "eccentric_from_true":
        return ["": [Double(try eccentricFromTrue(trueAnomaly: a[0], e: a[1]))]]
    case "mean_from_eccentric":
        return ["": [Double(try meanFromEccentric(eccentricAnomaly: a[0], e: a[1]))]]
    case "true_from_hyperbolic":
        return ["": [Double(try trueFromHyperbolic(hyperbolicAnomaly: a[0], e: a[1]))]]
    case "hyperbolic_from_true":
        return ["": [Double(try hyperbolicFromTrue(trueAnomaly: a[0], e: a[1]))]]
    case "mean_from_hyperbolic":
        return ["": [Double(try meanFromHyperbolic(hyperbolicAnomaly: a[0], e: a[1]))]]
    case "eccentric_from_mean":
        return ["": [Double(try eccentricFromMean(meanAnomaly: a[0], e: a[1]))]]
    case "hyperbolic_from_mean":
        return ["": [Double(try hyperbolicFromMean(meanAnomaly: a[0], e: a[1]))]]
    case "true_from_parabolic_mean":
        return ["": [Double(try trueFromParabolicMean(meanAnomaly: a[0]))]]
    case "parabolic_mean_from_true":
        return ["": [Double(try parabolicMeanFromTrue(trueAnomaly: a[0]))]]
    case "true_from_mean":
        return ["": [Double(try trueFromMean(meanAnomaly: a[0], e: a[1]))]]
    case "stumpff_c2":
        return ["": [Double(try stumpffC2(psi: a[0]))]]
    case "stumpff_c3":
        return ["": [Double(try stumpffC3(psi: a[0]))]]
    case "classical_to_state":
        return try classicalToState(elements: Classical(flat: Array(a[0..<6])), mu: a[6]).fieldValues
    case "state_to_classical":
        return try stateToClassical(state: State(flat: Array(a[0..<6])), mu: a[6]).fieldValues
    case "equinoctial_to_state":
        return try equinoctialToState(elements: Equinoctial(flat: Array(a[0..<6])), mu: a[6]).fieldValues
    case "state_to_equinoctial":
        return try stateToEquinoctial(state: State(flat: Array(a[0..<6])), mu: a[6]).fieldValues
    case "classical_to_equinoctial":
        return try classicalToEquinoctial(elements: Classical(flat: Array(a[0..<6]))).fieldValues
    case "equinoctial_to_classical":
        return try equinoctialToClassical(elements: Equinoctial(flat: Array(a[0..<6]))).fieldValues
    case "propagate":
        return try propagate(state: State(flat: Array(a[0..<6])), dt: a[6], mu: a[7]).fieldValues
    case "j2_rates":
        return try j2Rates(a: a[0], e: a[1], i: a[2], mu: a[3], j2: a[4], rEq: a[5]).fieldValues
    case "hohmann":
        return try hohmann(r1: a[0], r2: a[1], mu: a[2]).fieldValues
    case "bielliptic":
        return try bielliptic(r1: a[0], rb: a[1], r2: a[2], mu: a[3]).fieldValues
    case "plane_change":
        return ["": [Double(try planeChange(v: a[0], angle: a[1]))]]
    case "combined_plane_change":
        return ["": [Double(try combinedPlaneChange(v1: a[0], v2: a[1], angle: a[2]))]]
    case "universal_anomaly":
        return ["": [Double(try universalAnomaly(r0: a[0], rv0: a[1], alpha: a[2], dt: a[3], mu: a[4]))]]
    case "sun_synchronous_inclination":
        return ["": [Double(try sunSynchronousInclination(a: a[0], e: a[1], raanDot: a[2], mu: a[3], j2: a[4], rEq: a[5]))]]
    case "cr3bp_mass_ratio":
        return ["": [Double(try cr3bpMassRatio(m1: a[0], m2: a[1]))]]
    case "cr3bp_angular_rate":
        return ["": [Double(try cr3bpAngularRate(muTotal: a[0], a: a[1]))]]
    case "cr3bp_time_to_si":
        return ["": [Double(try cr3bpTimeToSi(t: a[0], n: a[1]))]]
    case "cr3bp_time_from_si":
        return ["": [Double(try cr3bpTimeFromSi(t: a[0], n: a[1]))]]
    case "lagrange_points":
        return try lagrangePoints(m: a[0]).fieldValues
    case "cr3bp_to_si":
        return try cr3bpToSi(state: State(flat: Array(a[0..<6])), a: a[6], n: a[7]).fieldValues
    case "cr3bp_from_si":
        return try cr3bpFromSi(state: State(flat: Array(a[0..<6])), a: a[6], n: a[7]).fieldValues
    case "state_transition_matrix":
        return try stateTransitionMatrix(state: State(flat: Array(a[0..<6])), dt: a[6], mu: a[7]).fieldValues
    case "propagate_covariance":
        return try propagateCovariance(state: State(flat: Array(a[0..<6])), cov: Matrix6(flat: testCovariance), dt: a[6], mu: a[7]).fieldValues
    case "propagate_covariance_with_noise":
        return try propagateCovarianceWithNoise(state: State(flat: Array(a[0..<6])), cov: Matrix6(flat: testCovariance), noise: Matrix6(flat: testCovariance), dt: a[6], mu: a[7]).fieldValues
    case "cr3bp_acceleration":
        return try cr3bpAcceleration(r: a[0..<3].map { Double($0) }, v: a[3..<6].map { Double($0) }, m: a[6]).fieldValues
    case "jacobi_constant":
        return ["": [Double(try jacobiConstant(r: a[0..<3].map { Double($0) }, v: a[3..<6].map { Double($0) }, m: a[6]))]]
    case "lambert":
        return try lambert(r1: a[0..<3].map { Double($0) }, r2: a[3..<6].map { Double($0) }, tof: a[6], mu: a[7], direction: variant.hasPrefix("retro") ? .retrograde : .prograde).fieldValues
    case "nodal_period":
        return ["": [Double(try nodalPeriod(a: a[0], e: a[1], i: a[2], mu: a[3], j2: a[4], rEq: a[5]))]]
    case "apsidal_period":
        return ["": [Double(try apsidalPeriod(a: a[0], e: a[1], i: a[2], mu: a[3], j2: a[4], rEq: a[5]))]]
    case "sun_synchronous_semi_major_axis":
        return ["": [Double(try sunSynchronousSemiMajorAxis(e: a[0], i: a[1], raanDot: a[2], mu: a[3], j2: a[4], rEq: a[5]))]]
    case "time_of_flight":
        return ["": [Double(try timeOfFlight(p: a[0], e: a[1], nu1: a[2], nu2: a[3], mu: a[4]))]]
    case "true_at_time":
        return ["": [Double(try trueAtTime(p: a[0], e: a[1], nu0: a[2], dt: a[3], mu: a[4]))]]
    case "departure_delta_v":
        return ["": [Double(try departureDeltaV(r: a[0], vInf: a[1], mu: a[2]))]]
    case "rendezvous_phase_angle":
        return ["": [Double(try rendezvousPhaseAngle(r1: a[0], r2: a[1], mu: a[2]))]]
    case "phasing":
        return try phasing(r: a[0], phase: a[1], revs: UInt32(a[2]), mu: a[3]).fieldValues
    case "hill_drift_per_orbit":
        return ["": [Double(try hillDriftPerOrbit(da: a[0]))]]
    case "hill_drift_rate":
        return ["": [Double(try hillDriftRate(n: a[0], da: a[1]))]]
    case "edelbaum_delta_v":
        return ["": [Double(try edelbaumDeltaV(v0: a[0], vf: a[1], di: a[2]))]]
    case "edelbaum_start_yaw":
        return ["": [Double(try edelbaumStartYaw(v0: a[0], vf: a[1], di: a[2]))]]
    case "constant_acceleration_time":
        return ["": [Double(try constantAccelerationTime(dv: a[0], a: a[1]))]]
    case "oberth_excess_speed":
        return ["": [Double(try oberthExcessSpeed(vInf: a[0], dv: a[1], rp: a[2], mu: a[3]))]]
    case "ground_track_shift":
        return ["": [Double(try groundTrackShift(period: a[0], omega: a[1]))]]
    case "cw_state_transition":
        return ["": [Double(try cwStateTransition(n: a[0], t: a[1]))]]
    case "cw_propagate":
        return try cwPropagate(state: State(flat: Array(a[0..<6])), n: a[6], t: a[7]).fieldValues
    case "cw_two_impulse":
        return try cwTwoImpulse(state: State(flat: Array(a[0..<6])), n: a[6], tof: a[7]).fieldValues
    case "repeat_ground_track_semi_major_axis":
        return ["": [Double(try repeatGroundTrackSemiMajorAxis(revs: UInt32(a[0]), days: UInt32(a[1]), omega: a[2], mu: a[3]))]]
    case "flight_path_angle":
        return ["": [Double(try flightPathAngle(e: a[0], nu: a[1]))]]
    case "radius_at_true":
        return ["": [Double(try radiusAtTrue(p: a[0], e: a[1], nu: a[2]))]]
    case "speed_at_true":
        return ["": [Double(try speedAtTrue(p: a[0], e: a[1], nu: a[2], mu: a[3]))]]
    case "true_at_radius":
        return ["": [Double(try trueAtRadius(p: a[0], e: a[1], r: a[2]))]]
    case "mean_longitude_from_true":
        return ["": [Double(try meanLongitudeFromTrue(f: a[0], g: a[1], trueLongitude: a[2]))]]
    case "eccentric_longitude_from_mean":
        return ["": [Double(try eccentricLongitudeFromMean(f: a[0], g: a[1], meanLongitude: a[2]))]]
    case "true_longitude_from_mean":
        return ["": [Double(try trueLongitudeFromMean(f: a[0], g: a[1], meanLongitude: a[2]))]]
    case "propagate_j2_secular":
        return try propagateJ2Secular(elements: Classical(flat: Array(a[0..<6])), dt: a[6], mu: a[7], j2: a[8], rEq: a[9]).fieldValues
    case "add":
        return try add(a: a[0..<3].map { Double($0) }, b: a[3..<6].map { Double($0) }).fieldValues
    case "sub":
        return try sub(a: a[0..<3].map { Double($0) }, b: a[3..<6].map { Double($0) }).fieldValues
    case "scale":
        return try scale(s: a[0], a: a[1..<4].map { Double($0) }).fieldValues
    case "dot":
        return ["": [Double(try dot(a: a[0..<3].map { Double($0) }, b: a[3..<6].map { Double($0) }))]]
    case "cross":
        return try cross(a: a[0..<3].map { Double($0) }, b: a[3..<6].map { Double($0) }).fieldValues
    case "norm":
        return ["": [Double(try norm(a: a[0..<3].map { Double($0) }))]]
    case "classical_to_delaunay":
        return try classicalToDelaunay(elements: Classical(flat: Array(a[0..<6])), mu: a[6]).fieldValues
    case "delaunay_to_classical":
        return try delaunayToClassical(d: Delaunay(flat: Array(a[0..<6])), mu: a[6]).fieldValues
    case "lambert_izzo":
        return try lambertIzzo(r1: a[0..<3].map { Double($0) }, r2: a[3..<6].map { Double($0) }, tof: a[6], mu: a[7], direction: variant.hasPrefix("retro") ? .retrograde : .prograde).fieldValues
    case "lambert_min_energy":
        return try lambertMinEnergy(r1: a[0..<3].map { Double($0) }, r2: a[3..<6].map { Double($0) }, mu: a[6], direction: variant.hasPrefix("retro") ? .retrograde : .prograde).fieldValues
    case "lambert_parabolic_time":
        return ["": [Double(try lambertParabolicTime(r1: a[0..<3].map { Double($0) }, r2: a[3..<6].map { Double($0) }, mu: a[6], direction: variant.hasPrefix("retro") ? .retrograde : .prograde))]]
    default:
        return nil
    }
}

func replayCall32(_ function: String, _ variant: String, _ a: [Double]) throws
    -> [String: [Double]]? {
    switch function {
    case "true_from_eccentric":
        return ["": [Double(try trueFromEccentric(eccentricAnomaly: Float(a[0]), e: Float(a[1])))]]
    case "eccentric_from_true":
        return ["": [Double(try eccentricFromTrue(trueAnomaly: Float(a[0]), e: Float(a[1])))]]
    case "mean_from_eccentric":
        return ["": [Double(try meanFromEccentric(eccentricAnomaly: Float(a[0]), e: Float(a[1])))]]
    case "true_from_hyperbolic":
        return ["": [Double(try trueFromHyperbolic(hyperbolicAnomaly: Float(a[0]), e: Float(a[1])))]]
    case "hyperbolic_from_true":
        return ["": [Double(try hyperbolicFromTrue(trueAnomaly: Float(a[0]), e: Float(a[1])))]]
    case "mean_from_hyperbolic":
        return ["": [Double(try meanFromHyperbolic(hyperbolicAnomaly: Float(a[0]), e: Float(a[1])))]]
    case "eccentric_from_mean":
        return ["": [Double(try eccentricFromMean(meanAnomaly: Float(a[0]), e: Float(a[1])))]]
    case "hyperbolic_from_mean":
        return ["": [Double(try hyperbolicFromMean(meanAnomaly: Float(a[0]), e: Float(a[1])))]]
    case "true_from_parabolic_mean":
        return ["": [Double(try trueFromParabolicMean(meanAnomaly: Float(a[0])))]]
    case "parabolic_mean_from_true":
        return ["": [Double(try parabolicMeanFromTrue(trueAnomaly: Float(a[0])))]]
    case "true_from_mean":
        return ["": [Double(try trueFromMean(meanAnomaly: Float(a[0]), e: Float(a[1])))]]
    case "stumpff_c2":
        return ["": [Double(try stumpffC2(psi: Float(a[0])))]]
    case "stumpff_c3":
        return ["": [Double(try stumpffC3(psi: Float(a[0])))]]
    case "classical_to_state":
        return try classicalToState(elements: ClassicalF32(flat: Array(a[0..<6])), mu: Float(a[6])).fieldValues
    case "state_to_classical":
        return try stateToClassical(state: StateF32(flat: Array(a[0..<6])), mu: Float(a[6])).fieldValues
    case "equinoctial_to_state":
        return try equinoctialToState(elements: EquinoctialF32(flat: Array(a[0..<6])), mu: Float(a[6])).fieldValues
    case "state_to_equinoctial":
        return try stateToEquinoctial(state: StateF32(flat: Array(a[0..<6])), mu: Float(a[6])).fieldValues
    case "classical_to_equinoctial":
        return try classicalToEquinoctial(elements: ClassicalF32(flat: Array(a[0..<6]))).fieldValues
    case "equinoctial_to_classical":
        return try equinoctialToClassical(elements: EquinoctialF32(flat: Array(a[0..<6]))).fieldValues
    case "propagate":
        return try propagate(state: StateF32(flat: Array(a[0..<6])), dt: Float(a[6]), mu: Float(a[7])).fieldValues
    case "j2_rates":
        return try j2Rates(a: Float(a[0]), e: Float(a[1]), i: Float(a[2]), mu: Float(a[3]), j2: Float(a[4]), rEq: Float(a[5])).fieldValues
    case "hohmann":
        return try hohmann(r1: Float(a[0]), r2: Float(a[1]), mu: Float(a[2])).fieldValues
    case "bielliptic":
        return try bielliptic(r1: Float(a[0]), rb: Float(a[1]), r2: Float(a[2]), mu: Float(a[3])).fieldValues
    case "plane_change":
        return ["": [Double(try planeChange(v: Float(a[0]), angle: Float(a[1])))]]
    case "combined_plane_change":
        return ["": [Double(try combinedPlaneChange(v1: Float(a[0]), v2: Float(a[1]), angle: Float(a[2])))]]
    case "universal_anomaly":
        return ["": [Double(try universalAnomaly(r0: Float(a[0]), rv0: Float(a[1]), alpha: Float(a[2]), dt: Float(a[3]), mu: Float(a[4])))]]
    case "sun_synchronous_inclination":
        return ["": [Double(try sunSynchronousInclination(a: Float(a[0]), e: Float(a[1]), raanDot: Float(a[2]), mu: Float(a[3]), j2: Float(a[4]), rEq: Float(a[5])))]]
    case "cr3bp_mass_ratio":
        return ["": [Double(try cr3bpMassRatio(m1: Float(a[0]), m2: Float(a[1])))]]
    case "cr3bp_angular_rate":
        return ["": [Double(try cr3bpAngularRate(muTotal: Float(a[0]), a: Float(a[1])))]]
    case "cr3bp_time_to_si":
        return ["": [Double(try cr3bpTimeToSi(t: Float(a[0]), n: Float(a[1])))]]
    case "cr3bp_time_from_si":
        return ["": [Double(try cr3bpTimeFromSi(t: Float(a[0]), n: Float(a[1])))]]
    case "lagrange_points":
        return try lagrangePoints(m: Float(a[0])).fieldValues
    case "cr3bp_to_si":
        return try cr3bpToSi(state: StateF32(flat: Array(a[0..<6])), a: Float(a[6]), n: Float(a[7])).fieldValues
    case "cr3bp_from_si":
        return try cr3bpFromSi(state: StateF32(flat: Array(a[0..<6])), a: Float(a[6]), n: Float(a[7])).fieldValues
    case "state_transition_matrix":
        return try stateTransitionMatrix(state: StateF32(flat: Array(a[0..<6])), dt: Float(a[6]), mu: Float(a[7])).fieldValues
    case "propagate_covariance":
        return try propagateCovariance(state: StateF32(flat: Array(a[0..<6])), cov: Matrix6F32(flat: testCovariance), dt: Float(a[6]), mu: Float(a[7])).fieldValues
    case "propagate_covariance_with_noise":
        return try propagateCovarianceWithNoise(state: StateF32(flat: Array(a[0..<6])), cov: Matrix6F32(flat: testCovariance), noise: Matrix6F32(flat: testCovariance), dt: Float(a[6]), mu: Float(a[7])).fieldValues
    case "cr3bp_acceleration":
        return try cr3bpAcceleration(r: a[0..<3].map { Float($0) }, v: a[3..<6].map { Float($0) }, m: Float(a[6])).fieldValues
    case "jacobi_constant":
        return ["": [Double(try jacobiConstant(r: a[0..<3].map { Float($0) }, v: a[3..<6].map { Float($0) }, m: Float(a[6])))]]
    case "lambert":
        return try lambert(r1: a[0..<3].map { Float($0) }, r2: a[3..<6].map { Float($0) }, tof: Float(a[6]), mu: Float(a[7]), direction: variant.hasPrefix("retro") ? .retrograde : .prograde).fieldValues
    case "nodal_period":
        return ["": [Double(try nodalPeriod(a: Float(a[0]), e: Float(a[1]), i: Float(a[2]), mu: Float(a[3]), j2: Float(a[4]), rEq: Float(a[5])))]]
    case "apsidal_period":
        return ["": [Double(try apsidalPeriod(a: Float(a[0]), e: Float(a[1]), i: Float(a[2]), mu: Float(a[3]), j2: Float(a[4]), rEq: Float(a[5])))]]
    case "sun_synchronous_semi_major_axis":
        return ["": [Double(try sunSynchronousSemiMajorAxis(e: Float(a[0]), i: Float(a[1]), raanDot: Float(a[2]), mu: Float(a[3]), j2: Float(a[4]), rEq: Float(a[5])))]]
    case "time_of_flight":
        return ["": [Double(try timeOfFlight(p: Float(a[0]), e: Float(a[1]), nu1: Float(a[2]), nu2: Float(a[3]), mu: Float(a[4])))]]
    case "true_at_time":
        return ["": [Double(try trueAtTime(p: Float(a[0]), e: Float(a[1]), nu0: Float(a[2]), dt: Float(a[3]), mu: Float(a[4])))]]
    case "departure_delta_v":
        return ["": [Double(try departureDeltaV(r: Float(a[0]), vInf: Float(a[1]), mu: Float(a[2])))]]
    case "rendezvous_phase_angle":
        return ["": [Double(try rendezvousPhaseAngle(r1: Float(a[0]), r2: Float(a[1]), mu: Float(a[2])))]]
    case "phasing":
        return try phasing(r: Float(a[0]), phase: Float(a[1]), revs: UInt32(a[2]), mu: Float(a[3])).fieldValues
    case "hill_drift_per_orbit":
        return ["": [Double(try hillDriftPerOrbit(da: Float(a[0])))]]
    case "hill_drift_rate":
        return ["": [Double(try hillDriftRate(n: Float(a[0]), da: Float(a[1])))]]
    case "edelbaum_delta_v":
        return ["": [Double(try edelbaumDeltaV(v0: Float(a[0]), vf: Float(a[1]), di: Float(a[2])))]]
    case "edelbaum_start_yaw":
        return ["": [Double(try edelbaumStartYaw(v0: Float(a[0]), vf: Float(a[1]), di: Float(a[2])))]]
    case "constant_acceleration_time":
        return ["": [Double(try constantAccelerationTime(dv: Float(a[0]), a: Float(a[1])))]]
    case "oberth_excess_speed":
        return ["": [Double(try oberthExcessSpeed(vInf: Float(a[0]), dv: Float(a[1]), rp: Float(a[2]), mu: Float(a[3])))]]
    case "ground_track_shift":
        return ["": [Double(try groundTrackShift(period: Float(a[0]), omega: Float(a[1])))]]
    case "cw_state_transition":
        return ["": [Double(try cwStateTransition(n: Float(a[0]), t: Float(a[1])))]]
    case "cw_propagate":
        return try cwPropagate(state: StateF32(flat: Array(a[0..<6])), n: Float(a[6]), t: Float(a[7])).fieldValues
    case "cw_two_impulse":
        return try cwTwoImpulse(state: StateF32(flat: Array(a[0..<6])), n: Float(a[6]), tof: Float(a[7])).fieldValues
    case "repeat_ground_track_semi_major_axis":
        return ["": [Double(try repeatGroundTrackSemiMajorAxis(revs: UInt32(a[0]), days: UInt32(a[1]), omega: Float(a[2]), mu: Float(a[3])))]]
    case "flight_path_angle":
        return ["": [Double(try flightPathAngle(e: Float(a[0]), nu: Float(a[1])))]]
    case "radius_at_true":
        return ["": [Double(try radiusAtTrue(p: Float(a[0]), e: Float(a[1]), nu: Float(a[2])))]]
    case "speed_at_true":
        return ["": [Double(try speedAtTrue(p: Float(a[0]), e: Float(a[1]), nu: Float(a[2]), mu: Float(a[3])))]]
    case "true_at_radius":
        return ["": [Double(try trueAtRadius(p: Float(a[0]), e: Float(a[1]), r: Float(a[2])))]]
    case "mean_longitude_from_true":
        return ["": [Double(try meanLongitudeFromTrue(f: Float(a[0]), g: Float(a[1]), trueLongitude: Float(a[2])))]]
    case "eccentric_longitude_from_mean":
        return ["": [Double(try eccentricLongitudeFromMean(f: Float(a[0]), g: Float(a[1]), meanLongitude: Float(a[2])))]]
    case "true_longitude_from_mean":
        return ["": [Double(try trueLongitudeFromMean(f: Float(a[0]), g: Float(a[1]), meanLongitude: Float(a[2])))]]
    case "propagate_j2_secular":
        return try propagateJ2Secular(elements: ClassicalF32(flat: Array(a[0..<6])), dt: Float(a[6]), mu: Float(a[7]), j2: Float(a[8]), rEq: Float(a[9])).fieldValues
    case "add":
        return try add(a: a[0..<3].map { Float($0) }, b: a[3..<6].map { Float($0) }).fieldValues
    case "sub":
        return try sub(a: a[0..<3].map { Float($0) }, b: a[3..<6].map { Float($0) }).fieldValues
    case "scale":
        return try scale(s: Float(a[0]), a: a[1..<4].map { Float($0) }).fieldValues
    case "dot":
        return ["": [Double(try dot(a: a[0..<3].map { Float($0) }, b: a[3..<6].map { Float($0) }))]]
    case "cross":
        return try cross(a: a[0..<3].map { Float($0) }, b: a[3..<6].map { Float($0) }).fieldValues
    case "norm":
        return ["": [Double(try norm(a: a[0..<3].map { Float($0) }))]]
    case "classical_to_delaunay":
        return try classicalToDelaunay(elements: ClassicalF32(flat: Array(a[0..<6])), mu: Float(a[6])).fieldValues
    case "delaunay_to_classical":
        return try delaunayToClassical(d: DelaunayF32(flat: Array(a[0..<6])), mu: Float(a[6])).fieldValues
    case "lambert_izzo":
        return try lambertIzzo(r1: a[0..<3].map { Float($0) }, r2: a[3..<6].map { Float($0) }, tof: Float(a[6]), mu: Float(a[7]), direction: variant.hasPrefix("retro") ? .retrograde : .prograde).fieldValues
    case "lambert_min_energy":
        return try lambertMinEnergy(r1: a[0..<3].map { Float($0) }, r2: a[3..<6].map { Float($0) }, mu: Float(a[6]), direction: variant.hasPrefix("retro") ? .retrograde : .prograde).fieldValues
    case "lambert_parabolic_time":
        return ["": [Double(try lambertParabolicTime(r1: a[0..<3].map { Float($0) }, r2: a[3..<6].map { Float($0) }, mu: Float(a[6]), direction: variant.hasPrefix("retro") ? .retrograde : .prograde))]]
    default:
        return nil
    }
}
