package orbit

import "math"

// Sgp4Kind names the failure of near-Earth SGP4, as the Rust Sgp4Error does.
type Sgp4Kind int

// The kinds of Sgp4Error.
const (
	Sgp4EccentricityOutOfRange Sgp4Kind = iota + 1
	Sgp4NegativeMeanMotion
	Sgp4DecayedSatellite
	Sgp4DeepSpaceNotSupported
	Sgp4InvalidInput
	Sgp4NoConvergence
)

// Sgp4Error is the error of Sgp4Init and Sgp4Propagate. A failure has no state.
// It matches ErrNoConvergence for Sgp4NoConvergence, ErrNoValue for a decayed
// satellite and ErrInvalidInput for every other kind.
type Sgp4Error struct{ Kind Sgp4Kind }

func (e *Sgp4Error) Error() string {
	switch e.Kind {
	case Sgp4EccentricityOutOfRange:
		return "SGP4 eccentricity out of range"
	case Sgp4NegativeMeanMotion:
		return "SGP4 mean motion must be positive and finite"
	case Sgp4DecayedSatellite:
		return "SGP4 satellite has decayed"
	case Sgp4DeepSpaceNotSupported:
		return "SGP4 deep-space orbits (period >= 225 minutes) are not supported"
	case Sgp4NoConvergence:
		return "SGP4 Kepler equation did not converge"
	case Sgp4InvalidInput:
		return "SGP4 input must be finite and within range"
	}
	return "SGP4 input must be finite and within range"
}

// Is maps the kind to the error categories of this package.
func (e *Sgp4Error) Is(target error) bool {
	switch e.Kind {
	case Sgp4NoConvergence:
		return target == ErrNoConvergence
	case Sgp4DecayedSatellite:
		return target == ErrNoValue
	}
	case Sgp4InvalidInput, Sgp4EccentricityOutOfRange, Sgp4NegativeMeanMotion, Sgp4DeepSpaceNotSupported:
		return target == ErrInvalidInput
	}
	return target == ErrInvalidInput
}

// GravityConstants selects the gravity model of SGP4.
type GravityConstants int

const (
	// Wgs72 is the model of the published verification cases (the default).
	Wgs72 GravityConstants = iota
	// Wgs84 is the WGS-84 model.
	Wgs84
)

type sgp4Gravity struct{ radius, j2, j3, j4, xke float64 }

func newSgp4Gravity(m GravityConstants) sgp4Gravity {
	radius, mu, j2, j3, j4 := 6378.135, 398600.8, 0.001082616, -0.00000253881, -0.00000165597
	if m == Wgs84 {
		radius, mu, j2, j3, j4 = 6378.137, 398600.4418, 0.00108262998905, -0.00000253215306, -0.00000161098761
	}
	return sgp4Gravity{radius, j2, j3, j4, 60.0 / math.Sqrt(radius*radius*radius/mu)}
}

type (
	sgp4Elements struct{ a, n, e, i, node, arg, mean, bstar float64 }
	sgp4Rates    struct{ mean, arg, node, nodeDrag float64 }
	sgp4Drag     struct {
		c1, c4, c5, arg, mean, eta, d2, d3, d4, t3, t4, t5 float64
		simple                                             bool
	}
)

// Sgp4 is an initialized near-Earth model. It is immutable: calls may use any
// time order. Make it with Sgp4Init.
type Sgp4 struct {
	gravity  sgp4Gravity
	elements sgp4Elements
	drag     sgp4Drag
	rates    sgp4Rates
}

func sgp4Err(k Sgp4Kind) error { return &Sgp4Error{Kind: k} }

func finite(x float64) bool { return !math.IsNaN(x) && !math.IsInf(x, 0) }

