//go:build cgo

package orbitcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_orbit_capi.a -ldl -lpthread -lm
#include "ricemath_orbit.h"
*/
import "C"

import (
	"fmt"
	"strings"
)

func statusError(code C.int32_t, d *C.rm_orbit_error_detail, names string) error {
	if code == 0 {
		return nil
	}
	reason := C.GoString(&d.reason[0])
	switch int32(code) & 255 {
	case C.RM_ORBIT_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		args := strings.Split(names, ",")
		if pos := int(code)/256 - 1; name == "" && pos >= 0 && pos < len(args) {
			name = args[pos]
		}
		return &orbit.InvalidInputError{Name: name, Reason: reason}
	case C.RM_ORBIT_NO_VALUE:
		return &orbit.NoValueError{Reason: reason}
	case C.RM_ORBIT_NO_CONVERGENCE:
		return &orbit.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("orbitcgo: %s (status %d): %s", C.GoString(C.rm_orbit_error_kind_name(code)), int32(code), reason)
	}
}

func invoke[O, R any](convert func(O) R, names string, call func(*O, *C.rm_orbit_error_detail) C.int32_t) (R, error) {
	var out O
	var detail C.rm_orbit_error_detail
	code := call(&out, &detail)
	return convert(out), statusError(code, &detail, names)
}

func number[T orbit.Float, N ~float32 | ~float64](n N) T { return T(n) }

func stateFromC64(x C.rm_orbit_state) orbit.State[float64] {
	return orbit.State[float64]{R: [3]float64{float64(x.r[0]), float64(x.r[1]), float64(x.r[2])}, V: [3]float64{float64(x.v[0]), float64(x.v[1]), float64(x.v[2])}}
}

func stateToC64(x orbit.State[float64]) C.rm_orbit_state {
	return C.rm_orbit_state{r: [3]C.double{C.double(x.R[0]), C.double(x.R[1]), C.double(x.R[2])}, v: [3]C.double{C.double(x.V[0]), C.double(x.V[1]), C.double(x.V[2])}}
}

func classicalFromC64(x C.rm_orbit_classical) orbit.Classical[float64] {
	return orbit.Classical[float64]{P: float64(x.p), E: float64(x.e), I: float64(x.i), Raan: float64(x.raan), Argp: float64(x.argp), Nu: float64(x.nu)}
}

func classicalToC64(x orbit.Classical[float64]) C.rm_orbit_classical {
	return C.rm_orbit_classical{p: C.double(x.P), e: C.double(x.E), i: C.double(x.I), raan: C.double(x.Raan), argp: C.double(x.Argp), nu: C.double(x.Nu)}
}

func equinoctialFromC64(x C.rm_orbit_equinoctial) orbit.Equinoctial[float64] {
	return orbit.Equinoctial[float64]{P: float64(x.p), F: float64(x.f), G: float64(x.g), H: float64(x.h), K: float64(x.k), L: float64(x.l)}
}

func equinoctialToC64(x orbit.Equinoctial[float64]) C.rm_orbit_equinoctial {
	return C.rm_orbit_equinoctial{p: C.double(x.P), f: C.double(x.F), g: C.double(x.G), h: C.double(x.H), k: C.double(x.K), l: C.double(x.L)}
}

func lambert_resultFromC64(x C.rm_orbit_lambert_result) orbit.Lambert[float64] {
	return orbit.Lambert[float64]{V1: [3]float64{float64(x.v1[0]), float64(x.v1[1]), float64(x.v1[2])}, V2: [3]float64{float64(x.v2[0]), float64(x.v2[1]), float64(x.v2[2])}}
}

func hohmann_resultFromC64(x C.rm_orbit_hohmann_result) orbit.Hohmann[float64] {
	return orbit.Hohmann[float64]{Dv1: float64(x.dv1), Dv2: float64(x.dv2), Tof: float64(x.tof)}
}

func bielliptic_resultFromC64(x C.rm_orbit_bielliptic_result) orbit.BiElliptic[float64] {
	return orbit.BiElliptic[float64]{Dv1: float64(x.dv1), Dv2: float64(x.dv2), Dv3: float64(x.dv3), Tof: float64(x.tof)}
}

