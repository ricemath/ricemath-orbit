/* Glue between R and the C library of ricemath-orbit. The adapters are in calls.h. */
#define R_NO_REMAP
#include <math.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_orbit.h"
#include "ricemath_orbit_uncertain.h"

#define RMO_MAX_OUT 36
#define RMO_MAX_IN 80

typedef int32_t (*rmo_fn)(const double *, double *, rm_orbit_error_detail *);
typedef struct {
    const char *name;
    int n_in;
    int n_out;
    rmo_fn f64;
    rmo_fn f32;
} rmo_entry;

typedef int32_t (*rmo_pfn)(const double *, const double *, const double *, uint32_t, double *,
                           double *, int32_t *, double *, rm_orbit_error_detail *);
typedef struct {
    const char *name;
    int n_in;
    int n_out;
    rmo_pfn f64;
    rmo_pfn f32;
} rmo_pentry;

#define RMO_LOAD(T, dst, src, n)                  \
    do {                                          \
        T t_[n];                                  \
        for (int k_ = 0; k_ < (n); k_++) {        \
            t_[k_] = (T)(src)[k_];                \
        }                                         \
        memcpy(&(dst), t_, sizeof(dst));          \
    } while (0)

#define RMO_STORE(T, src, dst, n)                 \
    do {                                          \
        T t_[n];                                  \
        memcpy(t_, &(src), sizeof(t_));           \
        for (int k_ = 0; k_ < (n); k_++) {        \
            (dst)[k_] = (double)t_[k_];           \
        }                                         \
    } while (0)

/* Is x a whole number between low and high? */
static int rmo_whole(double x, double low, double high)
{
    return x >= low && x <= high && x == floor(x);
}

/* Fill the detail for an integer argument that is not valid and give the status. */
static int32_t rmo_bad(rm_orbit_error_detail *d, int position, const char *name)
{
    if (d != NULL) {
        memset(d, 0, sizeof(*d));
        d->code = RM_ORBIT_INVALID_INPUT;
        snprintf(d->field, sizeof(d->field), "%s", name);
        snprintf(d->reason, sizeof(d->reason), "must be a whole number in range");
    }
    return RM_ORBIT_INVALID_INPUT + 256 * (position + 1);
}

#include "calls.h"

static SEXP rmo_text(const char *text)
{
    return Rf_ScalarString(Rf_mkChar(text));
}

static double rmo_flag(const rm_orbit_error_detail *d, unsigned bit, double value)
{
    return (d->set & bit) != 0 ? value : NA_REAL;
}

