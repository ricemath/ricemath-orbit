package orbit

// Uncertain forms of the Stumpff functions, ported from stumpff_u.rs.
// The seam at |psi| = 1 (series and closed form) has a step below rounding,
// so the result carries the near_limit warning only.

func stumpffSeriesDerivative[T Float](psi T, n int) T {
	fact := T(2)
	if n == 3 {
		fact = 6
	}
	m := T(n)
	power, k, sign, sum := T(1), T(0), T(1), T(0)
	for i := 0; i < 12; i++ {
		m++
		fact *= m
		m++
		fact *= m
		k++
		sign = -sign
		sum += sign * k * power / fact
		power *= psi
	}
	return sum
}

func stumpffC1[T Float](psi T) T {
	s := sqrt(abs(psi))
	if psi > 0 {
		return sin(s) / s
	}
	return sinh(s) / s
}

func stumpffLimit[T Float](c3 bool) T {
	if epsilon[T]() > 1e-10 {
		if c3 {
			return -10700
		}
		return -9700
	}
	if c3 {
		return -533000
	}
	return -524000
}

func stumpffSpec[T Float](psi T, c3 bool) smoothSpec[T] {
	plain := func() (T, error) {
		if c3 {
			return StumpffC3(psi)
		}
		return StumpffC2(psi)
	}
	grad := func(v T) []T {
		if abs(psi) <= 1 {
			if c3 {
				return []T{stumpffSeriesDerivative(psi, 3)}
			}
			return []T{stumpffSeriesDerivative(psi, 2)}
		}
		if c3 {
			c2, err := StumpffC2(psi)
			if err != nil {
				c2 = 0
			}
			return []T{(c2 - 3*v) / (2 * psi)}
		}
		return []T{(stumpffC1(psi) - 2*v) / (2 * psi)}
	}
	return spec1([]string{"psi"}, plain, grad, func(_ T, _ []T, in Inputs[T]) *Warning {
		lim := stumpffLimit[T](c3)
		return firstWarning(nearWarning("psi", psi, in.StdDev[0], &lim, nil), warnWhen(abs(abs(psi)-1) <= 2*in.StdDev[0], "psi"))
	})
}

func oneProp[T Float](n int, values, stdDev []T, corr [][]T, build func() smoothSpec[T]) (Propagated[T], error) {
	if len(values) != n || len(stdDev) != n {
		return Propagated[T]{}, invalid("inputs", "lengths differ")
	}
	return one1(build(), values, stdDev, corr)
}

// StumpffC2Propagate is StumpffC2 with a gradient and a standard deviation.
func StumpffC2Propagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(1, values, stdDev, correlation, func() smoothSpec[T] { return stumpffSpec(values[0], false) })
}

// StumpffC2U is StumpffC2 for a measured input.
func StumpffC2U[T Float](psi Measured[T]) (Uncertain[T], error) {
	return oneU(stumpffSpec(psi.Value, false), psi)
}

// StumpffC3Propagate is StumpffC3 with a gradient and a standard deviation.
func StumpffC3Propagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(1, values, stdDev, correlation, func() smoothSpec[T] { return stumpffSpec(values[0], true) })
}

// StumpffC3U is StumpffC3 for a measured input.
func StumpffC3U[T Float](psi Measured[T]) (Uncertain[T], error) {
	return oneU(stumpffSpec(psi.Value, true), psi)
}
