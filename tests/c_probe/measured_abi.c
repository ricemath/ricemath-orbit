/* Probe: measured _u and _f32_u calls against plain and propagate calls, in C99 with four threads. */
#define _POSIX_C_SOURCE 200809L
#include <math.h>
#include <pthread.h>
#include <string.h>
#include "ricemath_orbit.h"
#include "ricemath_orbit_uncertain.h"

static int same(double a, double b) { return memcmp(&a, &b, sizeof a) == 0; }
/* Compare fields: the struct has padding bytes that memcmp must not read. */
static int same_out(const rm_measured_out *a, const rm_measured_out *b) {
    return same(a->value, b->value) && same(a->std_dev, b->std_dev) && a->note == b->note;
}

/* Hohmann: plain bits, propagation deviations, exact inputs, both precisions. */
static int hohmann_case(double r1, double r2, double mu) {
    const double x[3] = {r1, r2, mu}, sd[3] = {0.01, 0.02, 0.0};
    double v[3], s[3], g[9];
    int32_t n[3];
    rm_orbit_error_detail d;
    rm_orbit_hohmann_result plain;
    rm_orbit_hohmann_result_u m;
    rm_measured a = {r1, 0.01}, b = {r2, 0.02}, c = {mu, 0.0};
    if (rm_orbit_hohmann_propagate(x, sd, NULL, v, s, n, g, &d) != 0) return 1;
    if (rm_orbit_hohmann(r1, r2, mu, &plain, &d) != 0) return 2;
    if (rm_orbit_hohmann_u(a, b, c, &m, &d) != 0) return 3;
    if (!same(m.dv1.value, plain.dv1) || !same(m.dv2.value, plain.dv2) || !same(m.tof.value, plain.tof)) return 4;
    if (!same(m.dv1.std_dev, s[0]) || !same(m.dv2.std_dev, s[1]) || !same(m.tof.std_dev, s[2])) return 5;
    if (m.dv1.note != n[0] || m.tof.note != n[2]) return 6;
    rm_measured e1 = {r1, 0.0}, e2 = {r2, 0.0};
    if (rm_orbit_hohmann_u(e1, e2, c, &m, &d) != 0) return 7;
    if (m.dv1.std_dev != 0.0 || m.dv2.std_dev != 0.0 || m.tof.std_dev != 0.0) return 8;
    {
        rm_orbit_hohmann_result_f32 pf;
        rm_orbit_hohmann_result_u_f32 mf;
        rm_measured_f32 fa = {(float)r1, 0.01f}, fb = {(float)r2, 0.02f}, fc = {(float)mu, 0.0f};
        if (rm_orbit_hohmann_f32((float)r1, (float)r2, (float)mu, &pf, &d) != 0) return 9;
        if (rm_orbit_hohmann_f32_u(fa, fb, fc, &mf, &d) != 0) return 10;
        if (memcmp(&mf.dv1.value, &pf.dv1, sizeof pf.dv1) != 0 || memcmp(&mf.tof.value, &pf.tof, sizeof pf.tof) != 0) return 11;
        if (!(mf.dv1.std_dev >= 0.0f)) return 12;
    }
    return 0;
}

/* Structs: classical_to_state against the plain call and the propagation call. */
static int struct_case(void) {
    const rm_orbit_classical el = {7000.0, 0.1, 0.5, 0.3, 0.2, 0.4};
    const rm_orbit_classical_u mel = {{7000.0, 1.0}, {0.1, 0.001}, {0.5, 0.0}, {0.3, 0.0}, {0.2, 0.0}, {0.4, 0.0}, };
    const double x[7] = {7000.0, 0.1, 0.5, 0.3, 0.2, 0.4, 398600.0};
    const double sd[7] = {1.0, 0.001, 0, 0, 0, 0, 0};
    double v[6], s[6];
    int32_t n[6];
    rm_orbit_state plain;
    rm_orbit_state_out_u m;
    rm_orbit_error_detail d;
    rm_measured mu = {398600.0, 0.0};
    int k;
    if (rm_orbit_classical_to_state_propagate(x, sd, NULL, v, s, n, NULL, &d) != 0) return 1;
    if (rm_orbit_classical_to_state(&el, 398600.0, &plain, &d) != 0) return 2;
    if (rm_orbit_classical_to_state_u(&mel, mu, &m, &d) != 0) return 3;
    for (k = 0; k < 3; k++) {
        if (!same(m.r[k].value, plain.r[k]) || !same(m.v[k].value, plain.v[k])) return 4;
        if (!same(m.r[k].std_dev, s[k]) || !same(m.v[k].std_dev, s[3 + k])) return 5;
    }
    return 0;
}