/* .Call entry: run the named function on flat doubles and return a list. */
SEXP rmo_call(SEXP name, SEXP single, SEXP args)
{
    if (!Rf_isString(name) || XLENGTH(name) != 1 || !Rf_isLogical(single) ||
        XLENGTH(single) != 1 || !Rf_isReal(args)) {
        Rf_error("invalid arguments for the native layer");
    }
    const char *wanted = CHAR(STRING_ELT(name, 0));
    const rmo_entry *entry = NULL;
    for (const rmo_entry *e = rmo_table; e->name != NULL; e++) {
        if (strcmp(e->name, wanted) == 0) {
            entry = e;
            break;
        }
    }
    if (entry == NULL || XLENGTH(args) != entry->n_in) {
        Rf_error("unknown function or wrong number of values");
    }
    double out[RMO_MAX_OUT] = {0.0};
    rm_orbit_error_detail detail;
    memset(&detail, 0, sizeof(detail));
    int32_t status = LOGICAL(single)[0] ? entry->f32(REAL(args), out, &detail)
                                        : entry->f64(REAL(args), out, &detail);
    detail.field[sizeof(detail.field) - 1] = '\0';
    detail.reason[sizeof(detail.reason) - 1] = '\0';
    const char *names[] = {"status", "value", "kind", "kind_name", "position", "field", "reason",
                           "expected", "found", "index", "expected_value", "found_value"};
    int count = (int)(sizeof(names) / sizeof(names[0]));
    SEXP result = PROTECT(Rf_allocVector(VECSXP, count));
    SEXP labels = PROTECT(Rf_allocVector(STRSXP, count));
    for (int i = 0; i < count; i++) {
        SET_STRING_ELT(labels, i, Rf_mkChar(names[i]));
    }
    Rf_setAttrib(result, R_NamesSymbol, labels);
    SET_VECTOR_ELT(result, 0, Rf_ScalarInteger((int)status));
    if (status == 0) {
        SEXP value = PROTECT(Rf_allocVector(REALSXP, entry->n_out));
        memcpy(REAL(value), out, (size_t)entry->n_out * sizeof(double));
        SET_VECTOR_ELT(result, 1, value);
        UNPROTECT(1);
    } else {
        SET_VECTOR_ELT(result, 2, Rf_ScalarInteger((int)rm_orbit_error_kind(status)));
        SET_VECTOR_ELT(result, 3, rmo_text(rm_orbit_error_kind_name(status)));
        SET_VECTOR_ELT(result, 4,
                       Rf_ScalarInteger(status >= 256 ? (int)(status / 256 - 1) : NA_INTEGER));
        SET_VECTOR_ELT(result, 5, rmo_text(detail.field));
        SET_VECTOR_ELT(result, 6, rmo_text(detail.reason));
        SET_VECTOR_ELT(result, 7, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_EXPECTED,
                                                         (double)detail.expected)));
        SET_VECTOR_ELT(result, 8, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_FOUND,
                                                         (double)detail.found)));
        SET_VECTOR_ELT(result, 9, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_INDEX,
                                                         (double)detail.index)));
        SET_VECTOR_ELT(result, 10, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_EXPECTED_VALUE,
                                                          detail.expected_value)));
        SET_VECTOR_ELT(result, 11, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_FOUND_VALUE,
                                                          detail.found_value)));
    }
    UNPROTECT(2);
    return result;
}

/* .Call entry: run the propagate export of the named function; return values, deviations,
 * notes, gradient rows (output-major) and note texts, or the error fields. */
