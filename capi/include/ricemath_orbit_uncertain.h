/* Optional uncertainty interface of ricemath-orbit. Hand written; the plain header is not changed.
 *
 * Frozen layouts (each type has its own guard, equal in every ricemath library, so headers of
 * several libraries can be included in any order):
 *   rm_measured         { double value, std_dev; }                 16 bytes, offsets 0, 8
 *   rm_measured_out     { double value, std_dev; int32_t note; }   24 bytes, offsets 0, 8, 16
 *   rm_measured_f32     { float value, std_dev; }                  8 bytes, offsets 0, 4
 *   rm_measured_out_f32 { float value, std_dev; int32_t note; }    12 bytes, offsets 0, 4, 8
 *
 * Notes: 0 is nothing to report. Else note = kind + 256 * (input position + 1), with positions
 * counted from zero. Kind 1 is near_limit; kind 2 is unavailable (value and std_dev are NaN).
 * A kind alone (no position) is a seam with no named input. A call with a note returns status 0.
 * Read a note: kind = note % 256; position = note / 256 - 1 when note >= 256.
 * rm_orbit_note_text(note) returns a static NUL-terminated text; never free it.
 */
#ifndef RICEMATH_ORBIT_UNCERTAIN_H
#define RICEMATH_ORBIT_UNCERTAIN_H
#include <stdint.h>
#include "ricemath_orbit.h"
#ifdef __cplusplus
extern "C" {
#endif
#define RM_ORBIT_NOTE_NONE 0 /* Nothing to report. */
#define RM_ORBIT_NOTE_NEAR_LIMIT 1 /* Kind: the input is near a limit. */
#define RM_ORBIT_NOTE_UNAVAILABLE 2 /* Kind: no uncertainty value; value and std_dev are NaN. */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
/* Static text of a note: "none", "near_limit", "unavailable" or "unknown". */
const char *rm_orbit_note_text(int32_t note);
/* BEGIN propagate exports (tools/capi/propagate_header.py) */
/* Propagate `true_from_eccentric`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_true_from_eccentric_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_from_eccentric_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `eccentric_from_true`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_eccentric_from_true_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_eccentric_from_true_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `mean_from_eccentric`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_mean_from_eccentric_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_mean_from_eccentric_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `true_from_hyperbolic`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_true_from_hyperbolic_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_from_hyperbolic_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `hyperbolic_from_true`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_hyperbolic_from_true_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_hyperbolic_from_true_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `mean_from_hyperbolic`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_mean_from_hyperbolic_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_mean_from_hyperbolic_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `eccentric_from_mean`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_eccentric_from_mean_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_eccentric_from_mean_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `hyperbolic_from_mean`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_hyperbolic_from_mean_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_hyperbolic_from_mean_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `true_from_parabolic_mean`. N=1 inputs, 1 outputs. */
int32_t rm_orbit_true_from_parabolic_mean_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_from_parabolic_mean_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `parabolic_mean_from_true`. N=1 inputs, 1 outputs. */
int32_t rm_orbit_parabolic_mean_from_true_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_parabolic_mean_from_true_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `true_from_mean`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_true_from_mean_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_from_mean_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `time_of_flight`. N=5 inputs, 1 outputs. */
int32_t rm_orbit_time_of_flight_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_time_of_flight_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `true_at_time`. N=5 inputs, 1 outputs. */
int32_t rm_orbit_true_at_time_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_at_time_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `stumpff_c2`. N=1 inputs, 1 outputs. */
int32_t rm_orbit_stumpff_c2_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_stumpff_c2_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `stumpff_c3`. N=1 inputs, 1 outputs. */
int32_t rm_orbit_stumpff_c3_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_stumpff_c3_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `flight_path_angle`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_flight_path_angle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_flight_path_angle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `radius_at_true`. N=3 inputs, 1 outputs. */
int32_t rm_orbit_radius_at_true_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_radius_at_true_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `speed_at_true`. N=4 inputs, 1 outputs. */
int32_t rm_orbit_speed_at_true_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_speed_at_true_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `true_at_radius`. N=3 inputs, 1 outputs. */
int32_t rm_orbit_true_at_radius_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_at_radius_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `classical_to_state`; outputs `r[3]`, `v[3]`. N=7 inputs, 6 outputs. */
int32_t rm_orbit_classical_to_state_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_classical_to_state_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `equinoctial_to_state`; outputs `r[3]`, `v[3]`. N=7 inputs, 6 outputs. */
int32_t rm_orbit_equinoctial_to_state_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_equinoctial_to_state_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `classical_to_delaunay`; outputs `big_l`, `big_g`, `big_h`, `l`, `g`, `h`. N=7 inputs, 6 outputs. */
int32_t rm_orbit_classical_to_delaunay_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_classical_to_delaunay_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `delaunay_to_classical`; outputs `p`, `e`, `i`, `raan`, `argp`, `nu`. N=7 inputs, 6 outputs. */
int32_t rm_orbit_delaunay_to_classical_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_delaunay_to_classical_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `mean_longitude_from_true`. N=3 inputs, 1 outputs. */
int32_t rm_orbit_mean_longitude_from_true_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_mean_longitude_from_true_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `eccentric_longitude_from_mean`. N=3 inputs, 1 outputs. */
int32_t rm_orbit_eccentric_longitude_from_mean_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_eccentric_longitude_from_mean_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `true_longitude_from_mean`. N=3 inputs, 1 outputs. */
int32_t rm_orbit_true_longitude_from_mean_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_longitude_from_mean_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `j2_rates`; outputs `raan_dot`, `argp_dot`, `mean_anomaly_dot`. N=6 inputs, 3 outputs. */
int32_t rm_orbit_j2_rates_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_j2_rates_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `nodal_period`. N=6 inputs, 1 outputs. */
int32_t rm_orbit_nodal_period_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_nodal_period_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `apsidal_period`. N=6 inputs, 1 outputs. */
int32_t rm_orbit_apsidal_period_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_apsidal_period_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `sun_synchronous_inclination`. N=6 inputs, 1 outputs. */
int32_t rm_orbit_sun_synchronous_inclination_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_sun_synchronous_inclination_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `sun_synchronous_semi_major_axis`. N=6 inputs, 1 outputs. */
int32_t rm_orbit_sun_synchronous_semi_major_axis_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_sun_synchronous_semi_major_axis_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `hohmann`; outputs `dv1`, `dv2`, `tof`. N=3 inputs, 3 outputs. */
int32_t rm_orbit_hohmann_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_hohmann_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `bielliptic`; outputs `dv1`, `dv2`, `dv3`, `tof`. N=4 inputs, 4 outputs. */
int32_t rm_orbit_bielliptic_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_bielliptic_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `plane_change`. N=2 inputs, 1 outputs. */
int32_t rm_orbit_plane_change_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_plane_change_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `combined_plane_change`. N=3 inputs, 1 outputs. */
int32_t rm_orbit_combined_plane_change_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_combined_plane_change_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `departure_delta_v`. N=3 inputs, 1 outputs. */
int32_t rm_orbit_departure_delta_v_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_departure_delta_v_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `rendezvous_phase_angle`. N=3 inputs, 1 outputs. */
int32_t rm_orbit_rendezvous_phase_angle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_rendezvous_phase_angle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `universal_anomaly`. N=5 inputs, 1 outputs. */
int32_t rm_orbit_universal_anomaly_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_universal_anomaly_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `propagate_j2_secular`; outputs `p`, `e`, `i`, `raan`, `argp`, `nu`. N=10 inputs, 6 outputs. */
int32_t rm_orbit_propagate_j2_secular_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_propagate_j2_secular_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate phasing: value is r, phase, mu; revs is exact. N=3 inputs, 3 outputs. */
int32_t rm_orbit_phasing_propagate(const double *value, const double *std_dev, const double *corr, uint32_t revs, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_phasing_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t revs, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* END propagate exports */
#ifdef __cplusplus
}
#endif
#endif
