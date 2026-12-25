package orbit

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func lin(g ...float64) Output[float64] {
	return Output[float64]{Plain: 1, Gradient: func([]int) ([]float64, error) { return g, nil }}
}

func TestPropagateIndependentAndCorrelated(t *testing.T) {
	names := []string{"a", "b"}
	r, err := run(names, []float64{1, 2}, []float64{0.3, 0.4}, nil, nil, []Output[float64]{lin(2, 3)})
	if err != nil || math.Abs(r[0].Output.StdDev-math.Hypot(0.6, 1.2)) > 1e-15 {
		t.Fatal(r, err)
	}
	c := [][]float64{{1, 0.5}, {0.5, 1}}
	r, err = run(names, []float64{1, 2}, []float64{0.3, 0.4}, nil, c, []Output[float64]{lin(2, 3)})
	want := math.Sqrt(0.36 + 1.44 + 2*0.6*1.2*0.5)
	if err != nil || math.Abs(r[0].Output.StdDev-want) > 1e-15 {
		t.Fatal(r, err)
	}
	r, err = run(names, []float64{1, 2}, []float64{0, 0}, nil, nil, []Output[float64]{lin(2, 3)})
	if err != nil {
		t.Fatal(err)
	}
	if r[0].Output.StdDev != 0 || r[0].Gradient[1] != 3 {
		t.Fatal(r)
	}
	bad := [][]float64{{1, 0.5}, {0.4, 1}}
	_, err = run(names, []float64{1, 2}, []float64{1, 1}, nil, bad, []Output[float64]{lin(2, 3)})
	var ce *BadCorrelationError
	if !errors.As(err, &ce) {
		t.Fatal(err)
	}
}

func TestPropagateInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := run([]string{"a"}, []float64{1}, []float64{s}, nil, nil, []Output[float64]{lin(1)})
		var e *BadStdDevError
		if !errors.As(err, &e) || e.Input != "a" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatal(s, err)
		}
		if err := (Measured[float64]{Value: 1, StdDev: s}).Validate(); !errors.As(err, &e) {
			t.Fatal(err)
		}
	}
}

func TestPropagateRangeWarning(t *testing.T) {
	rg := []Range[float64]{{Lo: 0, HasLo: true}}
	r, err := run([]string{"a"}, []float64{1}, []float64{0.6}, rg, nil, []Output[float64]{lin(1)})
	if err != nil || r[0].Output.Warning == nil || r[0].Output.Warning.Input != "a" ||
		!strings.Contains(r[0].Output.String(), "near_limit: a") {
		t.Fatal(r, err)
	}
	_, err = run([]string{"a"}, []float64{-1}, []float64{0.1}, rg, nil, []Output[float64]{lin(1)})
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != "a" || !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}

// seamOut has two seams; the gradient depends on both sides, so only the full maximizing gradient is right.
func seamOut(step float64) Output[float64] {
	return Output[float64]{
		Plain: 1,
		Seams: []Seam[float64]{
			{Name: "s1", Distance: 1, StdDev: 1, Step: step, Side: 1},
			{Name: "s2", Distance: 1, StdDev: 1, Step: 0, Side: 1},
		},
		Gradient: func(s []int) ([]float64, error) {
			return []float64{float64(2 + s[0]), float64(2 + s[1])}, nil
		},
	}
}

func TestPropagateCorners(t *testing.T) {
	r, err := run([]string{"a", "b"}, []float64{0, 0}, []float64{0.1, 0.1}, nil, nil, []Output[float64]{seamOut(0.001)})
	if err != nil {
		t.Fatal(err)
	}
	u := math.Hypot(0.3, 0.3)
	o := r[0]
	if o.Output.Warning == nil || o.Output.Warning.Kind != WarningNearLimit || math.Abs(o.Output.StdDev-(u+0.001)) > 1e-15 {
		t.Fatal(o)
	}
	if got := (Inputs[float64]{StdDev: []float64{0.1, 0.1}}).StdDevOf(o.Gradient); math.Abs(got-o.Output.StdDev) > 1e-15 {
		t.Fatal(got)
	}
	r, err = run([]string{"a", "b"}, []float64{0, 0}, []float64{0, 0}, nil, nil, []Output[float64]{seamOut(0)})
	if err != nil || r[0].Output.StdDev != 0 || r[0].Output.Warning == nil || math.IsNaN(r[0].Gradient[0]) {
		t.Fatal(r, err)
	}
}

func TestPropagateJumpAvailability(t *testing.T) {
	r, err := run([]string{"a", "b"}, []float64{0, 0}, []float64{0.1, 0.1}, nil, nil, []Output[float64]{seamOut(1), lin(1, 1)})
	if err != nil || !math.IsNaN(r[0].Output.Value) || r[0].Output.Err == nil || r[1].Output.Err != nil || r[1].Output.StdDev == 0 {
		t.Fatal(r, err)
	}
	_, err = run([]string{"a", "b"}, []float64{0, 0}, []float64{0.1, 0.1}, nil, nil, []Output[float64]{seamOut(1)})
	var e *UnavailableError
	if !errors.As(err, &e) {
		t.Fatal(err)
	}
}

func run(names []string, values, std []float64, ranges []Range[float64], corr [][]float64, outs []Output[float64]) ([]Propagated[float64], error) {
	return Inputs[float64]{Names: names, Values: values, StdDev: std, Ranges: ranges, Correlation: corr}.Propagate(outs)
}