SEXP rmo_propagate(SEXP name, SEXP single, SEXP value, SEXP sd, SEXP corr, SEXP revs)
{
    if (!Rf_isString(name) || XLENGTH(name) != 1 || !Rf_isLogical(single) ||
        XLENGTH(single) != 1 || !Rf_isReal(value) || !Rf_isReal(sd) || XLENGTH(sd) != XLENGTH(value) ||
        !Rf_isReal(revs) || XLENGTH(revs) != 1 || !(Rf_isNull(corr) || Rf_isReal(corr))) {
        Rf_error("invalid arguments for the native layer");
    }
    const char *wanted = CHAR(STRING_ELT(name, 0));
    const rmo_pentry *entry = NULL;
    for (const rmo_pentry *e = rmo_ptable; e->name != NULL; e++) {
        if (strcmp(e->name, wanted) == 0) {
            entry = e;
            break;
        }
    }
    int n = entry == NULL ? 0 : entry->n_in;
    if (entry == NULL || XLENGTH(value) != n ||
        (!Rf_isNull(corr) && XLENGTH(corr) != (R_xlen_t)n * n)) {
        Rf_error("unknown function or wrong number of values");
    }
    double r = REAL(revs)[0];
    uint32_t count = (r >= 0.0 && r <= 4294967295.0 && r == floor(r)) ? (uint32_t)r : 0U;
    int m = entry->n_out;
    double ov[RMO_MAX_OUT] = {0.0}, os[RMO_MAX_OUT] = {0.0}, og[RMO_MAX_OUT * RMO_MAX_IN] = {0.0};
    int32_t on[RMO_MAX_OUT] = {0};
    rm_orbit_error_detail detail;
    memset(&detail, 0, sizeof(detail));
    rmo_pfn f = LOGICAL(single)[0] ? entry->f32 : entry->f64;
    int32_t status = f(REAL(value), REAL(sd), Rf_isNull(corr) ? NULL : REAL(corr), count, ov, os,
                       on, og, &detail);
    detail.field[sizeof(detail.field) - 1] = '\0';
    detail.reason[sizeof(detail.reason) - 1] = '\0';
    const char *names[] = {"status", "value", "kind", "kind_name", "position", "field", "reason",
                           "expected", "found", "index", "expected_value", "found_value",
                           "std_dev", "note", "grad", "text"};
    int total = (int)(sizeof(names) / sizeof(names[0]));
    SEXP result = PROTECT(Rf_allocVector(VECSXP, total));
    SEXP labels = PROTECT(Rf_allocVector(STRSXP, total));
    for (int i = 0; i < total; i++) {
        SET_STRING_ELT(labels, i, Rf_mkChar(names[i]));
    }
    Rf_setAttrib(result, R_NamesSymbol, labels);
    SET_VECTOR_ELT(result, 0, Rf_ScalarInteger((int)status));
    if (status == 0) {
        SEXP vv = PROTECT(Rf_allocVector(REALSXP, m));
        SEXP vs = PROTECT(Rf_allocVector(REALSXP, m));
        SEXP vn = PROTECT(Rf_allocVector(INTSXP, m));
        SEXP vg = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)m * n));
        SEXP vt = PROTECT(Rf_allocVector(STRSXP, m));
        memcpy(REAL(vv), ov, (size_t)m * sizeof(double));
        memcpy(REAL(vs), os, (size_t)m * sizeof(double));
        memcpy(REAL(vg), og, (size_t)m * (size_t)n * sizeof(double));
        for (int k = 0; k < m; k++) {
            INTEGER(vn)[k] = (int)on[k];
            SET_STRING_ELT(vt, k, Rf_mkChar(rm_orbit_note_text(on[k])));
        }
        SET_VECTOR_ELT(result, 1, vv);
        SET_VECTOR_ELT(result, 12, vs);
        SET_VECTOR_ELT(result, 13, vn);
        SET_VECTOR_ELT(result, 14, vg);
        SET_VECTOR_ELT(result, 15, vt);
        UNPROTECT(5);
    } else {
        SET_VECTOR_ELT(result, 2, Rf_ScalarInteger((int)rm_orbit_error_kind(status)));
        SET_VECTOR_ELT(result, 3, rmo_text(rm_orbit_error_kind_name(status)));
        SET_VECTOR_ELT(result, 4,
                       Rf_ScalarInteger(status >= 256 ? (int)(status / 256 - 1) : NA_INTEGER));
        SET_VECTOR_ELT(result, 5, rmo_text(detail.field));
        SET_VECTOR_ELT(result, 6, rmo_text(detail.reason));
        SET_VECTOR_ELT(result, 7, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_EXPECTED,
                                                         (double)detail.expected)));
        SET_VECTOR_ELT(result, 8, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_FOUND,
                                                         (double)detail.found)));
        SET_VECTOR_ELT(result, 9, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_INDEX,
                                                         (double)detail.index)));
        SET_VECTOR_ELT(result, 10, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_EXPECTED_VALUE,
                                                          detail.expected_value)));
        SET_VECTOR_ELT(result, 11, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_FOUND_VALUE,
                                                          detail.found_value)));
    }
    UNPROTECT(2);
    return result;
}

/* .Call entry: the version text of the C library. */
SEXP rmo_version(void)
{
    return rmo_text(rm_orbit_version());
}

/* .Call entry: kind number or kind name of a status code. */
SEXP rmo_kind(SEXP code, SEXP want_name)
{
    if (!Rf_isInteger(code) || XLENGTH(code) != 1 || !Rf_isLogical(want_name) ||
        XLENGTH(want_name) != 1) {
        Rf_error("invalid arguments for the native layer");
    }
    int32_t value = (int32_t)INTEGER(code)[0];
    if (LOGICAL(want_name)[0]) {
        return rmo_text(rm_orbit_error_kind_name(value));
    }
    return Rf_ScalarInteger((int)rm_orbit_error_kind(value));
}

