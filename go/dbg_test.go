package orbit

import "testing"

func TestDbg(t *testing.T) {
	v, err := TrueLongitudeFromMean(0.1, 0.2, 0.001)
	p, err2 := TrueLongitudeFromMeanPropagate([]float64{0.1, 0.2, 0.001}, []float64{0, 0, 0.01}, nil)
	t.Log(v, err, p, err2)
}
