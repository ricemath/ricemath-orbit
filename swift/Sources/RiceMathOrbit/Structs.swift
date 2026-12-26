// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathOrbit

public struct Vector: Sendable, Equatable {
    public var v: [Double]

    public init(v: [Double]) {
        self.v = v
    }

    init(c: rm_orbit_vector) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.v = Array(raw[0..<3])
    }

    func toC() throws -> rm_orbit_vector {
        try requireCount(v, 3, "v")
        var raw: [Double] = []
        raw.append(contentsOf: v)
        var c = rm_orbit_vector()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 3 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.v = Array(raw[0..<3])
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "v": v.map { Double($0) },
        ]
    }
}

public struct VectorF32: Sendable, Equatable {
    public var v: [Float]

    public init(v: [Float]) {
        self.v = v
    }

    init(c: rm_orbit_vector_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.v = Array(raw[0..<3])
    }

    func toC() throws -> rm_orbit_vector_f32 {
        try requireCount(v, 3, "v")
        var raw: [Float] = []
        raw.append(contentsOf: v)
        var c = rm_orbit_vector_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 3 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.v = Array(raw[0..<3])
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "v": v.map { Double($0) },
        ]
    }
}

public struct Pair: Sendable, Equatable {
    public var axis: Double
    public var time: Double

    public init(axis: Double, time: Double) {
        self.axis = axis
        self.time = time
    }

    init(c: rm_orbit_pair) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.axis = raw[0]
        self.time = raw[1]
    }

    func toC() throws -> rm_orbit_pair {
        var raw: [Double] = []
        raw.append(axis)
        raw.append(time)
        var c = rm_orbit_pair()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 2 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.axis = raw[0]
        self.time = raw[1]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "axis": [Double(axis)],
            "time": [Double(time)],
        ]
    }
}

public struct PairF32: Sendable, Equatable {
    public var axis: Float
    public var time: Float

    public init(axis: Float, time: Float) {
        self.axis = axis
        self.time = time
    }

    init(c: rm_orbit_pair_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.axis = raw[0]
        self.time = raw[1]
    }

    func toC() throws -> rm_orbit_pair_f32 {
        var raw: [Float] = []
        raw.append(axis)
        raw.append(time)
        var c = rm_orbit_pair_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 2 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.axis = raw[0]
        self.time = raw[1]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "axis": [Double(axis)],
            "time": [Double(time)],
        ]
    }
}

public struct Delaunay: Sendable, Equatable {
    public var bigL: Double
    public var bigG: Double
    public var bigH: Double
    public var l: Double
    public var g: Double
    public var h: Double

    public init(bigL: Double, bigG: Double, bigH: Double, l: Double, g: Double, h: Double) {
        self.bigL = bigL
        self.bigG = bigG
        self.bigH = bigH
        self.l = l
        self.g = g
        self.h = h
    }

    init(c: rm_orbit_delaunay) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.bigL = raw[0]
        self.bigG = raw[1]
        self.bigH = raw[2]
        self.l = raw[3]
        self.g = raw[4]
        self.h = raw[5]
    }

    func toC() throws -> rm_orbit_delaunay {
        var raw: [Double] = []
        raw.append(bigL)
        raw.append(bigG)
        raw.append(bigH)
        raw.append(l)
        raw.append(g)
        raw.append(h)
        var c = rm_orbit_delaunay()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 6 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.bigL = raw[0]
        self.bigG = raw[1]
        self.bigH = raw[2]
        self.l = raw[3]
        self.g = raw[4]
        self.h = raw[5]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "big_l": [Double(bigL)],
            "big_g": [Double(bigG)],
            "big_h": [Double(bigH)],
            "l": [Double(l)],
            "g": [Double(g)],
            "h": [Double(h)],
        ]
    }
}

public struct DelaunayF32: Sendable, Equatable {
    public var bigL: Float
    public var bigG: Float
    public var bigH: Float
    public var l: Float
    public var g: Float
    public var h: Float

    public init(bigL: Float, bigG: Float, bigH: Float, l: Float, g: Float, h: Float) {
        self.bigL = bigL
        self.bigG = bigG
        self.bigH = bigH
        self.l = l
        self.g = g
        self.h = h
    }

    init(c: rm_orbit_delaunay_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.bigL = raw[0]
        self.bigG = raw[1]
        self.bigH = raw[2]
        self.l = raw[3]
        self.g = raw[4]
        self.h = raw[5]
    }

    func toC() throws -> rm_orbit_delaunay_f32 {
        var raw: [Float] = []
        raw.append(bigL)
        raw.append(bigG)
        raw.append(bigH)
        raw.append(l)
        raw.append(g)
        raw.append(h)
        var c = rm_orbit_delaunay_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 6 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.bigL = raw[0]
        self.bigG = raw[1]
        self.bigH = raw[2]
        self.l = raw[3]
        self.g = raw[4]
        self.h = raw[5]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "big_l": [Double(bigL)],
            "big_g": [Double(bigG)],
            "big_h": [Double(bigH)],
            "l": [Double(l)],
            "g": [Double(g)],
            "h": [Double(h)],
        ]
    }
}

public struct State: Sendable, Equatable {
    public var r: [Double]
    public var v: [Double]

    public init(r: [Double], v: [Double]) {
        self.r = r
        self.v = v
    }

    init(c: rm_orbit_state) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.r = Array(raw[0..<3])
        self.v = Array(raw[3..<6])
    }

    func toC() throws -> rm_orbit_state {
        try requireCount(r, 3, "r")
        try requireCount(v, 3, "v")
        var raw: [Double] = []
        raw.append(contentsOf: r)
        raw.append(contentsOf: v)
        var c = rm_orbit_state()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 6 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.r = Array(raw[0..<3])
        self.v = Array(raw[3..<6])
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "r": r.map { Double($0) },
            "v": v.map { Double($0) },
        ]
    }
}

public struct StateF32: Sendable, Equatable {
    public var r: [Float]
    public var v: [Float]