static SEXP rmo_tle_result(int32_t status, rm_orbit_error_detail detail, SEXP value)
{
    detail.field[sizeof(detail.field) - 1] = '\0';
    detail.reason[sizeof(detail.reason) - 1] = '\0';
    const char *names[] = {"status", "value", "kind", "kind_name", "position", "field", "reason",
                           "expected", "found", "index", "expected_value", "found_value"};
    int count = (int)(sizeof(names) / sizeof(names[0]));
    SEXP result = PROTECT(Rf_allocVector(VECSXP, count));
    SEXP labels = PROTECT(Rf_allocVector(STRSXP, count));
    for (int i = 0; i < count; i++) {
        SET_STRING_ELT(labels, i, Rf_mkChar(names[i]));
    }
    Rf_setAttrib(result, R_NamesSymbol, labels);
    SET_VECTOR_ELT(result, 0, Rf_ScalarInteger((int)status));
    if (status == 0) {
        SET_VECTOR_ELT(result, 1, value);
    } else {
        SET_VECTOR_ELT(result, 2, Rf_ScalarInteger((int)rm_orbit_error_kind(status)));
        SET_VECTOR_ELT(result, 3, rmo_text(rm_orbit_error_kind_name(status)));
        SET_VECTOR_ELT(result, 4,
                       Rf_ScalarInteger(status >= 256 ? (int)(status / 256 - 1) : NA_INTEGER));
        SET_VECTOR_ELT(result, 5, rmo_text(detail.field));
        SET_VECTOR_ELT(result, 6, rmo_text(detail.reason));
        SET_VECTOR_ELT(result, 7, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_EXPECTED,
                                                         (double)detail.expected)));
        SET_VECTOR_ELT(result, 8, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_FOUND,
                                                         (double)detail.found)));
        SET_VECTOR_ELT(result, 9, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_INDEX,
                                                         (double)detail.index)));
        SET_VECTOR_ELT(result, 10, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_EXPECTED_VALUE,
                                                          detail.expected_value)));
        SET_VECTOR_ELT(result, 11, Rf_ScalarReal(rmo_flag(&detail, RM_ORBIT_DETAIL_FOUND_VALUE,
                                                          detail.found_value)));
    }
    UNPROTECT(2);
    return result;
}

static const char *rmo_string(SEXP x)
{
    if (!Rf_isString(x) || XLENGTH(x) != 1 || STRING_ELT(x, 0) == NA_STRING) {
        Rf_error("expected one non-missing string");
    }
    return CHAR(STRING_ELT(x, 0));
}

SEXP rmo_tle_checksum(SEXP line)
{
    const char *text = rmo_string(line);
    uint8_t out = 0;
    rm_orbit_error_detail detail = {0};
    int32_t status = rm_orbit_tle_checksum(text, (uint64_t)LENGTH(STRING_ELT(line, 0)), &out, &detail);
    SEXP value = PROTECT(Rf_ScalarInteger(out));
    SEXP reply = rmo_tle_result(status, detail, value);
    UNPROTECT(1);
    return reply;
}

SEXP rmo_parse_tle(SEXP line1, SEXP line2)
{
    const char *a = rmo_string(line1), *b = rmo_string(line2);
    rm_orbit_tle out = {0};
    rm_orbit_error_detail detail = {0};
    int32_t status = rm_orbit_parse_tle(a, (uint64_t)LENGTH(STRING_ELT(line1, 0)),
                                       b, (uint64_t)LENGTH(STRING_ELT(line2, 0)), &out, &detail);
    const char *names[] = {"satnum", "epoch_year", "epoch_day", "ndot", "nddot", "bstar",
        "eccentricity", "inclination", "raan", "arg_perigee", "mean_anomaly", "mean_motion",
        "rev_number", "element_number", "ephemeris_type", "classification", "designator"};
    const double numbers[] = {out.satnum, out.epoch_year, out.epoch_day, out.ndot, out.nddot,
        out.bstar, out.eccentricity, out.inclination, out.raan, out.arg_perigee, out.mean_anomaly,
        out.mean_motion, out.rev_number, out.element_number, out.ephemeris_type};
    SEXP value = PROTECT(Rf_allocVector(VECSXP, 17));
    SEXP labels = PROTECT(Rf_allocVector(STRSXP, 17));
    for (int k = 0; k < 17; k++) SET_STRING_ELT(labels, k, Rf_mkChar(names[k]));
    for (int k = 0; k < 15; k++) SET_VECTOR_ELT(value, k, Rf_ScalarReal(numbers[k]));
    SET_VECTOR_ELT(value, 15, Rf_ScalarString(Rf_mkCharLen(status == 0 ? (const char *)&out.classification : "", status == 0 ? 1 : 0)));
    SET_VECTOR_ELT(value, 16, Rf_ScalarString(Rf_mkCharLen(status == 0 ? (const char *)out.designator : "", status == 0 ? 8 : 0)));
    Rf_setAttrib(value, R_NamesSymbol, labels);
    SEXP reply = rmo_tle_result(status, detail, value);
    UNPROTECT(2);
    return reply;
}

