package orbit

// Numbers with an uncertainty, ported from the rules in src/uncertain.rs.
//
// The output variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j].
// Plain calls do not use this file.

import (
	"fmt"
	"math"
)

// Measured is a value with its standard deviation.
type Measured[T Float] struct{ Value, StdDev T }

// Validate returns a *BadStdDevError for a negative, infinite or NaN standard deviation.
func (m Measured[T]) Validate() error {
	if !validStdDev(m.StdDev) {
		return &BadStdDevError{}
	}
	return nil
}

func validStdDev[T Float](s T) bool { return isFinite(s) && s >= 0 }

// Warning is a note on a result that is still complete.
type Warning struct{ Kind, Input string }

// WarningNearLimit is the only warning kind.
const WarningNearLimit = "near_limit"

// String displays the warning as kind: input.
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Uncertain is a result with its standard deviation. When Err is not nil the
// output has no correct standard deviation and Value and StdDev are NaN.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
	Err           error
}

// String displays the value, the deviation, and the warning or the error.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return fmt.Sprintf("NaN (%v)", u.Err)
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is one output with its gradient (also of an exact input).
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
}

// BadStdDevError names an input whose standard deviation is negative, infinite or NaN.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrInvalidInput.
func (e *BadStdDevError) Is(target error) bool { return target == ErrInvalidInput }

// BadCorrelationError describes a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrInvalidInput }

// UnavailableError says that an output has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *UnavailableError) Is(target error) bool { return target == ErrNoValue }

// Range is the valid range of an input: Lo is a closed end, Hi an open end.
type Range[T Float] struct {
	Lo, Hi       T
	HasLo, HasHi bool
}

// Seam is a branch seam of one output. Distance is the distance of the
// branch-deciding quantity from the seam, StdDev its propagated deviation and
// Step the size of the output step across the seam. Side is the nominal side, -1 or +1.
type Seam[T Float] struct {
	Name                   string
	Distance, StdDev, Step T
	Side                   int
}

// Output is one output of a propagate call. Gradient returns the gradient for
// a choice of sides (one entry, -1 or +1, per seam).
type Output[T Float] struct {
	Plain    T
	Seams    []Seam[T]
	Gradient func(sides []int) ([]T, error)
}

// Inputs is the set of inputs of a propagate call. Names, Values and StdDev
// have one entry per input; Ranges may be nil; a nil Correlation is the identity.
type Inputs[T Float] struct {
	Names       []string
	Values      []T
	StdDev      []T
	Ranges      []Range[T]
	Correlation [][]T
}

// StdDevOf returns sqrt of the sum g[i] g[j] u[i] u[j] r[i][j]. It checks no argument.
func (in Inputs[T]) StdDevOf(gradient []T) T {
	var variance float64
	for i := range gradient {
		for j := range gradient {
			r := 0.0
			switch {
			case in.Correlation != nil:
				r = float64(in.Correlation[i][j])
			case i == j:
				r = 1
			}
			variance += float64(gradient[i]) * float64(in.StdDev[i]) * float64(gradient[j]) * float64(in.StdDev[j]) * r
		}
	}
	if variance > 0 {
		return T(math.Sqrt(variance))
	}
	return 0
}

// checkCorrelation checks symmetry, unit diagonal and positive semidefiniteness.
func checkCorrelation[T Float](r [][]T, n int) error {
	if len(r) != n {
		return &BadCorrelationError{"has the wrong size"}
	}
	for _, row := range r {
		if len(row) != n {
			return &BadCorrelationError{"has the wrong size"}
		}
	}
	tol := 1000 * float64(epsilon[T]())
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			if !isFinite(r[i][j]) {
				return &BadCorrelationError{"is not finite"}
			}
			if r[i][j] != r[j][i] {
				return &BadCorrelationError{"is not symmetric"}
			}
		}
		if r[i][i] != 1 {
			return &BadCorrelationError{"has a diagonal other than 1"}
		}
	}
	notPSD := &BadCorrelationError{"is not positive semidefinite"}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := 1.0
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -tol {
			return notPSD
		}
		piv := 0.0
		if d > tol {
			piv = math.Sqrt(d)
		}
		for i := j + 1; i < n; i++ {
			s := float64(r[i][j])
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			switch {
			case piv > 0:
				l[i][j] = s / piv
			case math.Abs(s) > math.Sqrt(tol):
				return notPSD
			}
		}
		l[j][j] = piv
	}
	return nil
}

