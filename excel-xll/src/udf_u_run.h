/* The _U functions: values and standard deviations from cells, one row per output.
 * Arguments: the inputs in the order of the plain function, then one standard deviation for each
 * input (none for an exact whole count). Result rows: value, std_dev, note. The note is empty or
 * "near_limit: <input>"; an unavailable output has #N/A in the first two cells and its note text. */
#include "ricemath_orbit_uncertain.h"
typedef int32_t (*propagate_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_orbit_error_detail *);
typedef struct { const char *name; propagate_fn function; const char *kinds; size_t outputs; size_t inputs; const char *names; } u_spec;
static uint32_t u_revs;
/* phasing takes its exact count beside the arrays; this form gives it the shape of the others. */
static int32_t u_wrapped_phasing(const double *v, const double *s, const double *c, double *ov, double *os, int32_t *on, double *g, rm_orbit_error_detail *d) { return rm_orbit_phasing_propagate(v, s, c, u_revs, ov, os, on, g, d); }
static const u_spec u_specs[] = {
#include "udf_u_table.h"
};
enum { xltypeNilBit = 0x0100, xltypeMask = 0x0FFF };
static int is_empty_type(uint32_t type) { return type == xltypeMissing || type == xltypeNilBit; }
/* One cell of a coerced array as a number; an empty cell is 0 when zero_empty is set. */
static int cell_number(const XLOPER12 *cell, double *out, int zero_empty) {
    const uint32_t cell_type = cell->xltype & xltypeMask;
    if (cell_type == xltypeNum) { *out = cell->val.num; return 1; }
    if (cell_type == xltypeInt) { *out = (double)cell->val.w; return 1; }
    if (zero_empty != 0 && is_empty_type(cell_type)) { *out = 0.0; return 1; }
    return 0;
}
/* Coerce a range to an array of count numbers. */
static int read_coerced(XLOPER12 *input, double *values, size_t count, int zero_empty) {
    if (excel == NULL) { return 0; }
    XLOPER12 coerced = {0}; XLOPER12 want = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &want};
    if (excel(xlCoerce, 2, args, &coerced) != xlretSuccess) { return 0; }
    int valid = coerced.xltype == xltypeMulti && coerced.val.array.lparray != NULL && coerced.val.array.rows > 0 && coerced.val.array.columns > 0 && (uint64_t)coerced.val.array.rows * (uint64_t)coerced.val.array.columns == count;
    for (size_t i = 0; valid != 0 && i < count; ++i) { valid = cell_number(&coerced.val.array.lparray[i], &values[i], zero_empty); }
    XLOPER12 *release[] = {&coerced};
    if (excel(xlFree, 1, release, NULL) != xlretSuccess) { valid = 0; }
    return valid;
}
/* Read count numbers from one argument. A missing or empty cell is 0 when zero_empty is set. */
static int read_cells(XLOPER12 *input, double *values, size_t count, int zero_empty) {
    if (input == NULL) { return 0; }
    const uint32_t type = input->xltype & xltypeMask;
    if (is_empty_type(type)) {
        if (zero_empty == 0) { return 0; }
        for (size_t i = 0; i < count; ++i) { values[i] = 0.0; }
        return 1;
    }
    if (type == xltypeNum || type == xltypeInt) {
        if (count != 1) { return 0; }
        values[0] = type == xltypeNum ? input->val.num : (double)input->val.w;
        return 1;
    }
    return read_coerced(input, values, count, zero_empty);
}
/* A counted UTF-16 text from "prefix" and the name number n of the comma list names. */
static XCHAR *note_text(XCHAR buffer[96], const char *prefix, const char *names, size_t n) {
    size_t used = 0;
    for (const char *p = prefix; *p != 0 && used < 80; ++p) { buffer[++used] = (unsigned char)*p; }
    for (; n > 0 && *names != 0; ++names) { if (*names == ',') { --n; } }
    for (; *names != 0 && *names != ',' && used < 90; ++names) { buffer[++used] = (unsigned char)*names; }
    buffer[0] = (XCHAR)used;
    return buffer;
}
static const u_spec *find_spec(const char *name) {
    for (size_t i = 0; i < sizeof u_specs / sizeof u_specs[0]; ++i) { if (strcmp(u_specs[i].name, name) == 0) { return &u_specs[i]; } }
    return NULL;
}
/* The exact count of a revolutions argument: 0 for a bad cell, 1 when read, -1 when out of range. */
static int read_count(XLOPER12 *input) {
    double count = 0.0;
    if (read_cells(input, &count, 1, 0) == 0) { return 0; }
    if (!(count >= 0 && count <= UINT32_MAX) || (double)(uint32_t)count != count) { return -1; }
    u_revs = (uint32_t)count;
    return 1;
}
/* Fill value and dev from the arguments. Returns 1 when all were read, else 0 (or -1 for a bad count). */
static int read_inputs(const u_spec *spec, XLOPER12 *const *args, double *value, double *dev) {
    size_t used = 0; size_t devs = 0;
    const size_t plain = strlen(spec->kinds);
    for (size_t k = 0; k < plain; ++k) {
        const char kind = spec->kinds[k];
        if (kind == 'r') {
            const int counted = read_count(args[k]);
            if (counted != 1) { return counted; }
            continue;
        }
        const size_t width = kind == 'c' ? 6 : 1;
        if (used + width > 16 || read_cells(args[k], value + used, width, 0) == 0) { return 0; }
        if (read_cells(args[plain + devs], dev + used, width, 1) == 0) { return 0; }
        used += width; ++devs;
    }
    return used == spec->inputs ? 1 : 0;
}
/* The note cell text of one output. */
static void fill_note(XCHAR buffer[96], const u_spec *spec, int32_t note) {
    const int32_t kind = note % 256;
    buffer[0] = 0;
    if (kind == 2) { (void)note_text(buffer, rm_orbit_note_text(note), "", 0); }
    else if (kind == 1 && note >= 256) { (void)note_text(buffer, "near_limit: ", spec->names, (size_t)(note / 256 - 1)); }
    else if (kind == 1) { (void)note_text(buffer, "near_limit", "", 0); }
}
static XLOPER12 *run_u(const char *name, XLOPER12 *const *args) {
    const u_spec *spec = find_spec(name);
    if (spec == NULL) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); }
    double value[16] = {0}; double dev[16] = {0};
    const int read = read_inputs(spec, args, value, dev);
    if (read < 0) { return finish_result(RM_ORBIT_INVALID_INPUT, NULL, 0); }
    if (read == 0) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); }
    double out_value[6] = {0}; double out_dev[6] = {0}; int32_t out_note[6] = {0}; double gradient[64] = {0};
    rm_orbit_error_detail detail = {0};
    const int32_t status = spec->function(value, dev, NULL, out_value, out_dev, out_note, gradient, &detail);
    if (rm_orbit_error_kind(status) != RM_ORBIT_OK) { return finish_result(status, NULL, 0); }
    static _Thread_local XLOPER12 result; static _Thread_local XLOPER12 cells[18]; static _Thread_local XCHAR notes[6][96];
    result = (XLOPER12){0};
    for (size_t o = 0; o < spec->outputs; ++o) {
        const int unavailable = out_note[o] % 256 == 2;
        cells[o * 3] = unavailable ? (XLOPER12){.xltype = xltypeErr, .val.err = xlerrNA} : (XLOPER12){.xltype = xltypeNum, .val.num = out_value[o]};
        cells[o * 3 + 1] = unavailable ? cells[o * 3] : (XLOPER12){.xltype = xltypeNum, .val.num = out_dev[o]};
        fill_note(notes[o], spec, out_note[o]);
        cells[o * 3 + 2] = (XLOPER12){.xltype = xltypeStr, .val.str = notes[o]};
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = (int32_t)spec->outputs; result.val.array.columns = 3;
    return &result;
}
#include "udf_u_defs.h"