func j2_rates_resultFromC64(x C.rm_orbit_j2_rates_result) orbit.J2Rates[float64] {
	return orbit.J2Rates[float64]{RaanDot: float64(x.raan_dot), ArgpDot: float64(x.argp_dot), MeanAnomalyDot: float64(x.mean_anomaly_dot)}
}

func stateFromC32(x C.rm_orbit_state_f32) orbit.State[float32] {
	return orbit.State[float32]{R: [3]float32{float32(x.r[0]), float32(x.r[1]), float32(x.r[2])}, V: [3]float32{float32(x.v[0]), float32(x.v[1]), float32(x.v[2])}}
}

func stateToC32(x orbit.State[float32]) C.rm_orbit_state_f32 {
	return C.rm_orbit_state_f32{r: [3]C.float{C.float(x.R[0]), C.float(x.R[1]), C.float(x.R[2])}, v: [3]C.float{C.float(x.V[0]), C.float(x.V[1]), C.float(x.V[2])}}
}

func classicalFromC32(x C.rm_orbit_classical_f32) orbit.Classical[float32] {
	return orbit.Classical[float32]{P: float32(x.p), E: float32(x.e), I: float32(x.i), Raan: float32(x.raan), Argp: float32(x.argp), Nu: float32(x.nu)}
}

func classicalToC32(x orbit.Classical[float32]) C.rm_orbit_classical_f32 {
	return C.rm_orbit_classical_f32{p: C.float(x.P), e: C.float(x.E), i: C.float(x.I), raan: C.float(x.Raan), argp: C.float(x.Argp), nu: C.float(x.Nu)}
}

func equinoctialFromC32(x C.rm_orbit_equinoctial_f32) orbit.Equinoctial[float32] {
	return orbit.Equinoctial[float32]{P: float32(x.p), F: float32(x.f), G: float32(x.g), H: float32(x.h), K: float32(x.k), L: float32(x.l)}
}

func equinoctialToC32(x orbit.Equinoctial[float32]) C.rm_orbit_equinoctial_f32 {
	return C.rm_orbit_equinoctial_f32{p: C.float(x.P), f: C.float(x.F), g: C.float(x.G), h: C.float(x.H), k: C.float(x.K), l: C.float(x.L)}
}

func lambert_resultFromC32(x C.rm_orbit_lambert_result_f32) orbit.Lambert[float32] {
	return orbit.Lambert[float32]{V1: [3]float32{float32(x.v1[0]), float32(x.v1[1]), float32(x.v1[2])}, V2: [3]float32{float32(x.v2[0]), float32(x.v2[1]), float32(x.v2[2])}}
}

func hohmann_resultFromC32(x C.rm_orbit_hohmann_result_f32) orbit.Hohmann[float32] {
	return orbit.Hohmann[float32]{Dv1: float32(x.dv1), Dv2: float32(x.dv2), Tof: float32(x.tof)}
}

func bielliptic_resultFromC32(x C.rm_orbit_bielliptic_result_f32) orbit.BiElliptic[float32] {
	return orbit.BiElliptic[float32]{Dv1: float32(x.dv1), Dv2: float32(x.dv2), Dv3: float32(x.dv3), Tof: float32(x.tof)}
}

func j2_rates_resultFromC32(x C.rm_orbit_j2_rates_result_f32) orbit.J2Rates[float32] {
	return orbit.J2Rates[float32]{RaanDot: float32(x.raan_dot), ArgpDot: float32(x.argp_dot), MeanAnomalyDot: float32(x.mean_anomaly_dot)}
}

// TrueFromEccentric calls the Rust true_from_eccentric function; units, domains and errors match orbit.TrueFromEccentric.
func TrueFromEccentric(eccentric_anomaly float64, e float64) (float64, error) {
	return invoke(number[float64, C.double], "eccentric_anomaly,e", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_true_from_eccentric(C.double(eccentric_anomaly), C.double(e), out, detail)
	})
}

