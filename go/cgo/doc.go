// Package orbitcgo provides optional cgo calls to the Rust C library for
// anomalies, Stumpff functions, elements, propagation, Lambert transfers,
// maneuvers and J2 rates, using the value types of package orbit.
// It needs cgo, a C compiler and target/release/libricemath_orbit_capi.a;
// build that library with cargo build --release -p ricemath-orbit-capi first.
// Functions use float64; the F32 suffix selects float32. Errors use orbit types.
// Each call owns its error detail record; concurrent calls are supported.
// The pure Go package orbit is the default and also supports builds without cgo.
//
// The following functions have no mathematical C entry point and remain pure Go:
// Add, ApsidalPeriod, ClassicalToDelaunay, Cross,
// DelaunayToClassical, DepartureDeltaV, Dot, EccentricLongitudeFromMean,
// FlightPathAngle, LambertMinEnergy, LambertMulti, LambertParabolicTime,
// MeanLongitudeFromTrue, NodalPeriod, Norm, Phasing,
// PropagateJ2Secular, RadiusAtTrue, RendezvousPhaseAngle, Scale,
// SpeedAtTrue, Sub, SunSynchronousSemiMajorAxis, TimeOfFlight,
// TrueAtRadius, TrueAtTime, TrueLongitudeFromMean.
package orbitcgo
