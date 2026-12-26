import Foundation
import XCTest
@testable import RiceMathOrbit

final class CoverageTests: XCTestCase {
    /// Returns the functions that have no call in the sources and no line in the list.
    static func uncovered(names: [String], sources: String, listed: Set<String>) -> [String] {
        names.filter { name in
            if listed.contains(name) { return false }
            return sources.range(of: "\\b\(name)\\(", options: .regularExpression) == nil
        }
    }

    static func sources() throws -> String {
        let folder = Repository.root.appendingPathComponent("swift/Sources/RiceMathOrbit")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        return try files.filter { $0.hasSuffix(".swift") }.sorted()
            .map { try String(contentsOf: folder.appendingPathComponent($0), encoding: .utf8) }
            .joined(separator: "\n")
    }

    static func listed() throws -> [String: String] {
        var result: [String: String] = [:]
        for line in try Repository.read("swift/not-in-this-package.tsv").split(separator: "\n") {
            if line.hasPrefix("#") || line.isEmpty { continue }
            let parts = line.split(separator: "\t", maxSplits: 1)
            XCTAssertEqual(parts.count, 2, "a line needs a function, a tab and a reason: \(line)")
            if parts.count == 2 { result[String(parts[0])] = String(parts[1]) }
        }
        return result
    }

    func testEveryHeaderFunctionHasACallOrALine() throws {
        let names = try Repository.headerFunctions()
        XCTAssertFalse(names.isEmpty, "the headers have no function")
        let listed = try Self.listed()
        let missing = Self.uncovered(
            names: names, sources: try Self.sources(), listed: Set(listed.keys))
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in the list: \(missing)")
        for name in listed.keys {
            XCTAssertTrue(names.contains(name), "the list names a function that is not in the headers: \(name)")
        }
    }

    func testAMissingFunctionIsNamed() {
        let missing = Self.uncovered(
            names: ["rm_orbit_no_such_function", "rm_orbit_hohmann"],
            sources: "rm_orbit_hohmann(1)", listed: [])
        XCTAssertEqual(missing, ["rm_orbit_no_such_function"])
        let listed = Self.uncovered(
            names: ["rm_orbit_no_such_function"], sources: "", listed: ["rm_orbit_no_such_function"])
        XCTAssertTrue(listed.isEmpty)
    }

    func testFloatFormsAreCalled() throws {
        let sources = try Self.sources()
        for name in try Repository.headerFunctions() where name.hasSuffix("_f32") {
            XCTAssertNotNil(sources.range(of: "\\b\(name)\\(", options: .regularExpression), name)
        }
    }
}
