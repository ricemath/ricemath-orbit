#include <stdio.h>
#include "ricemath_orbit.h"
#include "ricemath_orbit_uncertain.h"

int main(void) {
    rm_orbit_error_detail detail;

    /* Plain call and measured call, side by side. */
    rm_orbit_hohmann_result plain;
    if (rm_orbit_hohmann(6778.0, 42164.0, 398600.4418, &plain, &detail) != 0) {
        return 1;
    }

    rm_measured r1 = {6778.0, 1.0};
    rm_measured r2 = {42164.0, 5.0};
    rm_measured mu = {398600.4418, 0.0};
    rm_orbit_hohmann_result_u m;
    if (rm_orbit_hohmann_u(r1, r2, mu, &m, &detail) != 0) {
        return 2;
    }
    printf("plain dv1 %.6f\n", plain.dv1);
    printf("measured dv1 %.6f +- %.6f note %d (%s)\n", m.dv1.value, m.dv1.std_dev, m.dv1.note,
           rm_orbit_note_text(m.dv1.note));

    /* A bad standard deviation is an error; the result memory is not changed. */
    rm_measured bad = {6778.0, -1.0};
    int32_t status = rm_orbit_hohmann_u(bad, r2, mu, &m, &detail);
    printf("bad std_dev: code=%d field=%s\n", status, detail.field);
    return 0;
}
