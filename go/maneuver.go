package orbit

import "math"

func checkSpeed[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return invalid(name, "must be finite and at least 0")
}
func checkAngle[T Float](angle T) error {
	if isFinite(angle) && angle >= 0 && float64(angle) <= math.Pi {
		return nil
	}
	return invalid("angle", "must be finite and in [0, pi]")
}
func halfPeriod[T Float](a, mu T) T { return T(math.Pi) * a * sqrt(a/mu) }
func checkRadii[T Float](r1, r2, mu T) error {
	if e := checkPositive("r1", r1); e != nil {
		return e
	}
	if e := checkPositive("r2", r2); e != nil {
		return e
	}
	return checkPositive("mu", mu)
}
func finiteHohmann[T Float](h Hohmann[T]) (Hohmann[T], error) {
	for _, v := range [...]T{h.Dv1, h.Dv2, h.Tof} {
		if _, e := value(v); e != nil {
			return Hohmann[T]{}, e
		}
	}
	return h, nil
}

// NewHohmann returns the two burns sqrt(mu/r) d/(1+q), d=(r2-r1)/(r1+r2),
// q=sqrt(2 rOther/(r1+r2)), and half-period pi a sqrt(a/mu), a=(r1+r2)/2.
// Radii use L, mu L³/t², burns L/t and time t. InvalidInputError names invalid
// positive inputs; NoValueError reports a nonfinite result.
func NewHohmann[T Float](r1 T, r2 T, mu T) (Hohmann[T], error) {
	if err := checkRadii(r1, r2, mu); err != nil {
		return Hohmann[T]{}, err
	}
	s := r1 + r2
	d := (r2 - r1) / s
	qTo, qFrom := sqrt(2*r2/s), sqrt(2*r1/s)
	return finiteHohmann(Hohmann[T]{sqrt(mu/r1) * d / (qTo + 1), sqrt(mu/r2) * d / (1 + qFrom), halfPeriod(s*.5, mu)})
}

// Bielliptic returns the three vis-viva burns through apoapsis rb and the sum
// of the two half-periods. Radii use L, mu L³/t², burns L/t and time t.
// InvalidInputError names nonpositive inputs or rb<max(r1,r2);
// NoValueError reports a nonfinite result.
func Bielliptic[T Float](r1 T, rb T, r2 T, mu T) (BiElliptic[T], error) {
	var b BiElliptic[T]
	if err := checkPositive("r1", r1); err != nil {
		return b, err
	}
	if err := checkPositive("rb", rb); err != nil {
		return b, err
	}
	if err := checkPositive("r2", r2); err != nil {
		return b, err
	}
	if err := checkPositive("mu", mu); err != nil {
		return b, err
	}
	if rb < fmax(r1, r2) {
		return b, invalid("rb", "must be at least the larger of r1 and r2")
	}
	s := r1 + rb
	d := (rb - r1) / s
	qTo := sqrt(2 * rb / s)
	dv1 := sqrt(mu/r1) * d / (qTo + 1)
	x, y := r2/(r2+rb), r1/(r1+rb)
	gap := rb * (r2 - r1) / ((r2 + rb) * (r1 + rb))
	dv2 := sqrt(2*mu/rb) * gap / (sqrt(x) + sqrt(y))
	qRb := sqrt(2 * rb / (r2 + rb))
	dv3 := -(sqrt(mu/r2) * (rb - r2) / (r2 + rb) / (1 + qRb))
	a1, a2 := (r1+rb)*.5, (r2+rb)*.5
	b = BiElliptic[T]{dv1, dv2, dv3, T(math.Pi) * (T(a1*sqrt(a1/mu)) + T(a2*sqrt(a2/mu)))}
	for _, v := range [...]T{b.Dv1, b.Dv2, b.Dv3, b.Tof} {
		if _, err := value(v); err != nil {
			return BiElliptic[T]{}, err
		}
	}
	return b, nil
}

