import CRiceMathOrbit

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable {
    case ok = 0
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
}

/// The direction of a transfer.
public enum Direction: Int32, Sendable {
    case prograde = 0
    case retrograde = 1
}

/// The gravity constants of the SGP4 model.
public enum Gravity: Int32, Sendable {
    case wgs72 = 0
    case wgs84 = 1
}

/// An error that a call of the C library reports.
public struct OrbitError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status code of the C library.
    public let code: Int32
    /// The position of the input that caused the error, counted from zero, or nil.
    public let argumentIndex: Int?
    /// The name of the input field that caused the error, or nil.
    public let field: String?
    /// The reason that the library gives, or nil.
    public let reason: String?

    init(kind: ErrorKind, code: Int32, argumentIndex: Int?, field: String?, reason: String?) {
        self.kind = kind
        self.code = code
        self.argumentIndex = argumentIndex
        self.field = field
        self.reason = reason
    }

    init(status: Int32, detail: rm_orbit_error_detail) {
        let kindNumber = rm_orbit_error_kind(status)
        self.init(
            kind: ErrorKind(rawValue: kindNumber) ?? .unknownError,
            code: status,
            argumentIndex: status >= 256 ? Int(status / 256 - 1) : nil,
            field: OrbitError.text(detail.field),
            reason: OrbitError.text(detail.reason)
        )
    }

    private static func text<T>(_ value: T) -> String? {
        let result = withUnsafeBytes(of: value) { raw in
            String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
        }
        return result.isEmpty ? nil : result
    }

    public var description: String {
        var text = "\(kind)"
        if let field { text += " in \(field)" }
        if let reason { text += ": \(reason)" }
        return text
    }
}

func checkStatus(_ status: Int32, _ detail: rm_orbit_error_detail) throws {
    if status != 0 {
        throw OrbitError(status: status, detail: detail)
    }
}

func requireCount<T>(_ values: [T], _ count: Int, _ name: String) throws {
    if values.count != count {
        throw OrbitError(
            kind: .invalidInput, code: ErrorKind.invalidInput.rawValue, argumentIndex: nil,
            field: name, reason: "expected \(count) numbers, found \(values.count)")
    }
}

/// The version text of the C library.
public func version() -> String {
    String(cString: rm_orbit_version())
}

/// The kind that a status code of the C library stands for.
public func errorKind(code: Int32) -> ErrorKind {
    ErrorKind(rawValue: rm_orbit_error_kind(code)) ?? .unknownError
}

/// The text name of the kind of a status code.
public func errorKindName(code: Int32) -> String {
    String(cString: rm_orbit_error_kind_name(code))
}

/// The text of a note of a measured result: "none", "near_limit", "unavailable" or "unknown".
public func noteText(_ note: Int32) -> String {
    String(cString: rm_orbit_note_text(note))
}

/// A number with its standard deviation.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    init(c: rm_measured) {
        self.init(value: c.value, stdDev: c.std_dev)
    }
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A number with its standard deviation, as `Float`.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    init(c: rm_measured_f32) {
        self.init(value: c.value, stdDev: c.std_dev)
    }
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and a note.
public struct MeasuredOut: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    /// 0 is nothing to report; else kind + 256 * (input position + 1).
    public var note: Int32
    public init(value: Double, stdDev: Double, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(c: rm_measured_out) {
        self.init(value: c.value, stdDev: c.std_dev, note: c.note)
    }
    var c: rm_measured_out { rm_measured_out(value: value, std_dev: stdDev, note: note) }
    /// The kind of the note: 0 none, 1 near_limit, 2 unavailable.
    public var noteKind: Int32 { note % 256 }
    /// The position of the input that the note names, counted from zero, or nil.
    public var inputPosition: Int? { note >= 256 ? Int(note / 256 - 1) : nil }
    /// The text of the note.
    public var noteDescription: String { noteText(note) }
}

/// A result with its standard deviation and a note, as `Float`.
public struct MeasuredOutF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public var note: Int32
    public init(value: Float, stdDev: Float, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(c: rm_measured_out_f32) {
        self.init(value: c.value, stdDev: c.std_dev, note: c.note)
    }
    var c: rm_measured_out_f32 { rm_measured_out_f32(value: value, std_dev: stdDev, note: note) }
    public var noteKind: Int32 { note % 256 }
    public var inputPosition: Int? { note >= 256 ? Int(note / 256 - 1) : nil }
    public var noteDescription: String { noteText(note) }
}

/// The result of a call with linked inputs (a `_propagate` call).
public struct PropagateResult: Sendable, Equatable {
    public var values: [Double]
    public var stdDevs: [Double]
    public var notes: [Int32]
    /// One row of partial derivatives for each output, row by row.
    public var gradient: [Double]
}

