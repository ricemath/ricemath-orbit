package orbit

import "testing"

// Scenario: a longitude output that is far from the wrap keeps its deviation.
func TestLongitudeAwayFromWrap(t *testing.T) {
	p, err := TrueLongitudeFromMeanPropagate([]float64{0.1, 0.2, 0.001}, []float64{0, 0, 0.01}, nil)
	if err != nil || !(p.Output.StdDev > 0) {
		t.Fatalf("%v %v", p, err)
	}
}
