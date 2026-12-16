/* Compile the generated declarations and exercise both precisions through C99. */
#include "ricemath_orbit.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static int failed;
static void check(int ok, const char *name)
{
    ++checks;
    if (!ok) {
        (void)printf("FAIL: %s\n", name);
        failed = 1;
    }
}
#define CHECK(expr) check((expr), #expr)
#define WIDE(x) x
#define NARROW(x) x##f
#define JOIN(a, b) a##b
#define NAME(a, b) JOIN(a, b)
#define LAYOUT(T, type, count, field, offset) \
    CHECK(sizeof(type) == (count) * sizeof(T)); \
    CHECK(offsetof(type, field) == (offset) * sizeof(T))
#define SCALAR(S, fn, ...) \
    CHECK(NAME(rm_orbit_##fn, S)(__VA_ARGS__, &out, NULL) == 0); \
    CHECK(isfinite(out))
#define NEAR(tol, field) CHECK(fabs((double)back.field - (double)c.field) <= (tol) * fabs((double)c.field))
#define STATE_FINITE(s) \
    CHECK(isfinite((s).r[0]) && isfinite((s).r[1]) && isfinite((s).r[2])); \
    CHECK(isfinite((s).v[0]) && isfinite((s).v[1]) && isfinite((s).v[2]))
#define ELEMENTS_FINITE(e) \
    CHECK(isfinite((e).p) && isfinite((e).f) && isfinite((e).g)); \
    CHECK(isfinite((e).h) && isfinite((e).k) && isfinite((e).l))
#define CLASSICAL_FINITE(c) \
    CHECK(isfinite((c).p) && isfinite((c).e) && isfinite((c).i)); \
    CHECK(isfinite((c).raan) && isfinite((c).argp) && isfinite((c).nu))
#define SUITE(T, S, N, root, mtol, tol, ptol) \
static void NAME(layout, S)(void) \
{ \
    LAYOUT(T, NAME(rm_orbit_state, S), 6, v, 3); \
    LAYOUT(T, NAME(rm_orbit_classical, S), 6, nu, 5); \
    LAYOUT(T, NAME(rm_orbit_equinoctial, S), 6, l, 5); \
    LAYOUT(T, NAME(rm_orbit_lambert_result, S), 6, v2, 3); \
    LAYOUT(T, NAME(rm_orbit_hohmann_result, S), 3, tof, 2); \
    LAYOUT(T, NAME(rm_orbit_bielliptic_result, S), 4, tof, 3); \
    LAYOUT(T, NAME(rm_orbit_j2_rates_result, S), 3, mean_anomaly_dot, 2); \
} \
static void NAME(scalars, S)(void) \
{ \
    T out = N(123.0); T mean = N(0.0); \
    SCALAR(S, true_from_eccentric, N(0.0), N(0.5)); CHECK(out == N(0.0)); \
    SCALAR(S, eccentric_from_true, N(1.0), N(0.3)); \
    CHECK(NAME(rm_orbit_mean_from_eccentric, S)(N(1.0), N(0.3), &mean, NULL) == 0); \
    CHECK(isfinite(mean)); \
    SCALAR(S, eccentric_from_mean, mean, N(0.3)); \
    CHECK(fabs((double)out - 1.0) <= (mtol)); \
    SCALAR(S, true_from_hyperbolic, N(1.0), N(2.0)); \
    SCALAR(S, hyperbolic_from_true, N(1.0), N(2.0)); \
    SCALAR(S, mean_from_hyperbolic, N(1.0), N(2.0)); \
    SCALAR(S, hyperbolic_from_mean, N(1.0), N(2.0)); \
    SCALAR(S, true_from_parabolic_mean, N(1.0)); \
    SCALAR(S, parabolic_mean_from_true, N(1.0)); \
    SCALAR(S, true_from_mean, N(1.0), N(0.3)); \
    SCALAR(S, stumpff_c2, N(0.0)); CHECK(out == N(0.5)); \
    SCALAR(S, stumpff_c3, N(0.0)); \
    SCALAR(S, plane_change, N(7.5), N(0.0)); CHECK(out == N(0.0)); \
    SCALAR(S, combined_plane_change, N(7.5), N(3.1), N(0.5)); \
    SCALAR(S, universal_anomaly, N(7000.0), N(0.0), N(1.0) / N(7000.0), N(600.0), N(398600.4418)); \
    SCALAR(S, sun_synchronous_inclination, N(7000.0), N(0.001), N(1.991e-7), N(398600.4418), N(1.08263e-3), N(6378.137)); \
} \
static void NAME(elements, S)(void) \
{ \
    const T mu = N(398600.4418); \
    const NAME(rm_orbit_classical, S) c = {N(7000.0), N(0.1), N(0.5), N(1.0), N(2.0), N(0.3)}; \
    NAME(rm_orbit_classical, S) back = {0}; \
    NAME(rm_orbit_state, S) state = {{0}, {0}}; NAME(rm_orbit_state, S) other = {{0}, {0}}; \
    NAME(rm_orbit_equinoctial, S) eq = {0}; \
    CHECK(NAME(rm_orbit_classical_to_state, S)(&c, mu, &state, NULL) == 0); STATE_FINITE(state); \
    CHECK(NAME(rm_orbit_state_to_classical, S)(&state, mu, &back, NULL) == 0); \
    NEAR(tol, p); NEAR(tol, e); NEAR(tol, i); NEAR(tol, raan); NEAR(tol, argp); NEAR(tol, nu); \
    CHECK(NAME(rm_orbit_classical_to_equinoctial, S)(&c, &eq, NULL) == 0); ELEMENTS_FINITE(eq); \
    CHECK(NAME(rm_orbit_equinoctial_to_classical, S)(&eq, &back, NULL) == 0); CLASSICAL_FINITE(back); \
    CHECK(NAME(rm_orbit_equinoctial_to_state, S)(&eq, mu, &other, NULL) == 0); STATE_FINITE(other); \
    CHECK(NAME(rm_orbit_state_to_equinoctial, S)(&state, mu, &eq, NULL) == 0); ELEMENTS_FINITE(eq); \
} \
static void NAME(transfers, S)(void) \
{ \
    const T r1[3] = {N(1.0), N(0.0), N(0.0)}; const T r2[3] = {N(0.0), N(1.0), N(0.0)}; \
    NAME(rm_orbit_lambert_result, S) lam = {{0}, {0}}; \
    NAME(rm_orbit_hohmann_result, S) hoh = {0}; \
    NAME(rm_orbit_bielliptic_result, S) bi = {0}; \
    NAME(rm_orbit_j2_rates_result, S) rates = {0}; \
    CHECK(NAME(rm_orbit_lambert, S)(r1, r2, N(1.0), N(1.0), 0, &lam, NULL) == 0); \
    CHECK(isfinite(lam.v1[0]) && isfinite(lam.v1[1]) && isfinite(lam.v1[2])); \
    CHECK(isfinite(lam.v2[0]) && isfinite(lam.v2[1]) && isfinite(lam.v2[2])); \
    CHECK(NAME(rm_orbit_hohmann, S)(N(7000.0), N(42164.0), N(398600.4418), &hoh, NULL) == 0); \
    CHECK(isfinite(hoh.dv1) && isfinite(hoh.dv2) && isfinite(hoh.tof)); \
    CHECK(NAME(rm_orbit_bielliptic, S)(N(7000.0), N(100000.0), N(42164.0), N(398600.4418), &bi, NULL) == 0); \
    CHECK(isfinite(bi.dv1) && isfinite(bi.dv2) && isfinite(bi.dv3) && isfinite(bi.tof)); \
    CHECK(NAME(rm_orbit_j2_rates, S)(N(7000.0), N(0.001), N(1.7), N(398600.4418), N(1.08263e-3), N(6378.137), &rates, NULL) == 0); \
    CHECK(isfinite(rates.raan_dot) && isfinite(rates.argp_dot) && isfinite(rates.mean_anomaly_dot)); \
    T scalar = N(0.0); \
    CHECK(NAME(rm_orbit_nodal_period, S)(N(7000.0), N(0.01), N(1.7), N(398600.4418), N(0.001), N(6378.137), &scalar, NULL) == 0); CHECK(isfinite(scalar)); \
    CHECK(NAME(rm_orbit_apsidal_period, S)(N(7000.0), N(0.01), N(1.7), N(398600.4418), N(0.001), N(6378.137), &scalar, NULL) == 0); CHECK(isfinite(scalar)); \
    CHECK(NAME(rm_orbit_sun_synchronous_semi_major_axis, S)(N(0.01), N(1.7), N(0.0000002), N(398600.4418), N(0.001), N(6378.137), &scalar, NULL) == 0); CHECK(isfinite(scalar)); \
    CHECK(NAME(rm_orbit_time_of_flight, S)(N(7000.0), N(0.1), N(0.0), N(0.5), N(398600.4418), &scalar, NULL) == 0); CHECK(isfinite(scalar)); \
    CHECK(NAME(rm_orbit_true_at_time, S)(N(7000.0), N(0.1), N(0.0), N(100.0), N(398600.4418), &scalar, NULL) == 0); CHECK(isfinite(scalar)); \
    CHECK(NAME(rm_orbit_departure_delta_v, S)(N(7000.0), N(3.0), N(398600.4418), &scalar, NULL) == 0); CHECK(isfinite(scalar)); \
    CHECK(NAME(rm_orbit_rendezvous_phase_angle, S)(N(7000.0), N(8000.0), N(398600.4418), &scalar, NULL) == 0); CHECK(isfinite(scalar)); \
    CHECK(NAME(rm_orbit_phasing, S)(N(7000.0), N(0.1), 1u, N(398600.4418), &hoh, NULL) == 0); \
    CHECK(NAME(rm_orbit_lambert, S)(r1, r2, N(1.0), N(1.0), 2, &lam, NULL) == 1281); \
} \
static void NAME(propagation, S)(void) \
{ \
    const T mu = N(398600.4418); \
    NAME(rm_orbit_state, S) state = {{N(7000.0), N(0.0), N(0.0)}, {N(0.0), N(0.0), N(0.0)}}; \
    NAME(rm_orbit_state, S) out = {{0}, {0}}; \
    const T period = N(6.283185307179586) * N(7000.0) * root(N(7000.0) / mu); \
    size_t i; \
    state.v[1] = root(mu / N(7000.0)); \
    CHECK(NAME(rm_orbit_propagate, S)(&state, period, mu, &out, NULL) == 0); STATE_FINITE(out); \
    for (i = 0; i < 3; ++i) { CHECK(fabs((double)out.r[i] - (double)state.r[i]) <= (ptol) * 7000.0); } \
    CHECK(NAME(rm_orbit_propagate, S)(&state, period, mu, &state, NULL) == 0); STATE_FINITE(state); \
    CHECK(fabs((double)state.r[0] - 7000.0) <= (ptol) * 7000.0); \
    CHECK(fabs((double)state.r[1]) <= (ptol) * 7000.0); \
    CHECK(fabs((double)state.r[2]) <= (ptol) * 7000.0); \
} \
static void NAME(errors, S)(void) \
{ \
    T out = N(123.0); \
    rm_orbit_error_detail d = {0}; \
    const unsigned char zero[208] = {0}; \
    CHECK(NAME(rm_orbit_eccentric_from_true, S)(N(1.0), N(1.0), &out, NULL) == 513); \
    CHECK(out == N(123.0)); \
    CHECK(NAME(rm_orbit_hyperbolic_from_true, S)(N(3.0), N(2.0), &out, NULL) == 2); \
    CHECK(out == N(123.0)); \
    (void)memset(&d, 0x5a, sizeof d); \
    CHECK(NAME(rm_orbit_eccentric_from_true, S)(N(1.0), N(1.0), &out, &d) == 513); \
    CHECK(d.code == 513 && d.set == 0 && strcmp(d.field, "e") == 0); \
    CHECK(out == N(123.0)); \
    CHECK(NAME(rm_orbit_true_from_mean, S)(N(0.0), N(0.0), &out, &d) == 0); \
    CHECK(out == N(0.0)); \
    CHECK(memcmp((const void *)&d, zero, sizeof d) == 0); \
    CHECK(NAME(rm_orbit_hyperbolic_from_true, S)(N(3.0), N(2.0), &out, &d) == 2); \
    CHECK(d.code == 2 && d.field[0] == '\0' && d.reason[0] != '\0'); \
    CHECK(out == N(0.0)); \
    CHECK(NAME(rm_orbit_true_from_mean, S)(N(1.0), N(-1.0), NULL, &d) == 772); \
    CHECK(d.code == 772 && strcmp(d.field, "out") == 0); \
    CHECK(strcmp(d.reason, "the pointer is null") == 0); \
    CHECK(NAME(rm_orbit_true_from_mean, S)(N(1.0), N(0.3), NULL, NULL) == 772); \
}
SUITE(double, , WIDE, sqrt, 1e-12, 1e-9, 1e-6)
SUITE(float, _f32, NARROW, sqrtf, 1e-5, 1e-3, 1e-2)

static void details(void)
{
    rm_orbit_error_detail d = {0};
    const unsigned char zero[208] = {0};
    const unsigned char *bytes = (const void *)&d;
    double out = 123.0;
    CHECK(sizeof(d) == 208);
    CHECK(offsetof(rm_orbit_error_detail, code) == 0);
    CHECK(offsetof(rm_orbit_error_detail, set) == 4);
    CHECK(offsetof(rm_orbit_error_detail, expected) == 8);
    CHECK(offsetof(rm_orbit_error_detail, found) == 16);
    CHECK(offsetof(rm_orbit_error_detail, index) == 24);
    CHECK(offsetof(rm_orbit_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_orbit_error_detail, found_value) == 40);
    CHECK(offsetof(rm_orbit_error_detail, field) == 48);
    CHECK(offsetof(rm_orbit_error_detail, reason) == 80);
    (void)memset(&d, 0x5a, sizeof d);
    CHECK(rm_orbit_eccentric_from_true(1.0, 1.0, &out, &d) == 513);
    CHECK(d.code == 513 && d.set == 0);
    CHECK(strcmp(d.field, "e") == 0);
    CHECK(strcmp(d.reason, "must be finite, at least 0 and less than 1") == 0);
    CHECK(rm_orbit_eccentric_from_true(1.0, 1.0, &out, NULL) == 513);
    CHECK(rm_orbit_eccentric_from_true(1.0, 0.3, &out, &d) == 0);
    CHECK(memcmp(bytes, zero, sizeof d) == 0);
}

/* Given one multi-revolution geometry, branch 0 and 1 succeed and differ in f64 and f32,
 * f32 agrees with f64 to single precision, and branch 2 is invalid input at position 6. */
static void lambert_multi_branches(void)
{
    const double r1[3] = {7000.0, 0.0, 0.0}; const double r2[3] = {0.0, 8000.0, 0.0};
    const float n1[3] = {7000.0f, 0.0f, 0.0f}; const float n2[3] = {0.0f, 8000.0f, 0.0f};
    rm_orbit_lambert_result wide[2] = {{{0}, {0}}, {{0}, {0}}};
    rm_orbit_lambert_result_f32 narrow[2] = {{{0}, {0}}, {{0}, {0}}};
    int32_t branch; int k;
    for (branch = 0; branch < 2; ++branch) {
        CHECK(rm_orbit_lambert_multi(r1, r2, 20000.0, 398600.4418, 0, 1u, branch, &wide[branch], NULL) == 0);
        CHECK(rm_orbit_lambert_multi_f32(n1, n2, 20000.0f, 398600.4418f, 0, 1u, branch, &narrow[branch], NULL) == 0);
        for (k = 0; k < 3; ++k) {
            CHECK(isfinite(wide[branch].v1[k]) && isfinite(wide[branch].v2[k]));
            CHECK(fabs((double)narrow[branch].v1[k] - wide[branch].v1[k]) <= 1e-3 * (fabs(wide[branch].v1[k]) + 1e-3));
            CHECK(fabs((double)narrow[branch].v2[k] - wide[branch].v2[k]) <= 1e-3 * (fabs(wide[branch].v2[k]) + 1e-3));
        }
    }
    CHECK(wide[0].v1[0] != wide[1].v1[0] || wide[0].v1[1] != wide[1].v1[1] || wide[0].v1[2] != wide[1].v1[2]);
    CHECK(narrow[0].v1[0] != narrow[1].v1[0] || narrow[0].v1[1] != narrow[1].v1[1] || narrow[0].v1[2] != narrow[1].v1[2]);
    CHECK(rm_orbit_lambert_multi(r1, r2, 20000.0, 398600.4418, 0, 1u, 2, &wide[0], NULL) == 1 + 7 * 256);
    CHECK(rm_orbit_lambert_multi_f32(n1, n2, 20000.0f, 398600.4418f, 0, 1u, 2, &narrow[0], NULL) == 1 + 7 * 256);
}

/* Given one geometry, Izzo single and multi-revolution calls succeed in f64 and f32, and a bad
 * branch is invalid input at position 6. */
static void lambert_izzo_calls(void)
{
    const double r1[3] = {7000.0, 0.0, 0.0}; const double r2[3] = {0.0, 8000.0, 0.0};
    const float n1[3] = {7000.0f, 0.0f, 0.0f}; const float n2[3] = {0.0f, 8000.0f, 0.0f};
    rm_orbit_lambert_result a = {{0}, {0}};
    rm_orbit_lambert_result b = {{0}, {0}};
    rm_orbit_lambert_result_f32 c = {{0}, {0}};
    int k;
    CHECK(rm_orbit_lambert_izzo(r1, r2, 3000.0, 398600.4418, 0, &a, NULL) == 0);
    CHECK(rm_orbit_lambert_izzo_f32(n1, n2, 3000.0f, 398600.4418f, 0, &c, NULL) == 0);
    for (k = 0; k < 3; ++k) { CHECK(isfinite(a.v1[k]) && fabs((double)c.v1[k] - a.v1[k]) <= 1e-3 * (fabs(a.v1[k]) + 1e-3)); }
    CHECK(rm_orbit_lambert_izzo_multi(r1, r2, 20000.0, 398600.4418, 0, 1u, 1, &b, NULL) == 0);
    CHECK(rm_orbit_lambert_izzo_multi_f32(n1, n2, 20000.0f, 398600.4418f, 0, 1u, 1, &c, NULL) == 0);
    CHECK(isfinite(b.v1[0]));
    CHECK(rm_orbit_lambert_izzo_multi(r1, r2, 20000.0, 398600.4418, 0, 1u, 2, &b, NULL) == 1 + 7 * 256);
}

int main(void)
{
    static const char *const names[] = {"ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"};
    int32_t i;
    layout(); layout_f32();
    if (!failed) {
        scalars(); scalars_f32(); elements(); elements_f32();
        transfers(); transfers_f32(); propagation(); propagation_f32(); errors(); errors_f32(); details(); lambert_multi_branches(); lambert_izzo_calls();
    }
    CHECK(rm_orbit_error_kind(513) == 1);
    CHECK(strcmp(rm_orbit_error_kind_name(513), "invalid_input") == 0);
    for (i = 0; i < 7; ++i) { CHECK(strcmp(rm_orbit_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_orbit_error_kind_name(99), "unknown") == 0);
    CHECK(strcmp(rm_orbit_version(), "0.1.1") == 0);
    (void)printf("%u checks\n", checks);
    return failed;
}
