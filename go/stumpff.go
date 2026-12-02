package orbit

func stumpffSeries[T Float](psi T, first int) T {
	fact := T(1)
	for j := 2; j <= first; j++ {
		fact *= T(j)
	}
	term := 1 / fact
	sum := term
	for k := 1; k <= 12; k++ {
		n := 2*k + first
		term = T(term*(-psi)) / T((n-1)*n)
		sum += term
	}
	return sum
}

// StumpffC2 returns dimensionless c2(psi) = sum (-psi)^k/(2k+2)!.
// InvalidInputError names nonfinite psi; NoValueError reports overflow.
func StumpffC2[T Float](psi T) (T, error) {
	if err := checkFinite("psi", psi); err != nil {
		return 0, err
	}
	if abs(psi) <= 1 {
		return value(stumpffSeries(psi, 2))
	}
	s := sqrt(abs(psi))
	h := sin(s/2) / s
	if psi < 0 {
		h = sinh(s/2) / s
	}
	return value(T(2*h) * h)
}

// StumpffC3 returns dimensionless c3(psi) = sum (-psi)^k/(2k+3)!.
// InvalidInputError names nonfinite psi; NoValueError reports overflow.
func StumpffC3[T Float](psi T) (T, error) {
	if err := checkFinite("psi", psi); err != nil {
		return 0, err
	}
	if abs(psi) <= 1 {
		return value(stumpffSeries(psi, 3))
	}
	s := sqrt(abs(psi))
	if psi > 0 {
		return value((s - sin(s)) / (psi * s))
	}
	sh := sinh(s)
	if isFinite(sh) {
		return value((sh - s) / (-psi * s))
	}
	return value(exp(s-T(3*ln(s))) / 2)
}