// Sgp4Init prepares a near-Earth SGP4 model from parsed TLE fields (angles in
// degrees, mean motion in rev/day). The recovered period must be below 225
// minutes. It returns an *Sgp4Error for a bad eccentricity, mean motion, angle
// or drag term, and for a deep-space period.
func Sgp4Init(tle Tle, constants GravityConstants) (*Sgp4, error) {
	if !finite(tle.Eccentricity) || tle.Eccentricity < 0 || tle.Eccentricity >= 1 {
		return nil, sgp4Err(Sgp4EccentricityOutOfRange)
	}
	if !finite(tle.MeanMotion) || tle.MeanMotion <= 0 {
		return nil, sgp4Err(Sgp4NegativeMeanMotion)
	}
	if !finite(tle.Bstar) || !finite(tle.Inclination) || tle.Inclination < 0 || tle.Inclination > 180 ||
		!finite(tle.Raan) || !finite(tle.ArgPerigee) || !finite(tle.MeanAnomaly) {
		return nil, sgp4Err(Sgp4InvalidInput)
	}
	g := newSgp4Gravity(constants)
	const deg = math.Pi / 180
	i := tle.Inclination * deg
	e := tle.Eccentricity
	n0 := tle.MeanMotion * (2 * math.Pi / 1440)
	a1 := math.Pow(g.xke/n0, 2.0/3.0)
	beta2 := 1 - e*e
	c := math.Cos(i)
	corr := 0.75 * g.j2 * (3*c*c - 1) / (beta2 * math.Sqrt(beta2))
	d1 := corr / (a1 * a1)
	a0 := a1 * (1 - d1*(1.0/3.0+d1*(1+134*d1/81)))
	n := n0 / (1 + corr/(a0*a0))
	if !finite(n) || n <= 0 {
		return nil, sgp4Err(Sgp4NegativeMeanMotion)
	}
	if 2*math.Pi/n >= 225 {
		return nil, sgp4Err(Sgp4DeepSpaceNotSupported)
	}
	el := sgp4Elements{
		a: math.Pow(g.xke/n, 2.0/3.0), n: n, e: e, i: i, node: tle.Raan * deg,
		arg: tle.ArgPerigee * deg, mean: tle.MeanAnomaly * deg, bstar: tle.Bstar,
	}
	d := newSgp4Drag(el, g)
	return &Sgp4{gravity: g, elements: el, drag: d, rates: newSgp4Rates(el, g, d.c1)}, nil
}

func newSgp4Rates(el sgp4Elements, g sgp4Gravity, c1 float64) sgp4Rates {
	c := math.Cos(el.i)
	c2 := c * c
	c4 := c2 * c2
	beta2 := 1 - el.e*el.e
	invp2 := 1 / (el.a * el.a * beta2 * beta2)
	t1 := 1.5 * g.j2 * invp2 * el.n
	t2 := 0.5 * t1 * g.j2 * invp2
	t3 := -0.46875 * g.j4 * invp2 * invp2 * el.n
	sb := math.Sqrt(beta2)
	return sgp4Rates{
		mean:     el.n + 0.5*t1*sb*(3*c2-1) + 0.0625*t2*sb*(13-78*c2+137*c4),
		arg:      -0.5*t1*(1-5*c2) + 0.0625*t2*(7-114*c2+395*c4) + t3*(3-36*c2+49*c4),
		node:     -t1*c + (0.5*t2*(4-19*c2)+2*t3*(3-7*c2))*c,
		nodeDrag: -3.5 * beta2 * t1 * c * c1,
	}
}

