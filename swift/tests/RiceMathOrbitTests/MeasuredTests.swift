import XCTest
import RiceMathOrbit

final class MeasuredTests: XCTestCase {
    func testMeasuredValueEqualsThePlainValue() throws {
        let plain = try hohmann(r1: 6678.137, r2: 42164.169, mu: 398600.4418)
        let measured = try hohmannMeasured(
            r1: Measured(value: 6678.137, stdDev: 1.0),
            r2: Measured(value: 42164.169, stdDev: 1.0),
            mu: Measured(value: 398600.4418, stdDev: 0.001))
        XCTAssertEqual(measured.dv1.value, plain.dv1)
        XCTAssertGreaterThan(measured.dv1.stdDev, 0)
        XCTAssertEqual(measured.dv1.note, 0)
        XCTAssertEqual(measured.dv1.noteDescription, "none")
    }

    func testANoteNamesTheInput() throws {
        let result = try hohmannMeasured(
            r1: Measured(value: 1.0e-3, stdDev: 1.0),
            r2: Measured(value: 42164.169, stdDev: 1.0),
            mu: Measured(value: 398600.4418, stdDev: 0.001))
        let note = result.dv1.note
        XCTAssertEqual(note % 256 == 0, result.dv1.noteKind == 0)
        if note >= 256 { XCTAssertNotNil(result.dv1.inputPosition) }
    }

    func testFloatMeasuredAndPropagate() throws {
        let result = try hohmannMeasured(
            r1: MeasuredF32(value: 6678.137, stdDev: 1.0),
            r2: MeasuredF32(value: 42164.169, stdDev: 1.0),
            mu: MeasuredF32(value: 398600.4418, stdDev: 0.001))
        XCTAssertEqual(result.dv1.value, 2.4257, accuracy: 1e-3)
        let linked = try hohmannPropagate(
            values: [6678.137, 42164.169, 398600.4418], stdDevs: [1.0, 1.0, 0.001])
        XCTAssertEqual(linked.values.count, 3)
        XCTAssertEqual(linked.gradient.count, 9)
        XCTAssertEqual(linked.values[0], try hohmann(r1: 6678.137, r2: 42164.169, mu: 398600.4418).dv1)
        XCTAssertThrowsError(try hohmannPropagate(values: [1.0], stdDevs: [1.0]))
    }

    func testPhasingPropagateTakesTheRevolutions() throws {
        let result = try phasingPropagate(
            values: [7000.0, 0.5, 398600.4418], stdDevs: [1.0, 0.001, 0.001], revs: 2)
        XCTAssertEqual(result.values.count, 3)
    }
}
