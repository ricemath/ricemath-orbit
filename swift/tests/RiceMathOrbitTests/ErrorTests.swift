import XCTest
import RiceMathOrbit

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try hohmann(r1: -1.0, r2: 42164.169, mu: 398600.4418)) { error in
            guard let error = error as? OrbitError else { return XCTFail("wrong error type") }
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "r1")
            XCTAssertEqual(error.argumentIndex, 0)
            XCTAssertFalse(error.description.isEmpty)
        }
    }

    func testFloatFormThrowsToo() {
        XCTAssertThrowsError(try hohmann(r1: Float(7000), r2: Float(-1), mu: Float(398600))) { error in
            XCTAssertEqual((error as? OrbitError)?.kind, .invalidInput)
        }
    }

    func testAVectorOfTheWrongLengthIsRefused() {
        XCTAssertThrowsError(try dot(a: [1.0, 2.0], b: [1.0, 2.0, 3.0])) { error in
            let error = error as? OrbitError
            XCTAssertEqual(error?.kind, .invalidInput)
            XCTAssertEqual(error?.field, "a")
        }
        XCTAssertEqual(try dot(a: [1.0, 2.0, 3.0], b: [4.0, 5.0, 6.0]), 32.0)
    }

    func testAStructWithAShortArrayIsRefused() {
        let state = State(r: [7000.0, 0.0], v: [0.0, 7.5, 0.0])
        XCTAssertThrowsError(try propagate(state: state, dt: 10.0, mu: 398600.4418)) { error in
            XCTAssertEqual((error as? OrbitError)?.kind, .invalidInput)
        }
    }

    func testNamesOfKinds() {
        XCTAssertEqual(errorKind(code: 0), .ok)
        XCTAssertEqual(errorKind(code: 1 + 256), .invalidInput)
        XCTAssertEqual(errorKindName(code: 2), "no_value")
        XCTAssertFalse(version().isEmpty)
    }

    func testABadTwoLineElementSetIsRefused() {
        XCTAssertThrowsError(try parseTle(line1: "1 bad", line2: "2 bad")) { error in
            XCTAssertEqual((error as? OrbitError)?.kind, .invalidInput)
        }
    }
}
