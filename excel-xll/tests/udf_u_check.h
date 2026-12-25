/* Given tests/data/uncertain_reference.tsv, when each _U function of the XLL runs with one standard
 * deviation of 1e-6 at the slot of the row (the other cells empty), then the value and the std_dev
 * agree with the table; empty cells count as 0, a bad std_dev is an error, #N/A marks nothing here. */
#include <math.h>
#include <stdlib.h>
typedef XLOPER12 *(__stdcall *UdfU)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *,
                                    XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef struct { const char *label; const char *function; size_t row; } UReference;
static const UReference u_references[] = {
    {"hohmann:dv1", "hohmann", 0}, {"hohmann:dv2", "hohmann", 1}, {"hohmann:tof", "hohmann", 2},
    {"bielliptic:dv1", "bielliptic", 0}, {"bielliptic:dv2", "bielliptic", 1},
    {"bielliptic:dv3", "bielliptic", 2}, {"bielliptic:tof", "bielliptic", 3},
    {"j2_rates:raan_dot", "j2_rates", 0}, {"j2_rates:argp_dot", "j2_rates", 1},
    {"j2_rates:mean_anomaly_dot", "j2_rates", 2},
    {"classical_to_equinoctial:p", "classical_to_equinoctial", 0},
    {"classical_to_equinoctial:f", "classical_to_equinoctial", 1},
    {"classical_to_equinoctial:g", "classical_to_equinoctial", 2},
    {"classical_to_equinoctial:h", "classical_to_equinoctial", 3},
    {"classical_to_equinoctial:k", "classical_to_equinoctial", 4},
    {"classical_to_equinoctial:l", "classical_to_equinoctial", 5},
    {"equinoctial_to_classical:p", "equinoctial_to_classical", 0},
    {"equinoctial_to_classical:e", "equinoctial_to_classical", 1},
    {"equinoctial_to_classical:i", "equinoctial_to_classical", 2},
    {"equinoctial_to_classical:raan", "equinoctial_to_classical", 3},
    {"equinoctial_to_classical:argp", "equinoctial_to_classical", 4},
    {"equinoctial_to_classical:nu", "equinoctial_to_classical", 5},
};
static int u_close(double actual, double expected, double relative, double absolute) {
    return fabs(actual - expected) <= (relative * fabs(expected) > absolute ? relative * fabs(expected) : absolute);
}
static UdfU u_find(HMODULE library, const char *function) {
    char procedure[96];
    (void)snprintf(procedure, sizeof procedure, "xll_%s_u", function);
    FARPROC address = GetProcAddress(library, procedure);
    UdfU udf = NULL; memcpy((void *)&udf, (const void *)&address, sizeof udf);
    return udf;
}
/* One call: n inputs, the slot with std_dev 1e-6 and the other cells missing. Returns the row. */
static const XLOPER12 *u_call(UdfU udf, const double *v, size_t n, size_t slot, double sd) {
    XLOPER12 cells[16] = {0}; XLOPER12 *args[12] = {0};
    for (size_t i = 0; i < n; ++i) { cells[i] = (XLOPER12){.xltype = xltypeNum, .val.num = v[i]}; args[i] = &cells[i]; }
    for (size_t i = 0; i < n; ++i) {
        cells[n + i] = i == slot ? (XLOPER12){.xltype = xltypeNum, .val.num = sd} : (XLOPER12){.xltype = xltypeMissing};
        args[n + i] = &cells[n + i];
    }
    return udf(args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7], args[8], args[9], args[10], args[11]);
}
/* The U2 functions take one array of 6 values and one array of 6 standard deviations. */
static XLOPER12 u_array_arg(XLOPER12 *cells, const double *v, size_t slot, double sd, int is_sd) {
    XLOPER12 arg = {0};
    for (size_t i = 0; i < 6; ++i) {
        double x = v[i];
        if (is_sd) { x = i == slot ? sd : 0.0; }
        cells[i] = (XLOPER12){.xltype = xltypeNum, .val.num = x};
    }
    arg.xltype = xltypeMulti;
    arg.val.array.rows = 1;
    arg.val.array.columns = 6;
    arg.val.array.lparray = cells;
    return arg;
}
/* Call a U2 function: the values and the standard deviations are arrays, the other arguments missing. */
static const XLOPER12 *u_call_array(UdfU udf, const double *v, size_t slot, double sd) {
    static XLOPER12 value_cells[6];
    static XLOPER12 sd_cells[6];
    static XLOPER12 missing[10];
    static XLOPER12 values;
    static XLOPER12 sds;
    values = u_array_arg(value_cells, v, slot, sd, 0);
    sds = u_array_arg(sd_cells, v, slot, sd, 1);
    XLOPER12 *args[10];
    for (size_t i = 0; i < 10; ++i) { missing[i].xltype = xltypeMissing; args[i] = &missing[i]; }
    return udf(&values, &sds, args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7], args[8], args[9]);
}
/* Split a reference line into its five tab fields. */
static void u_split(char *line, char *fields[5]) {
    char *save = line;
    for (size_t i = 0; i < 5; ++i) { fields[i] = save; char *tab = strchr(save, '\t'); if (tab == NULL) { break; } *tab = 0; save = tab + 1; }
    fields[4] = save;
}
/* Find the label in u_references; returns NULL when there is none. */
static const UReference *u_lookup(const char *label) {
    for (size_t i = 0; i < sizeof u_references / sizeof u_references[0]; ++i) {
        if (strcmp(label, u_references[i].label) == 0) { return &u_references[i]; }
    }
    return NULL;
}
/* Check one table line. Returns -1 when skipped, 0 when it agrees, 1 when it differs. */
static int u_check_line(HMODULE library, char *line) {
    char *fields[5] = {0};
    u_split(line, fields);
    const UReference *reference = u_lookup(fields[0]);
    if (strchr(fields[0], ':') != NULL && reference == NULL) { return -1; }
    const size_t row = reference != NULL ? reference->row : 0;
    const char *function = reference != NULL ? reference->function : fields[0];
    UdfU udf = u_find(library, function);
    if (udf == NULL) { return -1; }
    const int as_array = strcmp(function, "classical_to_equinoctial") == 0 || strcmp(function, "equinoctial_to_classical") == 0;
    double v[12] = {0}; size_t n = 0;
    for (const char *part = strtok(fields[2], ","); part != NULL && n < 6; part = strtok(NULL, ",")) { v[n++] = strtod(part, NULL); }
    const size_t slot = (size_t)strtoul(fields[1], NULL, 10);
    const XLOPER12 *result = as_array ? u_call_array(udf, v, slot, 1e-6) : u_call(udf, v, n, slot, 1e-6);
    const int good = result != NULL && result->xltype == xltypeMulti && result->val.array.columns == 3 && (size_t)result->val.array.rows > row
        && u_close(result->val.array.lparray[row * 3].val.num, strtod(fields[3], NULL), 1e-9, 1e-12)
        && u_close(result->val.array.lparray[row * 3 + 1].val.num, fabs(strtod(fields[4], NULL)) * 1e-6, 1e-6, 1e-13);
    if (!good) { (void)printf("U reference differs: %s slot %s\n", fields[0], fields[1]); }
    return good ? 0 : 1;
}
/* A negative std_dev is an error; a zero std_dev gives std_dev 0. */
static int u_check_edges(HMODULE library) {
    UdfU udf = u_find(library, "hohmann");
    if (udf == NULL) { return 1; }
    const double inputs[3] = {7000, 42000, 398600};
    const XLOPER12 *result = u_call(udf, inputs, 3, 0, -1.0);
    int failed = !(result != NULL && result->xltype == xltypeErr && result->val.err == xlerrNum);
    result = u_call(udf, inputs, 3, 0, 0.0);
    if (!(result != NULL && result->xltype == xltypeMulti && result->val.array.lparray[1].val.num == 0.0)) { failed = 1; }
    return failed;
}
static int u_check(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)puts("uncertain_reference.tsv not found"); return 1; }
    char line[512]; unsigned rows = 0; int failed = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        const int outcome = u_check_line(library, line);
        if (outcome == 1) { failed = 1; }
        if (outcome >= 0) { ++rows; }
    }
    (void)fclose(file);
    if (rows < 20) { (void)puts("too few _U reference rows"); failed = 1; }
    return u_check_edges(library) != 0 ? 1 : failed;
}
