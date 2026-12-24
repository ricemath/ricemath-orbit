package orbit

// Uncertain forms of the anomaly functions that were not yet ported, from anomaly_u.rs.

func ellWarn[T Float](e, se T) *Warning {
	z, one := T(0), T(1)
	return nearWarning("e", e, se, &z, &one)
}

func hypWarn[T Float](e, se T) *Warning { return warnWhen(e-2*se <= 1, "e") }

func meanEccSpec[T Float](x, e T) smoothSpec[T] {
	return spec1([]string{"eccentric_anomaly", "e"}, func() (T, error) { return MeanFromEccentric(x, e) },
		func(T) []T { return []T{1 - e*cos(x), -sin(x)} },
		func(_ T, _ []T, in Inputs[T]) *Warning { return ellWarn(e, in.StdDev[1]) })
}

func meanHypSpec[T Float](h, e T) smoothSpec[T] {
	return spec1([]string{"hyperbolic_anomaly", "e"}, func() (T, error) { return MeanFromHyperbolic(h, e) },
		func(T) []T { return []T{e*cosh(h) - 1, sinh(h)} },
		func(_ T, _ []T, in Inputs[T]) *Warning { return hypWarn(e, in.StdDev[1]) })
}

func hypFromTrueSpec[T Float](nu, e T) smoothSpec[T] {
	return spec1([]string{"true_anomaly", "e"}, func() (T, error) { return HyperbolicFromTrue(nu, e) },
		func(v T) []T {
			q := sqrt((e - 1) * (e + 1))
			return []T{(e*cosh(v) - 1) / q, sinh(v) / (q * q)}
		},
		func(_ T, _ []T, in Inputs[T]) *Warning {
			edge := acos(-1 / e)
			return firstWarning(warnWhen(abs(nu)+2*in.StdDev[0] >= edge, "true_anomaly"), hypWarn(e, in.StdDev[1]))
		})
}

// MeanFromEccentricPropagate is MeanFromEccentric with a gradient and a standard deviation.
func MeanFromEccentricPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(2, values, stdDev, correlation, func() smoothSpec[T] { return meanEccSpec(values[0], values[1]) })
}

// MeanFromEccentricU is MeanFromEccentric for measured inputs.
func MeanFromEccentricU[T Float](eccentricAnomaly, e Measured[T]) (Uncertain[T], error) {
	return oneU(meanEccSpec(eccentricAnomaly.Value, e.Value), eccentricAnomaly, e)
}

// MeanFromHyperbolicPropagate is MeanFromHyperbolic with a gradient and a standard deviation.
func MeanFromHyperbolicPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(2, values, stdDev, correlation, func() smoothSpec[T] { return meanHypSpec(values[0], values[1]) })
}

// MeanFromHyperbolicU is MeanFromHyperbolic for measured inputs.
func MeanFromHyperbolicU[T Float](hyperbolicAnomaly, e Measured[T]) (Uncertain[T], error) {
	return oneU(meanHypSpec(hyperbolicAnomaly.Value, e.Value), hyperbolicAnomaly, e)
}

// HyperbolicFromTruePropagate is HyperbolicFromTrue with a gradient and a standard deviation.
func HyperbolicFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(2, values, stdDev, correlation, func() smoothSpec[T] { return hypFromTrueSpec(values[0], values[1]) })
}

// HyperbolicFromTrueU is HyperbolicFromTrue for measured inputs.
func HyperbolicFromTrueU[T Float](trueAnomaly, e Measured[T]) (Uncertain[T], error) {
	return oneU(hypFromTrueSpec(trueAnomaly.Value, e.Value), trueAnomaly, e)
}
