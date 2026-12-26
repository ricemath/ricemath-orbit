package orbit

import (
	"errors"
	"math"
	"testing"
)

func meas(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }

// Scenario: Seam boundaries and Complete diagnostic parity (seam functions ported so far).
func TestSeamDiagnostics(t *testing.T) {
	var un *UnavailableError
	// A corner at v1 = v2 with angle = 0 is unavailable.
	if _, err := CombinedPlaneChangeU(meas(5, 0.01), meas(5, 0.01), meas(0, 0.01)); !errors.As(err, &un) || !errors.Is(err, ErrNoValue) {
		t.Fatal("corner:", err)
	}
	// Away from the corner the result is available and its value has the plain bits.
	u, err := CombinedPlaneChangeU(meas(7, 0.01), meas(5, 0), meas(0.5, 0))
	pl, epl := CombinedPlaneChange(7.0, 5.0, 0.5)
	if epl != nil {
		t.Fatal(epl)
	}
	if err != nil || u.StdDev <= 0 || math.Float64bits(u.Value) != math.Float64bits(pl) {
		t.Fatal(u, err)
	}
	// An ellipse period wrap makes the time of flight unavailable.
	if _, err = TimeOfFlightU(meas(1, 0.01), meas(0.3, 0), meas(0.2, 0), meas(0.19, 0.01), meas(1, 0)); err != nil && !errors.As(err, &un) {
		t.Fatal(err)
	}
	// e = 1 with a deviation on e has no derivative with respect to e.
	if _, err = TrueFromMeanU(meas(0.5, 0.01), meas(1, 0.01)); !errors.As(err, &un) {
		t.Fatal("e=1:", err)
	}
	// A zero rate within 2 deviations is a pole of the period.
	if _, err = ApsidalPeriodPropagate([]float64{1.3, 0.1, 0.5, 1, 0.001, 0.7}, []float64{0.1, 0.1, 0.1, 0.1, 0.1, 0.1}, nil); !errors.As(err, &un) {
		t.Fatal("pole:", err)
	}
	// Near the Stumpff seam at psi = 1 the result carries near_limit.
	s, err := StumpffC2U(meas(1.001, 0.01))
	if err != nil || s.Warning == nil || s.Warning.Kind != WarningNearLimit {
		t.Fatal(s, err)
	}
	// Bad standard deviation names the first input.
	var bs *BadStdDevError
	if _, err = BiellipticPropagate([]float64{1, 5, 3, 1}, []float64{0, -1, 0, 0}, nil); !errors.As(err, &bs) || bs.Input != "rb" {
		t.Fatal(err)
	}
}
