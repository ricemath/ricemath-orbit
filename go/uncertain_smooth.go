package orbit

// Uncertain forms of the smooth functions (no formula seam), ported from the
// *_u.rs files of the Rust crate. The value is the plain result; the gradient is
// the exact derivative. A U form takes one Measured per input in plain-call
// order; a Propagate form takes slices and an optional correlation matrix.

import "math"

// nearWarning is the near_limit warning when value +/- 2 std leaves [lo, hi).
func nearWarning[T Float](name string, v, s T, lo, hi *T) *Warning {
	w := 2 * s
	if (lo != nil && v-w < *lo) || (hi != nil && v+w >= *hi) {
		return &Warning{Kind: WarningNearLimit, Input: name}
	}
	return nil
}

func warnWhen(cond bool, name string) *Warning {
	if cond {
		return &Warning{Kind: WarningNearLimit, Input: name}
	}
	return nil
}

func above0[T Float](name string, v, s T) *Warning {
	z := T(0)
	return nearWarning(name, v, s, &z, nil)
}

func firstWarning(ws ...*Warning) *Warning {
	for _, w := range ws {
		if w != nil {
			return w
		}
	}
	return nil
}

// smoothSpec describes one smooth call: the plain values, one gradient per output.
type smoothSpec[T Float] struct {
	names   []string
	plain   func() ([]T, error)
	grads   func(plain []T) [][]T
	warning func(plain []T, g [][]T, in Inputs[T]) *Warning
}

// smoothRun runs a spec. With mask, a nonfinite slope of an exact input is zero.
func smoothRun[T Float](sp smoothSpec[T], values, std []T, corr [][]T, mask bool) ([]Propagated[T], error) {
	in := Inputs[T]{Names: sp.names, Values: values, StdDev: std, Correlation: corr}
	if _, err := in.check(); err != nil {
		return nil, err
	}
	pv, err := sp.plain()
	if err != nil {
		return nil, err
	}
	g := sp.grads(pv)
	for _, row := range g {
		for i, x := range row {
			if mask && std[i] == 0 && !isFinite(x) {
				row[i] = 0
			}
		}
	}
	var w *Warning
	if sp.warning != nil {
		w = sp.warning(pv, g, in)
	}
	outs := make([]Output[T], len(pv))
	for k := range pv {
		row := g[k]
		outs[k] = Output[T]{Plain: pv[k], Gradient: func([]int) ([]T, error) { return row, nil }}
	}
	res, err := in.Propagate(outs)
	for k := range res {
		if res[k].Output.Err == nil {
			res[k].Output.Warning = w
		}
	}
	if len(res) == 1 {
		return res, err
	}
	return res, nil
}

func one1[T Float](sp smoothSpec[T], values, std []T, corr [][]T) (Propagated[T], error) {
	r, err := smoothRun(sp, values, std, corr, false)
	if err != nil {
		return Propagated[T]{}, err
	}
	return r[0], nil
}

func oneU[T Float](sp smoothSpec[T], m ...Measured[T]) (Uncertain[T], error) {
	values, std := make([]T, len(m)), make([]T, len(m))
	for i, x := range m {
		values[i], std[i] = x.Value, x.StdDev
	}
	r, err := smoothRun(sp, values, std, nil, true)
	if err != nil {
		nan := T(math.NaN())
		return Uncertain[T]{Value: nan, StdDev: nan, Err: err}, err
	}
	return r[0].Output, nil
}

func spec1[T Float](names []string, plain func() (T, error), grad func(v T) []T, warn func(v T, g []T, in Inputs[T]) *Warning) smoothSpec[T] {
	sp := smoothSpec[T]{names: names}
	sp.plain = func() ([]T, error) {
		v, err := plain()
		return []T{v}, err
	}
	sp.grads = func(p []T) [][]T { return [][]T{grad(p[0])} }
	if warn != nil {
		sp.warning = func(p []T, g [][]T, in Inputs[T]) *Warning { return warn(p[0], g[0], in) }
	}
	return sp
}

