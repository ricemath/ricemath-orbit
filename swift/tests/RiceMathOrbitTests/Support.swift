import Foundation

/// Paths of the repository, found from the place of this file.
enum Repository {
    static let root: URL = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()

    static func read(_ path: String) throws -> String {
        try String(contentsOf: root.appendingPathComponent(path), encoding: .utf8)
    }

    /// The names of the C functions of the headers, read when the test runs.
    static func headerFunctions() throws -> [String] {
        var names: [String] = []
        for header in ["capi/include/ricemath_orbit.h", "capi/include/ricemath_orbit_uncertain.h"] {
            let text = try read(header)
            let pattern = try NSRegularExpression(
                pattern: "(?m)^(?:int32_t|const char \\*) ?(rm_orbit_\\w+)\\(")
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                if let found = Range(match.range(at: 1), in: text) {
                    names.append(String(text[found]))
                }
            }
        }
        return names
    }
}

/// Reads a number of the data files: `inf`, `-inf`, `nan` or a decimal number.
func number(_ text: Substring) -> Double {
    switch text {
    case "inf": return .infinity
    case "-inf": return -.infinity
    case "nan": return .nan
    default: return Double(text) ?? .nan
    }
}

/// The covariance of the three-body replay: a diagonal and two linked pairs.
let testCovariance: [Double] = {
    var cov = [Double](repeating: 0, count: 36)
    let diagonal = [1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12]
    for index in 0..<6 { cov[index * 7] = diagonal[index] }
    cov[3] = 3e-10
    cov[18] = 3e-10
    cov[10] = -5e-10
    cov[25] = -5e-10
    return cov
}()
