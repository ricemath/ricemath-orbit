/* Values use km and s, except the normalized Lambert transfer. */
#include "ricemath_orbit.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    const double mu = 398600.4418;
    const rm_orbit_classical elements = {7000.0, 0.1, 0.5, 1.0, 2.0, 0.3};
    const double r1[3] = {1.0, 0.0, 0.0};
    const double r2[3] = {0.0, 1.0, 0.0};
    rm_orbit_state state = {{0}, {0}};
    rm_orbit_state next = {{0}, {0}};
    rm_orbit_hohmann_result transfer = {0};
    rm_orbit_lambert_result velocities = {{0}, {0}};
    rm_orbit_error_detail detail = {0};
    double value = 0.0;
    float value_f32 = 0.0f;
    int32_t code;

    if (rm_orbit_true_from_mean(1.0, 0.3, &value, NULL) != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("true_from_mean: %.15g\n", value);
    if (rm_orbit_true_from_mean_f32(1.0f, 0.3f, &value_f32, NULL) != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("true_from_mean_f32: %.6g\n", (double)value_f32);
    if (rm_orbit_classical_to_state(&elements, mu, &state, NULL) != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("classical_to_state r: %.15g %.15g %.15g\n", state.r[0], state.r[1], state.r[2]);
    (void)printf("classical_to_state v: %.15g %.15g %.15g\n", state.v[0], state.v[1], state.v[2]);
    if (rm_orbit_propagate(&state, 600.0, mu, &next, NULL) != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("propagate r: %.15g %.15g %.15g\n", next.r[0], next.r[1], next.r[2]);
    (void)printf("propagate v: %.15g %.15g %.15g\n", next.v[0], next.v[1], next.v[2]);
    if (rm_orbit_hohmann(7000.0, 42164.0, mu, &transfer, NULL) != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("hohmann: %.15g %.15g %.15g\n", transfer.dv1, transfer.dv2, transfer.tof);
    if (rm_orbit_lambert(r1, r2, 1.0, 1.0, RM_ORBIT_DIRECTION_PROGRADE,
                         &velocities, NULL) != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("lambert v1: %.15g %.15g %.15g\n", velocities.v1[0], velocities.v1[1], velocities.v1[2]);
    (void)printf("lambert v2: %.15g %.15g %.15g\n", velocities.v2[0], velocities.v2[1], velocities.v2[2]);
    code = rm_orbit_eccentric_from_true(1.0, 1.0, &value, &detail);
    (void)printf("eccentric_from_true error: code=%" PRId32 " kind=%" PRId32
                 " name=%s position=%" PRId32 " field=%s\n", code,
                 rm_orbit_error_kind(code), rm_orbit_error_kind_name(code), code / 256 - 1, detail.field);
    return code == RM_ORBIT_INVALID_INPUT + 256 * 2 ? 0 : 1;
}