/* Element conversions: both directions against the plain call and the propagation call, f64 and f32. */
static int element_case(void) {
    const rm_orbit_classical el = {1.2, 0.3, 0.9, 0.5, 1.1, 0.7};
    const rm_orbit_classical_u mel = {{1.2, 0.01}, {0.3, 0.01}, {0.9, 0.0}, {0.5, 0.0}, {1.1, 0.0}, {0.7, 0.0}};
    const double x[6] = {1.2, 0.3, 0.9, 0.5, 1.1, 0.7}, sd[6] = {0.01, 0.01, 0, 0, 0, 0};
    double v[6], s[6];
    int32_t n[6];
    rm_orbit_error_detail d;
    rm_orbit_equinoctial q;
    rm_orbit_equinoctial_out_u mq;
    rm_orbit_classical back;
    rm_orbit_classical_out_u mb;
    rm_orbit_equinoctial_u meq;
    if (rm_orbit_classical_to_equinoctial_propagate(x, sd, NULL, v, s, n, NULL, &d) != 0) return 1;
    if (rm_orbit_classical_to_equinoctial(&el, &q, &d) != 0) return 2;
    if (rm_orbit_classical_to_equinoctial_u(&mel, &mq, &d) != 0) return 3;
    if (!same(mq.f.value, q.f) || !same(mq.l.value, q.l) || !same(mq.h.value, q.h)) return 4;
    if (!same(mq.f.std_dev, s[1]) || !same(mq.k.std_dev, s[4]) || !same(mq.p.std_dev, s[0])) return 5;
    meq.p.value = q.p; meq.f.value = q.f; meq.g.value = q.g; meq.h.value = q.h; meq.k.value = q.k; meq.l.value = q.l;
    meq.p.std_dev = 0.0; meq.f.std_dev = 0.01; meq.g.std_dev = 0.0; meq.h.std_dev = 0.0; meq.k.std_dev = 0.0; meq.l.std_dev = 0.0;
    if (rm_orbit_equinoctial_to_classical(&q, &back, &d) != 0) return 6;
    if (rm_orbit_equinoctial_to_classical_u(&meq, &mb, &d) != 0) return 7;
    if (!same(mb.e.value, back.e) || !same(mb.argp.value, back.argp) || !same(mb.nu.value, back.nu)) return 8;
    if (!(mb.e.std_dev > 0.0)) return 9;
    {
        rm_orbit_classical_f32 elf = {1.2f, 0.3f, 0.9f, 0.5f, 1.1f, 0.7f};
        rm_orbit_classical_u_f32 melf = {{1.2f, 0.01f}, {0.3f, 0.01f}, {0.9f, 0.0f}, {0.5f, 0.0f}, {1.1f, 0.0f}, {0.7f, 0.0f}};
        rm_orbit_equinoctial_f32 qf;
        rm_orbit_equinoctial_out_u_f32 mqf;
        if (rm_orbit_classical_to_equinoctial_f32(&elf, &qf, &d) != 0) return 10;
        if (rm_orbit_classical_to_equinoctial_f32_u(&melf, &mqf, &d) != 0) return 11;
        if (memcmp(&mqf.f.value, &qf.f, sizeof qf.f) != 0) return 12;
        if (!(mqf.f.std_dev > 0.0f)) return 13;
    }
    return 0;
}