// TrueFromEccentricF32 calls the Rust true_from_eccentric function; units, domains and errors match orbit.TrueFromEccentric.
func TrueFromEccentricF32(eccentric_anomaly float32, e float32) (float32, error) {
	return invoke(number[float32, C.float], "eccentric_anomaly,e", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_true_from_eccentric_f32(C.float(eccentric_anomaly), C.float(e), out, detail)
	})
}

// EccentricFromTrue calls the Rust eccentric_from_true function; units, domains and errors match orbit.EccentricFromTrue.
func EccentricFromTrue(true_anomaly float64, e float64) (float64, error) {
	return invoke(number[float64, C.double], "true_anomaly,e", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_eccentric_from_true(C.double(true_anomaly), C.double(e), out, detail)
	})
}

// EccentricFromTrueF32 calls the Rust eccentric_from_true function; units, domains and errors match orbit.EccentricFromTrue.
func EccentricFromTrueF32(true_anomaly float32, e float32) (float32, error) {
	return invoke(number[float32, C.float], "true_anomaly,e", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_eccentric_from_true_f32(C.float(true_anomaly), C.float(e), out, detail)
	})
}

// MeanFromEccentric calls the Rust mean_from_eccentric function; units, domains and errors match orbit.MeanFromEccentric.
func MeanFromEccentric(eccentric_anomaly float64, e float64) (float64, error) {
	return invoke(number[float64, C.double], "eccentric_anomaly,e", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_mean_from_eccentric(C.double(eccentric_anomaly), C.double(e), out, detail)
	})
}

// MeanFromEccentricF32 calls the Rust mean_from_eccentric function; units, domains and errors match orbit.MeanFromEccentric.
func MeanFromEccentricF32(eccentric_anomaly float32, e float32) (float32, error) {
	return invoke(number[float32, C.float], "eccentric_anomaly,e", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_mean_from_eccentric_f32(C.float(eccentric_anomaly), C.float(e), out, detail)
	})
}

// TrueFromHyperbolic calls the Rust true_from_hyperbolic function; units, domains and errors match orbit.TrueFromHyperbolic.
func TrueFromHyperbolic(hyperbolic_anomaly float64, e float64) (float64, error) {
	return invoke(number[float64, C.double], "hyperbolic_anomaly,e", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_true_from_hyperbolic(C.double(hyperbolic_anomaly), C.double(e), out, detail)
	})
}

// TrueFromHyperbolicF32 calls the Rust true_from_hyperbolic function; units, domains and errors match orbit.TrueFromHyperbolic.
func TrueFromHyperbolicF32(hyperbolic_anomaly float32, e float32) (float32, error) {
	return invoke(number[float32, C.float], "hyperbolic_anomaly,e", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_true_from_hyperbolic_f32(C.float(hyperbolic_anomaly), C.float(e), out, detail)
	})
}

// HyperbolicFromTrue calls the Rust hyperbolic_from_true function; units, domains and errors match orbit.HyperbolicFromTrue.
func HyperbolicFromTrue(true_anomaly float64, e float64) (float64, error) {
	return invoke(number[float64, C.double], "true_anomaly,e", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_hyperbolic_from_true(C.double(true_anomaly), C.double(e), out, detail)
	})
}

// HyperbolicFromTrueF32 calls the Rust hyperbolic_from_true function; units, domains and errors match orbit.HyperbolicFromTrue.
func HyperbolicFromTrueF32(true_anomaly float32, e float32) (float32, error) {
	return invoke(number[float32, C.float], "true_anomaly,e", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_hyperbolic_from_true_f32(C.float(true_anomaly), C.float(e), out, detail)
	})
}

// MeanFromHyperbolic calls the Rust mean_from_hyperbolic function; units, domains and errors match orbit.MeanFromHyperbolic.
func MeanFromHyperbolic(hyperbolic_anomaly float64, e float64) (float64, error) {
	return invoke(number[float64, C.double], "hyperbolic_anomaly,e", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_mean_from_hyperbolic(C.double(hyperbolic_anomaly), C.double(e), out, detail)
	})
}

