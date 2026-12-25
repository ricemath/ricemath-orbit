/* Given the rows of tests/data/relative.tsv (read in place), the relative-motion and low-thrust UDFs match the oracle at the tolerance of the Rust test (k * eps * scale), and bad input gives #NUM!. Array input is one range (xltypeMulti). */
#include <stdlib.h>
typedef XLOPER12 *(__stdcall *RelD1)(double);
typedef XLOPER12 *(__stdcall *RelD2)(double, double);
typedef XLOPER12 *(__stdcall *RelD3)(double, double, double);
typedef XLOPER12 *(__stdcall *RelD4)(double, double, double, double);
typedef XLOPER12 *(__stdcall *RelR2)(XLOPER12 *, double, double);
/* shape: 1..4 doubles; 'P' is one range of 6 cells then n and t (propagate and two impulse). */
static const struct { const char *name; char shape; } rel_functions[] = {
    {"cw_state_transition", '2'}, {"cw_propagate", 'P'}, {"cw_two_impulse", 'P'}, {"hill_drift_per_orbit", '1'},
    {"hill_drift_rate", '2'}, {"edelbaum_delta_v", '3'}, {"edelbaum_start_yaw", '3'}, {"constant_acceleration_time", '2'},
    {"oberth_excess_speed", '4'}, {"ground_track_shift", '2'}, {"repeat_ground_track_semi_major_axis", '4'},
};
enum { rel_count = sizeof rel_functions / sizeof rel_functions[0] };
/* Call one UDF; r2 shape reads the range that the caller owns. */
static XLOPER12 *rel_call(FARPROC address, char shape, const double *v, XLOPER12 *range) {
    RelD1 d1 = NULL; RelD2 d2 = NULL; RelD3 d3 = NULL; RelD4 d4 = NULL; RelR2 r2 = NULL;
    switch (shape) {
    case '1': memcpy((void *)&d1, (const void *)&address, sizeof d1); return d1(v[0]);
    case '2': memcpy((void *)&d2, (const void *)&address, sizeof d2); return d2(v[0], v[1]);
    case '3': memcpy((void *)&d3, (const void *)&address, sizeof d3); return d3(v[0], v[1], v[2]);
    case '4': memcpy((void *)&d4, (const void *)&address, sizeof d4); return d4(v[0], v[1], v[2], v[3]);
    default: memcpy((void *)&r2, (const void *)&address, sizeof r2); return r2(range, v[0], v[1]);
    }
}
static int rel_slot(const char *name, const char *variant) {
    if (strcmp(name, "cw_state_transition") == 0) { return (variant[0] - '0') * 6 + (variant[1] - '0'); }
    if (strcmp(name, "cw_propagate") == 0) { return variant[0] - '0'; }
    if (strcmp(name, "cw_two_impulse") == 0) { return (variant[2] - '1') * 3 + (variant[3] - '0'); }
    return 0;
}
/* The file lists n, t, r0, v0; one range holds r0 and v0. */
static void rel_range(XLOPER12 *range, XLOPER12 *cells, const double *v) {
    for (int i = 0; i < 6; ++i) { cells[i] = (XLOPER12){.xltype = xltypeNum}; cells[i].val.num = v[2 + i]; }
    *range = (XLOPER12){.val.array = {cells, 1, 6}, .xltype = xltypeMulti};
}
static int rel_value(const XLOPER12 *got, char *const *f, double *have) {
    if (got->xltype == xltypeNum && f[1][0] == '-') { *have = got->val.num; return 1; }
    if (got->xltype != xltypeMulti) { return 0; }
    const int slot = rel_slot(f[0], f[1]);
    if (slot >= got->val.array.rows * got->val.array.columns) { return 0; }
    const XLOPER12 *cell = &got->val.array.lparray[slot];
    if (cell->xltype != xltypeNum) { return 0; }
    *have = cell->val.num; return 1;
}
static int rel_row(HMODULE library, char *line, unsigned hits[rel_count], unsigned *bad_seen) {
    char *f[16] = {0}; size_t n = 0; char *context = NULL;
    for (char *cell = strtok_s(line, "\t\r\n", &context); cell != NULL && n < 16; cell = strtok_s(NULL, "\t\r\n", &context)) { f[n++] = cell; }
    size_t id = 0; while (n == 14 && id < rel_count && strcmp(rel_functions[id].name, f[0]) != 0) { ++id; }
    if (n != 14 || id == rel_count) { return 0; }
    double v[8]; for (size_t i = 0; i < 8; ++i) { v[i] = strcmp(f[2 + i], "-") == 0 ? 0.0 : strtod(f[2 + i], NULL); }
    char procedure[96]; (void)snprintf(procedure, sizeof procedure, "xll_%s", f[0]);
    FARPROC address = GetProcAddress(library, procedure);
    XLOPER12 cells[6]; XLOPER12 range; rel_range(&range, cells, v);
    const XLOPER12 *got = address == NULL ? NULL : rel_call(address, rel_functions[id].shape, v, &range);
    if (got == NULL) { return 0; }
    if (strcmp(f[10], "-") != 0) { ++*bad_seen; return got->xltype == xltypeErr && got->val.err == xlerrNum; }
    const double want = strtod(f[11], NULL); const double scale = strtod(f[12], NULL); const double k = strtod(f[13], NULL);
    double have = 0;
    if (!rel_value(got, f, &have)) { return 0; }
    const double diff = have > want ? have - want : want - have;
    if (diff <= k * DBL_EPSILON * scale) { ++hits[id]; return 1; }
    (void)printf("XLL relative: %s %s got %.17g want %.17g\n", f[0], f[1], have, want);
    return 0;
}
static int rel_edge(HMODULE library) {
    int failed = 0;
    FARPROC address = GetProcAddress(library, "xll_hill_drift_rate");
    RelD2 rate = NULL; memcpy((void *)&rate, (const void *)&address, sizeof rate);
    if (rate == NULL) { return 1; }
    const XLOPER12 *bad = rate(-1.0, 1.0);
    failed |= bad == NULL || bad->xltype != xltypeErr || bad->val.err != xlerrNum;
    address = GetProcAddress(library, "xll_repeat_ground_track_semi_major_axis");
    RelD4 repeat = NULL; memcpy((void *)&repeat, (const void *)&address, sizeof repeat);
    if (repeat == NULL) { return 1; }
    bad = repeat(1.5, 1.0, 7.2921159e-5, 398600.4418);
    failed |= bad == NULL || bad->xltype != xltypeErr || bad->val.err != xlerrNum;
    address = GetProcAddress(library, "xll_cw_propagate");
    RelR2 propagate = NULL; memcpy((void *)&propagate, (const void *)&address, sizeof propagate);
    if (propagate == NULL) { return 1; }
    XLOPER12 cells[5] = {{.xltype = xltypeNum}, {.xltype = xltypeNum}, {.xltype = xltypeNum}, {.xltype = xltypeNum}, {.xltype = xltypeNum}};
    XLOPER12 range = {.val.array = {cells, 1, 5}, .xltype = xltypeMulti};
    bad = propagate(&range, 0.001, 100.0);
    failed |= bad == NULL || bad->xltype != xltypeErr || bad->val.err != xlerrValue;
    return failed;
}
static int rel_check(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)puts("XLL relative: missing reference file"); return 1; }
    char line[2048]; unsigned hits[rel_count] = {0}; unsigned bad_seen = 0; unsigned wrong = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) { continue; }
        if (!rel_row(library, line, hits, &bad_seen)) { if (wrong < 10) { (void)printf("XLL relative difference: %s\n", line); } ++wrong; }
    }
    (void)fclose(file);
    for (size_t i = 0; i < rel_count; ++i) { if (hits[i] == 0) { (void)printf("XLL relative: no valid row for %s\n", rel_functions[i].name); ++wrong; } }
    if (bad_seen == 0) { ++wrong; }
    wrong += (unsigned)rel_edge(library);
    (void)printf("XLL relative: %u wrong\n", wrong);
    return wrong == 0 ? 0 : 1;
}
/* Given docs/excel-xll.md, each relative-motion function has one table row and the example block matches the output of the UDFs. */
static int rel_docs_lines(HMODULE library, char lines[3][docs_line_size]) {
    FARPROC address = GetProcAddress(library, "xll_hill_drift_rate");
    RelD2 rate = NULL; memcpy((void *)&rate, (const void *)&address, sizeof rate);
    address = GetProcAddress(library, "xll_edelbaum_delta_v");
    RelD3 edelbaum = NULL; memcpy((void *)&edelbaum, (const void *)&address, sizeof edelbaum);
    if (rate == NULL || edelbaum == NULL) { return 1; }
    /* Each result is a shared buffer: read it before the next call. */
    const XLOPER12 *first = rate(0.00113, 10.0);
    if (first == NULL || first->xltype != xltypeNum) { return 1; }
    const double first_value = first->val.num;
    const XLOPER12 *second = edelbaum(7.5, 7.3, 0.1);
    if (second == NULL || second->xltype != xltypeNum) { return 1; }
    const double second_value = second->val.num;
    (void)snprintf(lines[0], docs_line_size, "ORBIT.HILL_DRIFT_RATE(0.00113,10) = %.12g", first_value);
    (void)snprintf(lines[1], docs_line_size, "ORBIT.EDELBAUM_DELTA_V(7.5,7.3,0.1) = %.12g", second_value);
    (void)snprintf(lines[2], docs_line_size, "ORBIT.HILL_DRIFT_RATE(-1,10) = #NUM!");
    return 0;
}
static int rel_docs_block(FILE *document, const char *const *lines, unsigned *number) {
    char actual[docs_line_size] = {0}; int failed = 0;
    failed |= docs_read_line(document, actual, number) != 1 || strcmp(actual, "```text") != 0;
    for (size_t i = 0; i < 3; ++i) {
        actual[0] = '\0'; failed |= docs_read_line(document, actual, number) != 1 || strcmp(actual, lines[i]) != 0;
    }
    actual[0] = '\0'; failed |= docs_read_line(document, actual, number) != 1 || strcmp(actual, "```") != 0;
    if (failed) { (void)printf("docs/excel-xll.md:%u: relative example differs\n", *number); }
    return failed;
}
static void rel_docs_row(const char *line, unsigned rows[rel_count]) {
    for (size_t i = 0; i < rel_count; ++i) {
        char prefix[128]; (void)snprintf(prefix, sizeof prefix, "| `%s` |", ids_r[i]);
        if (strncmp(line, prefix, strlen(prefix)) == 0) { ++rows[i]; }
    }
}
static int rel_docs(HMODULE library) {
    char lines[3][docs_line_size] = {{0}};
    if (rel_docs_lines(library, lines) != 0) { return 1; }
    for (size_t i = 0; i < 3; ++i) { (void)puts(lines[i]); }
    FILE *document = fopen("docs/excel-xll.md", "r");
    if (document == NULL) { return 1; }
    char line[docs_line_size]; unsigned number = 0; unsigned rows[rel_count] = {0}; unsigned examples = 0; int failed = 0;
    while (docs_read_line(document, line, &number) == 1) {
        rel_docs_row(line, rows);
        if (strcmp(line, "<!-- expected output of the XLL relative example -->") == 0) { ++examples; const char *want[3] = {lines[0], lines[1], lines[2]}; failed |= rel_docs_block(document, want, &number); }
    }
    (void)fclose(document);
    for (size_t i = 0; i < rel_count; ++i) { failed |= rows[i] != 1; }
    return failed || examples != 1;
}
