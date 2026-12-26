package orbit

// First-order covariance propagation, ported from src/covariance.rs.
// Order of a state: x y z vx vy vz.

// Matrix6 is a 6x6 matrix, row major.
type Matrix6[T Float] [6][6]T

// dual6 is a value with its six partial derivatives.
type dual6[T Float] struct {
	v T
	g [6]T
}

func dConst[T Float](v T) dual6[T] { return dual6[T]{v: v} }

func dVar[T Float](v T, i int) dual6[T] {
	d := dual6[T]{v: v}
	d.g[i] = 1
	return d
}

func (a dual6[T]) add(b dual6[T]) dual6[T] {
	for i := range a.g {
		a.g[i] += b.g[i]
	}
	a.v += b.v
	return a
}

func (a dual6[T]) sub(b dual6[T]) dual6[T] {
	for i := range a.g {
		a.g[i] -= b.g[i]
	}
	a.v -= b.v
	return a
}

func (a dual6[T]) mul(b dual6[T]) dual6[T] {
	var g [6]T
	for i := range g {
		g[i] = a.g[i]*b.v + a.v*b.g[i]
	}
	return dual6[T]{a.v * b.v, g}
}

func (a dual6[T]) div(b dual6[T]) dual6[T] {
	q := a.v / b.v
	var g [6]T
	for i := range g {
		g[i] = (a.g[i] - q*b.g[i]) / b.v
	}
	return dual6[T]{q, g}
}

func (a dual6[T]) sqrt() dual6[T] {
	r := sqrt(a.v)
	for i := range a.g {
		if a.g[i] != 0 {
			a.g[i] *= 1 / (2 * r)
		}
	}
	a.v = r
	return a
}

func (a dual6[T]) scale(s T) dual6[T] {
	for i := range a.g {
		a.g[i] *= s
	}
	return a
}

const slopeSeriesTerms = 24

func slopeSeries[T Float](first int, psi T) T {
	term := T(1)
	for i := 1; i <= first; i++ {
		term /= T(i)
	}
	sum := term
	for j := 0; j < slopeSeriesTerms; j++ {
		a := first + 2*j + 1
		term = -term * psi / (T(a) * T(a+1))
		sum += term * T(j+2)
	}
	return -sum
}

func stumpffSlopes[T Float](psi, c2, c3 T) (dc2, dc3 T) {
	if abs(psi) < 1 {
		return slopeSeries(4, psi), slopeSeries(5, psi)
	}
	d := 2 * psi
	return (1 - psi*c3 - 2*c2) / d, (c2 - 3*c3) / d
}

func stumpffDual[T Float](psi dual6[T]) (c2, c3 dual6[T], err error) {
	v2, e2 := StumpffC2(psi.v)
	v3, e3 := StumpffC3(psi.v)
	if e2 != nil || e3 != nil {
		return c2, c3, noValue("a Stumpff function has no finite value")
	}
	s2, s3 := stumpffSlopes(psi.v, v2, v3)
	c2 = dual6[T]{v2, psi.scale(s2).g}
	c3 = dual6[T]{v3, psi.scale(s3).g}
	return c2, c3, nil
}

func checkTransitionInput[T Float](s State[T], dt, mu T) error {
	if err := checkParts("r", s.R); err != nil {
		return err
	}
	if s.R == [3]T{} {
		return invalid("r", "must not be the zero vector")
	}
	if err := firstError(checkParts("v", s.V), checkFinite("dt", dt)); err != nil {
		return err
	}
	return checkPositive("mu", mu)
}

// StateTransitionMatrix returns the 6x6 derivative of the state after dt with respect to the state now, for two-body motion with gravitational parameter mu. Order x y z vx vy vz. Lengths use L, dt t, mu L³/t². InvalidInputError names r (finite, not zero), v, dt or mu; NoValueError and NoConvergenceError report a failed step.
func StateTransitionMatrix[T Float](s State[T], dt, mu T) (Matrix6[T], error) {
	if err := checkTransitionInput(s, dt, mu); err != nil {
		return Matrix6[T]{}, err
	}
	x, y, z := dVar(s.R[0], 0), dVar(s.R[1], 1), dVar(s.R[2], 2)
	vx, vy, vz := dVar(s.V[0], 3), dVar(s.V[1], 4), dVar(s.V[2], 5)
	c := dConst[T]
	r0 := x.mul(x).add(y.mul(y)).add(z.mul(z)).sqrt()
	rv := x.mul(vx).add(y.mul(vy)).add(z.mul(vz))
	v2 := vx.mul(vx).add(vy.mul(vy)).add(vz.mul(vz))
	alpha := c(T(2)).div(r0).sub(v2.div(c(mu)))
	sqmu := sqrt(mu)
	chiV, err := UniversalAnomaly(r0.v, rv.v, alpha.v, dt, mu)
	if err != nil {
		return Matrix6[T]{}, err
	}
	chiC := c(chiV)
	psiC := alpha.mul(chiC).mul(chiC)
	c2, c3, err := stumpffDual(psiC)
	if err != nil {
		return Matrix6[T]{}, err
	}
	chi2 := chiC.mul(chiC)
	fp := rv.div(c(sqmu)).mul(chi2).mul(c2).
		add(c(1).sub(alpha.mul(r0)).mul(chi2).mul(chiC).mul(c3)).
		add(r0.mul(chiC)).sub(c(sqmu * dt))
	fchi := chiV*chiV*c2.v + rv.v/sqmu*chiV*(1-psiC.v*c3.v) + r0.v*(1-psiC.v*c2.v)
	if !isFinite(fchi) || fchi <= 0 {
		return Matrix6[T]{}, noValue("the universal Kepler slope is not positive")
	}
	chi := dual6[T]{chiV, fp.scale(-1 / fchi).g}
	psi := alpha.mul(chi).mul(chi)
	c2, c3, err = stumpffDual(psi)
	if err != nil {
		return Matrix6[T]{}, err
	}
	one := c(1)
	chiSq := chi.mul(chi)
	f := one.sub(chiSq.mul(c2).div(r0))
	g := chi.mul(r0.mul(one.sub(psi.mul(c3))).add(rv.div(c(sqmu)).mul(chi).mul(c2))).div(c(sqmu))
	rx, ry, rz := f.mul(x).add(g.mul(vx)), f.mul(y).add(g.mul(vy)), f.mul(z).add(g.mul(vz))
	n := rx.mul(rx).add(ry.mul(ry)).add(rz.mul(rz)).sqrt()
	fdot := c(sqmu).mul(chi).mul(psi.mul(c3).sub(one)).div(r0.mul(n))
	gdot := one.sub(chiSq.mul(c2).div(n))
	out := [6]dual6[T]{
		rx, ry, rz,
		fdot.mul(x).add(gdot.mul(vx)), fdot.mul(y).add(gdot.mul(vy)), fdot.mul(z).add(gdot.mul(vz)),
	}
	return gradientRows(out)
}