// MeanFromHyperbolicF32 calls the Rust mean_from_hyperbolic function; units, domains and errors match orbit.MeanFromHyperbolic.
func MeanFromHyperbolicF32(hyperbolic_anomaly float32, e float32) (float32, error) {
	return invoke(number[float32, C.float], "hyperbolic_anomaly,e", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_mean_from_hyperbolic_f32(C.float(hyperbolic_anomaly), C.float(e), out, detail)
	})
}

// EccentricFromMean calls the Rust eccentric_from_mean function; units, domains and errors match orbit.EccentricFromMean.
func EccentricFromMean(mean_anomaly float64, e float64) (float64, error) {
	return invoke(number[float64, C.double], "mean_anomaly,e", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_eccentric_from_mean(C.double(mean_anomaly), C.double(e), out, detail)
	})
}

// EccentricFromMeanF32 calls the Rust eccentric_from_mean function; units, domains and errors match orbit.EccentricFromMean.
func EccentricFromMeanF32(mean_anomaly float32, e float32) (float32, error) {
	return invoke(number[float32, C.float], "mean_anomaly,e", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_eccentric_from_mean_f32(C.float(mean_anomaly), C.float(e), out, detail)
	})
}

// HyperbolicFromMean calls the Rust hyperbolic_from_mean function; units, domains and errors match orbit.HyperbolicFromMean.
func HyperbolicFromMean(mean_anomaly float64, e float64) (float64, error) {
	return invoke(number[float64, C.double], "mean_anomaly,e", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_hyperbolic_from_mean(C.double(mean_anomaly), C.double(e), out, detail)
	})
}

// HyperbolicFromMeanF32 calls the Rust hyperbolic_from_mean function; units, domains and errors match orbit.HyperbolicFromMean.
func HyperbolicFromMeanF32(mean_anomaly float32, e float32) (float32, error) {
	return invoke(number[float32, C.float], "mean_anomaly,e", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_hyperbolic_from_mean_f32(C.float(mean_anomaly), C.float(e), out, detail)
	})
}

// TrueFromParabolicMean calls the Rust true_from_parabolic_mean function; units, domains and errors match orbit.TrueFromParabolicMean.
func TrueFromParabolicMean(mean_anomaly float64) (float64, error) {
	return invoke(number[float64, C.double], "mean_anomaly", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_true_from_parabolic_mean(C.double(mean_anomaly), out, detail)
	})
}

// TrueFromParabolicMeanF32 calls the Rust true_from_parabolic_mean function; units, domains and errors match orbit.TrueFromParabolicMean.
func TrueFromParabolicMeanF32(mean_anomaly float32) (float32, error) {
	return invoke(number[float32, C.float], "mean_anomaly", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_true_from_parabolic_mean_f32(C.float(mean_anomaly), out, detail)
	})
}

// ParabolicMeanFromTrue calls the Rust parabolic_mean_from_true function; units, domains and errors match orbit.ParabolicMeanFromTrue.
func ParabolicMeanFromTrue(true_anomaly float64) (float64, error) {
	return invoke(number[float64, C.double], "true_anomaly", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_parabolic_mean_from_true(C.double(true_anomaly), out, detail)
	})
}

// ParabolicMeanFromTrueF32 calls the Rust parabolic_mean_from_true function; units, domains and errors match orbit.ParabolicMeanFromTrue.
func ParabolicMeanFromTrueF32(true_anomaly float32) (float32, error) {
	return invoke(number[float32, C.float], "true_anomaly", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_parabolic_mean_from_true_f32(C.float(true_anomaly), out, detail)
	})
}

// TrueFromMean calls the Rust true_from_mean function; units, domains and errors match orbit.TrueFromMean.
func TrueFromMean(mean_anomaly float64, e float64) (float64, error) {
	return invoke(number[float64, C.double], "mean_anomaly,e", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_true_from_mean(C.double(mean_anomaly), C.double(e), out, detail)
	})
}

