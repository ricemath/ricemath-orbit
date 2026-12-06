package orbit

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-orbit-rust/go/internal/fixture"
)

// Replay helper, ported from tests/common/mod.rs. One function runs over all
// its rows of values.tsv (float64) or values_f32.tsv (float32).
//
// Column error: NoValue must give a NoValueError; InvalidInput:<name> must
// give an InvalidInputError with that name.
// Route O, other rows: |y - o| <= k * eps * scale (a row with scale 0 must give
// exactly o; eps is the machine epsilon of T).
// Route X: |y - x| <= k * eps * scale + |x - o| where the row has an x.
//
// The function under test is given as f(option, field, args): the column
// variant is <field> or <option>/<field> (option is "" when there is none;
// field is "-" for a function with one result); args holds the numeric
// arguments a1 .. a8 of the row that are not "-", in signature order.

// replayReport holds the counts of a replay.
type replayReport struct {
	rows, errorRows, xRows int
	worst                  float64 // largest route O error in units of eps*scale
}

var errNoNumber = errors.New("no number")

type replayFunc[T Float] func(option, field string, args []T) (T, error)

type replayColumns struct {
	function, variant, errorCol, o, scale, k, x int
	args                                        [8]int
}

func replayColumnsOf(t *fixture.Table) (replayColumns, error) {
	var c replayColumns
	var missing []string
	col := func(name string) int {
		i := t.Col(name)
		if i < 0 {
			missing = append(missing, name)
		}
		return i
	}
	c.function, c.variant, c.errorCol = col("function"), col("variant"), col("error")
	c.o, c.scale, c.k, c.x = col("o"), col("scale"), col("k"), col("x")
	for i := range c.args {
		c.args[i] = col("a" + strconv.Itoa(i+1))
	}
	if len(missing) > 0 {
		return c, fmt.Errorf("no column %s", strings.Join(missing, ", "))
	}
	return c, nil
}

func replayNum(field string) (float64, error) {
	v, ok, err := fixture.Float(field)
	if err != nil || !ok {
		return 0, fmt.Errorf("bad number %q: %w", field, errors.Join(err, errNoNumber))
	}
	return v, nil
}

// replayCheckError checks a row that must give an error; it returns a failure text or "".
func replayCheckError(want string, err error) string {
	var in *InvalidInputError
	var nv *NoValueError
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		if errors.As(err, &in) && in.Name == name {
			return ""
		}
	} else if errors.As(err, &nv) {
		return ""
	}
	return fmt.Sprintf("expected %s, got %v", want, err)
}

// replayCheckRow checks one row whose result is y, err; it adds to the report
// and returns the failure texts.
func replayCheckRow[T Float](c *replayColumns, r []string, y T, err error, rep *replayReport) ([]string, error) {
	if want := r[c.errorCol]; want != "-" {
		rep.errorRows++
		if msg := replayCheckError(want, err); msg != "" {
			return []string{msg}, nil
		}
		return nil, nil
	}
	o, e1 := replayNum(r[c.o])
	scale, e2 := replayNum(r[c.scale])
	k, e3 := replayNum(r[c.k])
	if e := errors.Join(e1, e2, e3); e != nil {
		return nil, e
	}
	if err != nil {
		return []string{fmt.Sprintf("expected %e, got the error %v", o, err)}, nil
	}
	got := float64(y)
	unit := float64(epsilon[T]()) * scale
	bound := k * unit
	dev := math.Abs(got - o)
	if unit > 0 {
		rep.worst = math.Max(rep.worst, dev/unit)
	}
	var fails []string
	if math.IsNaN(dev) || dev > bound {
		fails = append(fails, fmt.Sprintf("route O: got %e, oracle %e, error %e, bound %e", got, o, dev, bound))
	}
	if r[c.x] != "-" {
		x, e := replayNum(r[c.x])
		if e != nil {
			return nil, e
		}
		rep.xRows++
		dx := math.Abs(got - x)
		if math.IsNaN(dx) || dx > bound+math.Abs(x-o) {
			fails = append(fails, fmt.Sprintf("route X: got %e, x %e", got, x))
		}
	}
	return fails, nil
}

func replayArgs[T Float](c *replayColumns, r []string) ([]T, error) {
	bits := 64
	if is32[T]() {
		bits = 32
	}
	var args []T
	for _, i := range c.args {
		if r[i] == "-" {
			continue
		}
		v, err := strconv.ParseFloat(r[i], bits)
		if err != nil {
			return nil, fmt.Errorf("bad argument %q", r[i])
		}
		args = append(args, T(v))
	}
	return args, nil
}

// replayRows runs every row of function through f. The error starts with
// "failed rows" when checks fail; other errors name the fixture problem.
func replayRows[T Float](function string, f replayFunc[T]) (replayReport, error) {
	var rep replayReport
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", name))
	if err != nil {
		return rep, err
	}
	c, err := replayColumnsOf(table)
	if err != nil {
		return rep, fmt.Errorf("%s: %w", name, err)
	}
	var failures []string
	for _, r := range table.Rows {
		if r[c.function] != function {
			continue
		}
		rep.rows++
		args, err := replayArgs[T](&c, r)
		if err != nil {
			return rep, err
		}
		variant := r[c.variant]
		option, field, found := strings.Cut(variant, "/")
		if !found {
			option, field = "", variant
		}
		y, ferr := f(option, field, args)
		fails, err := replayCheckRow(&c, r, y, ferr, &rep)
		if err != nil {
			return rep, err
		}
		for _, msg := range fails {
			failures = append(failures, fmt.Sprintf("%s %s variant=%s args=%v: %s", name, function, variant, args, msg))
		}
	}
	if rep.rows == 0 {
		return rep, fmt.Errorf("%s: no rows of %s", name, function)
	}
	if len(failures) > 0 {
		return rep, fmt.Errorf("failed rows (%s, %d):\n%s", name, len(failures), strings.Join(failures, "\n"))
	}
	return rep, nil
}

