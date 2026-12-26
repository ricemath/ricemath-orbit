package orbit

import "math"

// Relative motion near a circular target (Clohessy-Wiltshire), ported from
// src/relative.rs. Frame: x radial outward, y along the track, z normal to the
// orbit. State order x, y, z, vx, vy, vz.

// TwoImpulse holds the two burns Dv1 and Dv2 of CwTwoImpulse, in L/t.
type TwoImpulse[T Float] struct{ Dv1, Dv2 [3]T }

func checkMeanMotion[T Float](n T) error {
	return inputError(isFinite(n) && n > 0, "n", "must be finite and greater than 0")
}

func checkVec3[T Float](name string, v [3]T) error {
	return inputError(isFinite(v[0]) && isFinite(v[1]) && isFinite(v[2]), name, "must have three finite components")
}

// sinMinusArg returns sin(x) - x without cancellation: a Maclaurin series for |x| below 1/2, the direct form otherwise.
func sinMinusArg[T Float](x T) T {
	if x >= .5 || x <= -.5 {
		return sin(x) - x
	}
	x2 := x * x
	term := -(x * x2) / 6
	sum := term
	for k := 2; k < 12; k++ {
		term = -term * x2 / T((2*k)*(2*k+1))
		sum += term
	}
	return sum
}

// CwStateTransition returns the 6 by 6 state transition matrix of the Clohessy-Wiltshire equations for time t. n is the mean motion of the target in rad/s (above 0), t is in s (finite, may be negative). InvalidInputError names n or t; NoValueError reports an entry that is not finite.
func CwStateTransition[T Float](n, t T) (Matrix6[T], error) {
	if err := firstError(checkMeanMotion(n), checkFinite("t", t)); err != nil {
		return Matrix6[T]{}, err
	}
	nt := n * t
	c, s := cos(nt), sin(nt)
	half := sin(nt * .5)
	omc := 2 * half * half
	sn, kn := s/n, 2*omc/n
	sd := sinMinusArg(nt)
	m := Matrix6[T]{
		{1 + 3*omc, 0, 0, sn, kn, 0},
		{6 * sd, 1, 0, -kn, (nt + 4*sd) / n, 0},
		{0, 0, c, 0, 0, sn},
		{3 * n * s, 0, 0, c, 2 * s, 0},
		{-(6 * n * omc), 0, 0, -(2 * s), 1 - 4*omc, 0},
		{0, 0, -(n * s), 0, 0, c},
	}
	for _, row := range m {
		if err := finiteResults(row[:]...); err != nil {
			return Matrix6[T]{}, err
		}
	}
	return m, nil
}

// CwPropagate propagates the relative state (r0, v0) by time t with the Clohessy-Wiltshire solution. r0 uses one length unit, v0 that unit per s, n is rad/s and t is s. InvalidInputError names n, t, r0 or v0; NoValueError reports a result that is not finite.
func CwPropagate[T Float](r0, v0 [3]T, n, t T) (State[T], error) {
	err := firstError(checkMeanMotion(n), checkFinite("t", t), checkVec3("r0", r0), checkVec3("v0", v0))
	if err != nil {
		return State[T]{}, err
	}
	m, err := CwStateTransition(n, t)
	if err != nil {
		return State[T]{}, err
	}
	s0 := [6]T{r0[0], r0[1], r0[2], v0[0], v0[1], v0[2]}
	var out [6]T
	for i, row := range m {
		var sum T
		for j, a := range row {
			sum += a * s0[j]
		}
		out[i] = sum
	}
	if err := finiteResults(out[:]...); err != nil {
		return State[T]{}, err
	}
	return State[T]{[3]T{out[0], out[1], out[2]}, [3]T{out[3], out[4], out[5]}}, nil
}

// CwTwoImpulse returns the two burns of a transfer from (r0, v0) to the origin in time tof, arriving at rest. Lengths use one unit, speeds that unit per s, n is rad/s and tof is s (above 0). InvalidInputError names n, tof, r0 or v0; NoValueError reports a singular position block (n tof near k pi or a root of 8 (1-cos x) - 3 x sin x) or a result that is not finite.
func CwTwoImpulse[T Float](r0, v0 [3]T, n, tof T) (TwoImpulse[T], error) {
	err := firstError(checkMeanMotion(n), inputError(isFinite(tof) && tof > 0, "tof", "must be finite and greater than 0"), checkVec3("r0", r0), checkVec3("v0", v0))
	if err != nil {
		return TwoImpulse[T]{}, err
	}
	nt := n * tof
	c, s := cos(nt), sin(nt)
	half := sin(nt * .5)
	omc := 2 * half * half
	limit := sqrt(epsilon[T]())
	det := 8*omc - 3*nt*s
	if nt > 1 && (abs(det) <= limit || abs(s) <= limit) || s == 0 {
		return TwoImpulse[T]{}, noValue("the position block is singular at this flight time (n tof near k pi or a root of the plane determinant)")
	}
	b11, b12, b22 := s/n, 2*omc/n, (4*s-3*nt)/n
	detB := det / (n * n)
	p0 := -((4 - 3*c) * r0[0])
	p1 := -(6*(s-nt)*r0[0] + r0[1])
	wx := (b22*p0 - b12*p1) / detB
	wy := (b12*p0 + b11*p1) / detB
	wz := -(c * r0[2]) * n / s
	ax := 3*n*s*r0[0] + c*wx + 2*s*wy
	ay := -(6*n*omc)*r0[0] - 2*s*wx + (4*c-3)*wy
	az := -(n*s)*r0[2] + c*wz
	out := TwoImpulse[T]{[3]T{wx - v0[0], wy - v0[1], wz - v0[2]}, [3]T{-ax, -ay, -az}}
	if err := finiteResults(out.Dv1[0], out.Dv1[1], out.Dv1[2], out.Dv2[0], out.Dv2[1], out.Dv2[2]); err != nil {
		return TwoImpulse[T]{}, err
	}
	return out, nil
}

// HillDriftPerOrbit returns -3 pi da, the along-track drift per orbit for a difference da in semi-major axis, in the unit of da. InvalidInputError names da; NoValueError reports a result that is not finite.
func HillDriftPerOrbit[T Float](da T) (T, error) {
	if err := checkFinite("da", da); err != nil {
		return 0, err
	}
	return value(-(3 * T(math.Pi) * da))
}

// HillDriftRate returns -(3/2) n da, the along-track drift rate, in the unit of da per s for n in rad/s. InvalidInputError names n or da; NoValueError reports a result that is not finite.
func HillDriftRate[T Float](n, da T) (T, error) {
	if err := firstError(checkMeanMotion(n), checkFinite("da", da)); err != nil {
		return 0, err
	}
	return value(-(3 * .5 * n * da))
}
