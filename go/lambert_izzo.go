package orbit

import "math"

// izzoTime is the dimensionless Izzo time of flight for the free variable x; it returns a huge value outside the domain.
func izzoTime[T Float](x, lambda T, revs uint16) T {
	if x <= -1 || (revs > 0 && x >= 1) {
		return T(math.MaxFloat32)
	}
	l2 := lambda * lambda
	d := 1 - x*x
	if x == 1 {
		return 2 / T(3) * (1 - l2*lambda)
	}
	if x < 1 {
		a := 1 / d
		alpha := 2 * acos(x)
		beta := copysign(2, lambda) * asin(sqrt(l2*d))
		rev := 2 * T(math.Pi) * T(revs)
		return a * sqrt(a) * T(0.5) * (alpha - sin(alpha) - beta + sin(beta) + rev)
	}
	na := 1 / -d
	alpha := 2 * ln(x+sqrt(x*x-1))
	beta := copysign(2, lambda) * asinh(sqrt(l2*-d))
	return na * sqrt(na) * T(0.5) * (sinh(alpha) - alpha - sinh(beta) + beta)
}

func izzoBisect[T Float](lo, hi, target, lambda T, revs uint16, decreasing bool) (T, error) {
	for range 4000 {
		mid := lo + (hi-lo)*T(0.5)
		if mid <= lo || mid >= hi {
			break
		}
		if (izzoTime(mid, lambda, revs) > target) == decreasing {
			lo = mid
		} else {
			hi = mid
		}
	}
	x := lo + (hi-lo)*T(0.5)
	if !isFinite(x) {
		return 0, noValue("Izzo root is not finite")
	}
	return x, nil
}

func izzoSolveX[T Float](lambda, t T, revs uint16, right bool) (T, error) {
	if revs == 0 {
		hi := T(2)
		for range 2000 {
			if izzoTime(hi, lambda, 0) < t {
				break
			}
			hi *= 2
		}
		return izzoBisect(-1, hi, t, lambda, 0, true)
	}
	g := (T(3) - sqrt(T(5))) * T(0.5)
	a, b := T(-1), T(1)
	for range 400 {
		c, d := a+g*(b-a), b-g*(b-a)
		if ok := c > a && d < b && c < d; !ok {
			break
		}
		if izzoTime(c, lambda, revs) < izzoTime(d, lambda, revs) {
			b = d
		} else {
			a = c
		}
	}
	xm := (a + b) * T(0.5)
	if izzoTime(xm, lambda, revs) > t {
		return 0, noValue("time below multi-revolution minimum")
	}
	if right {
		return izzoBisect(xm, 1, t, lambda, revs, false)
	}
	return izzoBisect(-1, xm, t, lambda, revs, true)
}

// NewLambertIzzo solves Izzo's Lambert problem with no complete revolution (Izzo 2015, Celest. Mech. Dyn. Astron. 121).
// r uses L, tof t, mu L³/t², v L/t. InvalidInputError checks r1,r2,tof,mu; NoValueError reports collinearity or non-finite results.
func NewLambertIzzo[T Float](r1, r2 [3]T, tof, mu T, direction Direction) (Lambert[T], error) {
	return LambertIzzoMulti(r1, r2, tof, mu, direction, 0, false)
}

// LambertIzzoMulti solves Izzo's problem for revs complete revolutions (at most 65535). rightBranch true picks the larger x,
// which is the low universal-variable branch, so the flag is the opposite of LambertMulti. Zero revolutions equals NewLambertIzzo.
// NoValueError also reports a tof below the minimum time for revs.
func LambertIzzoMulti[T Float](r1, r2 [3]T, tof, mu T, direction Direction, revs uint32, rightBranch bool) (Lambert[T], error) {
	if err := firstError(
		inputError(finiteVector(r1) && r1 != [3]T{}, "r1", "must have finite parts and be nonzero"),
		inputError(finiteVector(r2) && r2 != [3]T{}, "r2", "must have finite parts and be nonzero"),
		checkPositive("tof", tof), checkPositive("mu", mu),
	); err != nil {
		return Lambert[T]{}, err
	}
	if revs > 65535 {
		return Lambert[T]{}, invalid("revs", "must be at most 65535")
	}
	n1, n2, chord := Norm(r1), Norm(r2), Norm(Sub(r2, r1))
	h := Cross(r1, r2)
	hn := Norm(h)
	if !isFinite(n1) || !isFinite(n2) || !isFinite(chord) || !isFinite(hn) || hn == 0 {
		return Lambert[T]{}, noValue("collinear positions do not fix a transfer plane")
	}
	s := (n1 + n2 + chord) * T(0.5)
	lambda := sqrt(fmax(1-chord/s, 0))
	ih, ir1, ir2 := Scale(1/hn, h), Scale(1/n1, r1), Scale(1/n2, r2)
	it1, it2 := Cross(ih, ir1), Cross(ih, ir2)
	if (h[2] >= 0) != (direction == DirectionPrograde) {
		lambda = -lambda
		it1, it2 = Scale(-1, it1), Scale(-1, it2)
	}
	t := sqrt(2*mu/(s*s*s)) * tof
	x, err := izzoSolveX(lambda, t, uint16(revs), rightBranch)
	if err != nil {
		return Lambert[T]{}, err
	}
	gamma := sqrt(mu * s * T(0.5))
	rho := (n1 - n2) / chord
	sigma := sqrt(fmax(1-rho*rho, 0))
	y := sqrt(1 - lambda*lambda*(1-x*x))
	ly := lambda * y
	vr1 := gamma * ((ly - x) - rho*(ly+x)) / n1
	vr2 := -gamma * ((ly - x) + rho*(ly+x)) / n2
	vt := gamma * sigma * (y + lambda*x)
	v1 := Add(Scale(vr1, ir1), Scale(vt/n1, it1))
	v2 := Add(Scale(vr2, ir2), Scale(vt/n2, it2))
	if finiteResults(v1[0], v1[1], v1[2], v2[0], v2[1], v2[2]) != nil {
		return Lambert[T]{}, noValue("Izzo velocities are not finite")
	}
	return Lambert[T]{V1: v1, V2: v2}, nil
}