// TrueFromMeanF32 calls the Rust true_from_mean function; units, domains and errors match orbit.TrueFromMean.
func TrueFromMeanF32(mean_anomaly float32, e float32) (float32, error) {
	return invoke(number[float32, C.float], "mean_anomaly,e", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_true_from_mean_f32(C.float(mean_anomaly), C.float(e), out, detail)
	})
}

// StumpffC2 calls the Rust stumpff_c2 function; units, domains and errors match orbit.StumpffC2.
func StumpffC2(psi float64) (float64, error) {
	return invoke(number[float64, C.double], "psi", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_stumpff_c2(C.double(psi), out, detail)
	})
}

// StumpffC2F32 calls the Rust stumpff_c2 function; units, domains and errors match orbit.StumpffC2.
func StumpffC2F32(psi float32) (float32, error) {
	return invoke(number[float32, C.float], "psi", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_stumpff_c2_f32(C.float(psi), out, detail)
	})
}

// StumpffC3 calls the Rust stumpff_c3 function; units, domains and errors match orbit.StumpffC3.
func StumpffC3(psi float64) (float64, error) {
	return invoke(number[float64, C.double], "psi", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_stumpff_c3(C.double(psi), out, detail)
	})
}

// StumpffC3F32 calls the Rust stumpff_c3 function; units, domains and errors match orbit.StumpffC3.
func StumpffC3F32(psi float32) (float32, error) {
	return invoke(number[float32, C.float], "psi", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_stumpff_c3_f32(C.float(psi), out, detail)
	})
}

// ClassicalToState calls the Rust classical_to_state function; units, domains and errors match orbit.ClassicalToState.
func ClassicalToState(elements orbit.Classical[float64], mu float64) (orbit.State[float64], error) {
	c_elements := classicalToC64(elements)
	return invoke(stateFromC64, "elements,mu", func(out *C.rm_orbit_state, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_classical_to_state(&c_elements, C.double(mu), out, detail)
	})
}

// ClassicalToStateF32 calls the Rust classical_to_state function; units, domains and errors match orbit.ClassicalToState.
func ClassicalToStateF32(elements orbit.Classical[float32], mu float32) (orbit.State[float32], error) {
	c_elements := classicalToC32(elements)
	return invoke(stateFromC32, "elements,mu", func(out *C.rm_orbit_state_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_classical_to_state_f32(&c_elements, C.float(mu), out, detail)
	})
}

// StateToClassical calls the Rust state_to_classical function; units, domains and errors match orbit.StateToClassical.
func StateToClassical(state orbit.State[float64], mu float64) (orbit.Classical[float64], error) {
	c_state := stateToC64(state)
	return invoke(classicalFromC64, "state,mu", func(out *C.rm_orbit_classical, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_state_to_classical(&c_state, C.double(mu), out, detail)
	})
}

// StateToClassicalF32 calls the Rust state_to_classical function; units, domains and errors match orbit.StateToClassical.
func StateToClassicalF32(state orbit.State[float32], mu float32) (orbit.Classical[float32], error) {
	c_state := stateToC32(state)
	return invoke(classicalFromC32, "state,mu", func(out *C.rm_orbit_classical_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_state_to_classical_f32(&c_state, C.float(mu), out, detail)
	})
}

// EquinoctialToState calls the Rust equinoctial_to_state function; units, domains and errors match orbit.EquinoctialToState.
func EquinoctialToState(elements orbit.Equinoctial[float64], mu float64) (orbit.State[float64], error) {
	c_elements := equinoctialToC64(elements)
	return invoke(stateFromC64, "elements,mu", func(out *C.rm_orbit_state, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_equinoctial_to_state(&c_elements, C.double(mu), out, detail)
	})
}

// EquinoctialToStateF32 calls the Rust equinoctial_to_state function; units, domains and errors match orbit.EquinoctialToState.
func EquinoctialToStateF32(elements orbit.Equinoctial[float32], mu float32) (orbit.State[float32], error) {
	c_elements := equinoctialToC32(elements)
	return invoke(stateFromC32, "elements,mu", func(out *C.rm_orbit_state_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_equinoctial_to_state_f32(&c_elements, C.float(mu), out, detail)
	})
}

