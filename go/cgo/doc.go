// Package orbitcgo calls Rust through the optional cgo C library for anomalies, Stumpff functions, elements, propagation, Lambert transfers, maneuvers and J2 rates.
// It uses orbit's State, Classical, Equinoctial, Lambert, Hohmann, BiElliptic and J2Rates types and typed errors; F32 selects float32 instead of float64.
// It needs cgo, a C compiler and target/release/libricemath_orbit_capi.a. The pure Go package orbit is the default.
//
// Pure-Go-only functions: Add, Sub, Scale, Dot, Cross, Norm, ClassicalToDelaunay, DelaunayToClassical, FlightPathAngle, RadiusAtTrue, SpeedAtTrue, TrueAtRadius,
// MeanLongitudeFromTrue, EccentricLongitudeFromMean, TrueLongitudeFromMean, NodalPeriod, ApsidalPeriod, SunSynchronousSemiMajorAxis, TimeOfFlight, TrueAtTime,
// LambertMulti, LambertMinEnergy, LambertParabolicTime, DepartureDeltaV, Phasing, RendezvousPhaseAngle, PropagateJ2Secular.
package orbitcgo