    public init(r: [Float], v: [Float]) {
        self.r = r
        self.v = v
    }

    init(c: rm_orbit_state_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.r = Array(raw[0..<3])
        self.v = Array(raw[3..<6])
    }

    func toC() throws -> rm_orbit_state_f32 {
        try requireCount(r, 3, "r")
        try requireCount(v, 3, "v")
        var raw: [Float] = []
        raw.append(contentsOf: r)
        raw.append(contentsOf: v)
        var c = rm_orbit_state_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 6 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.r = Array(raw[0..<3])
        self.v = Array(raw[3..<6])
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "r": r.map { Double($0) },
            "v": v.map { Double($0) },
        ]
    }
}

public struct Classical: Sendable, Equatable {
    public var p: Double
    public var e: Double
    public var i: Double
    public var raan: Double
    public var argp: Double
    public var nu: Double

    public init(p: Double, e: Double, i: Double, raan: Double, argp: Double, nu: Double) {
        self.p = p
        self.e = e
        self.i = i
        self.raan = raan
        self.argp = argp
        self.nu = nu
    }

    init(c: rm_orbit_classical) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.p = raw[0]
        self.e = raw[1]
        self.i = raw[2]
        self.raan = raw[3]
        self.argp = raw[4]
        self.nu = raw[5]
    }

    func toC() throws -> rm_orbit_classical {
        var raw: [Double] = []
        raw.append(p)
        raw.append(e)
        raw.append(i)
        raw.append(raan)
        raw.append(argp)
        raw.append(nu)
        var c = rm_orbit_classical()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 6 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.p = raw[0]
        self.e = raw[1]
        self.i = raw[2]
        self.raan = raw[3]
        self.argp = raw[4]
        self.nu = raw[5]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "p": [Double(p)],
            "e": [Double(e)],
            "i": [Double(i)],
            "raan": [Double(raan)],
            "argp": [Double(argp)],
            "nu": [Double(nu)],
        ]
    }
}

public struct ClassicalF32: Sendable, Equatable {
    public var p: Float
    public var e: Float
    public var i: Float
    public var raan: Float
    public var argp: Float
    public var nu: Float

    public init(p: Float, e: Float, i: Float, raan: Float, argp: Float, nu: Float) {
        self.p = p
        self.e = e
        self.i = i
        self.raan = raan
        self.argp = argp
        self.nu = nu
    }

    init(c: rm_orbit_classical_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.p = raw[0]
        self.e = raw[1]
        self.i = raw[2]
        self.raan = raw[3]
        self.argp = raw[4]
        self.nu = raw[5]
    }

    func toC() throws -> rm_orbit_classical_f32 {
        var raw: [Float] = []
        raw.append(p)
        raw.append(e)
        raw.append(i)
        raw.append(raan)
        raw.append(argp)
        raw.append(nu)
        var c = rm_orbit_classical_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 6 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.p = raw[0]
        self.e = raw[1]
        self.i = raw[2]
        self.raan = raw[3]
        self.argp = raw[4]
        self.nu = raw[5]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "p": [Double(p)],
            "e": [Double(e)],
            "i": [Double(i)],
            "raan": [Double(raan)],
            "argp": [Double(argp)],
            "nu": [Double(nu)],
        ]
    }
}

public struct Equinoctial: Sendable, Equatable {
    public var p: Double
    public var f: Double
    public var g: Double
    public var h: Double
    public var k: Double
    public var l: Double

    public init(p: Double, f: Double, g: Double, h: Double, k: Double, l: Double) {
        self.p = p
        self.f = f
        self.g = g
        self.h = h
        self.k = k
        self.l = l
    }

    init(c: rm_orbit_equinoctial) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.p = raw[0]
        self.f = raw[1]
        self.g = raw[2]
        self.h = raw[3]
        self.k = raw[4]
        self.l = raw[5]
    }

    func toC() throws -> rm_orbit_equinoctial {
        var raw: [Double] = []
        raw.append(p)
        raw.append(f)
        raw.append(g)
        raw.append(h)
        raw.append(k)
        raw.append(l)
        var c = rm_orbit_equinoctial()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 6 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.p = raw[0]
        self.f = raw[1]
        self.g = raw[2]
        self.h = raw[3]
        self.k = raw[4]
        self.l = raw[5]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "p": [Double(p)],
            "f": [Double(f)],
            "g": [Double(g)],
            "h": [Double(h)],
            "k": [Double(k)],
            "l": [Double(l)],
        ]
    }
}

public struct EquinoctialF32: Sendable, Equatable {
    public var p: Float
    public var f: Float
    public var g: Float
    public var h: Float
    public var k: Float
    public var l: Float

    public init(p: Float, f: Float, g: Float, h: Float, k: Float, l: Float) {
        self.p = p
        self.f = f
        self.g = g
        self.h = h
        self.k = k
        self.l = l
    }

    init(c: rm_orbit_equinoctial_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.p = raw[0]
        self.f = raw[1]
        self.g = raw[2]
        self.h = raw[3]
        self.k = raw[4]
        self.l = raw[5]
    }

    func toC() throws -> rm_orbit_equinoctial_f32 {
        var raw: [Float] = []
        raw.append(p)
        raw.append(f)
        raw.append(g)
        raw.append(h)
        raw.append(k)
        raw.append(l)
        var c = rm_orbit_equinoctial_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 6 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.p = raw[0]
        self.f = raw[1]
        self.g = raw[2]
        self.h = raw[3]
        self.k = raw[4]
        self.l = raw[5]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "p": [Double(p)],
            "f": [Double(f)],
            "g": [Double(g)],
            "h": [Double(h)],
            "k": [Double(k)],
            "l": [Double(l)],
        ]
    }
}

public struct LambertResult: Sendable, Equatable {
    public var v1: [Double]
    public var v2: [Double]

    public init(v1: [Double], v2: [Double]) {
        self.v1 = v1
        self.v2 = v2
    }