func newSgp4Drag(el sgp4Elements, g sgp4Gravity) sgp4Drag {
	perigee := (el.a*(1-el.e) - 1) * g.radius
	sHeight := 78.0
	if perigee < 156 {
		sHeight = math.Max(perigee-78, 20)
	}
	s := 1 + sHeight/g.radius
	q := math.Pow((120-sHeight)/g.radius, 4)
	xi := 1 / (el.a - s)
	eta := el.a * el.e * xi
	eta2 := eta * eta
	eccEta := el.e * eta
	psi2 := math.Abs(1 - eta2)
	coef := q * math.Pow(xi, 4) / math.Pow(psi2, 3.5)
	c := math.Cos(el.i)
	theta2 := c * c
	beta2 := 1 - el.e*el.e
	c2 := coef * el.n * (el.a*(1+1.5*eta2+eccEta*(4+eta2)) +
		0.375*g.j2*xi/psi2*(3*theta2-1)*(8+3*eta2*(8+eta2)))
	c1 := el.bstar * c2
	c3 := 0.0
	if el.e > 1e-4 {
		c3 = -2 * q * math.Pow(xi, 5) * g.j3 / g.j2 * el.n * math.Sin(el.i) / el.e
	}
	c4 := 2 * el.n * coef * el.a * beta2 * (eta*(2+0.5*eta2) + el.e*(0.5+2*eta2) -
		g.j2*xi/(el.a*psi2)*(-3*(3*theta2-1)*(1+1.5*eta2-eccEta*(2+0.5*eta2))+
			0.75*(1-theta2)*(2*eta2-eccEta*(1+eta2))*math.Cos(2*el.arg)))
	c5 := 2 * coef * el.a * beta2 * (1 + 2.75*(eta2+eccEta) + eccEta*eta2)
	d2 := 4 * el.a * xi * c1 * c1
	d3 := 4.0 / 3.0 * el.a * xi * xi * (17*el.a + s) * c1 * c1 * c1
	d4 := 2.0 / 3.0 * el.a * el.a * xi * xi * xi * (221*el.a + 31*s) * c1 * c1 * c1 * c1
	d := sgp4Drag{
		c1: c1, c4: c4, c5: c5, eta: eta, d2: d2, d3: d3, d4: d4,
		simple: perigee < 220, arg: el.bstar * c3 * math.Cos(el.arg),
		t3: d2 + 2*c1*c1,
		t4: (3*d3 + 12*c1*d2 + 10*c1*c1*c1) / 4,
		t5: (3*d4 + 12*c1*d3 + 6*d2*d2 + 30*c1*c1*d2 + 15*math.Pow(c1, 4)) / 5,
	}
	if el.e > 1e-4 {
		d.mean = -2.0 / 3.0 * q * math.Pow(xi, 4) * el.bstar / eccEta
	}
	return d
}

// Sgp4Propagate returns the TEME position (km) and velocity (km/s) at the
// given minutes from the epoch of the element set; minutes may be negative.
// It returns an *Sgp4Error for a nonfinite time, a decayed satellite, a bad
// propagated eccentricity or a Kepler iteration that does not converge.
func Sgp4Propagate(m *Sgp4, minutes float64) (State[float64], error) {
	if !finite(minutes) {
		return State[float64]{}, sgp4Err(Sgp4InvalidInput)
	}
	el, err := m.secular(minutes)
	if err != nil {
		return State[float64]{}, err
	}
	return m.osculating(el)
}

func (m *Sgp4) secular(t float64) (sgp4Elements, error) {
	el, d := m.elements, m.drag
	meanDf := el.mean + m.rates.mean*t
	mean := meanDf
	arg := el.arg + m.rates.arg*t
	node := el.node + m.rates.node*t + m.rates.nodeDrag*t*t
	aFactor := 1 - d.c1*t
	eLoss := el.bstar * d.c4 * t
	longitude := 1.5 * d.c1 * t * t
	if !d.simple {
		shift := d.arg*t + d.mean*(math.Pow(1+d.eta*math.Cos(meanDf), 3)-math.Pow(1+d.eta*math.Cos(el.mean), 3))
		mean += shift
		arg -= shift
		aFactor -= t * t * (d.d2 + t*(d.d3+t*d.d4))
		eLoss += el.bstar * d.c5 * (math.Sin(mean) - math.Sin(el.mean))
		longitude += t * t * t * (d.t3 + t*(d.t4+t*d.t5))
	}
	a := el.a * aFactor * aFactor
	if !finite(a) || aFactor <= 0 || a <= 0 {
		return el, sgp4Err(Sgp4DecayedSatellite)
	}
	e := el.e - eLoss
	if !finite(e) || e < -0.001 || e >= 1 {
		return el, sgp4Err(Sgp4EccentricityOutOfRange)
	}
	el.a, el.e = a, math.Max(e, 1e-6)
	el.mean = math.Mod(mean+el.n*longitude, 2*math.Pi)
	el.arg = math.Mod(arg, 2*math.Pi)
	el.node = math.Mod(node, 2*math.Pi)
	el.n = m.gravity.xke / math.Pow(a, 1.5)
	return el, nil
}

