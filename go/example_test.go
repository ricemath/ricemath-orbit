package orbit_test

import (
	"errors"
	"fmt"
	"math"

	orbit "github.com/ricemath/ricemath-orbit-rust/go"
)

func ExampleTrueFromEccentric() {
	// docs:start
	nu, err := orbit.TrueFromEccentric(0.0, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("true anomaly: %.10g rad\n", nu)
	// docs:end

	// Output:
	// true anomaly: 0 rad
}

func ExampleNewJ2Rates() {
	rates, err := orbit.NewJ2Rates(7000.0, 0.001, 0.9, 398600.4418, 0.00108262668, 6378.137)
	if err != nil {
		panic(err)
	}
	fmt.Printf("J2 rates: %.10g %.10g %.10g rad/s\n", rates.RaanDot, rates.ArgpDot, rates.MeanAnomalyDot)
	// Output:
	// J2 rates: -9.034461225e-07 6.77279241e-07 0.001078123301 rad/s
}

func ExampleStumpffC2() {
	c2, err := orbit.StumpffC2(0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("c2: %.10g\n", c2)
	// Output:
	// c2: 0.5
}

func ExampleEquinoctialToState() {
	state, err := orbit.EquinoctialToState(orbit.Equinoctial[float64]{P: 1}, 1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("r: %.10g %.10g %.10g\nv: %.10g %.10g %.10g\n",
		state.R[0], state.R[1], state.R[2], state.V[0], state.V[1], state.V[2])
	// Output:
	// r: 1 0 0
	// v: 0 1 0
}

func Example_errors() {
	// docs:start
	_, err := orbit.TrueFromEccentric(math.NaN(), 0.5)
	fmt.Printf("invalid input: %t\n", errors.Is(err, orbit.ErrInvalidInput))
	var detail *orbit.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// field: eccentric_anomaly; reason: must be finite
	// error: invalid input eccentric_anomaly: must be finite
}
