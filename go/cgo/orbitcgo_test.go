//go:build cgo

package orbitcgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	orbit "github.com/ricemath/ricemath-orbit-rust/go"

	"github.com/ricemath/ricemath-orbit-rust/go/internal/fixture"
)

var agreementFunctions = []struct {
	name                 string
	go64, c64, go32, c32 any
}{
	{"true_from_eccentric", orbit.TrueFromEccentric[float64], TrueFromEccentric, orbit.TrueFromEccentric[float32], TrueFromEccentricF32},
	{"eccentric_from_true", orbit.EccentricFromTrue[float64], EccentricFromTrue, orbit.EccentricFromTrue[float32], EccentricFromTrueF32},
	{"mean_from_eccentric", orbit.MeanFromEccentric[float64], MeanFromEccentric, orbit.MeanFromEccentric[float32], MeanFromEccentricF32},
	{"true_from_hyperbolic", orbit.TrueFromHyperbolic[float64], TrueFromHyperbolic, orbit.TrueFromHyperbolic[float32], TrueFromHyperbolicF32},
	{"hyperbolic_from_true", orbit.HyperbolicFromTrue[float64], HyperbolicFromTrue, orbit.HyperbolicFromTrue[float32], HyperbolicFromTrueF32},
	{"mean_from_hyperbolic", orbit.MeanFromHyperbolic[float64], MeanFromHyperbolic, orbit.MeanFromHyperbolic[float32], MeanFromHyperbolicF32},
	{"eccentric_from_mean", orbit.EccentricFromMean[float64], EccentricFromMean, orbit.EccentricFromMean[float32], EccentricFromMeanF32},
	{"hyperbolic_from_mean", orbit.HyperbolicFromMean[float64], HyperbolicFromMean, orbit.HyperbolicFromMean[float32], HyperbolicFromMeanF32},
	{"true_from_parabolic_mean", orbit.TrueFromParabolicMean[float64], TrueFromParabolicMean, orbit.TrueFromParabolicMean[float32], TrueFromParabolicMeanF32},
	{"parabolic_mean_from_true", orbit.ParabolicMeanFromTrue[float64], ParabolicMeanFromTrue, orbit.ParabolicMeanFromTrue[float32], ParabolicMeanFromTrueF32},
	{"true_from_mean", orbit.TrueFromMean[float64], TrueFromMean, orbit.TrueFromMean[float32], TrueFromMeanF32},
	{"stumpff_c2", orbit.StumpffC2[float64], StumpffC2, orbit.StumpffC2[float32], StumpffC2F32},
	{"stumpff_c3", orbit.StumpffC3[float64], StumpffC3, orbit.StumpffC3[float32], StumpffC3F32},
	{"classical_to_state", orbit.ClassicalToState[float64], ClassicalToState, orbit.ClassicalToState[float32], ClassicalToStateF32},
	{"state_to_classical", orbit.StateToClassical[float64], StateToClassical, orbit.StateToClassical[float32], StateToClassicalF32},
	{"equinoctial_to_state", orbit.EquinoctialToState[float64], EquinoctialToState, orbit.EquinoctialToState[float32], EquinoctialToStateF32},
	{"state_to_equinoctial", orbit.StateToEquinoctial[float64], StateToEquinoctial, orbit.StateToEquinoctial[float32], StateToEquinoctialF32},
	{"classical_to_equinoctial", orbit.ClassicalToEquinoctial[float64], ClassicalToEquinoctial, orbit.ClassicalToEquinoctial[float32], ClassicalToEquinoctialF32},
	{"equinoctial_to_classical", orbit.EquinoctialToClassical[float64], EquinoctialToClassical, orbit.EquinoctialToClassical[float32], EquinoctialToClassicalF32},
	{"propagate", orbit.Propagate[float64], Propagate, orbit.Propagate[float32], PropagateF32},
	{"j2_rates", orbit.NewJ2Rates[float64], NewJ2Rates, orbit.NewJ2Rates[float32], NewJ2RatesF32},
	{"hohmann", orbit.NewHohmann[float64], NewHohmann, orbit.NewHohmann[float32], NewHohmannF32},
	{"bielliptic", orbit.Bielliptic[float64], Bielliptic, orbit.Bielliptic[float32], BiellipticF32},
	{"plane_change", orbit.PlaneChange[float64], PlaneChange, orbit.PlaneChange[float32], PlaneChangeF32},
	{"combined_plane_change", orbit.CombinedPlaneChange[float64], CombinedPlaneChange, orbit.CombinedPlaneChange[float32], CombinedPlaneChangeF32},
	{"universal_anomaly", orbit.UniversalAnomaly[float64], UniversalAnomaly, orbit.UniversalAnomaly[float32], UniversalAnomalyF32},
	{"sun_synchronous_inclination", orbit.SunSynchronousInclination[float64], SunSynchronousInclination, orbit.SunSynchronousInclination[float32], SunSynchronousInclinationF32},
	{"lambert", orbit.NewLambert[float64], NewLambert, orbit.NewLambert[float32], NewLambertF32},
}

