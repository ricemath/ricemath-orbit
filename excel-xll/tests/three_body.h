/* Given the generated three_body.tsv rows, when the XLL is called, then its
 * values meet the Rust replay bounds and its arrays have the documented shape. */
typedef XLOPER12 *(__stdcall *BodyPair)(XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(__stdcall *BodyCov)(XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(__stdcall *BodyNoise)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(__stdcall *BodyVersion)(void);
static const char *const body_names[] = {
    "cr3bp_acceleration", "cr3bp_angular_rate", "cr3bp_from_si",
    "cr3bp_time_from_si", "cr3bp_time_to_si", "cr3bp_to_si", "jacobi_constant",
    "lagrange_points", "propagate_covariance", "propagate_covariance_with_noise",
    "state_transition_matrix"
};
static XLOPER12 body_range(XLOPER12 *cells, const double *values, int32_t rows, int32_t columns) {
    for (int32_t i = 0; i < rows * columns; ++i) { cells[i] = (XLOPER12){.xltype = xltypeNum, .val.num = values[i]}; }
    return (XLOPER12){.xltype = xltypeMulti, .val.array = {cells, rows, columns}};
}
/* Same input covariance as tests/three_body_covariance.rs::sample_covariance. */
static XLOPER12 body_covariance(XLOPER12 cells[36]) {
    double p[36] = {0}; const double diagonal[] = {1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12};
    for (size_t i = 0; i < 6; ++i) { p[i * 7] = diagonal[i]; }
    p[3] = 3e-10; p[18] = 3e-10; p[10] = -5e-10; p[25] = -5e-10;
    return body_range(cells, p, 6, 6);
}
static XLOPER12 body_call(FARPROC address, size_t id, double a[8]) {
    XLOPER12 cells[6]; XLOPER12 state = body_range(cells, a, 1, 6);
    if (id == 1 || id == 3 || id == 4) { return *rel_call(address, '2', a, &state); }
    if (id == 7) { return *rel_call(address, '1', a, &state); }
    if (id == 2 || id == 5 || id == 10) {
        const double scalars[] = {a[6], a[7]}; return *rel_call(address, 'P', scalars, &state);
    }
    if (id == 0 || id == 6) {
        BodyPair call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);
        XLOPER12 velocity = {.xltype = xltypeMulti, .val.array = {cells + 3, 1, 3}};
        state.val.array.columns = 3; return *call(&state, &velocity, a[6]);
    }
    XLOPER12 covariance_cells[36]; XLOPER12 cov = body_covariance(covariance_cells);
    if (id == 8) {
        BodyCov call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);
        return *call(&state, &cov, a[6], a[7]);
    }
    BodyNoise call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);
    return *call(&state, &cov, &cov, a[6], a[7]);
}
static int body_value(const XLOPER12 *got, size_t id, const char *variant, double *value) {
    if (id == 1 || id == 3 || id == 4 || id == 6) {
        if (got->xltype != xltypeNum) { return 0; } *value = got->val.num; return 1;
    }
    int32_t rows = 1;
    if (id == 7) { rows = 5; }
    if (id >= 8) { rows = 6; }
    const int32_t columns = id == 0 || id == 7 ? 3 : 6;
    if (got->xltype != xltypeMulti || got->val.array.rows != rows || got->val.array.columns != columns) { return 0; }
    int slot = variant[0] - '0';
    if (id == 7) { slot = (variant[1] - '1') * 3; }
    if (id >= 8) { slot = (variant[0] - '0') * 6 + variant[1] - '0'; }
    if (slot < 0 || slot >= rows * columns || got->val.array.lparray[slot].xltype != xltypeNum) { return 0; }
    *value = got->val.array.lparray[slot].val.num; return 1;
}
static int body_row(HMODULE library, char *line, unsigned hits[11]) {
    char *f[12] = {0}; char *context = NULL; size_t n = 0;
    for (char *cell = strtok_s(line, "\t\r\n", &context); cell != NULL && n < 12; cell = strtok_s(NULL, "\t\r\n", &context)) { f[n++] = cell; }
    if (n != 12) { return 0; }
    size_t id = 0; while (id < 11 && strcmp(body_names[id], f[0]) != 0) { ++id; }
    if (id == 11) { return strcmp(f[0], "cr3bp_mass_ratio") == 0; }
    /* L-point Jacobi rows are exercised separately by the Rust replay; general states follow here. */
    if (id == 6 && f[1][0] == 'L') { return 1; }
    double a[8]; for (size_t i = 0; i < 8; ++i) { a[i] = strtod(f[2 + i], NULL); }
    char procedure[96]; (void)snprintf(procedure, sizeof procedure, "xll_%s", f[0]);
    FARPROC address = GetProcAddress(library, procedure); if (address == NULL) { return 0; }
    const XLOPER12 got = body_call(address, id, a); double value = 0;
    if (!body_value(&got, id, f[1], &value)) { return 0; }
    const double want = strtod(f[10], NULL); const double magnitude = want < 0 ? -want : want;
    double scale = magnitude;
    if ((id == 0 || id == 6 || id == 7) && scale < 1) { scale = 1; }
    if (id >= 8) { scale = strtod(f[11], NULL); }
    const double difference = value < want ? want - value : value - want;
    ++hits[id]; return difference <= 64 * DBL_EPSILON * scale;
}
/* Given malformed ranges and invalid parameters, each new adapter maps the error. */
static int body_edges(HMODULE library) {
    int wrong = 0;
    for (size_t id = 0; id < 11; ++id) {
        char procedure[96]; (void)snprintf(procedure, sizeof procedure, "xll_%s", body_names[id]);
        FARPROC address = GetProcAddress(library, procedure); if (address == NULL) { ++wrong; continue; }
        double a[8] = {1, 0, 0, 0, 1, 0, 0, -1};
        if (id == 1 || id == 3 || id == 4 || id == 7) { a[0] = 0; a[1] = 0; }
        const XLOPER12 got = body_call(address, id, a);
        if (got.xltype != xltypeErr || got.val.err != xlerrNum) { ++wrong; }
    }
    FARPROC address = GetProcAddress(library, "xll_propagate_covariance_with_noise");
    BodyNoise call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call);
    if (call == NULL) { return wrong + 1; }
    const double a[] = {1, 0, 0, 0, 1, 0}; XLOPER12 cells[6]; XLOPER12 state = body_range(cells, a, 1, 6);
    XLOPER12 matrix_cells[36]; XLOPER12 cov = body_covariance(matrix_cells);
    XLOPER12 bad = cov; bad.val.array.columns = 5;
    const XLOPER12 *got = call(&state, &cov, &bad, 0, 1);
    if (got->xltype != xltypeErr || got->val.err != xlerrValue) { ++wrong; }
    got = call(NULL, &cov, &cov, 0, 1);
    if (got->xltype != xltypeErr || got->val.err != xlerrValue) { ++wrong; }
    cov.val.array.lparray[1].xltype = xltypeMissing; got = call(&state, &cov, &cov, 0, 1);
    if (got->xltype != xltypeErr || got->val.err != xlerrValue) { ++wrong; }
    return wrong;
}
/* Given the registration list, the folder page documents each function once. */
static int body_docs(void) {
    FILE *file = fopen("excel-xll/README.md", "r"); if (file == NULL) { return 1; }
    unsigned documented[12] = {0}; char line[2048];
    while (fgets(line, sizeof line, file) != NULL) {
        for (size_t i = 0; i < 12; ++i) {
            char prefix[128]; (void)snprintf(prefix, sizeof prefix, "| `%s` |", body_registrations[i].id);
            if (strncmp(line, prefix, strlen(prefix)) == 0) { ++documented[i]; }
        }
    }
    int wrong = ferror(file) != 0; wrong |= fclose(file) != 0;
    for (size_t i = 0; i < 12; ++i) { wrong |= documented[i] != 1; }
    return wrong;
}
static int body_check(HMODULE library) {
    FILE *file = fopen("tests/data/three_body.tsv", "r"); if (file == NULL) { return 1; }
    char line[2048]; unsigned hits[11] = {0}; unsigned wrong = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] != '#' && strncmp(line, "function\t", 9) != 0 && !body_row(library, line, hits)) { ++wrong; }
    }
    (void)fclose(file);
    for (size_t i = 0; i < 11; ++i) { if (hits[i] == 0) { ++wrong; } }
    FARPROC address = GetProcAddress(library, "xll_version"); BodyVersion version = NULL;
    memcpy((void *)&version, (const void *)&address, sizeof version);
    if (version == NULL || !equals(version(), rm_orbit_version())) { ++wrong; }
    wrong += (unsigned)body_edges(library);
    wrong += (unsigned)body_docs();
    for (size_t i = 0; i < sizeof seen_b / sizeof seen_b[0]; ++i) { if (seen_b[i] != 1) { ++wrong; } }
    (void)printf("XLL three-body: %u wrong\n", wrong); return wrong == 0 ? 0 : 1;
}
