package orbit_test

import (
	"fmt"

	orbit "ricemath.com/orbit"
)

func ExampleCr3bpMassRatio() {
	value, err := orbit.Cr3bpMassRatio(5.972e24, 7.342e22)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.10g\n", value)
	// Output:
	// 0.01214473105
}

func ExampleCr3bpAcceleration() {
	a, err := orbit.Cr3bpAcceleration([3]float64{0.8, 0.1, 0.05}, [3]float64{0, 0.2, 0}, 0.01215058560962404)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%+.8g %+.8g %+.8g\n", a[0], a[1], a[2])
	// Output:
	// -0.037595031 -0.19560058 -0.14780029
}

func ExampleJacobiConstant() {
	c, err := orbit.JacobiConstant([3]float64{0.8, 0.1, 0.05}, [3]float64{0, 0.2, 0}, 0.01215058560962404)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.10g\n", c)
	// Output:
	// 3.131112591
}

func ExampleNewLagrangePoints() {
	p, err := orbit.NewLagrangePoints(0.01215058560962404)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.10g %.10g\n", p.L1[0], p.L4[1])
	// Output:
	// 0.8369151258 0.8660254038
}

func ExampleCr3bpAngularRate() {
	n, err := orbit.Cr3bpAngularRate(4.035032e14, 3.844e8)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.10g\n", n)
	// Output:
	// 2.665314262e-06
}

func ExampleCr3bpToSI() {
	s, err := orbit.Cr3bpToSI(orbit.State[float64]{R: [3]float64{0.8, 0.1, 0.05}, V: [3]float64{0, 0.2, 0}}, 3.844e8, 2.665e-6)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.8g %.8g\n", s.R[0], s.V[1])
	// Output:
	// 3.0752e+08 204.8852
}

func ExampleCr3bpFromSI() {
	s, err := orbit.Cr3bpFromSI(orbit.State[float64]{R: [3]float64{3.0752e8, 3.844e7, 1.922e7}, V: [3]float64{0, 204.9, 0}}, 3.844e8, 2.665e-6)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.8g %.8g\n", s.R[0], s.V[1])
	// Output:
	// 0.8 0.20001445
}

func ExampleCr3bpTimeToSI() {
	v, err := orbit.Cr3bpTimeToSI(6.283185307179586, 2.665e-6)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.8g\n", v)
	// Output:
	// 2357668
}

func ExampleCr3bpTimeFromSI() {
	v, err := orbit.Cr3bpTimeFromSI(2.358e6, 2.665e-6)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.8g\n", v)
	// Output:
	// 6.28407
}

func ExampleStateTransitionMatrix() {
	m, err := orbit.StateTransitionMatrix(orbit.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 1}}, 600.0, 398600.4418)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.8g %.8g\n", m[0][0], m[3][4])
	// Output:
	// 1.4017981 0.22536762
}

func ExamplePropagateCovariance() {
	var p orbit.Matrix6[float64]
	for i := range p {
		p[i][i] = 1e-6
	}
	c, err := orbit.PropagateCovariance(orbit.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 1}}, p, 600.0, 398600.4418)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.8g %.8g\n", c[0][0], c[1][1])
	// Output:
	// 0.45264961 0.33053086
}

func ExamplePropagateCovarianceWithNoise() {
	var p orbit.Matrix6[float64]
	for i := range p {
		p[i][i] = 1e-6
	}
	c, err := orbit.PropagateCovarianceWithNoise(orbit.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 1}}, p, p, 600.0, 398600.4418)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.8g %.8g\n", c[0][0], c[1][1])
	// Output:
	// 0.45265061 0.33053186
}