    init(c: rm_orbit_lambert_result) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.v1 = Array(raw[0..<3])
        self.v2 = Array(raw[3..<6])
    }

    func toC() throws -> rm_orbit_lambert_result {
        try requireCount(v1, 3, "v1")
        try requireCount(v2, 3, "v2")
        var raw: [Double] = []
        raw.append(contentsOf: v1)
        raw.append(contentsOf: v2)
        var c = rm_orbit_lambert_result()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 6 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.v1 = Array(raw[0..<3])
        self.v2 = Array(raw[3..<6])
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "v1": v1.map { Double($0) },
            "v2": v2.map { Double($0) },
        ]
    }
}

public struct LambertResultF32: Sendable, Equatable {
    public var v1: [Float]
    public var v2: [Float]

    public init(v1: [Float], v2: [Float]) {
        self.v1 = v1
        self.v2 = v2
    }

    init(c: rm_orbit_lambert_result_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.v1 = Array(raw[0..<3])
        self.v2 = Array(raw[3..<6])
    }

    func toC() throws -> rm_orbit_lambert_result_f32 {
        try requireCount(v1, 3, "v1")
        try requireCount(v2, 3, "v2")
        var raw: [Float] = []
        raw.append(contentsOf: v1)
        raw.append(contentsOf: v2)
        var c = rm_orbit_lambert_result_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 6 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.v1 = Array(raw[0..<3])
        self.v2 = Array(raw[3..<6])
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "v1": v1.map { Double($0) },
            "v2": v2.map { Double($0) },
        ]
    }
}

public struct HohmannResult: Sendable, Equatable {
    public var dv1: Double
    public var dv2: Double
    public var tof: Double

    public init(dv1: Double, dv2: Double, tof: Double) {
        self.dv1 = dv1
        self.dv2 = dv2
        self.tof = tof
    }

    init(c: rm_orbit_hohmann_result) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.dv1 = raw[0]
        self.dv2 = raw[1]
        self.tof = raw[2]
    }

    func toC() throws -> rm_orbit_hohmann_result {
        var raw: [Double] = []
        raw.append(dv1)
        raw.append(dv2)
        raw.append(tof)
        var c = rm_orbit_hohmann_result()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 3 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.dv1 = raw[0]
        self.dv2 = raw[1]
        self.tof = raw[2]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "dv1": [Double(dv1)],
            "dv2": [Double(dv2)],
            "tof": [Double(tof)],
        ]
    }
}

public struct HohmannResultF32: Sendable, Equatable {
    public var dv1: Float
    public var dv2: Float
    public var tof: Float

    public init(dv1: Float, dv2: Float, tof: Float) {
        self.dv1 = dv1
        self.dv2 = dv2
        self.tof = tof
    }

    init(c: rm_orbit_hohmann_result_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.dv1 = raw[0]
        self.dv2 = raw[1]
        self.tof = raw[2]
    }

    func toC() throws -> rm_orbit_hohmann_result_f32 {
        var raw: [Float] = []
        raw.append(dv1)
        raw.append(dv2)
        raw.append(tof)
        var c = rm_orbit_hohmann_result_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 3 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.dv1 = raw[0]
        self.dv2 = raw[1]
        self.tof = raw[2]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "dv1": [Double(dv1)],
            "dv2": [Double(dv2)],
            "tof": [Double(tof)],
        ]
    }
}

public struct BiellipticResult: Sendable, Equatable {
    public var dv1: Double
    public var dv2: Double
    public var dv3: Double
    public var tof: Double

    public init(dv1: Double, dv2: Double, dv3: Double, tof: Double) {
        self.dv1 = dv1
        self.dv2 = dv2
        self.dv3 = dv3
        self.tof = tof
    }

    init(c: rm_orbit_bielliptic_result) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.dv1 = raw[0]
        self.dv2 = raw[1]
        self.dv3 = raw[2]
        self.tof = raw[3]
    }

    func toC() throws -> rm_orbit_bielliptic_result {
        var raw: [Double] = []
        raw.append(dv1)
        raw.append(dv2)
        raw.append(dv3)
        raw.append(tof)
        var c = rm_orbit_bielliptic_result()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 4 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.dv1 = raw[0]
        self.dv2 = raw[1]
        self.dv3 = raw[2]
        self.tof = raw[3]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "dv1": [Double(dv1)],
            "dv2": [Double(dv2)],
            "dv3": [Double(dv3)],
            "tof": [Double(tof)],
        ]
    }
}

public struct BiellipticResultF32: Sendable, Equatable {
    public var dv1: Float
    public var dv2: Float
    public var dv3: Float
    public var tof: Float

    public init(dv1: Float, dv2: Float, dv3: Float, tof: Float) {
        self.dv1 = dv1
        self.dv2 = dv2
        self.dv3 = dv3
        self.tof = tof
    }

    init(c: rm_orbit_bielliptic_result_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.dv1 = raw[0]
        self.dv2 = raw[1]
        self.dv3 = raw[2]
        self.tof = raw[3]
    }

    func toC() throws -> rm_orbit_bielliptic_result_f32 {
        var raw: [Float] = []
        raw.append(dv1)
        raw.append(dv2)
        raw.append(dv3)
        raw.append(tof)
        var c = rm_orbit_bielliptic_result_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 4 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.dv1 = raw[0]
        self.dv2 = raw[1]
        self.dv3 = raw[2]
        self.tof = raw[3]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "dv1": [Double(dv1)],
            "dv2": [Double(dv2)],
            "dv3": [Double(dv3)],
            "tof": [Double(tof)],
        ]
    }
}

public struct J2RatesResult: Sendable, Equatable {
    public var raanDot: Double
    public var argpDot: Double
    public var meanAnomalyDot: Double

    public init(raanDot: Double, argpDot: Double, meanAnomalyDot: Double) {
        self.raanDot = raanDot
        self.argpDot = argpDot
        self.meanAnomalyDot = meanAnomalyDot
    }

