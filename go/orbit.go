// Package orbit ports the ricemath-orbit Rust crate in this repository:
// two-body orbital mechanics for float32 and float64. Units are consistent:
// lengths in L, times in t, gravitational parameters in L^3/t^2, speeds in L/t.
// Angles are in radians.
package orbit

// Version is the library version.
const Version = "0.1.1"

// Float is a supported floating-point type, including user-defined types.
type Float interface{ ~float32 | ~float64 }
