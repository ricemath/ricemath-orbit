import Dispatch
import Foundation
import XCTest
import RiceMathOrbit

private final class Results: @unchecked Sendable {
    private let lock = NSLock()
    private var values = [Double](repeating: 0, count: 4)
    func set(_ index: Int, _ value: Double) {
        lock.lock()
        values[index] = value
        lock.unlock()
    }
    var all: [Double] {
        lock.lock()
        defer { lock.unlock() }
        return values
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResultAsOne() throws {
        let expected = try (0..<4).map { index in
            try hohmann(r1: 7000 + Double(index), r2: 42164.169, mu: 398600.4418).dv1
        }
        let results = Results()
        DispatchQueue.concurrentPerform(iterations: 4) { index in
            var last = 0.0
            for _ in 0..<2000 {
                last = (try? hohmann(r1: 7000 + Double(index), r2: 42164.169, mu: 398600.4418).dv1)
                    ?? .nan
            }
            results.set(index, last)
        }
        XCTAssertEqual(results.all, expected)
    }
}