    init(c: rm_orbit_j2_rates_result) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.raanDot = raw[0]
        self.argpDot = raw[1]
        self.meanAnomalyDot = raw[2]
    }

    func toC() throws -> rm_orbit_j2_rates_result {
        var raw: [Double] = []
        raw.append(raanDot)
        raw.append(argpDot)
        raw.append(meanAnomalyDot)
        var c = rm_orbit_j2_rates_result()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 3 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.raanDot = raw[0]
        self.argpDot = raw[1]
        self.meanAnomalyDot = raw[2]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "raan_dot": [Double(raanDot)],
            "argp_dot": [Double(argpDot)],
            "mean_anomaly_dot": [Double(meanAnomalyDot)],
        ]
    }
}

public struct J2RatesResultF32: Sendable, Equatable {
    public var raanDot: Float
    public var argpDot: Float
    public var meanAnomalyDot: Float

    public init(raanDot: Float, argpDot: Float, meanAnomalyDot: Float) {
        self.raanDot = raanDot
        self.argpDot = argpDot
        self.meanAnomalyDot = meanAnomalyDot
    }

    init(c: rm_orbit_j2_rates_result_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.raanDot = raw[0]
        self.argpDot = raw[1]
        self.meanAnomalyDot = raw[2]
    }

    func toC() throws -> rm_orbit_j2_rates_result_f32 {
        var raw: [Float] = []
        raw.append(raanDot)
        raw.append(argpDot)
        raw.append(meanAnomalyDot)
        var c = rm_orbit_j2_rates_result_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 3 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.raanDot = raw[0]
        self.argpDot = raw[1]
        self.meanAnomalyDot = raw[2]
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "raan_dot": [Double(raanDot)],
            "argp_dot": [Double(argpDot)],
            "mean_anomaly_dot": [Double(meanAnomalyDot)],
        ]
    }
}

public struct Lagrange: Sendable, Equatable {
    public var l1: [Double]
    public var l2: [Double]
    public var l3: [Double]
    public var l4: [Double]
    public var l5: [Double]

    public init(l1: [Double], l2: [Double], l3: [Double], l4: [Double], l5: [Double]) {
        self.l1 = l1
        self.l2 = l2
        self.l3 = l3
        self.l4 = l4
        self.l5 = l5
    }

    init(c: rm_orbit_lagrange) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.l1 = Array(raw[0..<3])
        self.l2 = Array(raw[3..<6])
        self.l3 = Array(raw[6..<9])
        self.l4 = Array(raw[9..<12])
        self.l5 = Array(raw[12..<15])
    }

    func toC() throws -> rm_orbit_lagrange {
        try requireCount(l1, 3, "l1")
        try requireCount(l2, 3, "l2")
        try requireCount(l3, 3, "l3")
        try requireCount(l4, 3, "l4")
        try requireCount(l5, 3, "l5")
        var raw: [Double] = []
        raw.append(contentsOf: l1)
        raw.append(contentsOf: l2)
        raw.append(contentsOf: l3)
        raw.append(contentsOf: l4)
        raw.append(contentsOf: l5)
        var c = rm_orbit_lagrange()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 15 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.l1 = Array(raw[0..<3])
        self.l2 = Array(raw[3..<6])
        self.l3 = Array(raw[6..<9])
        self.l4 = Array(raw[9..<12])
        self.l5 = Array(raw[12..<15])
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "l1": l1.map { Double($0) },
            "l2": l2.map { Double($0) },
            "l3": l3.map { Double($0) },
            "l4": l4.map { Double($0) },
            "l5": l5.map { Double($0) },
        ]
    }
}

public struct LagrangeF32: Sendable, Equatable {
    public var l1: [Float]
    public var l2: [Float]
    public var l3: [Float]
    public var l4: [Float]
    public var l5: [Float]

    public init(l1: [Float], l2: [Float], l3: [Float], l4: [Float], l5: [Float]) {
        self.l1 = l1
        self.l2 = l2
        self.l3 = l3
        self.l4 = l4
        self.l5 = l5
    }

    init(c: rm_orbit_lagrange_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.l1 = Array(raw[0..<3])
        self.l2 = Array(raw[3..<6])
        self.l3 = Array(raw[6..<9])
        self.l4 = Array(raw[9..<12])
        self.l5 = Array(raw[12..<15])
    }

    func toC() throws -> rm_orbit_lagrange_f32 {
        try requireCount(l1, 3, "l1")
        try requireCount(l2, 3, "l2")
        try requireCount(l3, 3, "l3")
        try requireCount(l4, 3, "l4")
        try requireCount(l5, 3, "l5")
        var raw: [Float] = []
        raw.append(contentsOf: l1)
        raw.append(contentsOf: l2)
        raw.append(contentsOf: l3)
        raw.append(contentsOf: l4)
        raw.append(contentsOf: l5)
        var c = rm_orbit_lagrange_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 15 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.l1 = Array(raw[0..<3])
        self.l2 = Array(raw[3..<6])
        self.l3 = Array(raw[6..<9])
        self.l4 = Array(raw[9..<12])
        self.l5 = Array(raw[12..<15])
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "l1": l1.map { Double($0) },
            "l2": l2.map { Double($0) },
            "l3": l3.map { Double($0) },
            "l4": l4.map { Double($0) },
            "l5": l5.map { Double($0) },
        ]
    }
}

public struct Matrix6: Sendable, Equatable {
    public var m: [Double]

    public init(m: [Double]) {
        self.m = m
    }

    init(c: rm_orbit_matrix6) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Double.self)) }
        self.m = Array(raw[0..<36])
    }

    func toC() throws -> rm_orbit_matrix6 {
        try requireCount(m, 36, "m")
        var raw: [Double] = []
        raw.append(contentsOf: m)
        var c = rm_orbit_matrix6()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 36 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Double] = flat.map { Double($0) }
        self.m = Array(raw[0..<36])
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "m": m.map { Double($0) },
        ]
    }
}

public struct Matrix6F32: Sendable, Equatable {
    public var m: [Float]

    public init(m: [Float]) {
        self.m = m
    }