func tableFor(t testing.TB, suffix string) *fixture.Table {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/values" + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	return table
}

func numberFor(t testing.TB, s string, bits int) float64 {
	t.Helper()
	x, err := strconv.ParseFloat(s, bits)
	if err != nil {
		t.Fatal(err)
	}
	return x
}

// Reflection assembles the public structs without duplicating each replay adapter.
func fillInput(v reflect.Value, args *[]float64) {
	switch v.Kind() {
	case reflect.Struct:
		for i := 0; i < v.NumField(); i++ {
			fillInput(v.Field(i), args)
		}
	case reflect.Array:
		for i := 0; i < v.Len(); i++ {
			fillInput(v.Index(i), args)
		}
	default:
		v.SetFloat((*args)[0])
		*args = (*args)[1:]
	}
}

func callFixture(fn any, args []float64, variant string) (reflect.Value, error) {
	f := reflect.ValueOf(fn)
	in := make([]reflect.Value, f.Type().NumIn())
	for i := range in {
		in[i] = reflect.New(f.Type().In(i)).Elem()
		if in[i].Kind() == reflect.Int {
			if strings.HasPrefix(variant, "retrograde/") {
				in[i].SetInt(1)
			}
		} else {
			fillInput(in[i], &args)
		}
	}
	out := f.Call(in)
	if !out[1].IsNil() {
		err, _ := out[1].Interface().(error)
		return out[0], err
	}
	return out[0], nil
}

func resultField(v reflect.Value, field string) float64 {
	if v.Kind() != reflect.Struct {
		return v.Float()
	}
	normalized := strings.ReplaceAll(field, "_", "")
	for i := 0; i < v.NumField(); i++ {
		name := v.Type().Field(i).Name
		if strings.EqualFold(name, normalized) {
			return v.Field(i).Float()
		}
		if v.Field(i).Kind() == reflect.Array && strings.HasPrefix(field, strings.ToLower(name)+"_") {
			return v.Field(i).Index(strings.Index("xyz", field[len(field)-1:])).Float()
		}
	}
	panic("unknown result field " + field)
}

func errorKind(err error) string {
	if err == nil {
		return "-"
	}
	var in *orbit.InvalidInputError
	if errors.As(err, &in) {
		return "InvalidInput:" + in.Name
	}
	var nv *orbit.NoValueError
	if errors.As(err, &nv) {
		return "NoValue"
	}
	var nc *orbit.NoConvergenceError
	if errors.As(err, &nc) {
		return "NoConvergence"
	}
	return err.Error()
}