/* Errors: bad deviations, invalid input, NULL pointers; result memory stays as it was. */
static int error_case(void) {
    rm_measured_out o, keep;
    rm_measured good = {0.5, 0.01}, e = {0.3, 0.0};
    rm_measured bad[3];
    rm_orbit_error_detail d;
    int i;
    /* Zero all bytes first: struct padding must compare equal in memcmp. */
    memset(&o, 0, sizeof o);
    o.value = 1.5; o.std_dev = 2.5; o.note = 77;
    keep = o;
    bad[0].value = 0.5; bad[0].std_dev = -1.0;
    bad[1].value = 0.5; bad[1].std_dev = INFINITY;
    bad[2].value = 0.5; bad[2].std_dev = NAN;
    for (i = 0; i < 3; i++) {
        if (rm_orbit_true_from_eccentric_u(bad[i], e, &o, &d) != 1 + 256 * 2) return 1;
        if (strcmp(d.field, "std_dev") != 0) return 2;
        if (!same_out(&o, &keep)) return 3;
    }
    {
        rm_measured big = {0.5, 0.0}, ebad = {1.5, 0.0};
        if (rm_orbit_true_from_eccentric_u(big, ebad, &o, &d) == 0) return 4;
        if (!same_out(&o, &keep)) return 5;
    }
    if (rm_orbit_true_from_eccentric_u(good, e, NULL, &d) != 4 + 256 * 3) return 6;
    if (rm_orbit_true_from_eccentric_u(good, e, &o, NULL) != 0) return 7;
    {
        rm_orbit_state_out_u so;
        rm_measured mu = {398600.0, 0.0};
        memset(&so, 0x5a, sizeof so);
        if (rm_orbit_classical_to_state_u(NULL, mu, &so, &d) != 4 + 256) return 8;
        if (so.r[0].note != 0x5a5a5a5a) return 9;
    }
    return 0;
}

/* Notes: the measured note equals the propagation note; no note means 0. */
static int note_case(void) {
    const double x[2] = {0.2, 0.95}, sd[2] = {0.01, 0.01};
    double v[1], s[1];
    int32_t n[1];
    rm_orbit_error_detail d;
    rm_measured_out o;
    rm_measured a = {0.2, 0.01}, b = {0.95, 0.01};
    if (rm_orbit_true_from_eccentric_propagate(x, sd, NULL, v, s, n, NULL, &d) != 0) return 1;
    if (rm_orbit_true_from_eccentric_u(a, b, &o, &d) != 0) return 2;
    if (o.note != n[0] || !same(o.value, v[0]) || !same(o.std_dev, s[0])) return 3;
    if (strcmp(rm_orbit_note_text(o.note), n[0] ? "near_limit" : "none") != 0) return 4;
    return 0;
}

/* Warnings and partial results: near_limit with status 0; only the unavailable field has kind 2. */
static int partial_case(void) {
    rm_measured a = {0.5, 0.01}, e = {0.99, 0.01};
    rm_measured_out o;
    rm_orbit_delaunay_u dl = {{1.0, 0.01}, {1.0, 0.0}, {0.5, 0.0}, {0.1, 0.0}, {0.2, 0.0}, {0.3, 0.0}};
    rm_orbit_classical_out_u c;
    rm_orbit_error_detail d;
    rm_measured mu = {1.0, 0.0};
    if (rm_orbit_true_from_eccentric_u(a, e, &o, &d) != 0) return 1;
    if (o.note != RM_ORBIT_NOTE_NEAR_LIMIT + 256 * 2) return 2;
    if (strcmp(rm_orbit_note_text(o.note % 256), "near_limit") != 0) return 3;
    if (rm_orbit_delaunay_to_classical_u(&dl, mu, &c, &d) != 0) return 4;
    if (c.e.note != RM_ORBIT_NOTE_UNAVAILABLE || !isnan(c.e.value) || !isnan(c.e.std_dev)) return 5;
    if (c.raan.note == RM_ORBIT_NOTE_UNAVAILABLE || isnan(c.raan.value)) return 6;
    return 0;
}

static void *work(void *arg) {
    int *r = (int *)arg;
    int k;
    *r = 0;
    for (k = 0; k < 200 && *r == 0; k++) *r = hohmann_case(1.0 + 0.01 * k + 0.1 * (double)(*r), 2.0 + 0.01 * k, 1.0);
    if (*r == 0) *r = error_case();
    if (*r == 0) *r = note_case();
    if (*r == 0) *r = partial_case();
    return NULL;
}

int main(void) {
    pthread_t t[4];
    int res[4], i, k;
    k = hohmann_case(1.0, 2.0, 1.0);
    if (k) return 10 + k;
    k = struct_case();
    if (k) return 30 + k;
    k = element_case();
    if (k) return 70 + k;
    k = error_case();
    if (k) return 50 + k;
    k = note_case();
    if (k) return 70 + k;
    k = partial_case();
    if (k) return 80 + k;
    for (i = 0; i < 4; i++) pthread_create(&t[i], NULL, work, &res[i]);
    for (i = 0; i < 4; i++) pthread_join(t[i], NULL);
    for (i = 0; i < 4; i++) if (res[i]) return 90 + res[i];
    return 0;
}