    init(c: rm_orbit_matrix6_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: Float.self)) }
        self.m = Array(raw[0..<36])
    }

    func toC() throws -> rm_orbit_matrix6_f32 {
        try requireCount(m, 36, "m")
        var raw: [Float] = []
        raw.append(contentsOf: m)
        var c = rm_orbit_matrix6_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }

    /// Reads the 36 numbers of the fields in order.
    public init(flat: [Double]) {
        let raw: [Float] = flat.map { Float($0) }
        self.m = Array(raw[0..<36])
    }

    /// The numbers of each field, by the C name of the field.
    public var fieldValues: [String: [Double]] {
        [
            "m": m.map { Double($0) },
        ]
    }
}

public struct ClassicalU: Sendable, Equatable {
    public var p: Measured
    public var e: Measured
    public var i: Measured
    public var raan: Measured
    public var argp: Measured
    public var nu: Measured

    public init(p: Measured, e: Measured, i: Measured, raan: Measured, argp: Measured, nu: Measured) {
        self.p = p
        self.e = e
        self.i = i
        self.raan = raan
        self.argp = argp
        self.nu = nu
    }

    init(c: rm_orbit_classical_u) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured.self)) }
        self.p = Measured(c: raw[0])
        self.e = Measured(c: raw[1])
        self.i = Measured(c: raw[2])
        self.raan = Measured(c: raw[3])
        self.argp = Measured(c: raw[4])
        self.nu = Measured(c: raw[5])
    }

    func toC() throws -> rm_orbit_classical_u {
        var raw: [rm_measured] = []
        raw.append(p.c)
        raw.append(e.c)
        raw.append(i.c)
        raw.append(raan.c)
        raw.append(argp.c)
        raw.append(nu.c)
        var c = rm_orbit_classical_u()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct EquinoctialU: Sendable, Equatable {
    public var p: Measured
    public var f: Measured
    public var g: Measured
    public var h: Measured
    public var k: Measured
    public var l: Measured

    public init(p: Measured, f: Measured, g: Measured, h: Measured, k: Measured, l: Measured) {
        self.p = p
        self.f = f
        self.g = g
        self.h = h
        self.k = k
        self.l = l
    }

    init(c: rm_orbit_equinoctial_u) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured.self)) }
        self.p = Measured(c: raw[0])
        self.f = Measured(c: raw[1])
        self.g = Measured(c: raw[2])
        self.h = Measured(c: raw[3])
        self.k = Measured(c: raw[4])
        self.l = Measured(c: raw[5])
    }

    func toC() throws -> rm_orbit_equinoctial_u {
        var raw: [rm_measured] = []
        raw.append(p.c)
        raw.append(f.c)
        raw.append(g.c)
        raw.append(h.c)
        raw.append(k.c)
        raw.append(l.c)
        var c = rm_orbit_equinoctial_u()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct DelaunayU: Sendable, Equatable {
    public var bigL: Measured
    public var bigG: Measured
    public var bigH: Measured
    public var l: Measured
    public var g: Measured
    public var h: Measured

    public init(bigL: Measured, bigG: Measured, bigH: Measured, l: Measured, g: Measured, h: Measured) {
        self.bigL = bigL
        self.bigG = bigG
        self.bigH = bigH
        self.l = l
        self.g = g
        self.h = h
    }

    init(c: rm_orbit_delaunay_u) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured.self)) }
        self.bigL = Measured(c: raw[0])
        self.bigG = Measured(c: raw[1])
        self.bigH = Measured(c: raw[2])
        self.l = Measured(c: raw[3])
        self.g = Measured(c: raw[4])
        self.h = Measured(c: raw[5])
    }

    func toC() throws -> rm_orbit_delaunay_u {
        var raw: [rm_measured] = []
        raw.append(bigL.c)
        raw.append(bigG.c)
        raw.append(bigH.c)
        raw.append(l.c)
        raw.append(g.c)
        raw.append(h.c)
        var c = rm_orbit_delaunay_u()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct StateOutU: Sendable, Equatable {
    public var r: [MeasuredOut]
    public var v: [MeasuredOut]

    public init(r: [MeasuredOut], v: [MeasuredOut]) {
        self.r = r
        self.v = v
    }

    init(c: rm_orbit_state_out_u) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out.self)) }
        self.r = raw[0..<3].map { MeasuredOut(c: $0) }
        self.v = raw[3..<6].map { MeasuredOut(c: $0) }
    }

    func toC() throws -> rm_orbit_state_out_u {
        try requireCount(r, 3, "r")
        try requireCount(v, 3, "v")
        var raw: [rm_measured_out] = []
        raw.append(contentsOf: r.map { $0.c })
        raw.append(contentsOf: v.map { $0.c })
        var c = rm_orbit_state_out_u()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct ClassicalOutU: Sendable, Equatable {
    public var p: MeasuredOut
    public var e: MeasuredOut
    public var i: MeasuredOut
    public var raan: MeasuredOut
    public var argp: MeasuredOut
    public var nu: MeasuredOut

    public init(p: MeasuredOut, e: MeasuredOut, i: MeasuredOut, raan: MeasuredOut, argp: MeasuredOut, nu: MeasuredOut) {
        self.p = p
        self.e = e
        self.i = i
        self.raan = raan
        self.argp = argp
        self.nu = nu
    }

    init(c: rm_orbit_classical_out_u) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out.self)) }
        self.p = MeasuredOut(c: raw[0])
        self.e = MeasuredOut(c: raw[1])
        self.i = MeasuredOut(c: raw[2])
        self.raan = MeasuredOut(c: raw[3])
        self.argp = MeasuredOut(c: raw[4])
        self.nu = MeasuredOut(c: raw[5])
    }

    func toC() throws -> rm_orbit_classical_out_u {
        var raw: [rm_measured_out] = []
        raw.append(p.c)
        raw.append(e.c)
        raw.append(i.c)
        raw.append(raan.c)
        raw.append(argp.c)
        raw.append(nu.c)
        var c = rm_orbit_classical_out_u()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct DelaunayOutU: Sendable, Equatable {
    public var bigL: MeasuredOut
    public var bigG: MeasuredOut
    public var bigH: MeasuredOut
    public var l: MeasuredOut
    public var g: MeasuredOut
    public var h: MeasuredOut

    public init(bigL: MeasuredOut, bigG: MeasuredOut, bigH: MeasuredOut, l: MeasuredOut, g: MeasuredOut, h: MeasuredOut) {
        self.bigL = bigL
        self.bigG = bigG
        self.bigH = bigH
        self.l = l
        self.g = g
        self.h = h
    }

    init(c: rm_orbit_delaunay_out_u) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out.self)) }
        self.bigL = MeasuredOut(c: raw[0])
        self.bigG = MeasuredOut(c: raw[1])
        self.bigH = MeasuredOut(c: raw[2])
        self.l = MeasuredOut(c: raw[3])
        self.g = MeasuredOut(c: raw[4])
        self.h = MeasuredOut(c: raw[5])
    }

    func toC() throws -> rm_orbit_delaunay_out_u {
        var raw: [rm_measured_out] = []
        raw.append(bigL.c)
        raw.append(bigG.c)
        raw.append(bigH.c)
        raw.append(l.c)
        raw.append(g.c)
        raw.append(h.c)
        var c = rm_orbit_delaunay_out_u()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct EquinoctialOutU: Sendable, Equatable {
    public var p: MeasuredOut
    public var f: MeasuredOut
    public var g: MeasuredOut
    public var h: MeasuredOut
    public var k: MeasuredOut
    public var l: MeasuredOut

    public init(p: MeasuredOut, f: MeasuredOut, g: MeasuredOut, h: MeasuredOut, k: MeasuredOut, l: MeasuredOut) {
        self.p = p
        self.f = f
        self.g = g
        self.h = h
        self.k = k
        self.l = l
    }

    init(c: rm_orbit_equinoctial_out_u) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out.self)) }
        self.p = MeasuredOut(c: raw[0])
        self.f = MeasuredOut(c: raw[1])
        self.g = MeasuredOut(c: raw[2])
        self.h = MeasuredOut(c: raw[3])
        self.k = MeasuredOut(c: raw[4])
        self.l = MeasuredOut(c: raw[5])
    }

    func toC() throws -> rm_orbit_equinoctial_out_u {
        var raw: [rm_measured_out] = []
        raw.append(p.c)
        raw.append(f.c)
        raw.append(g.c)
        raw.append(h.c)
        raw.append(k.c)
        raw.append(l.c)
        var c = rm_orbit_equinoctial_out_u()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct HohmannResultU: Sendable, Equatable {
    public var dv1: MeasuredOut
    public var dv2: MeasuredOut
    public var tof: MeasuredOut

    public init(dv1: MeasuredOut, dv2: MeasuredOut, tof: MeasuredOut) {
        self.dv1 = dv1
        self.dv2 = dv2
        self.tof = tof
    }

    init(c: rm_orbit_hohmann_result_u) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out.self)) }
        self.dv1 = MeasuredOut(c: raw[0])
        self.dv2 = MeasuredOut(c: raw[1])
        self.tof = MeasuredOut(c: raw[2])
    }

    func toC() throws -> rm_orbit_hohmann_result_u {
        var raw: [rm_measured_out] = []
        raw.append(dv1.c)
        raw.append(dv2.c)
        raw.append(tof.c)
        var c = rm_orbit_hohmann_result_u()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct BiellipticResultU: Sendable, Equatable {
    public var dv1: MeasuredOut
    public var dv2: MeasuredOut
    public var dv3: MeasuredOut
    public var tof: MeasuredOut

    public init(dv1: MeasuredOut, dv2: MeasuredOut, dv3: MeasuredOut, tof: MeasuredOut) {
        self.dv1 = dv1
        self.dv2 = dv2
        self.dv3 = dv3
        self.tof = tof
    }

    init(c: rm_orbit_bielliptic_result_u) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out.self)) }
        self.dv1 = MeasuredOut(c: raw[0])
        self.dv2 = MeasuredOut(c: raw[1])
        self.dv3 = MeasuredOut(c: raw[2])
        self.tof = MeasuredOut(c: raw[3])
    }

    func toC() throws -> rm_orbit_bielliptic_result_u {
        var raw: [rm_measured_out] = []
        raw.append(dv1.c)
        raw.append(dv2.c)
        raw.append(dv3.c)
        raw.append(tof.c)
        var c = rm_orbit_bielliptic_result_u()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct J2RatesResultU: Sendable, Equatable {
    public var raanDot: MeasuredOut
    public var argpDot: MeasuredOut
    public var meanAnomalyDot: MeasuredOut

    public init(raanDot: MeasuredOut, argpDot: MeasuredOut, meanAnomalyDot: MeasuredOut) {
        self.raanDot = raanDot
        self.argpDot = argpDot
        self.meanAnomalyDot = meanAnomalyDot
    }

    init(c: rm_orbit_j2_rates_result_u) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out.self)) }
        self.raanDot = MeasuredOut(c: raw[0])
        self.argpDot = MeasuredOut(c: raw[1])
        self.meanAnomalyDot = MeasuredOut(c: raw[2])
    }

    func toC() throws -> rm_orbit_j2_rates_result_u {
        var raw: [rm_measured_out] = []
        raw.append(raanDot.c)
        raw.append(argpDot.c)
        raw.append(meanAnomalyDot.c)
        var c = rm_orbit_j2_rates_result_u()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct ClassicalUF32: Sendable, Equatable {
    public var p: MeasuredF32
    public var e: MeasuredF32
    public var i: MeasuredF32
    public var raan: MeasuredF32
    public var argp: MeasuredF32
    public var nu: MeasuredF32

    public init(p: MeasuredF32, e: MeasuredF32, i: MeasuredF32, raan: MeasuredF32, argp: MeasuredF32, nu: MeasuredF32) {
        self.p = p
        self.e = e
        self.i = i
        self.raan = raan
        self.argp = argp
        self.nu = nu
    }

    init(c: rm_orbit_classical_u_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_f32.self)) }
        self.p = MeasuredF32(c: raw[0])
        self.e = MeasuredF32(c: raw[1])
        self.i = MeasuredF32(c: raw[2])
        self.raan = MeasuredF32(c: raw[3])
        self.argp = MeasuredF32(c: raw[4])
        self.nu = MeasuredF32(c: raw[5])
    }

    func toC() throws -> rm_orbit_classical_u_f32 {
        var raw: [rm_measured_f32] = []
        raw.append(p.c)
        raw.append(e.c)
        raw.append(i.c)
        raw.append(raan.c)
        raw.append(argp.c)
        raw.append(nu.c)
        var c = rm_orbit_classical_u_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct EquinoctialUF32: Sendable, Equatable {
    public var p: MeasuredF32
    public var f: MeasuredF32
    public var g: MeasuredF32
    public var h: MeasuredF32
    public var k: MeasuredF32
    public var l: MeasuredF32

    public init(p: MeasuredF32, f: MeasuredF32, g: MeasuredF32, h: MeasuredF32, k: MeasuredF32, l: MeasuredF32) {
        self.p = p
        self.f = f
        self.g = g
        self.h = h
        self.k = k
        self.l = l
    }

    init(c: rm_orbit_equinoctial_u_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_f32.self)) }
        self.p = MeasuredF32(c: raw[0])
        self.f = MeasuredF32(c: raw[1])
        self.g = MeasuredF32(c: raw[2])
        self.h = MeasuredF32(c: raw[3])
        self.k = MeasuredF32(c: raw[4])
        self.l = MeasuredF32(c: raw[5])
    }

    func toC() throws -> rm_orbit_equinoctial_u_f32 {
        var raw: [rm_measured_f32] = []
        raw.append(p.c)
        raw.append(f.c)
        raw.append(g.c)
        raw.append(h.c)
        raw.append(k.c)
        raw.append(l.c)
        var c = rm_orbit_equinoctial_u_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct DelaunayUF32: Sendable, Equatable {
    public var bigL: MeasuredF32
    public var bigG: MeasuredF32
    public var bigH: MeasuredF32
    public var l: MeasuredF32
    public var g: MeasuredF32
    public var h: MeasuredF32

    public init(bigL: MeasuredF32, bigG: MeasuredF32, bigH: MeasuredF32, l: MeasuredF32, g: MeasuredF32, h: MeasuredF32) {
        self.bigL = bigL
        self.bigG = bigG
        self.bigH = bigH
        self.l = l
        self.g = g
        self.h = h
    }

    init(c: rm_orbit_delaunay_u_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_f32.self)) }
        self.bigL = MeasuredF32(c: raw[0])
        self.bigG = MeasuredF32(c: raw[1])
        self.bigH = MeasuredF32(c: raw[2])
        self.l = MeasuredF32(c: raw[3])
        self.g = MeasuredF32(c: raw[4])
        self.h = MeasuredF32(c: raw[5])
    }

    func toC() throws -> rm_orbit_delaunay_u_f32 {
        var raw: [rm_measured_f32] = []
        raw.append(bigL.c)
        raw.append(bigG.c)
        raw.append(bigH.c)
        raw.append(l.c)
        raw.append(g.c)
        raw.append(h.c)
        var c = rm_orbit_delaunay_u_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct StateOutUF32: Sendable, Equatable {
    public var r: [MeasuredOutF32]
    public var v: [MeasuredOutF32]

    public init(r: [MeasuredOutF32], v: [MeasuredOutF32]) {
        self.r = r
        self.v = v
    }

    init(c: rm_orbit_state_out_u_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out_f32.self)) }
        self.r = raw[0..<3].map { MeasuredOutF32(c: $0) }
        self.v = raw[3..<6].map { MeasuredOutF32(c: $0) }
    }

    func toC() throws -> rm_orbit_state_out_u_f32 {
        try requireCount(r, 3, "r")
        try requireCount(v, 3, "v")
        var raw: [rm_measured_out_f32] = []
        raw.append(contentsOf: r.map { $0.c })
        raw.append(contentsOf: v.map { $0.c })
        var c = rm_orbit_state_out_u_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct ClassicalOutUF32: Sendable, Equatable {
    public var p: MeasuredOutF32
    public var e: MeasuredOutF32
    public var i: MeasuredOutF32
    public var raan: MeasuredOutF32
    public var argp: MeasuredOutF32
    public var nu: MeasuredOutF32

    public init(p: MeasuredOutF32, e: MeasuredOutF32, i: MeasuredOutF32, raan: MeasuredOutF32, argp: MeasuredOutF32, nu: MeasuredOutF32) {
        self.p = p
        self.e = e
        self.i = i
        self.raan = raan
        self.argp = argp
        self.nu = nu
    }

    init(c: rm_orbit_classical_out_u_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out_f32.self)) }
        self.p = MeasuredOutF32(c: raw[0])
        self.e = MeasuredOutF32(c: raw[1])
        self.i = MeasuredOutF32(c: raw[2])
        self.raan = MeasuredOutF32(c: raw[3])
        self.argp = MeasuredOutF32(c: raw[4])
        self.nu = MeasuredOutF32(c: raw[5])
    }

    func toC() throws -> rm_orbit_classical_out_u_f32 {
        var raw: [rm_measured_out_f32] = []
        raw.append(p.c)
        raw.append(e.c)
        raw.append(i.c)
        raw.append(raan.c)
        raw.append(argp.c)
        raw.append(nu.c)
        var c = rm_orbit_classical_out_u_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct DelaunayOutUF32: Sendable, Equatable {
    public var bigL: MeasuredOutF32
    public var bigG: MeasuredOutF32
    public var bigH: MeasuredOutF32
    public var l: MeasuredOutF32
    public var g: MeasuredOutF32
    public var h: MeasuredOutF32

    public init(bigL: MeasuredOutF32, bigG: MeasuredOutF32, bigH: MeasuredOutF32, l: MeasuredOutF32, g: MeasuredOutF32, h: MeasuredOutF32) {
        self.bigL = bigL
        self.bigG = bigG
        self.bigH = bigH
        self.l = l
        self.g = g
        self.h = h
    }

    init(c: rm_orbit_delaunay_out_u_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out_f32.self)) }
        self.bigL = MeasuredOutF32(c: raw[0])
        self.bigG = MeasuredOutF32(c: raw[1])
        self.bigH = MeasuredOutF32(c: raw[2])
        self.l = MeasuredOutF32(c: raw[3])
        self.g = MeasuredOutF32(c: raw[4])
        self.h = MeasuredOutF32(c: raw[5])
    }

    func toC() throws -> rm_orbit_delaunay_out_u_f32 {
        var raw: [rm_measured_out_f32] = []
        raw.append(bigL.c)
        raw.append(bigG.c)
        raw.append(bigH.c)
        raw.append(l.c)
        raw.append(g.c)
        raw.append(h.c)
        var c = rm_orbit_delaunay_out_u_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct EquinoctialOutUF32: Sendable, Equatable {
    public var p: MeasuredOutF32
    public var f: MeasuredOutF32
    public var g: MeasuredOutF32
    public var h: MeasuredOutF32
    public var k: MeasuredOutF32
    public var l: MeasuredOutF32

    public init(p: MeasuredOutF32, f: MeasuredOutF32, g: MeasuredOutF32, h: MeasuredOutF32, k: MeasuredOutF32, l: MeasuredOutF32) {
        self.p = p
        self.f = f
        self.g = g
        self.h = h
        self.k = k
        self.l = l
    }

    init(c: rm_orbit_equinoctial_out_u_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out_f32.self)) }
        self.p = MeasuredOutF32(c: raw[0])
        self.f = MeasuredOutF32(c: raw[1])
        self.g = MeasuredOutF32(c: raw[2])
        self.h = MeasuredOutF32(c: raw[3])
        self.k = MeasuredOutF32(c: raw[4])
        self.l = MeasuredOutF32(c: raw[5])
    }

    func toC() throws -> rm_orbit_equinoctial_out_u_f32 {
        var raw: [rm_measured_out_f32] = []
        raw.append(p.c)
        raw.append(f.c)
        raw.append(g.c)
        raw.append(h.c)
        raw.append(k.c)
        raw.append(l.c)
        var c = rm_orbit_equinoctial_out_u_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct HohmannResultUF32: Sendable, Equatable {
    public var dv1: MeasuredOutF32
    public var dv2: MeasuredOutF32
    public var tof: MeasuredOutF32

    public init(dv1: MeasuredOutF32, dv2: MeasuredOutF32, tof: MeasuredOutF32) {
        self.dv1 = dv1
        self.dv2 = dv2
        self.tof = tof
    }

    init(c: rm_orbit_hohmann_result_u_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out_f32.self)) }
        self.dv1 = MeasuredOutF32(c: raw[0])
        self.dv2 = MeasuredOutF32(c: raw[1])
        self.tof = MeasuredOutF32(c: raw[2])
    }

    func toC() throws -> rm_orbit_hohmann_result_u_f32 {
        var raw: [rm_measured_out_f32] = []
        raw.append(dv1.c)
        raw.append(dv2.c)
        raw.append(tof.c)
        var c = rm_orbit_hohmann_result_u_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct BiellipticResultUF32: Sendable, Equatable {
    public var dv1: MeasuredOutF32
    public var dv2: MeasuredOutF32
    public var dv3: MeasuredOutF32
    public var tof: MeasuredOutF32

    public init(dv1: MeasuredOutF32, dv2: MeasuredOutF32, dv3: MeasuredOutF32, tof: MeasuredOutF32) {
        self.dv1 = dv1
        self.dv2 = dv2
        self.dv3 = dv3
        self.tof = tof
    }

    init(c: rm_orbit_bielliptic_result_u_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out_f32.self)) }
        self.dv1 = MeasuredOutF32(c: raw[0])
        self.dv2 = MeasuredOutF32(c: raw[1])
        self.dv3 = MeasuredOutF32(c: raw[2])
        self.tof = MeasuredOutF32(c: raw[3])
    }

    func toC() throws -> rm_orbit_bielliptic_result_u_f32 {
        var raw: [rm_measured_out_f32] = []
        raw.append(dv1.c)
        raw.append(dv2.c)
        raw.append(dv3.c)
        raw.append(tof.c)
        var c = rm_orbit_bielliptic_result_u_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}