// PlaneChange returns 2 v sin(angle/2) in L/t for v in L/t and angle in radians.
// InvalidInputError reports invalid speed or angle outside [0,pi];
// NoValueError reports a nonfinite result.
func PlaneChange[T Float](v T, angle T) (T, error) {
	if err := checkSpeed("v", v); err != nil {
		return 0, err
	}
	if err := checkAngle(angle); err != nil {
		return 0, err
	}
	return value(2 * v * sin(angle*.5))
}

// CombinedPlaneChange returns hypot(v1-v2,2 sqrt(v1 v2) sin(angle/2)) in L/t.
// Speeds use L/t and angle radians. InvalidInputError reports invalid speeds
// or angle outside [0,pi]; NoValueError reports a nonfinite result.
func CombinedPlaneChange[T Float](v1 T, v2 T, angle T) (T, error) {
	if err := checkSpeed("v1", v1); err != nil {
		return 0, err
	}
	if err := checkSpeed("v2", v2); err != nil {
		return 0, err
	}
	if err := checkAngle(angle); err != nil {
		return 0, err
	}
	lateral := 2 * sqrt(v1*v2) * sin(angle*.5)
	return value(hypot(v1-v2, lateral))
}

// DepartureDeltaV returns sqrt(vInf²+2 mu/r)-sqrt(mu/r), evaluated as a
// quotient, in L/t. r uses L, vInf L/t and mu L³/t². InvalidInputError names
// invalid inputs; NoValueError reports a nonfinite result.
func DepartureDeltaV[T Float](r T, vInf T, mu T) (T, error) {
	if err := checkPositive("r", r); err != nil {
		return 0, err
	}
	if err := checkSpeed("v_inf", vInf); err != nil {
		return 0, err
	}
	if err := checkPositive("mu", mu); err != nil {
		return 0, err
	}
	circular := sqrt(mu / r)
	hyperbolic := hypot(vInf, sqrt(T(2))*circular)
	ratio := circular / hyperbolic
	return value((T(vInf*(vInf/hyperbolic)) + T(circular*ratio)) / (1 + ratio))
}

// Phasing returns equal burn magnitudes for a circular phasing orbit, using
// gap=expm1(-2/3 log1p(-phase/(2 pi revs))) and dv=vc |gap|/(sqrt(1-gap)+1).
// r uses L, phase radians, mu L³/t²; burns use L/t and time t.
// InvalidInputError reports invalid arguments or nonpositive period/apsis;
// NoValueError reports a nonfinite result.
func Phasing[T Float](r T, phase T, revs uint32, mu T) (Hohmann[T], error) {
	var h Hohmann[T]
	if err := checkPositive("r", r); err != nil {
		return h, err
	}
	if !isFinite(phase) || float64(abs(phase)) >= 2*math.Pi {
		return h, invalid("phase", "must be finite and have magnitude below 2 pi")
	}
	if revs == 0 {
		return h, invalid("revs", "must be greater than 0")
	}
	if err := checkPositive("mu", mu); err != nil {
		return h, err
	}
	turns := T(T(revs>>16)*256*256) + T(revs&65535)
	fraction := -phase / (T(2*math.Pi) * turns)
	gap := expM1(-(T(2) / 3) * ln1p(fraction))
	if fraction <= -1 || gap >= 1 {
		return h, invalid("phase", "period and other apsis must be positive")
	}
	circular := sqrt(mu / r)
	dv := circular * abs(gap) / (sqrt(1-gap) + 1)
	tof := (T(T(2*math.Pi)*turns) - phase) * r / circular
	return finiteHohmann(Hohmann[T]{dv, dv, tof})
}

// RendezvousPhaseAngle returns -pi expm1(3/2 log1p((r1-r2)/(2 r2))) in radians.
// Radii use L and mu L³/t². InvalidInputError names nonpositive/nonfinite
// inputs; NoValueError reports a nonfinite result.
func RendezvousPhaseAngle[T Float](r1 T, r2 T, mu T) (T, error) {
	if err := checkRadii(r1, r2, mu); err != nil {
		return 0, err
	}
	offset := ((r1 - r2) / r2) * .5
	return value(-T(math.Pi) * expM1((1+.5)*ln1p(offset)))
}