func gradientRows[T Float](out [6]dual6[T]) (Matrix6[T], error) {
	var m Matrix6[T]
	for i, d := range out {
		for _, a := range d.g {
			if !isFinite(a) {
				return Matrix6[T]{}, noValue("the transition matrix is not finite")
			}
		}
		m[i] = d.g
	}
	return m, nil
}

func checkCovariance[T Float](name string, p *Matrix6[T]) error {
	tol := 64 * epsilon[T]()
	const reason = "must be finite with no negative diagonal"
	for i := 0; i < 6; i++ {
		if d := p[i][i]; !isFinite(d) || d < 0 {
			return invalid(name, reason)
		}
		for j := 0; j < i; j++ {
			a, b := p[i][j], p[j][i]
			if !isFinite(a) || !isFinite(b) {
				return invalid(name, reason)
			}
			if abs(a-b) > tol*(abs(a)+abs(b)) {
				return invalid(name, "must be symmetric")
			}
		}
	}
	return nil
}

// upper reads the symmetric matrix from its upper triangle.
func upper[T Float](s *Matrix6[T], i, j int) T {
	if i <= j {
		return s[i][j]
	}
	return s[j][i]
}

func congruence[T Float](m, s *Matrix6[T]) Matrix6[T] {
	var a, out Matrix6[T]
	for i := 0; i < 6; i++ {
		for j := 0; j < 6; j++ {
			var sum T
			for k := 0; k < 6; k++ {
				sum += m[i][k] * upper(s, k, j)
			}
			a[i][j] = sum
		}
	}
	for i := 0; i < 6; i++ {
		for j := i; j < 6; j++ {
			var sum T
			for k := 0; k < 6; k++ {
				sum += a[i][k] * m[j][k]
			}
			out[i][j], out[j][i] = sum, sum
		}
	}
	return out
}

func finiteMatrix[T Float](m Matrix6[T]) (Matrix6[T], error) {
	for _, row := range m {
		for _, x := range row {
			if _, err := value(x); err != nil {
				return Matrix6[T]{}, err
			}
		}
	}
	return m, nil
}

// PropagateCovariance returns M P Mᵀ, with M from StateTransitionMatrix. cov must be finite, symmetric and have no negative diagonal. Units follow the state. InvalidInputError names state, dt, mu or cov; NoValueError reports a nonfinite result.
func PropagateCovariance[T Float](s State[T], cov Matrix6[T], dt, mu T) (Matrix6[T], error) {
	m, err := StateTransitionMatrix(s, dt, mu)
	if err != nil {
		return Matrix6[T]{}, err
	}
	if err := checkCovariance("cov", &cov); err != nil {
		return Matrix6[T]{}, err
	}
	return finiteMatrix(congruence(&m, &cov))
}

// PropagateCovarianceWithNoise returns M P Mᵀ + Q, where noise Q must satisfy the same rules as cov. Errors as PropagateCovariance; InvalidInputError can also name noise.
func PropagateCovarianceWithNoise[T Float](s State[T], cov, noise Matrix6[T], dt, mu T) (Matrix6[T], error) {
	m, err := StateTransitionMatrix(s, dt, mu)
	if err != nil {
		return Matrix6[T]{}, err
	}
	if err := firstError(checkCovariance("cov", &cov), checkCovariance("noise", &noise)); err != nil {
		return Matrix6[T]{}, err
	}
	out := congruence(&m, &cov)
	for i := 0; i < 6; i++ {
		for j := 0; j < 6; j++ {
			out[i][j] += upper(&noise, i, j)
		}
	}
	return finiteMatrix(out)
}
