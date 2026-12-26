import Foundation
import RiceMathOrbit

// Earth gravity: 398600.4418 km^3/s^2. A low orbit and a geostationary orbit, radii in km.
let mu = 398_600.4418
do {
    let transfer = try hohmann(r1: 6678.137, r2: 42164.169, mu: mu)
    print(String(format: "first burn  %.4f km/s", transfer.dv1))
    print(String(format: "second burn %.4f km/s", transfer.dv2))
    print(String(format: "flight time %.1f s", transfer.tof))

    let measured = try hohmannMeasured(
        r1: Measured(value: 6678.137, stdDev: 1.0),
        r2: Measured(value: 42164.169, stdDev: 1.0),
        mu: Measured(value: mu, stdDev: 0.001))
    print(String(format: "first burn  %.4f +/- %.6f km/s, note: %@",
                 measured.dv1.value, measured.dv1.stdDev, measured.dv1.noteDescription))

    _ = try hohmann(r1: -1.0, r2: 42164.169, mu: mu)
} catch let error as OrbitError {
    print("error: \(error.kind), input \(error.field ?? "unknown")")
}