public struct J2RatesResultUF32: Sendable, Equatable {
    public var raanDot: MeasuredOutF32
    public var argpDot: MeasuredOutF32
    public var meanAnomalyDot: MeasuredOutF32

    public init(raanDot: MeasuredOutF32, argpDot: MeasuredOutF32, meanAnomalyDot: MeasuredOutF32) {
        self.raanDot = raanDot
        self.argpDot = argpDot
        self.meanAnomalyDot = meanAnomalyDot
    }

    init(c: rm_orbit_j2_rates_result_u_f32) {
        let raw = withUnsafeBytes(of: c) { Array($0.bindMemory(to: rm_measured_out_f32.self)) }
        self.raanDot = MeasuredOutF32(c: raw[0])
        self.argpDot = MeasuredOutF32(c: raw[1])
        self.meanAnomalyDot = MeasuredOutF32(c: raw[2])
    }

    func toC() throws -> rm_orbit_j2_rates_result_u_f32 {
        var raw: [rm_measured_out_f32] = []
        raw.append(raanDot.c)
        raw.append(argpDot.c)
        raw.append(meanAnomalyDot.c)
        var c = rm_orbit_j2_rates_result_u_f32()
        raw.withUnsafeBytes { source in
            withUnsafeMutableBytes(of: &c) { $0.copyMemory(from: source) }
        }
        return c
    }
}