// StateToEquinoctial calls the Rust state_to_equinoctial function; units, domains and errors match orbit.StateToEquinoctial.
func StateToEquinoctial(state orbit.State[float64], mu float64) (orbit.Equinoctial[float64], error) {
	c_state := stateToC64(state)
	return invoke(equinoctialFromC64, "state,mu", func(out *C.rm_orbit_equinoctial, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_state_to_equinoctial(&c_state, C.double(mu), out, detail)
	})
}

// StateToEquinoctialF32 calls the Rust state_to_equinoctial function; units, domains and errors match orbit.StateToEquinoctial.
func StateToEquinoctialF32(state orbit.State[float32], mu float32) (orbit.Equinoctial[float32], error) {
	c_state := stateToC32(state)
	return invoke(equinoctialFromC32, "state,mu", func(out *C.rm_orbit_equinoctial_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_state_to_equinoctial_f32(&c_state, C.float(mu), out, detail)
	})
}

// ClassicalToEquinoctial calls the Rust classical_to_equinoctial function; units, domains and errors match orbit.ClassicalToEquinoctial.
func ClassicalToEquinoctial(elements orbit.Classical[float64]) (orbit.Equinoctial[float64], error) {
	c_elements := classicalToC64(elements)
	return invoke(equinoctialFromC64, "elements", func(out *C.rm_orbit_equinoctial, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_classical_to_equinoctial(&c_elements, out, detail)
	})
}

// ClassicalToEquinoctialF32 calls the Rust classical_to_equinoctial function; units, domains and errors match orbit.ClassicalToEquinoctial.
func ClassicalToEquinoctialF32(elements orbit.Classical[float32]) (orbit.Equinoctial[float32], error) {
	c_elements := classicalToC32(elements)
	return invoke(equinoctialFromC32, "elements", func(out *C.rm_orbit_equinoctial_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_classical_to_equinoctial_f32(&c_elements, out, detail)
	})
}

// EquinoctialToClassical calls the Rust equinoctial_to_classical function; units, domains and errors match orbit.EquinoctialToClassical.
func EquinoctialToClassical(elements orbit.Equinoctial[float64]) (orbit.Classical[float64], error) {
	c_elements := equinoctialToC64(elements)
	return invoke(classicalFromC64, "elements", func(out *C.rm_orbit_classical, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_equinoctial_to_classical(&c_elements, out, detail)
	})
}

// EquinoctialToClassicalF32 calls the Rust equinoctial_to_classical function; units, domains and errors match orbit.EquinoctialToClassical.
func EquinoctialToClassicalF32(elements orbit.Equinoctial[float32]) (orbit.Classical[float32], error) {
	c_elements := equinoctialToC32(elements)
	return invoke(classicalFromC32, "elements", func(out *C.rm_orbit_classical_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_equinoctial_to_classical_f32(&c_elements, out, detail)
	})
}

// Propagate calls the Rust propagate function; units, domains and errors match orbit.Propagate.
func Propagate(state orbit.State[float64], dt float64, mu float64) (orbit.State[float64], error) {
	c_state := stateToC64(state)
	return invoke(stateFromC64, "state,dt,mu", func(out *C.rm_orbit_state, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_propagate(&c_state, C.double(dt), C.double(mu), out, detail)
	})
}

// PropagateF32 calls the Rust propagate function; units, domains and errors match orbit.Propagate.
func PropagateF32(state orbit.State[float32], dt float32, mu float32) (orbit.State[float32], error) {
	c_state := stateToC32(state)
	return invoke(stateFromC32, "state,dt,mu", func(out *C.rm_orbit_state_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_propagate_f32(&c_state, C.float(dt), C.float(mu), out, detail)
	})
}

// NewJ2Rates calls the Rust j2_rates function; units, domains and errors match orbit.NewJ2Rates.
func NewJ2Rates(a float64, e float64, i float64, mu float64, j2 float64, r_eq float64) (orbit.J2Rates[float64], error) {
	return invoke(j2_rates_resultFromC64, "a,e,i,mu,j2,r_eq", func(out *C.rm_orbit_j2_rates_result, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_j2_rates(C.double(a), C.double(e), C.double(i), C.double(mu), C.double(j2), C.double(r_eq), out, detail)
	})
}