// replay runs replayRows, logs the report and reports all failures in one t.Errorf.
func replay[T Float](t *testing.T, function string, f replayFunc[T]) replayReport {
	t.Helper()
	rep, err := replayRows(function, f)
	if err != nil {
		t.Errorf("%v", err)
		return rep
	}
	t.Logf("%s: rows %d, error rows %d, x rows %d, worst %.3g", function, rep.rows, rep.errorRows, rep.xRows, rep.worst)
	return rep
}

// replayCounts replays a function of two arguments and returns (rows, error rows).
func replayCounts[T Float](t *testing.T, function string, f func(a, b T) (T, error)) [2]int {
	t.Helper()
	rep := replay(t, function, func(_, _ string, a []T) (T, error) {
		if len(a) < 2 {
			return 0, errors.New("too few arguments")
		}
		return f(a[0], a[1])
	})
	return [2]int{rep.rows, rep.errorRows}
}

func TestReplayGuardRejectsWrongResults(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + math.Ldexp(1, -40)} {
		_, err := replayRows("true_from_eccentric", func(_, _ string, a []float64) (float64, error) {
			y, err := TrueFromEccentric(a[0], a[1])
			return y * factor, err
		})
		if err == nil || !strings.HasPrefix(err.Error(), "failed rows") {
			t.Fatalf("factor %v: want failed rows, got %v", factor, err)
		}
	}
	_, err := replayRows("no_such_function", func(_, _ string, _ []float64) (float64, error) { return 0, nil })
	if err == nil || strings.HasPrefix(err.Error(), "failed rows") {
		t.Fatalf("a function without rows must fail: %v", err)
	}
	// An error row that gets a value fails too.
	_, err = replayRows("true_from_eccentric", func(_, _ string, a []float64) (float64, error) {
		y, conversionErr := TrueFromEccentric(a[0], math.Mod(a[1], 1))
		// Deliberately suppress invalid-input errors to test the replay guard.
		var invalidInput *InvalidInputError
		if conversionErr != nil && !errors.As(conversionErr, &invalidInput) {
			t.Fatalf("unexpected anomaly conversion error: %v", conversionErr)
		}
		return y, nil
	})
	if err == nil || !strings.HasPrefix(err.Error(), "failed rows") {
		t.Fatalf("want failed rows, got %v", err)
	}
}

func TestReplayFloatHelpers(t *testing.T) {
	if is32[float64]() || !is32[float32]() {
		t.Fatal("is32")
	}
	if epsilon[float64]() != math.Pow(2, -52) || epsilon[float32]() != float32(math.Pow(2, -23)) {
		t.Fatal("epsilon")
	}
	nan := math.NaN()
	if fmin(nan, 1) != 1 || fmax(nan, 1) != 1 || fmin(1.0, 2) != 1 || fmax(float32(1), 2) != 2 {
		t.Fatal("fmin, fmax: other when the first is NaN")
	}
	if isFinite(math.Inf(1)) || isFinite(float32(nan)) || !isFinite(-1e300) {
		t.Fatal("isFinite")
	}
	cases := []struct {
		name      string
		got, want float64
	}{
		{"abs", abs(-2.5), 2.5},
		{"copysign", copysign(2.0, -1), -2},
		{"round", round(2.5), 3},
		{"sqrt", sqrt(4.0), 2},
		{"cbrt", cbrt(27.0), 3},
		{"hypot", hypot(3.0, 4), 5},
		{"exp", exp(0.0), 1},
		{"expM1", expM1(0.0), 0},
		{"ln", ln(1.0), 0},
		{"ln1p", ln1p(0.0), 0},
		{"sin", sin(0.0), 0},
		{"cos", cos(0.0), 1},
		{"tan", tan(0.0), 0},
		{"asin", asin(1.0), math.Pi / 2},
		{"acos", acos(1.0), 0},
		{"atan", atan(0.0), 0},
		{"atan2", atan2(1.0, 0), math.Pi / 2},
		{"sinh", sinh(0.0), 0},
		{"cosh", cosh(0.0), 1},
		{"tanh", tanh(0.0), 0},
		{"asinh", asinh(0.0), 0},
		{"atanh", atanh(0.0), 0},
		{"float32 sqrt", float64(sqrt(float32(9))), 3},
		{"float32 hypot", float64(hypot(float32(3), 4)), 5},
	}
	for _, tc := range cases {
		if math.Float64bits(tc.got) != math.Float64bits(tc.want) {
			t.Errorf("%s: got %v, want %v", tc.name, tc.got, tc.want)
		}
	}
	if fromF64[float32](0.5) != 0.5 || !math.Signbit(float64(round(float32(-0.4)))) {
		t.Fatal("fromF64 or round")
	}
}
