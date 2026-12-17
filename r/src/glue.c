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

#define RMO_MAX_OUT 8

typedef int32_t (*rmo_fn)(const double *, double *, rm_orbit_error_detail *);
typedef struct {
    const char *name;
    int n_in;
    int n_out;
    rmo_fn f64;
    rmo_fn f32;
} rmo_entry;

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

static const R_CallMethodDef call_methods[] = {
    {"rmo_call", (DL_FUNC)&rmo_call, 3},
    {"rmo_version", (DL_FUNC)&rmo_version, 0},
    {"rmo_kind", (DL_FUNC)&rmo_kind, 2},
    {NULL, NULL, 0}};

void R_init_ricemathorbit(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