// eccSpec builds the spec of true_from_eccentric (kind 0), eccentric_from_true (1)
// or true_from_hyperbolic (2); v holds the anomaly and e.
func eccSpec[T Float](kind int, names []string, v []T, std []T) smoothSpec[T] {
	x, e := v[0], v[1]
	z, one := T(0), T(1)
	ell := func(_ T, _ []T, in Inputs[T]) *Warning { return nearWarning("e", e, in.StdDev[1], &z, &one) }
	switch kind {
	case 2:
		return spec1(names, func() (T, error) { return TrueFromHyperbolic(x, e) }, func(T) []T {
			q, k := sqrt((e-1)*(e+1)), e*cosh(x)-1
			return []T{q / k, -sinh(x) / (q * k)}
		}, func(_ T, _ []T, in Inputs[T]) *Warning { return warnWhen(e-2*in.StdDev[1] <= 1, "e") })
	case 1:
		return spec1(names, func() (T, error) { return EccentricFromTrue(x, e) }, func(r T) []T {
			q := sqrt((1 - e) * (1 + e))
			return []T{(1 - e*cos(r)) / q, -sin(r) / (q * q)}
		}, ell)
	}
	return spec1(names, func() (T, error) { return TrueFromEccentric(x, e) }, func(T) []T {
		q, k := sqrt((1-e)*(1+e)), 1-e*cos(x)
		return []T{q / k, sin(x) / (q * k)}
	}, ell)
}

func eccNames(kind int) []string {
	return [][]string{{"eccentric_anomaly", "e"}, {"true_anomaly", "e"}, {"hyperbolic_anomaly", "e"}}[kind]
}

func eccProp[T Float](kind int, values, stdDev []T, corr [][]T) (Propagated[T], error) {
	if len(values) != 2 || len(stdDev) != 2 {
		return Propagated[T]{}, invalid("inputs", "lengths differ")
	}
	return one1(eccSpec(kind, eccNames(kind), values, stdDev), values, stdDev, corr)
}

func eccU[T Float](kind int, a, e Measured[T]) (Uncertain[T], error) {
	return oneU(eccSpec(kind, eccNames(kind), []T{a.Value, e.Value}, nil), a, e)
}

// TrueFromEccentricPropagate is TrueFromEccentric with a gradient and a standard deviation.
// values and stdDev are in the plain-call order; correlation may be nil.
func TrueFromEccentricPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return eccProp(0, values, stdDev, correlation)
}

// TrueFromEccentricU is TrueFromEccentric for measured inputs.
func TrueFromEccentricU[T Float](eccentricAnomaly, e Measured[T]) (Uncertain[T], error) {
	return eccU(0, eccentricAnomaly, e)
}

// EccentricFromTruePropagate is EccentricFromTrue with a gradient and a standard deviation.
func EccentricFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return eccProp(1, values, stdDev, correlation)
}

// EccentricFromTrueU is EccentricFromTrue for measured inputs.
func EccentricFromTrueU[T Float](trueAnomaly, e Measured[T]) (Uncertain[T], error) {
	return eccU(1, trueAnomaly, e)
}

// TrueFromHyperbolicPropagate is TrueFromHyperbolic with a gradient and a standard deviation.
func TrueFromHyperbolicPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return eccProp(2, values, stdDev, correlation)
}

// TrueFromHyperbolicU is TrueFromHyperbolic for measured inputs.
func TrueFromHyperbolicU[T Float](hyperbolicAnomaly, e Measured[T]) (Uncertain[T], error) {
	return eccU(2, hyperbolicAnomaly, e)
}

func parabolicSpec[T Float](m T) smoothSpec[T] {
	return spec1([]string{"mean_anomaly"}, func() (T, error) { return TrueFromParabolicMean(m) }, func(v T) []T {
		d := tan(abs(v) * 0.5)
		k := 1 + d*d
		return []T{2 / (k * k)}
	}, nil)
}

// TrueFromParabolicMeanPropagate is TrueFromParabolicMean with a gradient and a standard deviation.
func TrueFromParabolicMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 1 || len(stdDev) != 1 {
		return Propagated[T]{}, invalid("inputs", "lengths differ")
	}
	return one1(parabolicSpec(values[0]), values, stdDev, correlation)
}

