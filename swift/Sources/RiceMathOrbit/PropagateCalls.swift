// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathOrbit

/// Calls `rm_orbit_true_from_eccentric_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func trueFromEccentricPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_from_eccentric_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_from_eccentric_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func trueFromEccentricPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_from_eccentric_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_eccentric_from_true_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func eccentricFromTruePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_eccentric_from_true_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_eccentric_from_true_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func eccentricFromTruePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_eccentric_from_true_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_mean_from_eccentric_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func meanFromEccentricPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_mean_from_eccentric_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_mean_from_eccentric_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func meanFromEccentricPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_mean_from_eccentric_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_from_hyperbolic_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func trueFromHyperbolicPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_from_hyperbolic_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_from_hyperbolic_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func trueFromHyperbolicPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_from_hyperbolic_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_hyperbolic_from_true_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func hyperbolicFromTruePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_hyperbolic_from_true_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_hyperbolic_from_true_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func hyperbolicFromTruePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_hyperbolic_from_true_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_mean_from_hyperbolic_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func meanFromHyperbolicPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_mean_from_hyperbolic_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_mean_from_hyperbolic_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func meanFromHyperbolicPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_mean_from_hyperbolic_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_eccentric_from_mean_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func eccentricFromMeanPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_eccentric_from_mean_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_eccentric_from_mean_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func eccentricFromMeanPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_eccentric_from_mean_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_hyperbolic_from_mean_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func hyperbolicFromMeanPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_hyperbolic_from_mean_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_hyperbolic_from_mean_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func hyperbolicFromMeanPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_hyperbolic_from_mean_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_from_parabolic_mean_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func trueFromParabolicMeanPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 1, "values")
    try requireCount(stdDevs, 1, "stdDevs")
    if let corr { try requireCount(corr, 1, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_from_parabolic_mean_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_from_parabolic_mean_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func trueFromParabolicMeanPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 1, "values")
    try requireCount(stdDevs, 1, "stdDevs")
    if let corr { try requireCount(corr, 1, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_from_parabolic_mean_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_parabolic_mean_from_true_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func parabolicMeanFromTruePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 1, "values")
    try requireCount(stdDevs, 1, "stdDevs")
    if let corr { try requireCount(corr, 1, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_parabolic_mean_from_true_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_parabolic_mean_from_true_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func parabolicMeanFromTruePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 1, "values")
    try requireCount(stdDevs, 1, "stdDevs")
    if let corr { try requireCount(corr, 1, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_parabolic_mean_from_true_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_from_mean_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func trueFromMeanPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_from_mean_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_from_mean_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func trueFromMeanPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_from_mean_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_time_of_flight_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func timeOfFlightPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 5, "values")
    try requireCount(stdDevs, 5, "stdDevs")
    if let corr { try requireCount(corr, 25, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 5)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_time_of_flight_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_time_of_flight_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func timeOfFlightPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 5, "values")
    try requireCount(stdDevs, 5, "stdDevs")
    if let corr { try requireCount(corr, 25, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 5)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_time_of_flight_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_at_time_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func trueAtTimePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 5, "values")
    try requireCount(stdDevs, 5, "stdDevs")
    if let corr { try requireCount(corr, 25, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 5)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_at_time_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_at_time_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func trueAtTimePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 5, "values")
    try requireCount(stdDevs, 5, "stdDevs")
    if let corr { try requireCount(corr, 25, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 5)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_at_time_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_stumpff_c2_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func stumpffC2Propagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 1, "values")
    try requireCount(stdDevs, 1, "stdDevs")
    if let corr { try requireCount(corr, 1, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_stumpff_c2_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_stumpff_c2_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func stumpffC2Propagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 1, "values")
    try requireCount(stdDevs, 1, "stdDevs")
    if let corr { try requireCount(corr, 1, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_stumpff_c2_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_stumpff_c3_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func stumpffC3Propagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 1, "values")
    try requireCount(stdDevs, 1, "stdDevs")
    if let corr { try requireCount(corr, 1, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 1)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_stumpff_c3_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_stumpff_c3_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func stumpffC3Propagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 1, "values")
    try requireCount(stdDevs, 1, "stdDevs")
    if let corr { try requireCount(corr, 1, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 1)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_stumpff_c3_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_flight_path_angle_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func flightPathAnglePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_flight_path_angle_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_flight_path_angle_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func flightPathAnglePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_flight_path_angle_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_radius_at_true_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func radiusAtTruePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_radius_at_true_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_radius_at_true_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func radiusAtTruePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_radius_at_true_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_speed_at_true_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func speedAtTruePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 4, "values")
    try requireCount(stdDevs, 4, "stdDevs")
    if let corr { try requireCount(corr, 16, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 4)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_speed_at_true_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_speed_at_true_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func speedAtTruePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 4, "values")
    try requireCount(stdDevs, 4, "stdDevs")
    if let corr { try requireCount(corr, 16, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 4)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_speed_at_true_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_at_radius_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func trueAtRadiusPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_at_radius_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_at_radius_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func trueAtRadiusPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_at_radius_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_classical_to_state_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func classicalToStatePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 7, "values")
    try requireCount(stdDevs, 7, "stdDevs")
    if let corr { try requireCount(corr, 49, "corr") }
    var outValues = [Double](repeating: 0, count: 6)
    var outStdDevs = [Double](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Double](repeating: 0, count: 42)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_classical_to_state_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_classical_to_state_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func classicalToStatePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 7, "values")
    try requireCount(stdDevs, 7, "stdDevs")
    if let corr { try requireCount(corr, 49, "corr") }
    var outValues = [Float](repeating: 0, count: 6)
    var outStdDevs = [Float](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Float](repeating: 0, count: 42)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_classical_to_state_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_equinoctial_to_state_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func equinoctialToStatePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 7, "values")
    try requireCount(stdDevs, 7, "stdDevs")
    if let corr { try requireCount(corr, 49, "corr") }
    var outValues = [Double](repeating: 0, count: 6)
    var outStdDevs = [Double](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Double](repeating: 0, count: 42)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_equinoctial_to_state_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_equinoctial_to_state_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func equinoctialToStatePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 7, "values")
    try requireCount(stdDevs, 7, "stdDevs")
    if let corr { try requireCount(corr, 49, "corr") }
    var outValues = [Float](repeating: 0, count: 6)
    var outStdDevs = [Float](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Float](repeating: 0, count: 42)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_equinoctial_to_state_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_classical_to_delaunay_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func classicalToDelaunayPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 7, "values")
    try requireCount(stdDevs, 7, "stdDevs")
    if let corr { try requireCount(corr, 49, "corr") }
    var outValues = [Double](repeating: 0, count: 6)
    var outStdDevs = [Double](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Double](repeating: 0, count: 42)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_classical_to_delaunay_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_classical_to_delaunay_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func classicalToDelaunayPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 7, "values")
    try requireCount(stdDevs, 7, "stdDevs")
    if let corr { try requireCount(corr, 49, "corr") }
    var outValues = [Float](repeating: 0, count: 6)
    var outStdDevs = [Float](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Float](repeating: 0, count: 42)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_classical_to_delaunay_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_delaunay_to_classical_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func delaunayToClassicalPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 7, "values")
    try requireCount(stdDevs, 7, "stdDevs")
    if let corr { try requireCount(corr, 49, "corr") }
    var outValues = [Double](repeating: 0, count: 6)
    var outStdDevs = [Double](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Double](repeating: 0, count: 42)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_delaunay_to_classical_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_delaunay_to_classical_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func delaunayToClassicalPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 7, "values")
    try requireCount(stdDevs, 7, "stdDevs")
    if let corr { try requireCount(corr, 49, "corr") }
    var outValues = [Float](repeating: 0, count: 6)
    var outStdDevs = [Float](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Float](repeating: 0, count: 42)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_delaunay_to_classical_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_classical_to_equinoctial_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func classicalToEquinoctialPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Double](repeating: 0, count: 6)
    var outStdDevs = [Double](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Double](repeating: 0, count: 36)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_classical_to_equinoctial_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_classical_to_equinoctial_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func classicalToEquinoctialPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Float](repeating: 0, count: 6)
    var outStdDevs = [Float](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Float](repeating: 0, count: 36)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_classical_to_equinoctial_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_equinoctial_to_classical_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func equinoctialToClassicalPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Double](repeating: 0, count: 6)
    var outStdDevs = [Double](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Double](repeating: 0, count: 36)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_equinoctial_to_classical_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_equinoctial_to_classical_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func equinoctialToClassicalPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Float](repeating: 0, count: 6)
    var outStdDevs = [Float](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Float](repeating: 0, count: 36)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_equinoctial_to_classical_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_mean_longitude_from_true_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func meanLongitudeFromTruePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_mean_longitude_from_true_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_mean_longitude_from_true_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func meanLongitudeFromTruePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_mean_longitude_from_true_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_eccentric_longitude_from_mean_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func eccentricLongitudeFromMeanPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_eccentric_longitude_from_mean_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_eccentric_longitude_from_mean_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func eccentricLongitudeFromMeanPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_eccentric_longitude_from_mean_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_longitude_from_mean_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func trueLongitudeFromMeanPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_longitude_from_mean_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_true_longitude_from_mean_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func trueLongitudeFromMeanPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_true_longitude_from_mean_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_j2_rates_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func j2RatesPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Double](repeating: 0, count: 3)
    var outStdDevs = [Double](repeating: 0, count: 3)
    var outNotes = [Int32](repeating: 0, count: 3)
    var gradient = [Double](repeating: 0, count: 18)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_j2_rates_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_j2_rates_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func j2RatesPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Float](repeating: 0, count: 3)
    var outStdDevs = [Float](repeating: 0, count: 3)
    var outNotes = [Int32](repeating: 0, count: 3)
    var gradient = [Float](repeating: 0, count: 18)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_j2_rates_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_nodal_period_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func nodalPeriodPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 6)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_nodal_period_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_nodal_period_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func nodalPeriodPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 6)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_nodal_period_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_apsidal_period_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func apsidalPeriodPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 6)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_apsidal_period_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_apsidal_period_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func apsidalPeriodPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 6)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_apsidal_period_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_sun_synchronous_inclination_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func sunSynchronousInclinationPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 6)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_sun_synchronous_inclination_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_sun_synchronous_inclination_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func sunSynchronousInclinationPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 6)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_sun_synchronous_inclination_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_sun_synchronous_semi_major_axis_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func sunSynchronousSemiMajorAxisPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 6)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_sun_synchronous_semi_major_axis_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_sun_synchronous_semi_major_axis_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func sunSynchronousSemiMajorAxisPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 6, "values")
    try requireCount(stdDevs, 6, "stdDevs")
    if let corr { try requireCount(corr, 36, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 6)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_sun_synchronous_semi_major_axis_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_hohmann_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func hohmannPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Double](repeating: 0, count: 3)
    var outStdDevs = [Double](repeating: 0, count: 3)
    var outNotes = [Int32](repeating: 0, count: 3)
    var gradient = [Double](repeating: 0, count: 9)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_hohmann_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_hohmann_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func hohmannPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Float](repeating: 0, count: 3)
    var outStdDevs = [Float](repeating: 0, count: 3)
    var outNotes = [Int32](repeating: 0, count: 3)
    var gradient = [Float](repeating: 0, count: 9)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_hohmann_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_bielliptic_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func biellipticPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 4, "values")
    try requireCount(stdDevs, 4, "stdDevs")
    if let corr { try requireCount(corr, 16, "corr") }
    var outValues = [Double](repeating: 0, count: 4)
    var outStdDevs = [Double](repeating: 0, count: 4)
    var outNotes = [Int32](repeating: 0, count: 4)
    var gradient = [Double](repeating: 0, count: 16)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_bielliptic_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_bielliptic_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func biellipticPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 4, "values")
    try requireCount(stdDevs, 4, "stdDevs")
    if let corr { try requireCount(corr, 16, "corr") }
    var outValues = [Float](repeating: 0, count: 4)
    var outStdDevs = [Float](repeating: 0, count: 4)
    var outNotes = [Int32](repeating: 0, count: 4)
    var gradient = [Float](repeating: 0, count: 16)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_bielliptic_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_plane_change_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func planeChangePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_plane_change_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_plane_change_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func planeChangePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 2, "values")
    try requireCount(stdDevs, 2, "stdDevs")
    if let corr { try requireCount(corr, 4, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 2)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_plane_change_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_combined_plane_change_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func combinedPlaneChangePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_combined_plane_change_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_combined_plane_change_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func combinedPlaneChangePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_combined_plane_change_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_departure_delta_v_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func departureDeltaVPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_departure_delta_v_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_departure_delta_v_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func departureDeltaVPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_departure_delta_v_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_rendezvous_phase_angle_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func rendezvousPhaseAnglePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_rendezvous_phase_angle_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_rendezvous_phase_angle_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func rendezvousPhaseAnglePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 3, "values")
    try requireCount(stdDevs, 3, "stdDevs")
    if let corr { try requireCount(corr, 9, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 3)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_rendezvous_phase_angle_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_universal_anomaly_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func universalAnomalyPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 5, "values")
    try requireCount(stdDevs, 5, "stdDevs")
    if let corr { try requireCount(corr, 25, "corr") }
    var outValues = [Double](repeating: 0, count: 1)
    var outStdDevs = [Double](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Double](repeating: 0, count: 5)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_universal_anomaly_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_universal_anomaly_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func universalAnomalyPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 5, "values")
    try requireCount(stdDevs, 5, "stdDevs")
    if let corr { try requireCount(corr, 25, "corr") }
    var outValues = [Float](repeating: 0, count: 1)
    var outStdDevs = [Float](repeating: 0, count: 1)
    var outNotes = [Int32](repeating: 0, count: 1)
    var gradient = [Float](repeating: 0, count: 5)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_universal_anomaly_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_propagate_j2_secular_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func propagateJ2SecularPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> PropagateResult {
    try requireCount(values, 10, "values")
    try requireCount(stdDevs, 10, "stdDevs")
    if let corr { try requireCount(corr, 100, "corr") }
    var outValues = [Double](repeating: 0, count: 6)
    var outStdDevs = [Double](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Double](repeating: 0, count: 60)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_propagate_j2_secular_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_propagate_j2_secular_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func propagateJ2SecularPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagateResultF32 {
    try requireCount(values, 10, "values")
    try requireCount(stdDevs, 10, "stdDevs")
    if let corr { try requireCount(corr, 100, "corr") }
    var outValues = [Float](repeating: 0, count: 6)
    var outStdDevs = [Float](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Float](repeating: 0, count: 60)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_propagate_j2_secular_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_phasing_propagate`: inputs that are linked by the matrix `corr`, or independent.
public func phasingPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, revs: UInt32) throws -> PropagateResult {
    try requireCount(values, 10, "values")
    try requireCount(stdDevs, 10, "stdDevs")
    if let corr { try requireCount(corr, 100, "corr") }
    var outValues = [Double](repeating: 0, count: 6)
    var outStdDevs = [Double](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Double](repeating: 0, count: 60)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_phasing_propagate(values, stdDevs, corr == nil ? nil : matrix.baseAddress, revs, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResult(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}

/// Calls `rm_orbit_phasing_propagate_f32`: inputs that are linked by the matrix `corr`, or independent.
public func phasingPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, revs: UInt32) throws -> PropagateResultF32 {
    try requireCount(values, 10, "values")
    try requireCount(stdDevs, 10, "stdDevs")
    if let corr { try requireCount(corr, 100, "corr") }
    var outValues = [Float](repeating: 0, count: 6)
    var outStdDevs = [Float](repeating: 0, count: 6)
    var outNotes = [Int32](repeating: 0, count: 6)
    var gradient = [Float](repeating: 0, count: 60)
    var detail = rm_orbit_error_detail()
    let linked = corr ?? []
    let status = linked.withUnsafeBufferPointer { matrix in
        rm_orbit_phasing_propagate_f32(values, stdDevs, corr == nil ? nil : matrix.baseAddress, revs, &outValues, &outStdDevs, &outNotes, &gradient, &detail)
    }
    try checkStatus(status, detail)
    return PropagateResultF32(values: outValues, stdDevs: outStdDevs, notes: outNotes, gradient: gradient)
}