// Given every fixture row, when both implementations run, then bounds and typed errors agree.
func TestFixtureAgreement(t *testing.T) {
	for _, precision := range []struct {
		suffix string
		bits   int
		eps    float64
	}{{"", 64, math.Ldexp(1, -52)}, {"_f32", 32, math.Ldexp(1, -23)}} {
		table := tableFor(t, precision.suffix)
		equal, total := 0, 0
		for _, f := range agreementFunctions {
			t.Run(f.name+precision.suffix, func(t *testing.T) {
				rows := 0
				for _, row := range table.Rows {
					if row[table.Col("function")] != f.name {
						continue
					}
					rows++
					args := make([]float64, 0, 8)
					for i := 1; i <= 8; i++ {
						s := row[table.Col("a"+strconv.Itoa(i))]
						if s != "-" {
							args = append(args, numberFor(t, s, precision.bits))
						}
					}
					gofn, cfn := f.go64, f.c64
					if precision.bits == 32 {
						gofn, cfn = f.go32, f.c32
					}
					variant := row[table.Col("variant")]
					gv, ge := callFixture(gofn, args, variant)
					cv, ce := callFixture(cfn, args, variant)
					want := row[table.Col("error")]
					if errorKind(ge) != want || errorKind(ce) != want {
						t.Errorf("%v: want %s; Go %v; cgo %v", args, want, ge, ce)
						continue
					}
					if ge != nil {
						continue
					}
					_, field, found := strings.Cut(variant, "/")
					if !found {
						field = variant
					}
					g, c := resultField(gv, field), resultField(cv, field)
					oracle := numberFor(t, row[table.Col("o")], 64)
					bound := numberFor(t, row[table.Col("k")], 64) * precision.eps * numberFor(t, row[table.Col("scale")], 64)
					if math.IsNaN(g) || math.IsNaN(c) || math.Abs(g-oracle) > bound || math.Abs(c-oracle) > bound || math.Abs(g-c) > 2*bound {
						t.Errorf("%v %s: Go %.17g, cgo %.17g, oracle %.17g, bound %g", args, variant, g, c, oracle, bound)
					}
					total++
					if math.Float64bits(g) == math.Float64bits(c) {
						equal++
					}
				}
				if rows == 0 {
					t.Fatal("no fixture rows")
				}
			})
		}
		t.Logf("%d-bit: equal bits %d / %d value rows", precision.bits, equal, total)
	}
}

// Given eight concurrent callers, when valid and invalid calls mix, then details stay local.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for worker := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := range 100 {
				x := float64(worker*100+i) / 100
				got, err := TrueFromEccentric(x, 0)
				if err != nil || math.Float64bits(got) != math.Float64bits(x) {
					t.Errorf("worker %d: %g %v", worker, got, err)
				}
				_, err = UniversalAnomaly(0, 0, 1, x, 1)
				var detail *orbit.InvalidInputError
				if !errors.As(err, &detail) || detail.Name != "r0" {
					t.Errorf("worker %d: %v", worker, err)
				}
				_, err = TrueFromEccentric(math.NaN(), 0)
				if !errors.As(err, &detail) || detail.Name != "eccentric_anomaly" {
					t.Errorf("worker %d: %v", worker, err)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmarkArgs(b *testing.B, name string) []float64 {
	b.Helper()
	table := tableFor(b, "")
	for _, row := range table.Rows {
		if row[table.Col("function")] == name && row[table.Col("error")] == "-" {
			a := make([]float64, 0, 8)
			for i := 1; i <= 8; i++ {
				s := row[table.Col("a"+strconv.Itoa(i))]
				if s != "-" {
					a = append(a, numberFor(b, s, 64))
				}
			}
			return a
		}
	}
	b.Fatalf("no good row for %s", name)
	return nil
}

func benchUniversal(b *testing.B, f func(float64, float64, float64, float64, float64) (float64, error)) {
	a := benchmarkArgs(b, "universal_anomaly")
	b.ResetTimer()
	for range b.N {
		if _, err := f(a[0], a[1], a[2], a[3], a[4]); err != nil {
			b.Fatal(err)
		}
	}
}

func benchTrue(b *testing.B, f func(float64, float64) (float64, error)) {
	a := benchmarkArgs(b, "true_from_eccentric")
	b.ResetTimer()
	for range b.N {
		if _, err := f(a[0], a[1]); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkUniversalAnomalyGo(b *testing.B)   { benchUniversal(b, orbit.UniversalAnomaly[float64]) }
func BenchmarkUniversalAnomalyCgo(b *testing.B)  { benchUniversal(b, UniversalAnomaly) }
func BenchmarkTrueFromEccentricGo(b *testing.B)  { benchTrue(b, orbit.TrueFromEccentric[float64]) }
func BenchmarkTrueFromEccentricCgo(b *testing.B) { benchTrue(b, TrueFromEccentric) }