// TrueFromParabolicMeanU is TrueFromParabolicMean for a measured input.
func TrueFromParabolicMeanU[T Float](meanAnomaly Measured[T]) (Uncertain[T], error) {
	return oneU(parabolicSpec(meanAnomaly.Value), meanAnomaly)
}

// conicWarning is the warning of the conic functions: the denominator
// d = 1+e cos(nu) with gradient dg, or the closed end e = 0.
func conicWarning[T Float](d T, dg []T, e, se T, in Inputs[T]) *Warning {
	if w := warnWhen(d-2*in.StdDevOf(dg) <= 0, "nu"); w != nil {
		return w
	}
	return above0("e", e, se)
}

// conicSpec builds the spec of flight_path_angle (0), radius_at_true (1) or speed_at_true (2).
func conicSpec[T Float](kind int, v []T) smoothSpec[T] {
	switch kind {
	case 0:
		e, nu := v[0], v[1]
		return spec1(conicNames(0), func() (T, error) { return FlightPathAngle(e, nu) }, func(T) []T {
			h := 1 + 2*e*cos(nu) + e*e
			return []T{sin(nu) / h, (e*cos(nu) + e*e) / h}
		}, func(_ T, _ []T, in Inputs[T]) *Warning {
			return conicWarning(1+e*cos(nu), []T{cos(nu), -e * sin(nu)}, e, in.StdDev[0], in)
		})
	case 1:
		p, e, nu := v[0], v[1], v[2]
		return spec1(conicNames(1), func() (T, error) { return RadiusAtTrue(p, e, nu) }, func(T) []T {
			d := 1 + e*cos(nu)
			return []T{1 / d, -p * cos(nu) / (d * d), p * e * sin(nu) / (d * d)}
		}, func(_ T, _ []T, in Inputs[T]) *Warning {
			return conicWarning(1+e*cos(nu), []T{0, cos(nu), -e * sin(nu)}, e, in.StdDev[1], in)
		})
	}
	p, e, nu, mu := v[0], v[1], v[2], v[3]
	return spec1(conicNames(2), func() (T, error) { return SpeedAtTrue(p, e, nu, mu) }, func(r T) []T {
		h, c := sqrt(1+2*e*cos(nu)+e*e), sqrt(mu/p)
		return []T{-r / (2 * p), c * (cos(nu) + e) / h, -c * e * sin(nu) / h, r / (2 * mu)}
	}, func(_ T, _ []T, in Inputs[T]) *Warning {
		return conicWarning(1+e*cos(nu), []T{0, cos(nu), -e * sin(nu), 0}, e, in.StdDev[1], in)
	})
}

func conicNames(kind int) []string {
	return [][]string{{"e", "nu"}, {"p", "e", "nu"}, {"p", "e", "nu", "mu"}}[kind]
}

func conicProp[T Float](kind int, values, stdDev []T, corr [][]T) (Propagated[T], error) {
	if n := len(conicNames(kind)); len(values) != n || len(stdDev) != n {
		return Propagated[T]{}, invalid("inputs", "lengths differ")
	}
	return one1(conicSpec(kind, values), values, stdDev, corr)
}

func conicU[T Float](kind int, m ...Measured[T]) (Uncertain[T], error) {
	v := make([]T, len(m))
	for i := range m {
		v[i] = m[i].Value
	}
	return oneU(conicSpec(kind, v), m...)
}

// FlightPathAnglePropagate is FlightPathAngle with a gradient and a standard deviation.
func FlightPathAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return conicProp(0, values, stdDev, correlation)
}

// FlightPathAngleU is FlightPathAngle for measured inputs.
func FlightPathAngleU[T Float](e, nu Measured[T]) (Uncertain[T], error) {
	return conicU(0, e, nu)
}

// RadiusAtTruePropagate is RadiusAtTrue with a gradient and a standard deviation.
func RadiusAtTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return conicProp(1, values, stdDev, correlation)
}

// RadiusAtTrueU is RadiusAtTrue for measured inputs.
func RadiusAtTrueU[T Float](p, e, nu Measured[T]) (Uncertain[T], error) {
	return conicU(1, p, e, nu)
}

