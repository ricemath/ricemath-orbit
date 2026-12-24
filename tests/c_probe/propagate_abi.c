/* Probe: both headers, linked propagation, NULL checks and atomic errors, in C99. */
#include <math.h>
#include <string.h>
#include "ricemath_orbit.h"
#include "ricemath_orbit_uncertain.h"
int main(void) {
    const double x[3] = {1.0, 2.0, 1.0}, sd[3] = {0.01, 0.02, 0.0};
    const double r[9] = {1, 0.6, 0, 0.6, 1, 0, 0, 0, 1};
    double v[3], s[3], g[9];
    int32_t n[3];
    rm_orbit_error_detail d;
    if (rm_orbit_hohmann_propagate(x, sd, r, v, s, n, g, &d) != 0) return 1;
    for (int k = 0; k < 3; k++) {
        double var = 0;
        for (int i = 0; i < 3; i++)
            for (int j = 0; j < 3; j++) var += g[3 * k + i] * g[3 * k + j] * sd[i] * sd[j] * r[3 * i + j];
        if (fabs(s[k] - sqrt(var)) > 1e-12 * (1 + s[k])) return 2;
    }
    rm_orbit_hohmann_result plain;
    if (rm_orbit_hohmann(x[0], x[1], x[2], &plain, &d) != 0) return 3;
    if (plain.dv1 != v[0] || plain.dv2 != v[1] || plain.tof != v[2]) return 4;
    double v0[3] = {7, 7, 7};
    double bad[3] = {-1, 0, 0};
    if (rm_orbit_hohmann_propagate(x, bad, NULL, v0, s, n, NULL, &d) != 1 + 256 * 2) return 5;
    if (v0[0] != 7 || v0[2] != 7) return 6;
    if (rm_orbit_hohmann_propagate(NULL, sd, NULL, v0, s, n, NULL, NULL) != 4 + 256) return 7;
    const float xf[3] = {1.0f, 2.0f, 1.0f}, sf[3] = {0.01f, 0.02f, 0.0f};
    float vf[3], ssf[3], gf[9];
    if (rm_orbit_hohmann_propagate_f32(xf, sf, NULL, vf, ssf, n, gf, &d) != 0) return 8;
    if (rm_orbit_phasing_propagate(x, sd, NULL, 2u, v, s, n, g, &d) != 0) return 9;
    return 0;
}
