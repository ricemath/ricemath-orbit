/* Given native R rows, invoking each exported UDF must preserve f64 bits and errors. */
#include <stdlib.h>
#include <errno.h>
#include <limits.h>
static int same_result(const XLOPER12 *actual, int status, const double *want, size_t count);
static int invoke_S0(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);  return same_result(call(a[0], a[1]), status, expected, outputs); }
static int invoke_S1(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);  return same_result(call(a[0]), status, expected, outputs); }
static int invoke_S2(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[6]; for (size_t j = 0; j < 6; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 6}, .xltype = xltypeMulti}; return same_result(call(&q0, a[6]), status, expected, outputs); }
static int invoke_S3(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[6]; for (size_t j = 0; j < 6; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 6}, .xltype = xltypeMulti}; return same_result(call(&q0, a[6]), status, expected, outputs); }
static int invoke_S4(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[6]; for (size_t j = 0; j < 6; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 6}, .xltype = xltypeMulti}; return same_result(call(&q0, a[6]), status, expected, outputs); }
static int invoke_S5(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[6]; for (size_t j = 0; j < 6; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 6}, .xltype = xltypeMulti}; return same_result(call(&q0, a[6]), status, expected, outputs); }
static int invoke_S6(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[6]; for (size_t j = 0; j < 6; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 6}, .xltype = xltypeMulti}; return same_result(call(&q0), status, expected, outputs); }
static int invoke_S7(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[6]; for (size_t j = 0; j < 6; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 6}, .xltype = xltypeMulti}; return same_result(call(&q0), status, expected, outputs); }
static int invoke_S8(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[6]; for (size_t j = 0; j < 6; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 6}, .xltype = xltypeMulti}; return same_result(call(&q0, a[6], a[7]), status, expected, outputs); }
static int invoke_S9(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double, double, double, double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);  return same_result(call(a[0], a[1], a[2], a[3], a[4], a[5]), status, expected, outputs); }
static int invoke_S10(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);  return same_result(call(a[0], a[1], a[2]), status, expected, outputs); }
static int invoke_S11(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double, double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);  return same_result(call(a[0], a[1], a[2], a[3]), status, expected, outputs); }
static int invoke_S12(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);  return same_result(call(a[0], a[1], a[2]), status, expected, outputs); }
static int invoke_S13(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double, double, double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);  return same_result(call(a[0], a[1], a[2], a[3], a[4]), status, expected, outputs); }
static int invoke_S14(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double, double, double, double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);  return same_result(call(a[0], a[1], a[2], a[3], a[4], a[5]), status, expected, outputs); }
static int invoke_S15(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, XLOPER12 *, double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[3]; for (size_t j = 0; j < 3; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 3}, .xltype = xltypeMulti}; XLOPER12 cells1[3]; for (size_t j = 0; j < 3; ++j) { cells1[j] = (XLOPER12){.val.num = a[3 + j], .xltype = xltypeNum}; } XLOPER12 q1 = {.val.array = {cells1, 1, 3}, .xltype = xltypeMulti}; return same_result(call(&q0, &q1, a[6], a[7], a[8]), status, expected, outputs); }
static int invoke_S16(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[6]; for (size_t j = 0; j < 6; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 6}, .xltype = xltypeMulti}; return same_result(call(&q0, a[6]), status, expected, outputs); }
static int invoke_S17(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[6]; for (size_t j = 0; j < 6; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 6}, .xltype = xltypeMulti}; return same_result(call(&q0, a[6]), status, expected, outputs); }
static int invoke_S18(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double, double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);  return same_result(call(a[0], a[1], a[2], a[3]), status, expected, outputs); }
static int invoke_S19(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, XLOPER12 *, double, double, double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[3]; for (size_t j = 0; j < 3; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 3}, .xltype = xltypeMulti}; XLOPER12 cells1[3]; for (size_t j = 0; j < 3; ++j) { cells1[j] = (XLOPER12){.val.num = a[3 + j], .xltype = xltypeNum}; } XLOPER12 q1 = {.val.array = {cells1, 1, 3}, .xltype = xltypeMulti}; return same_result(call(&q0, &q1, a[6], a[7], a[8], a[9], a[10]), status, expected, outputs); }
static int invoke_S20(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, XLOPER12 *, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[3]; for (size_t j = 0; j < 3; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 3}, .xltype = xltypeMulti}; XLOPER12 cells1[3]; for (size_t j = 0; j < 3; ++j) { cells1[j] = (XLOPER12){.val.num = a[3 + j], .xltype = xltypeNum}; } XLOPER12 q1 = {.val.array = {cells1, 1, 3}, .xltype = xltypeMulti}; return same_result(call(&q0, &q1, a[6], a[7]), status, expected, outputs); }
static int invoke_S21(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, XLOPER12 *, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[3]; for (size_t j = 0; j < 3; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 3}, .xltype = xltypeMulti}; XLOPER12 cells1[3]; for (size_t j = 0; j < 3; ++j) { cells1[j] = (XLOPER12){.val.num = a[3 + j], .xltype = xltypeNum}; } XLOPER12 q1 = {.val.array = {cells1, 1, 3}, .xltype = xltypeMulti}; return same_result(call(&q0, &q1, a[6], a[7]), status, expected, outputs); }
static int invoke_S22(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double, double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);  return same_result(call(a[0], a[1], a[2], a[3]), status, expected, outputs); }
static int invoke_S23(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, double, double, double, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[6]; for (size_t j = 0; j < 6; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 6}, .xltype = xltypeMulti}; return same_result(call(&q0, a[6], a[7], a[8], a[9]), status, expected, outputs); }
static int invoke_S24(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[3]; for (size_t j = 0; j < 3; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 3}, .xltype = xltypeMulti}; XLOPER12 cells1[3]; for (size_t j = 0; j < 3; ++j) { cells1[j] = (XLOPER12){.val.num = a[3 + j], .xltype = xltypeNum}; } XLOPER12 q1 = {.val.array = {cells1, 1, 3}, .xltype = xltypeMulti}; return same_result(call(&q0, &q1), status, expected, outputs); }
static int invoke_S25(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(double, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells1[3]; for (size_t j = 0; j < 3; ++j) { cells1[j] = (XLOPER12){.val.num = a[1 + j], .xltype = xltypeNum}; } XLOPER12 q1 = {.val.array = {cells1, 1, 3}, .xltype = xltypeMulti}; return same_result(call(a[0], &q1), status, expected, outputs); }
static int invoke_S26(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[3]; for (size_t j = 0; j < 3; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 3}, .xltype = xltypeMulti}; XLOPER12 cells1[3]; for (size_t j = 0; j < 3; ++j) { cells1[j] = (XLOPER12){.val.num = a[3 + j], .xltype = xltypeNum}; } XLOPER12 q1 = {.val.array = {cells1, 1, 3}, .xltype = xltypeMulti}; return same_result(call(&q0, &q1), status, expected, outputs); }
static int invoke_S27(FARPROC address, const double *a, int status, const double *expected, size_t outputs) { typedef XLOPER12 *(__stdcall *Call)(XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); XLOPER12 cells0[3]; for (size_t j = 0; j < 3; ++j) { cells0[j] = (XLOPER12){.val.num = a[0 + j], .xltype = xltypeNum}; } XLOPER12 q0 = {.val.array = {cells0, 1, 3}, .xltype = xltypeMulti}; return same_result(call(&q0), status, expected, outputs); }
typedef int (*Invoke)(FARPROC, const double *, int, const double *, size_t);
static const struct { const char *name; Invoke invoke; const char *signature; size_t inputs; } replay_functions[] = {
    {"true_from_eccentric", invoke_S0, "QBB$", 2},
    {"eccentric_from_true", invoke_S0, "QBB$", 2},
    {"mean_from_eccentric", invoke_S0, "QBB$", 2},
    {"true_from_hyperbolic", invoke_S0, "QBB$", 2},
    {"hyperbolic_from_true", invoke_S0, "QBB$", 2},
    {"mean_from_hyperbolic", invoke_S0, "QBB$", 2},
    {"eccentric_from_mean", invoke_S0, "QBB$", 2},
    {"hyperbolic_from_mean", invoke_S0, "QBB$", 2},
    {"true_from_parabolic_mean", invoke_S1, "QB$", 1},
    {"parabolic_mean_from_true", invoke_S1, "QB$", 1},
    {"true_from_mean", invoke_S0, "QBB$", 2},
    {"stumpff_c2", invoke_S1, "QB$", 1},
    {"stumpff_c3", invoke_S1, "QB$", 1},
    {"classical_to_state", invoke_S2, "QQB$", 7},
    {"state_to_classical", invoke_S3, "QQB$", 7},
    {"equinoctial_to_state", invoke_S4, "QQB$", 7},
    {"state_to_equinoctial", invoke_S5, "QQB$", 7},
    {"classical_to_equinoctial", invoke_S6, "QQ$", 6},
    {"equinoctial_to_classical", invoke_S7, "QQ$", 6},
    {"propagate", invoke_S8, "QQBB$", 8},
    {"j2_rates", invoke_S9, "QBBBBBB$", 6},
    {"hohmann", invoke_S10, "QBBB$", 3},
    {"bielliptic", invoke_S11, "QBBBB$", 4},
    {"plane_change", invoke_S0, "QBB$", 2},
    {"combined_plane_change", invoke_S12, "QBBB$", 3},
    {"universal_anomaly", invoke_S13, "QBBBBB$", 5},
    {"sun_synchronous_inclination", invoke_S14, "QBBBBBB$", 6},
    {"lambert", invoke_S15, "QQQBBB$", 9},
    {"classical_to_delaunay", invoke_S16, "QQB$", 7},
    {"delaunay_to_classical", invoke_S17, "QQB$", 7},
    {"flight_path_angle", invoke_S0, "QBB$", 2},
    {"radius_at_true", invoke_S12, "QBBB$", 3},
    {"speed_at_true", invoke_S18, "QBBBB$", 4},
    {"true_at_radius", invoke_S12, "QBBB$", 3},
    {"mean_longitude_from_true", invoke_S12, "QBBB$", 3},
    {"eccentric_longitude_from_mean", invoke_S12, "QBBB$", 3},
    {"true_longitude_from_mean", invoke_S12, "QBBB$", 3},
    {"nodal_period", invoke_S14, "QBBBBBB$", 6},
    {"apsidal_period", invoke_S14, "QBBBBBB$", 6},
    {"sun_synchronous_semi_major_axis", invoke_S14, "QBBBBBB$", 6},
    {"time_of_flight", invoke_S13, "QBBBBB$", 5},
    {"true_at_time", invoke_S13, "QBBBBB$", 5},
    {"lambert_multi", invoke_S19, "QQQBBBBB$", 11},
    {"lambert_min_energy", invoke_S20, "QQQBB$", 8},
    {"lambert_parabolic_time", invoke_S21, "QQQBB$", 8},
    {"departure_delta_v", invoke_S12, "QBBB$", 3},
    {"phasing", invoke_S22, "QBBBB$", 4},
    {"rendezvous_phase_angle", invoke_S12, "QBBB$", 3},
    {"propagate_j2_secular", invoke_S23, "QQBBBB$", 10},
    {"add", invoke_S24, "QQQ$", 6},
    {"sub", invoke_S24, "QQQ$", 6},
    {"scale", invoke_S25, "QBQ$", 4},
    {"dot", invoke_S26, "QQQ$", 6},
    {"cross", invoke_S24, "QQQ$", 6},
    {"norm", invoke_S27, "QQ$", 3},
};
static int parse_bits(char *text, double values[16], size_t *count) {
    *count = 0;
    if (strcmp(text, "-") == 0) { return 1; }
    char *context = NULL;
    for (const char *cell = strtok_s(text, ",", &context); cell != NULL; cell = strtok_s(NULL, ",", &context)) {
        if (*count == 16 || strlen(cell) != 16 || strspn(cell, "0123456789abcdef") != 16) { return 0; }
        char *end = NULL; errno = 0;
        const uint64_t bits = strtoull(cell, &end, 16);
        if (errno != 0 || end == NULL || *end != '\0') { return 0; }
        memcpy(&values[*count], &bits, sizeof bits); ++*count;
    }
    return *count != 0;
}
static int equal_bits(double first, double second) {
    uint64_t a = 0; uint64_t b = 0; memcpy(&a, &first, sizeof a); memcpy(&b, &second, sizeof b); return a == b;
}
static int same_result(const XLOPER12 *actual, int status, const double *want, size_t count) {
    if (actual == NULL) { return 0; }
    if (status != 0) {
        const int kind = rm_orbit_error_kind(status);
        return count == 0 && actual->xltype == xltypeErr && actual->val.err ==
            (kind == RM_ORBIT_INVALID_INPUT || kind == RM_ORBIT_NO_VALUE ? xlerrNum : xlerrValue);
    }
    if (count == 1) { return actual->xltype == xltypeNum && equal_bits(actual->val.num, *want); }
    if (actual->xltype != xltypeMulti || actual->val.array.rows != 1 ||
        actual->val.array.columns != (int32_t)count || actual->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        const XLOPER12 *cell = &actual->val.array.lparray[i];
        if (cell->xltype != xltypeNum || !equal_bits(cell->val.num, want[i])) { return 0; }
    }
    return 1;
}
static int replay_line(HMODULE library, char *line, unsigned seen_valid[55], unsigned *skipped) {
    char *fields[8] = {0}; char *context = NULL; size_t count = 0;
    for (char *cell = strtok_s(line, "\t\r\n", &context); cell != NULL; cell = strtok_s(NULL, "\t\r\n", &context)) {
        if (count == 8) { return 0; } fields[count++] = cell;
    }
    if (count != 8 || strcmp(fields[0], "R") != 0) { return 0; }
    if (strcmp(fields[1], "f32") == 0) { return 1; }
    if (strcmp(fields[1], "f64") != 0) { return 0; }
    char *end = NULL; const unsigned long id = strtoul(fields[2], &end, 10);
    if (end == NULL || *end != '\0' || id >= 55) { return 0; }
    char procedure[96]; (void)snprintf(procedure, sizeof procedure, "xll_%s", replay_functions[id].name);
    FARPROC address = GetProcAddress(library, procedure);
    if (address == NULL) { ++*skipped; return 1; }
    double args[16] = {0}; double expected[16] = {0}; size_t inputs = 0; size_t outputs = 0;
    if (!parse_bits(fields[4], args, &inputs) || !parse_bits(fields[5], expected, &outputs) || inputs != replay_functions[id].inputs) { return 0; }
    const long long status = strtoll(fields[6], &end, 10);
    if (end == NULL || *end != '\0' || status < 0 || status > INT_MAX) { return 0; }
    const int equal = replay_functions[id].invoke(address, args, (int)status, expected, outputs);
    if (equal && status == 0) { ++seen_valid[id]; }
    return equal;
}
static int replay(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)puts("XLL replay: missing results file"); return 1; }
    char line[4096]; unsigned rows = 0; unsigned skipped = 0; unsigned differences = 0;
    unsigned seen_valid[55] = {0}; unsigned end_count = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { char *end = NULL; errno = 0; const unsigned long long n = strtoull(line + 4, &end, 10); if (ended || errno != 0 || n > UINT_MAX || end == line + 4 || (*end != '\n' && *end != '\r' && *end != '\0')) { ++differences; } end_count = (unsigned)n; ended = 1; continue; }
        char original[4096]; (void)snprintf(original, sizeof original, "%s", line);
        if (ended || !replay_line(library, line, seen_valid, &skipped)) {
            if (differences < 10) { (void)printf("XLL replay difference: %s", original); } ++differences;
        }
        ++rows;
    }
    if (ferror(file) || !ended || rows != end_count) { ++differences; }
    (void)fclose(file);
    for (size_t i = 0; i < 55; ++i) {
        if (seen_valid[i] == 0) { (void)printf("XLL missing valid replay: rm_orbit_%s\n", replay_functions[i].name); ++differences; }
    }
    (void)printf("XLL replay: %u rows, %u unregistered, %u differences\n", rows, skipped, differences);
    return differences == 0 ? 0 : 1;
}