// SpeedAtTruePropagate is SpeedAtTrue with a gradient and a standard deviation.
func SpeedAtTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return conicProp(2, values, stdDev, correlation)
}

// SpeedAtTrueU is SpeedAtTrue for measured inputs.
func SpeedAtTrueU[T Float](p, e, nu, mu Measured[T]) (Uncertain[T], error) {
	return conicU(2, p, e, nu, mu)
}

// maneuverSpec builds the spec of plane_change (0), departure_delta_v (1) or
// rendezvous_phase_angle (2).
func maneuverSpec[T Float](kind int, v []T) smoothSpec[T] {
	pi := T(math.Pi)
	switch kind {
	case 0:
		x, a := v[0], v[1]
		z := T(0)
		return spec1([]string{"v", "angle"}, func() (T, error) { return PlaneChange(x, a) }, func(T) []T {
			return []T{2 * sin(a*0.5), x * cos(a*0.5)}
		}, func(_ T, _ []T, in Inputs[T]) *Warning {
			if w := above0("v", x, in.StdDev[0]); w != nil {
				return w
			}
			return nearWarning("angle", a, in.StdDev[1], &z, &pi)
		})
	case 1:
		r, vi, mu := v[0], v[1], v[2]
		return spec1([]string{"r", "v_inf", "mu"}, func() (T, error) { return DepartureDeltaV(r, vi, mu) }, func(T) []T {
			c := sqrt(mu / r)
			h := sqrt(vi*vi + 2*c*c)
			n, dn := vi*vi+c*c, h+c
			dv := (2*vi*dn - n*vi/h) / (dn * dn)
			dc := (2*c*dn - n*(2*c/h+1)) / (dn * dn)
			return []T{dc * (-c / (2 * r)), dv, dc * (c / (2 * mu))}
		}, func(_ T, _ []T, in Inputs[T]) *Warning {
			return firstWarning(above0("r", r, in.StdDev[0]), above0("v_inf", vi, in.StdDev[1]), above0("mu", mu, in.StdDev[2]))
		})
	}
	r1, r2, mu := v[0], v[1], v[2]
	return spec1([]string{"r1", "r2", "mu"}, func() (T, error) { return RendezvousPhaseAngle(r1, r2, mu) }, func(T) []T {
		w := (r1 + r2) / (2 * r2)
		f := -pi * 1.5 * sqrt(w)
		return []T{f / (2 * r2), f * (-r1 / (2 * r2 * r2)), 0}
	}, func(_ T, _ []T, in Inputs[T]) *Warning {
		return firstWarning(above0("r1", r1, in.StdDev[0]), above0("r2", r2, in.StdDev[1]), above0("mu", mu, in.StdDev[2]))
	})
}

func maneuverProp[T Float](kind, n int, values, stdDev []T, corr [][]T) (Propagated[T], error) {
	if len(values) != n || len(stdDev) != n {
		return Propagated[T]{}, invalid("inputs", "lengths differ")
	}
	return one1(maneuverSpec(kind, values), values, stdDev, corr)
}

func maneuverU[T Float](kind int, m ...Measured[T]) (Uncertain[T], error) {
	v := make([]T, len(m))
	for i := range m {
		v[i] = m[i].Value
	}
	return oneU(maneuverSpec(kind, v), m...)
}

// PlaneChangePropagate is PlaneChange with a gradient and a standard deviation.
func PlaneChangePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return maneuverProp(0, 2, values, stdDev, correlation)
}

// PlaneChangeU is PlaneChange for measured inputs.
func PlaneChangeU[T Float](v, angle Measured[T]) (Uncertain[T], error) {
	return maneuverU(0, v, angle)
}

// DepartureDeltaVPropagate is DepartureDeltaV with a gradient and a standard deviation.
func DepartureDeltaVPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return maneuverProp(1, 3, values, stdDev, correlation)
}

// DepartureDeltaVU is DepartureDeltaV for measured inputs.
func DepartureDeltaVU[T Float](r, vInf, mu Measured[T]) (Uncertain[T], error) {
	return maneuverU(1, r, vInf, mu)
}

