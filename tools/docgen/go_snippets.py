"""Go examples of the three-body and covariance functions (docs and example tests)."""
S = {}


def add(rust, go, sig, ren, body):
    S[rust] = {"go": go, "sig": sig, "ren": ren, "body": body}


M = "0.01215058560962404"
PRE = 'if err != nil {\n\tpanic(err)\n}\n'
add("cr3bp_mass_ratio", "Cr3bpMassRatio", "func Cr3bpMassRatio[T Float](m1, m2 T) (T, error)", {},
    'value, err := orbit.Cr3bpMassRatio(5.972e24, 7.342e22)\n' + PRE + 'fmt.Printf("%.10g\\n", value)')
add("cr3bp_acceleration", "Cr3bpAcceleration", "func Cr3bpAcceleration[T Float](r, v [3]T, m T) ([3]T, error)", {},
    'a, err := orbit.Cr3bpAcceleration([3]float64{0.8, 0.1, 0.05}, [3]float64{0, 0.2, 0}, ' + M + ')\n' + PRE +
    'fmt.Printf("%+.8g %+.8g %+.8g\\n", a[0], a[1], a[2])')
add("jacobi_constant", "JacobiConstant", "func JacobiConstant[T Float](r, v [3]T, m T) (T, error)", {},
    'c, err := orbit.JacobiConstant([3]float64{0.8, 0.1, 0.05}, [3]float64{0, 0.2, 0}, ' + M + ')\n' + PRE +
    'fmt.Printf("%.10g\\n", c)')
add("lagrange_points", "NewLagrangePoints", "func NewLagrangePoints[T Float](m T) (LagrangePoints[T], error)", {},
    'p, err := orbit.NewLagrangePoints(' + M + ')\n' + PRE + 'fmt.Printf("%.10g %.10g\\n", p.L1[0], p.L4[1])')
add("cr3bp_angular_rate", "Cr3bpAngularRate", "func Cr3bpAngularRate[T Float](muTotal, a T) (T, error)", {"mu_total": "muTotal"},
    'n, err := orbit.Cr3bpAngularRate(4.035032e14, 3.844e8)\n' + PRE + 'fmt.Printf("%.10g\\n", n)')
ST = 'orbit.State[float64]{R: [3]float64{0.8, 0.1, 0.05}, V: [3]float64{0, 0.2, 0}}'
add("cr3bp_to_si", "Cr3bpToSI", "func Cr3bpToSI[T Float](state State[T], a, n T) (State[T], error)", {},
    's, err := orbit.Cr3bpToSI(' + ST + ', 3.844e8, 2.665e-6)\n' + PRE + 'fmt.Printf("%.8g %.8g\\n", s.R[0], s.V[1])')
add("cr3bp_from_si", "Cr3bpFromSI", "func Cr3bpFromSI[T Float](state State[T], a, n T) (State[T], error)", {},
    's, err := orbit.Cr3bpFromSI(orbit.State[float64]{R: [3]float64{3.0752e8, 3.844e7, 1.922e7}, V: [3]float64{0, 204.9, 0}}, 3.844e8, 2.665e-6)\n' + PRE +
    'fmt.Printf("%.8g %.8g\\n", s.R[0], s.V[1])')
add("cr3bp_time_to_si", "Cr3bpTimeToSI", "func Cr3bpTimeToSI[T Float](t, n T) (T, error)", {},
    'v, err := orbit.Cr3bpTimeToSI(6.283185307179586, 2.665e-6)\n' + PRE + 'fmt.Printf("%.8g\\n", v)')
add("cr3bp_time_from_si", "Cr3bpTimeFromSI", "func Cr3bpTimeFromSI[T Float](t, n T) (T, error)", {},
    'v, err := orbit.Cr3bpTimeFromSI(2.358e6, 2.665e-6)\n' + PRE + 'fmt.Printf("%.8g\\n", v)')
ORB = 'orbit.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 1}}'
add("state_transition_matrix", "StateTransitionMatrix", "func StateTransitionMatrix[T Float](state State[T], dt, mu T) (Matrix6[T], error)", {},
    'm, err := orbit.StateTransitionMatrix(' + ORB + ', 600.0, 398600.4418)\n' + PRE + 'fmt.Printf("%.8g %.8g\\n", m[0][0], m[3][4])')
COV = 'var p orbit.Matrix6[float64]\nfor i := range p {\n\tp[i][i] = 1e-6\n}\n'
add("propagate_covariance", "PropagateCovariance", "func PropagateCovariance[T Float](state State[T], cov Matrix6[T], dt, mu T) (Matrix6[T], error)", {},
    COV + 'c, err := orbit.PropagateCovariance(' + ORB + ', p, 600.0, 398600.4418)\n' + PRE + 'fmt.Printf("%.8g %.8g\\n", c[0][0], c[1][1])')
add("propagate_covariance_with_noise", "PropagateCovarianceWithNoise", "func PropagateCovarianceWithNoise[T Float](state State[T], cov, noise Matrix6[T], dt, mu T) (Matrix6[T], error)", {},
    COV + 'c, err := orbit.PropagateCovarianceWithNoise(' + ORB + ', p, p, 600.0, 398600.4418)\n' + PRE + 'fmt.Printf("%.8g %.8g\\n", c[0][0], c[1][1])')
