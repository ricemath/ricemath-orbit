#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <winnt.h>
/* Given the XLL, loading and opening it proves registration and scalar ABI calls. */
#include "xll_abi.h"
#include "ricemath_orbit.h"
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <float.h>

typedef XLOPER12 *(__stdcall *Udf)(double, double);
typedef int (__stdcall *Lifecycle)(void);
static unsigned registrations;
static unsigned failures;
#include "replay.h"
static const char *const names[] = {
#define UDF(name, id, shape, help, args, ...) #name,
#include "udf_list.h"
#undef UDF
};
static unsigned seen[sizeof names / sizeof names[0]];
static const char *const ids[] = {
#define UDF(name, id, shape, help, args, ...) "ORBIT." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const names_u[] = {
#define UDF(name, id, shape, help, args, ...) #name,
#include "udf_list_u.h"
#undef UDF
};
static const char *const ids_u[] = {
#define UDF(name, id, shape, help, args, ...) "ORBIT." #id,
#include "udf_list_u.h"
#undef UDF
};
static unsigned seen_u[sizeof names_u / sizeof names_u[0]];
static const char *const ids_r[] = {
#define UDF(name, id, shape, help, args, ...) "ORBIT." #id,
#include "udf_list_r.h"
#undef UDF
};
static const char *const names_r[] = {
#define UDF(name, id, shape, help, args, ...) #name,
#include "udf_list_r.h"
#undef UDF
};
static unsigned seen_r[sizeof names_r / sizeof names_r[0]];
#define BODY_SIG_S0 "QBB$"
#define BODY_SIG_S8 "QQBB$"
#define BODY_SIG_B0 "QQQB$"
#define BODY_SIG_B1 "QQQB$"
#define BODY_SIG_B2 "QB$"
#define BODY_SIG_B3 "QQBB$"
#define BODY_SIG_B4 "QQQBB$"
#define BODY_SIG_B5 "QQQQBB$"
#define BODY_SIG_B6 "Q$"
static const struct { const char *name; const char *id; const char *signature; } body_registrations[] = {
#define UDF(name, id, shape, help, args, ...) {#name, "ORBIT." #id, BODY_SIG_##shape},
#include "udf_list_b.h"
#undef UDF
};
static unsigned seen_b[sizeof body_registrations / sizeof body_registrations[0]];
#include "docs.h"
#include "udf_u_check.h"
#include "tle.h"
#include "relative.h"
static void check(int condition) {
    if (condition == 0) { ++failures; }
}
static int equals(const XLOPER12 *value, const char *text) {
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL) { return 0; }
    const size_t length = strlen(text);
    if (value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; }
    }
    return 1;
}
#include "three_body.h"
static unsigned body_registration(XLOPER12 **args) {
    unsigned matched = 0;
    for (size_t i = 0; i < sizeof seen_b / sizeof seen_b[0]; ++i) {
        if (equals(args[3], body_registrations[i].id)) {
            char procedure[96]; (void)snprintf(procedure, sizeof procedure, "xll_%s", body_registrations[i].name);
            check(equals(args[1], procedure) && equals(args[2], body_registrations[i].signature)); ++seen_b[i]; ++matched;
        }
    }
    return matched;
}
__declspec(dllexport) int __stdcall MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int __stdcall MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && result != NULL) {
        result->xltype = xltypeStr; result->val.str = module; return xlretSuccess;
    }
    if (function == xlFree) { return xlretSuccess; }
    if (function == xlCoerce && count >= 1 && args != NULL && result != NULL) {
        *result = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || count < 10 || args == NULL || result == NULL) { return 1; }
    ++registrations;
    check(equals(args[6], "ricemath orbit"));
    unsigned matched = 0;
    for (size_t i = 0; i < sizeof ids / sizeof ids[0]; ++i) {
        if (equals(args[3], ids[i])) {
            char procedure[80];
            (void)snprintf(procedure, sizeof procedure, "xll_%s", names[i]);
            check(equals(args[1], procedure) && equals(args[2], replay_functions[i].signature)); ++seen[i]; ++matched;
        }
    }
    for (size_t i = 0; i < sizeof ids_u / sizeof ids_u[0]; ++i) {
        if (equals(args[3], ids_u[i])) {
            char procedure[96];
            (void)snprintf(procedure, sizeof procedure, "xll_%s", names_u[i]);
            check(equals(args[1], procedure)); ++seen_u[i]; ++matched;
        }
    }
    for (size_t i = 0; i < sizeof ids_r / sizeof ids_r[0]; ++i) {
        if (equals(args[3], ids_r[i])) {
            char procedure[96];
            (void)snprintf(procedure, sizeof procedure, "xll_%s", names_r[i]);
            check(equals(args[1], procedure)); ++seen_r[i]; ++matched;
        }
    }
    matched += body_registration(args);
    check(matched == 1); result->xltype = xltypeNum; result->val.num = 1.0;
    return xlretSuccess;
}
/* Given malformed ranges or nonintegral counts, calls return the documented Excel error. */
static void edge_checks(HMODULE library) {
    typedef XLOPER12 *(__stdcall *RangeCall)(XLOPER12 *);
    typedef XLOPER12 *(__stdcall *PhasingCall)(double, double, double, double);
    FARPROC address = GetProcAddress(library, "xll_norm"); RangeCall norm = NULL;
    memcpy((void *)&norm, (const void *)&address, sizeof norm); check(norm != NULL);
    if (norm != NULL) {
        XLOPER12 cells[3] = {{.val.w = 3, .xltype = xltypeInt}, {.val.num = 4, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
        XLOPER12 range = {.val.array = {cells, 3, 1}, .xltype = xltypeMulti};
        check(equal_bits(norm(&range)->val.num, 5)); range.val.array.rows = 1; range.val.array.columns = 3;
        check(equal_bits(norm(&range)->val.num, 5)); range.val.array.columns = 2;
        check(norm(&range)->xltype == xltypeErr && norm(&range)->val.err == xlerrValue);
        XLOPER12 missing[3] = {{.xltype = xltypeMissing}, cells[1], cells[2]};
        range.val.array.columns = 3; range.val.array.lparray = missing;
        check(norm(&range)->xltype == xltypeErr && norm(&range)->val.err == xlerrValue);
        range.val.array.lparray = NULL; check(norm(&range)->val.err == xlerrValue);
        check(norm(NULL)->xltype == xltypeErr && norm(NULL)->val.err == xlerrValue);
    }
    address = GetProcAddress(library, "xll_phasing"); PhasingCall phasing = NULL;
    memcpy((void *)&phasing, (const void *)&address, sizeof phasing); check(phasing != NULL);
    if (phasing != NULL) {
        const double bad[] = {-1, 0.5, 4294967296.0};
        for (size_t i = 0; i < sizeof bad / sizeof bad[0]; ++i) { check(phasing(1, 0.1, bad[i], 1)->xltype == xltypeErr && phasing(1, 0.1, bad[i], 1)->val.err == xlerrNum); }
    }
}
/* Given inputs that reach each XLL error status, each UDF returns the Excel error that its core status maps to.
 * Panic and UnknownError are unreachable from public inputs; docs/sverif/report.md names the reasons. */
static void error_witnesses(HMODULE library) {
    typedef XLOPER12 *(__stdcall *ScalarCall)(double, double);
    typedef XLOPER12 *(__stdcall *PairCall)(XLOPER12 *, XLOPER12 *);
    double ignored = 0.0;
    const double mean = DBL_MAX; const double eccentricity = 1.0 + DBL_EPSILON;
    check(rm_orbit_error_kind(rm_orbit_hyperbolic_from_mean(mean, eccentricity, &ignored, NULL)) == RM_ORBIT_NO_CONVERGENCE);
    FARPROC address = GetProcAddress(library, "xll_hyperbolic_from_mean"); ScalarCall hyperbolic = NULL;
    memcpy((void *)&hyperbolic, (const void *)&address, sizeof hyperbolic); check(hyperbolic != NULL);
    if (hyperbolic != NULL) {
        const XLOPER12 *actual = hyperbolic(mean, eccentricity);
        check(actual != NULL && actual->xltype == xltypeErr && actual->val.err == xlerrValue);
        check(same_result(actual, RM_ORBIT_NO_CONVERGENCE, NULL, 0));
    }
    check(rm_orbit_error_kind(rm_orbit_dot(NULL, NULL, &ignored, NULL)) == RM_ORBIT_NULL_POINTER);
    address = GetProcAddress(library, "xll_dot"); PairCall dot = NULL;
    memcpy((void *)&dot, (const void *)&address, sizeof dot); check(dot != NULL);
    if (dot != NULL) {
        XLOPER12 cells[3] = {{.val.num = 1, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum}, {.val.num = 3, .xltype = xltypeNum}};
        XLOPER12 range = {.val.array = {cells, 1, 3}, .xltype = xltypeMulti};
        const XLOPER12 *actual = dot(NULL, &range);
        check(actual != NULL && same_result(actual, RM_ORBIT_NULL_POINTER, NULL, 0));
        actual = dot(&range, NULL);
        check(actual != NULL && same_result(actual, RM_ORBIT_NULL_POINTER, NULL, 0));
    }
}
static void check_coverage(void) {
    for (size_t i = 0; i < sizeof seen / sizeof seen[0]; ++i) {
        if (seen[i] != 1) {
            (void)printf("Missing UDF row: rm_orbit_%s\n", replay_functions[i].name); check(0);
        }
    }
}
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { (void)puts("XLL load failed"); return 1; }
    FARPROC address = GetProcAddress(library, "xlAutoOpen");
    Lifecycle open = NULL; memcpy((void *)&open, (const void *)&address, sizeof open);
    check(open != NULL);
    if (open != NULL) { check(open() == 1); }
    check(registrations == sizeof seen / sizeof seen[0] + sizeof seen_u / sizeof seen_u[0] + sizeof seen_r / sizeof seen_r[0] + sizeof seen_b / sizeof seen_b[0]);
    for (size_t i = 0; i < sizeof seen_r / sizeof seen_r[0]; ++i) { check(seen_r[i] == 1); }
    check(rel_check(library, "tests/data/relative.tsv") == 0);
    check(body_check(library) == 0);
    check(rel_docs(library) == 0);
    for (size_t i = 0; i < sizeof seen_u / sizeof seen_u[0]; ++i) { check(seen_u[i] == 1); }
    check(u_check(library, "tests/data/uncertain_reference.tsv") == 0);
    check_coverage();
    check(docs_check(library) == 0);
    edge_checks(library);
    error_witnesses(library);
    check(tle_check(library, "tests/data/tle.tsv") == 0);
    check(argc >= 3 && replay(library, argv[2]) == 0);
    typedef int32_t (*Core)(double, double, double *, rm_orbit_error_detail *);
    const Core cores[] = {rm_orbit_true_from_eccentric, rm_orbit_eccentric_from_true,
        rm_orbit_mean_from_eccentric, rm_orbit_true_from_hyperbolic};
    for (size_t i = 0; i < 4; ++i) {
        char procedure[80];
        (void)snprintf(procedure, sizeof procedure, "xll_%s", names[i]);
        address = GetProcAddress(library, procedure);
        Udf udf = NULL; memcpy((void *)&udf, (const void *)&address, sizeof udf);
        check(seen[i] == 1 && udf != NULL);
        if (udf == NULL) { continue; }
        const double eccentricity = i == 3 ? 1.5 : 0.5;
        double expected = 0.0;
        check(cores[i](0.25, eccentricity, &expected, NULL) == RM_ORBIT_OK);
        const XLOPER12 *actual = udf(0.25, eccentricity);
        check(actual != NULL && actual->xltype == xltypeNum);
        if (actual != NULL) {
            uint64_t actual_bits = 0; uint64_t expected_bits = 0;
            memcpy(&actual_bits, &actual->val.num, sizeof actual_bits);
            memcpy(&expected_bits, &expected, sizeof expected_bits);
            check(actual_bits == expected_bits);
        }
        actual = udf(0.25, -1.0);
        check(actual != NULL && actual->xltype == xltypeErr && actual->val.err == xlerrNum);
    }
    typedef XLOPER12 *(__stdcall *Manager)(const XLOPER12 *);
    address = GetProcAddress(library, "xlAddInManagerInfo12");
    Manager manager = NULL; memcpy((void *)&manager, (const void *)&address, sizeof manager);
    check(manager != NULL);
    if (manager != NULL) {
        XLOPER12 action = {.val.w = 1, .xltype = xltypeInt};
        check(equals(manager(&action), "ricemath orbit"));
        action = (XLOPER12){.val.num = 1.0, .xltype = xltypeNum};
        check(equals(manager(&action), "ricemath orbit"));
        check(manager(NULL)->xltype == xltypeErr);
    }
    address = GetProcAddress(library, "xlAutoClose");
    Lifecycle close = NULL; memcpy((void *)&close, (const void *)&address, sizeof close);
    check(close != NULL);
    if (close != NULL) { check(close() == 1); }
    check(FreeLibrary(library) != 0);
    (void)printf("XLL: %u registrations, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