// RendezvousPhaseAnglePropagate is RendezvousPhaseAngle with a gradient and a standard deviation.
func RendezvousPhaseAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return maneuverProp(2, 3, values, stdDev, correlation)
}

// RendezvousPhaseAngleU is RendezvousPhaseAngle for measured inputs.
func RendezvousPhaseAngleU[T Float](r1, r2, mu Measured[T]) (Uncertain[T], error) {
	return maneuverU(2, r1, r2, mu)
}

// HohmannPropagated holds the three outputs of NewHohmannPropagate, each with its gradient.
type HohmannPropagated[T Float] struct{ Dv1, Dv2, Tof Propagated[T] }

// HohmannU holds the three outputs of NewHohmannU.
type HohmannU[T Float] struct{ Dv1, Dv2, Tof Uncertain[T] }

// hohmannGradients differentiates the formulas of NewHohmann by the quotient and
// chain rules. Inputs are r1, r2, mu.
func hohmannGradients[T Float](r1, r2, mu T) [][]T {
	s := r1 + r2
	d := (r2 - r1) / s
	dd := []T{-2 * r2 / (s * s), 2 * r1 / (s * s), 0}
	qTo, qFrom := sqrt(2*r2/s), sqrt(2*r1/s)
	dqTo := []T{-r2 / (s * s * qTo), r1 / (s * s * qTo), 0}
	dqFrom := []T{r2 / (s * s * qFrom), -r1 / (s * s * qFrom), 0}
	burn := func(r T, idx int, q T, dq []T) []T {
		c := sqrt(mu / r)
		den := q + 1
		g := make([]T, 3)
		for i := range g {
			g[i] = c * (dd[i]/den - d*dq[i]/(den*den))
		}
		g[idx] += -c * d / (2 * r * den)
		g[2] += c * d / (2 * mu * den)
		return g
	}
	a := s / 2
	k := T(math.Pi) * sqrt(a/mu)
	tof := []T{0.75 * k, 0.75 * k, -T(math.Pi) * a * sqrt(a/mu) / (2 * mu)}
	return [][]T{burn(r1, 0, qTo, dqTo), burn(r2, 1, qFrom, dqFrom), tof}
}

func hohmannSpec[T Float](v []T) smoothSpec[T] {
	r1, r2, mu := v[0], v[1], v[2]
	return smoothSpec[T]{
		names: []string{"r1", "r2", "mu"},
		plain: func() ([]T, error) {
			h, err := NewHohmann(r1, r2, mu)
			return []T{h.Dv1, h.Dv2, h.Tof}, err
		},
		grads: func([]T) [][]T { return hohmannGradients(r1, r2, mu) },
		warning: func(_ []T, _ [][]T, in Inputs[T]) *Warning {
			return firstWarning(above0("r1", r1, in.StdDev[0]), above0("r2", r2, in.StdDev[1]), above0("mu", mu, in.StdDev[2]))
		},
	}
}

// NewHohmannPropagate is NewHohmann with a gradient and a standard deviation for each output.
// An output without a correct deviation carries its error in Output.Err.
func NewHohmannPropagate[T Float](values, stdDev []T, correlation [][]T) (HohmannPropagated[T], error) {
	if len(values) != 3 || len(stdDev) != 3 {
		return HohmannPropagated[T]{}, invalid("inputs", "lengths differ")
	}
	r, err := smoothRun(hohmannSpec(values), values, stdDev, correlation, false)
	if r == nil {
		return HohmannPropagated[T]{}, err
	}
	return HohmannPropagated[T]{r[0], r[1], r[2]}, nil
}

// NewHohmannU is NewHohmann for measured inputs.
func NewHohmannU[T Float](r1, r2, mu Measured[T]) (HohmannU[T], error) {
	v := []T{r1.Value, r2.Value, mu.Value}
	r, err := smoothRun(hohmannSpec(v), v, []T{r1.StdDev, r2.StdDev, mu.StdDev}, nil, true)
	if r == nil {
		return HohmannU[T]{}, err
	}
	return HohmannU[T]{r[0].Output, r[1].Output, r[2].Output}, nil
}