/// The result of a call with linked inputs, as `Float`.
public struct PropagateResultF32: Sendable, Equatable {
    public var values: [Float]
    public var stdDevs: [Float]
    public var notes: [Int32]
    public var gradient: [Float]
}

/// A parsed two-line element set.
public struct Tle: Sendable, Equatable {
    public var satnum: UInt32
    public var classification: UInt8
    public var designator: [UInt8]
    public var epochYear: UInt32
    public var epochDay: Double
    public var ndot: Double
    public var nddot: Double
    public var bstar: Double
    public var ephemerisType: UInt8
    public var elementNumber: UInt32
    public var inclination: Double
    public var raan: Double
    public var eccentricity: Double
    public var argPerigee: Double
    public var meanAnomaly: Double
    public var meanMotion: Double
    public var revNumber: UInt32

    init(c: rm_orbit_tle) {
        var name = c.designator
        satnum = c.satnum
        classification = c.classification
        designator = withUnsafeBytes(of: &name) { Array($0) }
        epochYear = c.epoch_year
        epochDay = c.epoch_day
        ndot = c.ndot
        nddot = c.nddot
        bstar = c.bstar
        ephemerisType = c.ephemeris_type
        elementNumber = c.element_number
        inclination = c.inclination
        raan = c.raan
        eccentricity = c.eccentricity
        argPerigee = c.arg_perigee
        meanAnomaly = c.mean_anomaly
        meanMotion = c.mean_motion
        revNumber = c.rev_number
    }

    func toC() throws -> rm_orbit_tle {
        try requireCount(designator, 8, "designator")
        var c = rm_orbit_tle()
        c.satnum = satnum
        c.classification = classification
        withUnsafeMutableBytes(of: &c.designator) { buffer in
            for index in 0..<8 { buffer[index] = designator[index] }
        }
        c.epoch_year = epochYear
        c.epoch_day = epochDay
        c.ndot = ndot
        c.nddot = nddot
        c.bstar = bstar
        c.ephemeris_type = ephemerisType
        c.element_number = elementNumber
        c.inclination = inclination
        c.raan = raan
        c.eccentricity = eccentricity
        c.arg_perigee = argPerigee
        c.mean_anomaly = meanAnomaly
        c.mean_motion = meanMotion
        c.rev_number = revNumber
        return c
    }
}

/// The state of an SGP4 model, made by `sgp4Init`.
public struct Sgp4Model: Sendable, Equatable {
    var words: [UInt64]

    init(c: rm_orbit_sgp4) {
        words = withUnsafeBytes(of: c) { Array($0.bindMemory(to: UInt64.self)) }
    }

    func toC() -> rm_orbit_sgp4 {
        var c = rm_orbit_sgp4()
        words.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

private func withText<R>(_ text: String, _ body: (UnsafePointer<CChar>?, UInt64) -> R) -> R {
    let bytes = Array(text.utf8CString.dropLast())
    return bytes.withUnsafeBufferPointer { body($0.baseAddress, UInt64($0.count)) }
}

/// The check digit of a line of a two-line element set.
public func tleChecksum(line: String) throws -> UInt8 {
    var detail = rm_orbit_error_detail()
    var out: UInt8 = 0
    let status = withText(line) { pointer, length in
        rm_orbit_tle_checksum(pointer, length, &out, &detail)
    }
    try checkStatus(status, detail)
    return out
}

/// Reads the two lines of a two-line element set.
public func parseTle(line1: String, line2: String) throws -> Tle {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_tle()
    let status = withText(line1) { first, firstLength in
        withText(line2) { second, secondLength in
            rm_orbit_parse_tle(first, firstLength, second, secondLength, &out, &detail)
        }
    }
    try checkStatus(status, detail)
    return Tle(c: out)
}

/// Makes an SGP4 model from a two-line element set.
public func sgp4Init(tle: Tle, gravity: Gravity = .wgs72) throws -> Sgp4Model {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_sgp4()
    var raw = try tle.toC()
    let status = rm_orbit_sgp4_init(&raw, gravity.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return Sgp4Model(c: out)
}

/// The position and velocity (km, km/s) of a model at a time in minutes after the epoch.
public func sgp4Propagate(model: Sgp4Model, minutes: Double) throws -> State {
    var detail = rm_orbit_error_detail()
    var out = rm_orbit_state()
    var raw = model.toC()
    let status = rm_orbit_sgp4_propagate(&raw, minutes, &out, &detail)
    try checkStatus(status, detail)
    return State(c: out)
}
