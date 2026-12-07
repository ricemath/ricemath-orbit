package orbit

// State is a position R in L and a velocity V in L/t in an inertial frame
// centered on the attracting body. It has no errors.
type State[T Float] struct{ R, V [3]T }

// Classical holds the classical elements with the semi-latus rectum P in L
// (P = h^2/mu, greater than 0), the eccentricity E (at least 0) and the angles
// I, Raan, Argp, Nu in radians. It has no errors.
type Classical[T Float] struct{ P, E, I, Raan, Argp, Nu T }

// Equinoctial holds the modified equinoctial elements: P in L,
// F = e cos(argp+raan), G = e sin(argp+raan), H = tan(i/2) cos(raan),
// K = tan(i/2) sin(raan) and the true longitude L = raan+argp+nu in radians.
// It has no errors.
type Equinoctial[T Float] struct{ P, F, G, H, K, L T }

// Lambert holds the velocities V1 and V2 in L/t at the start and the end of a
// Lambert transfer. It has no errors.
type Lambert[T Float] struct{ V1, V2 [3]T }

// Hohmann holds the velocity changes Dv1 and Dv2 in L/t (below 0 for a
// transfer down) and the time of flight Tof in t (half the transfer period).
// It has no errors.
type Hohmann[T Float] struct{ Dv1, Dv2, Tof T }

// BiElliptic holds the velocity changes Dv1, Dv2, Dv3 in L/t and the time of
// flight Tof in t (half the periods of both transfer ellipses). It has no
// errors.
type BiElliptic[T Float] struct{ Dv1, Dv2, Dv3, Tof T }

// J2Rates holds the secular rates of the node (RaanDot), of the argument of
// periapsis (ArgpDot) and of the mean anomaly (MeanAnomalyDot) from J2, in
// radians per t. It has no errors.
type J2Rates[T Float] struct{ RaanDot, ArgpDot, MeanAnomalyDot T }

// Direction is the direction of motion of a Lambert transfer about the z axis.
type Direction int

const (
	// DirectionPrograde means the z part of the angular momentum is at least 0.
	DirectionPrograde Direction = iota
	// DirectionRetrograde means the z part of the angular momentum is at most 0.
	DirectionRetrograde
)

// String returns the name of the direction, or "Direction(?)" if unknown.
func (d Direction) String() string {
	switch d {
	case DirectionPrograde:
		return "Prograde"
	case DirectionRetrograde:
		return "Retrograde"
	}
	return "Direction(?)"
}