static void rmo_sgp4_finalize(SEXP pointer)
{
    rm_orbit_sgp4 *model = R_ExternalPtrAddr(pointer);
    if (model != NULL) {
        R_Free(model);
        R_ClearExternalPtr(pointer);
    }
}

SEXP rmo_sgp4_init(SEXP values, SEXP classification, SEXP designator, SEXP gravity)
{
    const char *cl = rmo_string(classification), *des = rmo_string(designator);
    if (!Rf_isReal(values) || XLENGTH(values) != 15 || !Rf_isReal(gravity) || XLENGTH(gravity) != 1 ||
        LENGTH(STRING_ELT(classification, 0)) != 1 || LENGTH(STRING_ELT(designator, 0)) != 8) {
        Rf_error("invalid TLE record");
    }
    const double *v = REAL(values);
    const int positions[] = {0, 1, 12, 13, 14};
    for (int k = 0; k < 5; k++) {
        if (!rmo_whole(v[positions[k]], 0, k == 4 ? 255 : 4294967295.0)) {
            Rf_error("invalid TLE integer field");
        }
    }
    if (!rmo_whole(REAL(gravity)[0], -2147483648.0, 2147483647.0)) Rf_error("invalid gravity");
    rm_orbit_tle tle = {0};
    tle.satnum = (uint32_t)v[0]; tle.epoch_year = (uint32_t)v[1]; tle.epoch_day = v[2];
    tle.ndot = v[3]; tle.nddot = v[4]; tle.bstar = v[5]; tle.eccentricity = v[6];
    tle.inclination = v[7]; tle.raan = v[8]; tle.arg_perigee = v[9]; tle.mean_anomaly = v[10];
    tle.mean_motion = v[11]; tle.rev_number = (uint32_t)v[12]; tle.element_number = (uint32_t)v[13];
    tle.ephemeris_type = (uint8_t)v[14]; tle.classification = (uint8_t)cl[0];
    memcpy(tle.designator, des, 8);
    rm_orbit_sgp4 model = {0};
    rm_orbit_error_detail detail = {0};
    int32_t status = rm_orbit_sgp4_init(&tle, (int32_t)REAL(gravity)[0], &model, &detail);
    SEXP value = PROTECT(R_MakeExternalPtr(NULL, R_NilValue, R_NilValue));
    if (status == 0) {
        rm_orbit_sgp4 *owned = R_Calloc(1, rm_orbit_sgp4);
        R_SetExternalPtrAddr(value, owned);
        R_RegisterCFinalizerEx(value, rmo_sgp4_finalize, TRUE);
        memcpy(owned, &model, sizeof(model));
    }
    SEXP reply = rmo_tle_result(status, detail, value);
    UNPROTECT(1);
    return reply;
}

static const R_CallMethodDef call_methods[] = {
    {"rmo_tle_checksum", (DL_FUNC)&rmo_tle_checksum, 1},
    {"rmo_parse_tle", (DL_FUNC)&rmo_parse_tle, 2},
    {"rmo_sgp4_init", (DL_FUNC)&rmo_sgp4_init, 4},
    {"rmo_call", (DL_FUNC)&rmo_call, 3},
    {"rmo_propagate", (DL_FUNC)&rmo_propagate, 6},
    {"rmo_version", (DL_FUNC)&rmo_version, 0},
    {"rmo_kind", (DL_FUNC)&rmo_kind, 2},
    {NULL, NULL, 0}};

void R_init_ricemathorbit(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
