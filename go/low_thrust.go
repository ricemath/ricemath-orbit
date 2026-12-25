package orbit

import "math"

// Low-thrust transfers, the Oberth effect and repeat ground tracks, ported from
// src/low_thrust.rs.

func checkEdelbaum[T Float](v0, vf, di T) error {
	return firstError(checkPositive("v0", v0), checkPositive("vf", vf), inputError(isFinite(di) && di >= 0 && di <= 2, "di", "must be finite and in [0, 2] rad"))
}

// EdelbaumDeltaV returns hypot(v0-vf, 2 sqrt(v0 vf) sin(pi di/4)), the delta-v of a low-thrust transfer between circular orbits with an inclination change. v0 and vf are circular speeds in one unit, di is in rad (0 to 2). InvalidInputError names v0, vf or di; NoValueError reports a result that is not finite.
func EdelbaumDeltaV[T Float](v0, vf, di T) (T, error) {
	if err := checkEdelbaum(v0, vf, di); err != nil {
		return 0, err
	}
	quarter := T(math.Pi) * di / 4
	return value(hypot(v0-vf, 2*sqrt(v0*vf)*sin(quarter)))
}

// EdelbaumStartYaw returns the thrust yaw angle at the start of an Edelbaum transfer, in rad, in [0, pi]. Inputs and errors are those of EdelbaumDeltaV.
func EdelbaumStartYaw[T Float](v0, vf, di T) (T, error) {
	if err := checkEdelbaum(v0, vf, di); err != nil {
		return 0, err
	}
	angle := T(math.Pi) * di * .5
	return value(atan2(sin(angle), v0/vf-cos(angle)))
}

// ConstantAccelerationTime returns dv/a, the time of a burn at constant acceleration. dv is a speed (at least 0) and a an acceleration (above 0) in matching units; the result is in s when dv is per s. InvalidInputError names dv or a.
func ConstantAccelerationTime[T Float](dv, a T) (T, error) {
	err := firstError(inputError(isFinite(dv) && dv >= 0, "dv", "must be finite and at least 0"), checkPositive("a", a))
	return checkedValue(dv/a, err)
}

// OberthExcessSpeed returns the excess speed after a burn dv at the periapsis of a hyperbola with excess speed vInf. vInf is at least 0, dv may be negative, rp and mu are above 0, all in consistent units. InvalidInputError names vInf (as v_inf), dv, rp or mu; NoValueError reports a bound orbit after the burn or a result that is not finite.
func OberthExcessSpeed[T Float](vInf, dv, rp, mu T) (T, error) {
	err := firstError(inputError(isFinite(vInf) && vInf >= 0, "v_inf", "must be finite and at least 0"), checkFinite("dv", dv), checkPositive("rp", rp), checkPositive("mu", mu))
	if err != nil {
		return 0, err
	}
	escape := sqrt(2 * mu / rp)
	periapsis := hypot(vInf, escape)
	e := vInf*(vInf/(periapsis+escape)) + dv
	if e < 0 {
		return 0, noValue("the orbit stays bound after the burn")
	}
	return value(sqrt(e * (periapsis + dv + escape)))
}

// GroundTrackShift returns -omega*period, the westward shift of the ground track per orbit in rad. period is in s (above 0) and omega the rotation rate of the body in rad/s (finite). InvalidInputError names period or omega.
func GroundTrackShift[T Float](period, omega T) (T, error) {
	err := firstError(checkPositive("period", period), checkFinite("omega", omega))
	return checkedValue(-(omega * period), err)
}

// RepeatGroundTrackSemiMajorAxis returns the semi-major axis of a circular orbit whose ground track repeats after revs orbits in days body rotations, in the length unit of mu. omega is in rad/s and mu above 0; there is no J2 term. InvalidInputError names revs, days, omega or mu; NoValueError reports a result that is not finite.
func RepeatGroundTrackSemiMajorAxis[T Float](revs, days uint32, omega, mu T) (T, error) {
	err := firstError(inputError(revs > 0, "revs", "must be greater than 0"), inputError(days > 0, "days", "must be greater than 0"), checkPositive("omega", omega), checkPositive("mu", mu))
	if err != nil {
		return 0, err
	}
	ratio := T(days) / (omega * T(revs))
	return value(cbrt(mu * ratio * ratio))
}