func (m *Sgp4) osculating(el sgp4Elements) (State[float64], error) {
	g := m.gravity
	c, s := math.Cos(el.i), math.Sin(el.i)
	invp := 1 / (el.a * (1 - el.e*el.e))
	divisor := 1.5e-12
	if math.Abs(1+c) > 1.5e-12 {
		divisor = 1 + c
	}
	ax := el.e * math.Cos(el.arg)
	ay := el.e*math.Sin(el.arg) - 0.5*g.j3/g.j2*s*invp
	u := math.Mod(el.mean+el.arg-0.25*g.j3/g.j2*s*(3+5*c)/divisor*ax*invp, 2*math.Pi)
	ea, err := sgp4Kepler(u, ax, ay)
	if err != nil {
		return State[float64]{}, err
	}
	se, ce := math.Sin(ea), math.Cos(ea)
	ecos := ax*ce + ay*se
	esin := ax*se - ay*ce
	beta2 := 1 - ax*ax - ay*ay
	p := el.a * beta2
	if !finite(p) || p <= 0 {
		return State[float64]{}, sgp4Err(Sgp4EccentricityOutOfRange)
	}
	r := el.a * (1 - ecos)
	beta := math.Sqrt(beta2)
	cosu := el.a / r * (ce - ax + ay*esin/(1+beta))
	sinu := el.a / r * (se - ay - ax*esin/(1+beta))
	sd := 2 * sinu * cosu
	cd := 1 - 2*sinu*sinu
	k2p := 0.5 * g.j2 / p
	k2p2 := k2p / p
	radius := r*(1-1.5*k2p2*beta*(3*c*c-1)) + 0.5*k2p*(1-c*c)*cd
	if !finite(radius) || radius < 1 {
		return State[float64]{}, sgp4Err(Sgp4DecayedSatellite)
	}
	uk := math.Atan2(sinu, cosu) - 0.25*k2p2*(7*c*c-1)*sd
	node := el.node + 1.5*k2p2*c*sd
	incl := el.i + 1.5*k2p2*c*s*cd
	radial := g.xke*math.Sqrt(el.a)*esin/r - k2p*el.n*(1-c*c)*sd
	transverse := g.xke*math.Sqrt(p)/r + k2p*el.n*((1-c*c)*cd+1.5*(3*c*c-1))
	return sgp4Rotate(g, uk, node, incl, radius, radial, transverse)
}

func sgp4Rotate(g sgp4Gravity, uk, node, incl, radius, radial, transverse float64) (State[float64], error) {
	su, cu := math.Sin(uk), math.Cos(uk)
	sn, cn := math.Sin(node), math.Cos(node)
	si, ci := math.Sin(incl), math.Cos(incl)
	dir := [3]float64{cn*cu - sn*ci*su, sn*cu + cn*ci*su, si * su}
	tan := [3]float64{-cn*su - sn*ci*cu, -sn*su + cn*ci*cu, si * cu}
	var out State[float64]
	for k := range 3 {
		out.R[k] = dir[k] * radius * g.radius
		out.V[k] = (radial*dir[k] + transverse*tan[k]) * (g.radius / 60)
		if !finite(out.R[k]) || !finite(out.V[k]) {
			return State[float64]{}, sgp4Err(Sgp4InvalidInput)
		}
	}
	return out, nil
}

func sgp4Kepler(u, ax, ay float64) (float64, error) {
	v := u
	for range 20 {
		s, c := math.Sin(v), math.Cos(v)
		d := math.Min(math.Max((u-ay*c+ax*s-v)/(1-ay*s-ax*c), -0.95), 0.95)
		v += d
		if math.Abs(d) <= 1e-12 {
			return v, nil
		}
	}
	return 0, sgp4Err(Sgp4NoConvergence)
}