// NewJ2RatesF32 calls the Rust j2_rates function; units, domains and errors match orbit.NewJ2Rates.
func NewJ2RatesF32(a float32, e float32, i float32, mu float32, j2 float32, r_eq float32) (orbit.J2Rates[float32], error) {
	return invoke(j2_rates_resultFromC32, "a,e,i,mu,j2,r_eq", func(out *C.rm_orbit_j2_rates_result_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_j2_rates_f32(C.float(a), C.float(e), C.float(i), C.float(mu), C.float(j2), C.float(r_eq), out, detail)
	})
}

// NewHohmann calls the Rust hohmann function; units, domains and errors match orbit.NewHohmann.
func NewHohmann(r1 float64, r2 float64, mu float64) (orbit.Hohmann[float64], error) {
	return invoke(hohmann_resultFromC64, "r1,r2,mu", func(out *C.rm_orbit_hohmann_result, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_hohmann(C.double(r1), C.double(r2), C.double(mu), out, detail)
	})
}

// NewHohmannF32 calls the Rust hohmann function; units, domains and errors match orbit.NewHohmann.
func NewHohmannF32(r1 float32, r2 float32, mu float32) (orbit.Hohmann[float32], error) {
	return invoke(hohmann_resultFromC32, "r1,r2,mu", func(out *C.rm_orbit_hohmann_result_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_hohmann_f32(C.float(r1), C.float(r2), C.float(mu), out, detail)
	})
}

// Bielliptic calls the Rust bielliptic function; units, domains and errors match orbit.Bielliptic.
func Bielliptic(r1 float64, rb float64, r2 float64, mu float64) (orbit.BiElliptic[float64], error) {
	return invoke(bielliptic_resultFromC64, "r1,rb,r2,mu", func(out *C.rm_orbit_bielliptic_result, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_bielliptic(C.double(r1), C.double(rb), C.double(r2), C.double(mu), out, detail)
	})
}

// BiellipticF32 calls the Rust bielliptic function; units, domains and errors match orbit.Bielliptic.
func BiellipticF32(r1 float32, rb float32, r2 float32, mu float32) (orbit.BiElliptic[float32], error) {
	return invoke(bielliptic_resultFromC32, "r1,rb,r2,mu", func(out *C.rm_orbit_bielliptic_result_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_bielliptic_f32(C.float(r1), C.float(rb), C.float(r2), C.float(mu), out, detail)
	})
}

// PlaneChange calls the Rust plane_change function; units, domains and errors match orbit.PlaneChange.
func PlaneChange(v float64, angle float64) (float64, error) {
	return invoke(number[float64, C.double], "v,angle", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_plane_change(C.double(v), C.double(angle), out, detail)
	})
}

// PlaneChangeF32 calls the Rust plane_change function; units, domains and errors match orbit.PlaneChange.
func PlaneChangeF32(v float32, angle float32) (float32, error) {
	return invoke(number[float32, C.float], "v,angle", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_plane_change_f32(C.float(v), C.float(angle), out, detail)
	})
}

// CombinedPlaneChange calls the Rust combined_plane_change function; units, domains and errors match orbit.CombinedPlaneChange.
func CombinedPlaneChange(v1 float64, v2 float64, angle float64) (float64, error) {
	return invoke(number[float64, C.double], "v1,v2,angle", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_combined_plane_change(C.double(v1), C.double(v2), C.double(angle), out, detail)
	})
}

// CombinedPlaneChangeF32 calls the Rust combined_plane_change function; units, domains and errors match orbit.CombinedPlaneChange.
func CombinedPlaneChangeF32(v1 float32, v2 float32, angle float32) (float32, error) {
	return invoke(number[float32, C.float], "v1,v2,angle", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_combined_plane_change_f32(C.float(v1), C.float(v2), C.float(angle), out, detail)
	})
}

