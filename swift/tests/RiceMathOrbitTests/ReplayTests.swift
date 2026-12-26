import Foundation
import XCTest
import RiceMathOrbit

final class ReplayTests: XCTestCase {
    /// Replays one data file of tests/fixtures; returns the names of the functions it ran.
    func replay(_ file: String, float: Bool) throws -> (rows: Int, errors: Int, names: Set<String>) {
        let epsilon = float ? pow(2.0, -23.0) : pow(2.0, -52.0)
        var rows = 0
        var errors = 0
        var names: Set<String> = []
        for line in try Repository.read("tests/fixtures/\(file)").split(separator: "\n") {
            if line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
            let c = line.split(separator: "\t", omittingEmptySubsequences: false)
            let function = String(c[0])
            let variant = String(c[1])
            let args = c[2..<10].filter { $0 != "-" }.map(number)
            let error = c[10]
            let table = float ? replayCall32 : replayCall64
            let where_ = "\(file) \(line)"
            rows += 1
            names.insert(function)
            if error != "-" {
                do {
                    _ = try table(function, variant, args)
                    XCTFail("no error: \(where_)")
                } catch let failure as OrbitError {
                    errors += 1
                    if error == "NoValue" {
                        XCTAssertEqual(failure.kind, .noValue, where_)
                    } else {
                        XCTAssertEqual(failure.kind, .invalidInput, where_)
                        XCTAssertEqual(failure.field, String(error.dropFirst("InvalidInput:".count)), where_)
                    }
                }
                continue
            }
            guard let result = try table(function, variant, args) else {
                XCTFail("no replay case for \(function)")
                continue
            }
            let got = try pick(result, variant)
            let oracle = number(c[11])
            let scale = number(c[12])
            let factor = number(c[13])
            var bound = factor * epsilon * scale
            var diff = abs(got - oracle)
            if c[14] != "-" {
                bound += abs(number(c[14]) - oracle)
                diff = abs(got - number(c[14]))
            }
            XCTAssertTrue(diff <= bound, "value \(got) \(where_)")
        }
        return (rows, errors, names)
    }

    func pick(_ result: [String: [Double]], _ variant: String) throws -> Double {
        var name = variant.split(separator: "/").last.map(String.init) ?? variant
        var axis = 0
        if name == "-" { name = "" }
        if name.count > 2, name.dropLast().last == "_", let last = name.last, "xyz".contains(last) {
            axis = "xyz".firstIndex(of: last).map { "xyz".distance(from: "xyz".startIndex, to: $0) } ?? 0
            name = String(name.dropLast(2))
        }
        let values = try XCTUnwrap(result[name] ?? result[""], "no field \(name)")
        return values[axis]
    }

    func testReplayDouble() throws {
        let out = try replay("values.tsv", float: false)
        XCTAssertGreaterThan(out.rows, 2000)
        XCTAssertGreaterThan(out.errors, 100)
        print("replay double: \(out.rows) rows, \(out.errors) error rows, \(out.names.count) functions")
    }

    func testReplayFloat() throws {
        let out = try replay("values_f32.tsv", float: true)
        XCTAssertGreaterThan(out.rows, 2000)
        XCTAssertGreaterThan(out.errors, 100)
        print("replay float: \(out.rows) rows, \(out.errors) error rows, \(out.names.count) functions")
    }

    func testThreeBodyReplay() throws {
        let epsilon = pow(2.0, -52.0)
        var rows = 0
        let cov = Matrix6(m: testCovariance)
        for line in try Repository.read("tests/data/three_body.tsv").split(separator: "\n") {
            if line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
            let f = line.split(separator: "\t", omittingEmptySubsequences: false)
            let a = f[2..<10].map { $0 == "-" ? 0.0 : number($0) }
            let oracle = number(f[10])
            let scale = number(f[11])
            let name = String(f[0])
            let variant = String(f[1])
            let state = State(r: Array(a[0..<3]), v: Array(a[3..<6]))
            let first = variant.first.flatMap { $0.wholeNumberValue } ?? 0
            let at = 6 * first + (variant.last?.wholeNumberValue ?? 0)
            var bound = abs(oracle)
            let got: Double
            switch name {
            case "lagrange_points":
                let point = try lagrangePoints(m: a[0]).fieldValues["l\(variant.last!)"]!
                got = point[0]
                bound = max(bound, 1)
            case "jacobi_constant":
                if variant.first == "L" {
                    let point = try lagrangePoints(m: a[0]).fieldValues["l\(variant.last!)"]!
                    got = try jacobiConstant(r: point, v: [0, 0, 0], m: a[0])
                } else {
                    got = try jacobiConstant(r: Array(a[0..<3]), v: Array(a[3..<6]), m: a[6])
                }
                bound = max(bound, 1)
            case "cr3bp_acceleration":
                got = try cr3bpAcceleration(r: Array(a[0..<3]), v: Array(a[3..<6]), m: a[6]).v[first]
                bound = max(bound, 1)
            case "state_transition_matrix":
                got = try stateTransitionMatrix(state: state, dt: a[6], mu: a[7]).m[at]
                bound = scale
            case "propagate_covariance":
                got = try propagateCovariance(state: state, cov: cov, dt: a[6], mu: a[7]).m[at]
                bound = scale
            case "propagate_covariance_with_noise":
                got = try propagateCovarianceWithNoise(
                    state: state, cov: cov, noise: cov, dt: a[6], mu: a[7]).m[at]
                bound = scale
            case "cr3bp_mass_ratio": got = try cr3bpMassRatio(m1: a[0], m2: a[1])
            case "cr3bp_angular_rate": got = try cr3bpAngularRate(muTotal: a[0], a: a[1])
            case "cr3bp_time_to_si": got = try cr3bpTimeToSi(t: a[0], n: a[1])
            case "cr3bp_time_from_si": got = try cr3bpTimeFromSi(t: a[0], n: a[1])
            case "cr3bp_to_si":
                got = try cr3bpToSi(state: state, a: a[6], n: a[7]).fieldValues[first < 3 ? "r" : "v"]![first % 3]
            case "cr3bp_from_si":
                got = try cr3bpFromSi(state: state, a: a[6], n: a[7]).fieldValues[first < 3 ? "r" : "v"]![first % 3]
            default:
                XCTFail("unknown function \(name)")
                continue
            }
            XCTAssertTrue(abs(got - oracle) <= 64.0 * epsilon * bound, "\(name) \(variant): \(got) vs \(oracle)")
            rows += 1
        }
        XCTAssertGreaterThan(rows, 500)
        print("replay three body: \(rows) rows")
    }

    func testFunctionsWithNoReplayData() throws {
        var replayed: Set<String> = []
        for file in ["values.tsv", "values_f32.tsv", "../data/three_body.tsv"] {
            for line in try Repository.read("tests/fixtures/\(file)").split(separator: "\n") {
                if line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
                replayed.insert(String(line.split(separator: "\t")[0]))
            }
        }
        let reason = "no row in the data files that the Java replay reads (values.tsv, values_f32.tsv, three_body.tsv)"
        for name in try Repository.headerFunctions() {
            var base = String(name.dropFirst("rm_orbit_".count))
            for suffix in ["_u", "_f32", "_propagate"] where base.hasSuffix(suffix) && base != "propagate" {
                base = String(base.dropLast(suffix.count))
            }
            if !replayed.contains(base) {
                print("no replay data: \(name): \(reason)")
            }
        }
    }
}
