// Package orbit calculates two-body orbital mechanics for float32 and float64.
//
// It is a port of the ricemath-orbit Rust crate in the same repository.
// The package is pure Go. It uses the standard library only.
// It needs no cgo and no other module.
//
// Units are consistent. Lengths use L and times use t.
// Gravitational parameters use L^3/t^2 and speeds use L/t.
// Angles are in radians. The package makes no unit conversion.
//
// # Types
//
// The type set [Float] is ~float32 | ~float64. The value types are generic:
// [State], [Classical], [Equinoctial], [Delaunay], [Lambert], [Hohmann],
// [BiElliptic] and [J2Rates]. The type [Direction] selects prograde or
// retrograde motion. The constant [Version] is the library version.
//
// # Errors
//
// A function returns a result and an error. A nil error means success.
// Use [errors.Is] with [ErrInvalidInput], [ErrNoValue] or [ErrNoConvergence]
// to find the category. Use [errors.As] with [InvalidInputError],
// [NoValueError] or [NoConvergenceError] to read the fields.
//
// # Examples
//
// See the examples on this page. They come from the file example_test.go.
// The file docs/go.md of the repository maps each Rust function to its Go function.
package orbit
