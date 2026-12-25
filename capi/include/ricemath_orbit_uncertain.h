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
/* Measured structs: input structs hold measured fields; result structs hold measured outputs. */
typedef struct { rm_measured p, e, i, raan, argp, nu; } rm_orbit_classical_u;
typedef struct { rm_measured p, f, g, h, k, l; } rm_orbit_equinoctial_u;
typedef struct { rm_measured big_l, big_g, big_h, l, g, h; } rm_orbit_delaunay_u;
typedef struct { rm_measured_out r[3], v[3]; } rm_orbit_state_out_u;
typedef struct { rm_measured_out p, e, i, raan, argp, nu; } rm_orbit_classical_out_u;
typedef struct { rm_measured_out big_l, big_g, big_h, l, g, h; } rm_orbit_delaunay_out_u;
typedef struct { rm_measured_out p, f, g, h, k, l; } rm_orbit_equinoctial_out_u;
typedef struct { rm_measured_out dv1, dv2, tof; } rm_orbit_hohmann_result_u;
typedef struct { rm_measured_out dv1, dv2, dv3, tof; } rm_orbit_bielliptic_result_u;
typedef struct { rm_measured_out raan_dot, argp_dot, mean_anomaly_dot; } rm_orbit_j2_rates_result_u;
typedef struct { rm_measured_f32 p, e, i, raan, argp, nu; } rm_orbit_classical_u_f32;
typedef struct { rm_measured_f32 p, f, g, h, k, l; } rm_orbit_equinoctial_u_f32;
typedef struct { rm_measured_f32 big_l, big_g, big_h, l, g, h; } rm_orbit_delaunay_u_f32;
typedef struct { rm_measured_out_f32 r[3], v[3]; } rm_orbit_state_out_u_f32;
typedef struct { rm_measured_out_f32 p, e, i, raan, argp, nu; } rm_orbit_classical_out_u_f32;
typedef struct { rm_measured_out_f32 big_l, big_g, big_h, l, g, h; } rm_orbit_delaunay_out_u_f32;
typedef struct { rm_measured_out_f32 p, f, g, h, k, l; } rm_orbit_equinoctial_out_u_f32;
typedef struct { rm_measured_out_f32 dv1, dv2, tof; } rm_orbit_hohmann_result_u_f32;
typedef struct { rm_measured_out_f32 dv1, dv2, dv3, tof; } rm_orbit_bielliptic_result_u_f32;
typedef struct { rm_measured_out_f32 raan_dot, argp_dot, mean_anomaly_dot; } rm_orbit_j2_rates_result_u_f32;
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
/* Propagate `classical_to_equinoctial`; outputs `p`, `f`, `g`, `h`, `k`, `l`. N=6 inputs, 6 outputs. */
int32_t rm_orbit_classical_to_equinoctial_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_classical_to_equinoctial_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* Propagate `equinoctial_to_classical`; outputs `p`, `e`, `i`, `raan`, `argp`, `nu`. N=6 inputs, 6 outputs. */
int32_t rm_orbit_equinoctial_to_classical_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_equinoctial_to_classical_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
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
/* Propagate phasing: value is r, phase, mu; revs is exact. N=3, 3 outputs. */
int32_t rm_orbit_phasing_propagate(const double *value, const double *std_dev, const double *corr, uint32_t revs, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_orbit_error_detail *detail);
int32_t rm_orbit_phasing_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t revs, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_orbit_error_detail *detail);
/* END propagate exports */
/* BEGIN measured exports (tools/capi/measured_header.py) */
/* Measured `true_from_eccentric`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_true_from_eccentric_u(rm_measured eccentric_anomaly, rm_measured e, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_from_eccentric_f32_u(rm_measured_f32 eccentric_anomaly, rm_measured_f32 e, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `eccentric_from_true`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_eccentric_from_true_u(rm_measured true_anomaly, rm_measured e, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_eccentric_from_true_f32_u(rm_measured_f32 true_anomaly, rm_measured_f32 e, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `mean_from_eccentric`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_mean_from_eccentric_u(rm_measured eccentric_anomaly, rm_measured e, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_mean_from_eccentric_f32_u(rm_measured_f32 eccentric_anomaly, rm_measured_f32 e, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `true_from_hyperbolic`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_true_from_hyperbolic_u(rm_measured hyperbolic_anomaly, rm_measured e, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_from_hyperbolic_f32_u(rm_measured_f32 hyperbolic_anomaly, rm_measured_f32 e, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `hyperbolic_from_true`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_hyperbolic_from_true_u(rm_measured true_anomaly, rm_measured e, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_hyperbolic_from_true_f32_u(rm_measured_f32 true_anomaly, rm_measured_f32 e, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `mean_from_hyperbolic`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_mean_from_hyperbolic_u(rm_measured hyperbolic_anomaly, rm_measured e, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_mean_from_hyperbolic_f32_u(rm_measured_f32 hyperbolic_anomaly, rm_measured_f32 e, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `eccentric_from_mean`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_eccentric_from_mean_u(rm_measured mean_anomaly, rm_measured e, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_eccentric_from_mean_f32_u(rm_measured_f32 mean_anomaly, rm_measured_f32 e, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `hyperbolic_from_mean`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_hyperbolic_from_mean_u(rm_measured mean_anomaly, rm_measured e, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_hyperbolic_from_mean_f32_u(rm_measured_f32 mean_anomaly, rm_measured_f32 e, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `true_from_parabolic_mean`. N=1 measured inputs, 1 measured outputs. */
int32_t rm_orbit_true_from_parabolic_mean_u(rm_measured mean_anomaly, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_from_parabolic_mean_f32_u(rm_measured_f32 mean_anomaly, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `parabolic_mean_from_true`. N=1 measured inputs, 1 measured outputs. */
int32_t rm_orbit_parabolic_mean_from_true_u(rm_measured true_anomaly, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_parabolic_mean_from_true_f32_u(rm_measured_f32 true_anomaly, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `true_from_mean`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_true_from_mean_u(rm_measured mean_anomaly, rm_measured e, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_from_mean_f32_u(rm_measured_f32 mean_anomaly, rm_measured_f32 e, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `time_of_flight`. N=5 measured inputs, 1 measured outputs. */
int32_t rm_orbit_time_of_flight_u(rm_measured p, rm_measured e, rm_measured nu1, rm_measured nu2, rm_measured mu, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_time_of_flight_f32_u(rm_measured_f32 p, rm_measured_f32 e, rm_measured_f32 nu1, rm_measured_f32 nu2, rm_measured_f32 mu, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `true_at_time`. N=5 measured inputs, 1 measured outputs. */
int32_t rm_orbit_true_at_time_u(rm_measured p, rm_measured e, rm_measured nu0, rm_measured dt, rm_measured mu, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_at_time_f32_u(rm_measured_f32 p, rm_measured_f32 e, rm_measured_f32 nu0, rm_measured_f32 dt, rm_measured_f32 mu, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `stumpff_c2`. N=1 measured inputs, 1 measured outputs. */
int32_t rm_orbit_stumpff_c2_u(rm_measured psi, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_stumpff_c2_f32_u(rm_measured_f32 psi, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `stumpff_c3`. N=1 measured inputs, 1 measured outputs. */
int32_t rm_orbit_stumpff_c3_u(rm_measured psi, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_stumpff_c3_f32_u(rm_measured_f32 psi, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `flight_path_angle`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_flight_path_angle_u(rm_measured e, rm_measured nu, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_flight_path_angle_f32_u(rm_measured_f32 e, rm_measured_f32 nu, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `radius_at_true`. N=3 measured inputs, 1 measured outputs. */
int32_t rm_orbit_radius_at_true_u(rm_measured p, rm_measured e, rm_measured nu, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_radius_at_true_f32_u(rm_measured_f32 p, rm_measured_f32 e, rm_measured_f32 nu, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `speed_at_true`. N=4 measured inputs, 1 measured outputs. */
int32_t rm_orbit_speed_at_true_u(rm_measured p, rm_measured e, rm_measured nu, rm_measured mu, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_speed_at_true_f32_u(rm_measured_f32 p, rm_measured_f32 e, rm_measured_f32 nu, rm_measured_f32 mu, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `true_at_radius`. N=3 measured inputs, 1 measured outputs. */
int32_t rm_orbit_true_at_radius_u(rm_measured p, rm_measured e, rm_measured r, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_at_radius_f32_u(rm_measured_f32 p, rm_measured_f32 e, rm_measured_f32 r, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `classical_to_state`. N=7 measured inputs, 6 measured outputs. */
int32_t rm_orbit_classical_to_state_u(const rm_orbit_classical_u *elements, rm_measured mu, rm_orbit_state_out_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_classical_to_state_f32_u(const rm_orbit_classical_u_f32 *elements, rm_measured_f32 mu, rm_orbit_state_out_u_f32 *out, rm_orbit_error_detail *detail);
/* Measured `equinoctial_to_state`. N=7 measured inputs, 6 measured outputs. */
int32_t rm_orbit_equinoctial_to_state_u(const rm_orbit_equinoctial_u *elements, rm_measured mu, rm_orbit_state_out_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_equinoctial_to_state_f32_u(const rm_orbit_equinoctial_u_f32 *elements, rm_measured_f32 mu, rm_orbit_state_out_u_f32 *out, rm_orbit_error_detail *detail);
/* Measured `classical_to_delaunay`. N=7 measured inputs, 6 measured outputs. */
int32_t rm_orbit_classical_to_delaunay_u(const rm_orbit_classical_u *elements, rm_measured mu, rm_orbit_delaunay_out_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_classical_to_delaunay_f32_u(const rm_orbit_classical_u_f32 *elements, rm_measured_f32 mu, rm_orbit_delaunay_out_u_f32 *out, rm_orbit_error_detail *detail);
/* Measured `delaunay_to_classical`. N=7 measured inputs, 6 measured outputs. */
int32_t rm_orbit_delaunay_to_classical_u(const rm_orbit_delaunay_u *d, rm_measured mu, rm_orbit_classical_out_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_delaunay_to_classical_f32_u(const rm_orbit_delaunay_u_f32 *d, rm_measured_f32 mu, rm_orbit_classical_out_u_f32 *out, rm_orbit_error_detail *detail);
/* Measured `classical_to_equinoctial`. N=6 measured inputs, 6 measured outputs. */
int32_t rm_orbit_classical_to_equinoctial_u(const rm_orbit_classical_u *elements, rm_orbit_equinoctial_out_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_classical_to_equinoctial_f32_u(const rm_orbit_classical_u_f32 *elements, rm_orbit_equinoctial_out_u_f32 *out, rm_orbit_error_detail *detail);
/* Measured `equinoctial_to_classical`. N=6 measured inputs, 6 measured outputs. */
int32_t rm_orbit_equinoctial_to_classical_u(const rm_orbit_equinoctial_u *elements, rm_orbit_classical_out_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_equinoctial_to_classical_f32_u(const rm_orbit_equinoctial_u_f32 *elements, rm_orbit_classical_out_u_f32 *out, rm_orbit_error_detail *detail);
/* Measured `mean_longitude_from_true`. N=3 measured inputs, 1 measured outputs. */
int32_t rm_orbit_mean_longitude_from_true_u(rm_measured f, rm_measured g, rm_measured true_longitude, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_mean_longitude_from_true_f32_u(rm_measured_f32 f, rm_measured_f32 g, rm_measured_f32 true_longitude, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `eccentric_longitude_from_mean`. N=3 measured inputs, 1 measured outputs. */
int32_t rm_orbit_eccentric_longitude_from_mean_u(rm_measured f, rm_measured g, rm_measured mean_longitude, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_eccentric_longitude_from_mean_f32_u(rm_measured_f32 f, rm_measured_f32 g, rm_measured_f32 mean_longitude, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `true_longitude_from_mean`. N=3 measured inputs, 1 measured outputs. */
int32_t rm_orbit_true_longitude_from_mean_u(rm_measured f, rm_measured g, rm_measured mean_longitude, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_true_longitude_from_mean_f32_u(rm_measured_f32 f, rm_measured_f32 g, rm_measured_f32 mean_longitude, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `j2_rates`. N=6 measured inputs, 3 measured outputs. */
int32_t rm_orbit_j2_rates_u(rm_measured a, rm_measured e, rm_measured i, rm_measured mu, rm_measured j2, rm_measured r_eq, rm_orbit_j2_rates_result_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_j2_rates_f32_u(rm_measured_f32 a, rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 mu, rm_measured_f32 j2, rm_measured_f32 r_eq, rm_orbit_j2_rates_result_u_f32 *out, rm_orbit_error_detail *detail);
/* Measured `nodal_period`. N=6 measured inputs, 1 measured outputs. */
int32_t rm_orbit_nodal_period_u(rm_measured a, rm_measured e, rm_measured i, rm_measured mu, rm_measured j2, rm_measured r_eq, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_nodal_period_f32_u(rm_measured_f32 a, rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 mu, rm_measured_f32 j2, rm_measured_f32 r_eq, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `apsidal_period`. N=6 measured inputs, 1 measured outputs. */
int32_t rm_orbit_apsidal_period_u(rm_measured a, rm_measured e, rm_measured i, rm_measured mu, rm_measured j2, rm_measured r_eq, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_apsidal_period_f32_u(rm_measured_f32 a, rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 mu, rm_measured_f32 j2, rm_measured_f32 r_eq, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `sun_synchronous_inclination`. N=6 measured inputs, 1 measured outputs. */
int32_t rm_orbit_sun_synchronous_inclination_u(rm_measured a, rm_measured e, rm_measured raan_dot, rm_measured mu, rm_measured j2, rm_measured r_eq, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_sun_synchronous_inclination_f32_u(rm_measured_f32 a, rm_measured_f32 e, rm_measured_f32 raan_dot, rm_measured_f32 mu, rm_measured_f32 j2, rm_measured_f32 r_eq, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `sun_synchronous_semi_major_axis`. N=6 measured inputs, 1 measured outputs. */
int32_t rm_orbit_sun_synchronous_semi_major_axis_u(rm_measured e, rm_measured i, rm_measured raan_dot, rm_measured mu, rm_measured j2, rm_measured r_eq, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_sun_synchronous_semi_major_axis_f32_u(rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 raan_dot, rm_measured_f32 mu, rm_measured_f32 j2, rm_measured_f32 r_eq, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `hohmann`. N=3 measured inputs, 3 measured outputs. */
int32_t rm_orbit_hohmann_u(rm_measured r1, rm_measured r2, rm_measured mu, rm_orbit_hohmann_result_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_hohmann_f32_u(rm_measured_f32 r1, rm_measured_f32 r2, rm_measured_f32 mu, rm_orbit_hohmann_result_u_f32 *out, rm_orbit_error_detail *detail);
/* Measured `bielliptic`. N=4 measured inputs, 4 measured outputs. */
int32_t rm_orbit_bielliptic_u(rm_measured r1, rm_measured rb, rm_measured r2, rm_measured mu, rm_orbit_bielliptic_result_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_bielliptic_f32_u(rm_measured_f32 r1, rm_measured_f32 rb, rm_measured_f32 r2, rm_measured_f32 mu, rm_orbit_bielliptic_result_u_f32 *out, rm_orbit_error_detail *detail);
/* Measured `plane_change`. N=2 measured inputs, 1 measured outputs. */
int32_t rm_orbit_plane_change_u(rm_measured v, rm_measured angle, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_plane_change_f32_u(rm_measured_f32 v, rm_measured_f32 angle, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `combined_plane_change`. N=3 measured inputs, 1 measured outputs. */
int32_t rm_orbit_combined_plane_change_u(rm_measured v1, rm_measured v2, rm_measured angle, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_combined_plane_change_f32_u(rm_measured_f32 v1, rm_measured_f32 v2, rm_measured_f32 angle, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `departure_delta_v`. N=3 measured inputs, 1 measured outputs. */
int32_t rm_orbit_departure_delta_v_u(rm_measured r, rm_measured v_inf, rm_measured mu, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_departure_delta_v_f32_u(rm_measured_f32 r, rm_measured_f32 v_inf, rm_measured_f32 mu, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `rendezvous_phase_angle`. N=3 measured inputs, 1 measured outputs. */
int32_t rm_orbit_rendezvous_phase_angle_u(rm_measured r1, rm_measured r2, rm_measured mu, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_rendezvous_phase_angle_f32_u(rm_measured_f32 r1, rm_measured_f32 r2, rm_measured_f32 mu, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `universal_anomaly`. N=5 measured inputs, 1 measured outputs. */
int32_t rm_orbit_universal_anomaly_u(rm_measured r0, rm_measured rv0, rm_measured alpha, rm_measured dt, rm_measured mu, rm_measured_out *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_universal_anomaly_f32_u(rm_measured_f32 r0, rm_measured_f32 rv0, rm_measured_f32 alpha, rm_measured_f32 dt, rm_measured_f32 mu, rm_measured_out_f32 *out, rm_orbit_error_detail *detail);
/* Measured `propagate_j2_secular`. N=10 measured inputs, 6 measured outputs. */
int32_t rm_orbit_propagate_j2_secular_u(const rm_orbit_classical_u *elements, rm_measured dt, rm_measured mu, rm_measured j2, rm_measured r_eq, rm_orbit_classical_out_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_propagate_j2_secular_f32_u(const rm_orbit_classical_u_f32 *elements, rm_measured_f32 dt, rm_measured_f32 mu, rm_measured_f32 j2, rm_measured_f32 r_eq, rm_orbit_classical_out_u_f32 *out, rm_orbit_error_detail *detail);
/* Measured `phasing`; `revs` is exact. N=3 measured inputs, 3 measured outputs. */
int32_t rm_orbit_phasing_u(rm_measured r, rm_measured phase, uint32_t revs, rm_measured mu, rm_orbit_hohmann_result_u *out, rm_orbit_error_detail *detail);
int32_t rm_orbit_phasing_f32_u(rm_measured_f32 r, rm_measured_f32 phase, uint32_t revs, rm_measured_f32 mu, rm_orbit_hohmann_result_u_f32 *out, rm_orbit_error_detail *detail);
/* END measured exports */
#ifdef __cplusplus
}
#endif
#endif