// Propagate propagates the standard deviations of the inputs through the outputs.
//
// names, values, stdDev and ranges have one entry per input (ranges may be nil).
// A *BadStdDevError names the first bad standard deviation, a
// *BadCorrelationError a bad correlation, and an *InvalidInputError a nominal
// value outside its range. An input whose value plus or minus 2 standard
// deviations leaves its range gives a near_limit warning and no error. A
// nearby seam is a corner when its step s is at most 0.01 times the largest
// deviation u: the maximizing gradient over all side combinations is used, the
// deviation is u+s and the result carries near_limit. Otherwise the output is
// NaN with an Err. The call returns an error when no output remains.
func (in Inputs[T]) Propagate(outputs []Output[T]) ([]Propagated[T], error) {
	warn, err := in.check()
	if err != nil {
		return nil, err
	}
	res := make([]Propagated[T], 0, len(outputs))
	usable := 0
	for _, o := range outputs {
		p, err := in.propagateOne(o, warn)
		if err != nil {
			nan := T(math.NaN())
			p = Propagated[T]{Output: Uncertain[T]{Value: nan, StdDev: nan, Err: err}}
		} else {
			usable++
		}
		res = append(res, p)
	}
	if usable == 0 {
		err := error(&UnavailableError{"no output has a correct standard deviation"})
		if len(res) > 0 {
			err = res[0].Output.Err
		}
		return res, err
	}
	return res, nil
}

// check validates the inputs and returns the near_limit warning, if any.
func (in Inputs[T]) check() (*Warning, error) {
	names, values, stdDev, ranges, correlation := in.Names, in.Values, in.StdDev, in.Ranges, in.Correlation
	n := len(values)
	if len(names) != n || len(stdDev) != n || (ranges != nil && len(ranges) != n) {
		return nil, &InvalidInputError{Name: "inputs", Reason: "lengths differ"}
	}
	for i, s := range stdDev {
		if !validStdDev(s) {
			return nil, &BadStdDevError{Input: names[i]}
		}
	}
	if correlation != nil {
		if err := checkCorrelation(correlation, n); err != nil {
			return nil, err
		}
	}
	var warn *Warning
	for i, rg := range ranges {
		v := values[i]
		if math.IsNaN(float64(v)) || (rg.HasLo && v < rg.Lo) || (rg.HasHi && v >= rg.Hi) {
			return nil, &InvalidInputError{Name: names[i], Reason: "outside the valid range"}
		}
		w := 2 * stdDev[i]
		if warn == nil && ((rg.HasLo && v-w < rg.Lo) || (rg.HasHi && v+w >= rg.Hi)) {
			warn = &Warning{Kind: WarningNearLimit, Input: names[i]}
		}
	}
	return warn, nil
}

func (in Inputs[T]) propagateOne(o Output[T], warn *Warning) (Propagated[T], error) {
	sides := make([]int, len(o.Seams))
	var near []int
	for i, s := range o.Seams {
		sides[i] = s.Side
		if s.Distance <= 2*s.StdDev {
			near = append(near, i)
		}
	}
	best, bestU := []T(nil), T(-1)
	for mask := 0; mask < 1<<len(near); mask++ {
		trial := append([]int(nil), sides...)
		for b, idx := range near {
			trial[idx] = -1
			if mask>>b&1 == 1 {
				trial[idx] = 1
			}
		}
		g, err := o.Gradient(trial)
		if err != nil {
			return Propagated[T]{}, err
		}
		for _, x := range g {
			if !isFinite(x) {
				return Propagated[T]{}, &UnavailableError{"the derivative is not finite"}
			}
		}
		if u := in.StdDevOf(g); u > bestU || math.IsNaN(float64(u)) || math.IsNaN(float64(bestU)) {
			best, bestU = g, u
		}
	}
	u := bestU
	if !isFinite(u) {
		return Propagated[T]{}, &UnavailableError{"the standard deviation is not finite"}
	}
	if len(near) > 0 {
		var step T
		for _, idx := range near {
			step = fmax(step, abs(o.Seams[idx].Step))
		}
		if step > T(0.01)*u {
			return Propagated[T]{}, &UnavailableError{"the output jumps within 2 standard deviations of " + o.Seams[near[0]].Name}
		}
		if warn == nil {
			warn = &Warning{Kind: WarningNearLimit, Input: o.Seams[near[0]].Name}
		}
		if u > 0 {
			scaled := make([]T, len(best))
			for i, x := range best {
				scaled[i] = x * ((u + step) / u)
			}
			best = scaled
		}
		u += step
	}
	return Propagated[T]{Output: Uncertain[T]{Value: o.Plain, StdDev: u, Warning: warn}, Gradient: best}, nil
}