// UniversalAnomaly calls the Rust universal_anomaly function; units, domains and errors match orbit.UniversalAnomaly.
func UniversalAnomaly(r0 float64, rv0 float64, alpha float64, dt float64, mu float64) (float64, error) {
	return invoke(number[float64, C.double], "r0,rv0,alpha,dt,mu", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_universal_anomaly(C.double(r0), C.double(rv0), C.double(alpha), C.double(dt), C.double(mu), out, detail)
	})
}

// UniversalAnomalyF32 calls the Rust universal_anomaly function; units, domains and errors match orbit.UniversalAnomaly.
func UniversalAnomalyF32(r0 float32, rv0 float32, alpha float32, dt float32, mu float32) (float32, error) {
	return invoke(number[float32, C.float], "r0,rv0,alpha,dt,mu", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_universal_anomaly_f32(C.float(r0), C.float(rv0), C.float(alpha), C.float(dt), C.float(mu), out, detail)
	})
}

// SunSynchronousInclination calls the Rust sun_synchronous_inclination function; units, domains and errors match orbit.SunSynchronousInclination.
func SunSynchronousInclination(a float64, e float64, raan_dot float64, mu float64, j2 float64, r_eq float64) (float64, error) {
	return invoke(number[float64, C.double], "a,e,raan_dot,mu,j2,r_eq", func(out *C.double, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_sun_synchronous_inclination(C.double(a), C.double(e), C.double(raan_dot), C.double(mu), C.double(j2), C.double(r_eq), out, detail)
	})
}

// SunSynchronousInclinationF32 calls the Rust sun_synchronous_inclination function; units, domains and errors match orbit.SunSynchronousInclination.
func SunSynchronousInclinationF32(a float32, e float32, raan_dot float32, mu float32, j2 float32, r_eq float32) (float32, error) {
	return invoke(number[float32, C.float], "a,e,raan_dot,mu,j2,r_eq", func(out *C.float, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_sun_synchronous_inclination_f32(C.float(a), C.float(e), C.float(raan_dot), C.float(mu), C.float(j2), C.float(r_eq), out, detail)
	})
}

// NewLambert calls the Rust lambert function; units, domains and errors match orbit.NewLambert.
func NewLambert(r1 [3]float64, r2 [3]float64, tof float64, mu float64, direction orbit.Direction) (orbit.Lambert[float64], error) {
	c_r1 := [3]C.double{C.double(r1[0]), C.double(r1[1]), C.double(r1[2])}
	c_r2 := [3]C.double{C.double(r2[0]), C.double(r2[1]), C.double(r2[2])}
	c_direction := C.int32_t(-1)
	if direction == orbit.DirectionPrograde || direction == orbit.DirectionRetrograde {
		c_direction = C.int32_t(direction)
	}
	return invoke(lambert_resultFromC64, "r1,r2,tof,mu,direction", func(out *C.rm_orbit_lambert_result, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_lambert(&c_r1[0], &c_r2[0], C.double(tof), C.double(mu), c_direction, out, detail)
	})
}

// NewLambertF32 calls the Rust lambert function; units, domains and errors match orbit.NewLambert.
func NewLambertF32(r1 [3]float32, r2 [3]float32, tof float32, mu float32, direction orbit.Direction) (orbit.Lambert[float32], error) {
	c_r1 := [3]C.float{C.float(r1[0]), C.float(r1[1]), C.float(r1[2])}
	c_r2 := [3]C.float{C.float(r2[0]), C.float(r2[1]), C.float(r2[2])}
	c_direction := C.int32_t(-1)
	if direction == orbit.DirectionPrograde || direction == orbit.DirectionRetrograde {
		c_direction = C.int32_t(direction)
	}
	return invoke(lambert_resultFromC32, "r1,r2,tof,mu,direction", func(out *C.rm_orbit_lambert_result_f32, detail *C.rm_orbit_error_detail) C.int32_t {
		return C.rm_orbit_lambert_f32(&c_r1[0], &c_r2[0], C.float(tof), C.float(mu), c_direction, out, detail)
	})
}
