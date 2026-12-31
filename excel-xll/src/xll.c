#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_orbit.h"
#include <string.h>
#include <stdint.h>
#include <limits.h>
static Excel12Callback excel;
static XLOPER12 *finish_shaped(int32_t status, const void *output, size_t bytes, int32_t rows) {
    static _Thread_local XLOPER12 result; static _Thread_local XLOPER12 cells[36];
    const int32_t kind = rm_orbit_error_kind(status); result = (XLOPER12){0};
    if (kind != RM_ORBIT_OK) { result.xltype = xltypeErr; result.val.err = kind == RM_ORBIT_INVALID_INPUT || kind == RM_ORBIT_NO_VALUE ? xlerrNum : xlerrValue; return &result; }
    const size_t count = bytes / sizeof(double);
    for (size_t i = 0; i < count; ++i) { cells[i] = (XLOPER12){.xltype = xltypeNum}; memcpy(&cells[i].val.num, (const unsigned char *)output + i * sizeof(double), sizeof(double)); }
    if (count == 1) { result = cells[0]; } else { result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = rows; result.val.array.columns = (int32_t)count / rows; }
    return &result;
}
static XLOPER12 *finish_result(int32_t status, const void *output, size_t bytes) { return finish_shaped(status, output, bytes, 1); }
static int read_range(XLOPER12 *input, double *values, size_t count) {
    if (excel == NULL || input == NULL) { return 0; }
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &type};
    if (excel(xlCoerce, 2, args, &coerced) != xlretSuccess) { return 0; }
    int valid = coerced.xltype == xltypeMulti && coerced.val.array.rows > 0 && coerced.val.array.columns > 0 && coerced.val.array.lparray != NULL && (uint64_t)coerced.val.array.rows * (uint64_t)coerced.val.array.columns == count;
    if (valid) {
        for (size_t i = 0; i < count; ++i) {
            const XLOPER12 *cell = &coerced.val.array.lparray[i];
            if (cell->xltype == xltypeNum) { values[i] = cell->val.num; }
            else if (cell->xltype == xltypeInt) { values[i] = (double)cell->val.w; } else { valid = 0; }
        }
    }
    XLOPER12 *release[] = {&coerced};
    if (excel(xlFree, 1, release, NULL) != xlretSuccess) { valid = 0; }
    return valid;
}
static XLOPER12 *adapt_S0(int32_t (*function)(double, double, double *, rm_orbit_error_detail *), double a0, double a1) {  double output = {0}; const int32_t status = function(a0, a1, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S0(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1); XLOPER12 *__stdcall xll_##name(double a0, double a1) { return adapt_S0(rm_orbit_##name, a0, a1); }
#define TYPE_S0 "QBB$"
static XLOPER12 *adapt_S1(int32_t (*function)(double, double *, rm_orbit_error_detail *), double a0) {  double output = {0}; const int32_t status = function(a0, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S1(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0); XLOPER12 *__stdcall xll_##name(double a0) { return adapt_S1(rm_orbit_##name, a0); }
#define TYPE_S1 "QB$"
static XLOPER12 *adapt_S2(int32_t (*function)(const rm_orbit_classical *, double, rm_orbit_state *, rm_orbit_error_detail *), XLOPER12 *a0, double a1) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_classical in0; memcpy(&in0, v0, sizeof in0); rm_orbit_state output = {0}; const int32_t status = function(&in0, a1, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S2(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1) { return adapt_S2(rm_orbit_##name, a0, a1); }
#define TYPE_S2 "QQB$"
static XLOPER12 *adapt_S3(int32_t (*function)(const rm_orbit_state *, double, rm_orbit_classical *, rm_orbit_error_detail *), XLOPER12 *a0, double a1) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_state in0; memcpy(&in0, v0, sizeof in0); rm_orbit_classical output = {0}; const int32_t status = function(&in0, a1, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S3(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1) { return adapt_S3(rm_orbit_##name, a0, a1); }
#define TYPE_S3 "QQB$"
static XLOPER12 *adapt_S4(int32_t (*function)(const rm_orbit_equinoctial *, double, rm_orbit_state *, rm_orbit_error_detail *), XLOPER12 *a0, double a1) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_equinoctial in0; memcpy(&in0, v0, sizeof in0); rm_orbit_state output = {0}; const int32_t status = function(&in0, a1, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S4(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1) { return adapt_S4(rm_orbit_##name, a0, a1); }
#define TYPE_S4 "QQB$"
static XLOPER12 *adapt_S5(int32_t (*function)(const rm_orbit_state *, double, rm_orbit_equinoctial *, rm_orbit_error_detail *), XLOPER12 *a0, double a1) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_state in0; memcpy(&in0, v0, sizeof in0); rm_orbit_equinoctial output = {0}; const int32_t status = function(&in0, a1, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S5(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1) { return adapt_S5(rm_orbit_##name, a0, a1); }
#define TYPE_S5 "QQB$"
static XLOPER12 *adapt_S6(int32_t (*function)(const rm_orbit_classical *, rm_orbit_equinoctial *, rm_orbit_error_detail *), XLOPER12 *a0) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_classical in0; memcpy(&in0, v0, sizeof in0); rm_orbit_equinoctial output = {0}; const int32_t status = function(&in0, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S6(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0) { return adapt_S6(rm_orbit_##name, a0); }
#define TYPE_S6 "QQ$"
static XLOPER12 *adapt_S7(int32_t (*function)(const rm_orbit_equinoctial *, rm_orbit_classical *, rm_orbit_error_detail *), XLOPER12 *a0) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_equinoctial in0; memcpy(&in0, v0, sizeof in0); rm_orbit_classical output = {0}; const int32_t status = function(&in0, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S7(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0) { return adapt_S7(rm_orbit_##name, a0); }
#define TYPE_S7 "QQ$"
static XLOPER12 *adapt_S8(int32_t (*function)(const rm_orbit_state *, double, double, rm_orbit_state *, rm_orbit_error_detail *), XLOPER12 *a0, double a1, double a2) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_state in0; memcpy(&in0, v0, sizeof in0); rm_orbit_state output = {0}; const int32_t status = function(&in0, a1, a2, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S8(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1, double a2); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1, double a2) { return adapt_S8(rm_orbit_##name, a0, a1, a2); }
#define TYPE_S8 "QQBB$"
static XLOPER12 *adapt_S9(int32_t (*function)(double, double, double, double, double, double, rm_orbit_j2_rates_result *, rm_orbit_error_detail *), double a0, double a1, double a2, double a3, double a4, double a5) {  rm_orbit_j2_rates_result output = {0}; const int32_t status = function(a0, a1, a2, a3, a4, a5, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S9(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3, double a4, double a5); XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3, double a4, double a5) { return adapt_S9(rm_orbit_##name, a0, a1, a2, a3, a4, a5); }
#define TYPE_S9 "QBBBBBB$"
static XLOPER12 *adapt_S10(int32_t (*function)(double, double, double, rm_orbit_hohmann_result *, rm_orbit_error_detail *), double a0, double a1, double a2) {  rm_orbit_hohmann_result output = {0}; const int32_t status = function(a0, a1, a2, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S10(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2); XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2) { return adapt_S10(rm_orbit_##name, a0, a1, a2); }
#define TYPE_S10 "QBBB$"
static XLOPER12 *adapt_S11(int32_t (*function)(double, double, double, double, rm_orbit_bielliptic_result *, rm_orbit_error_detail *), double a0, double a1, double a2, double a3) {  rm_orbit_bielliptic_result output = {0}; const int32_t status = function(a0, a1, a2, a3, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S11(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3); XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3) { return adapt_S11(rm_orbit_##name, a0, a1, a2, a3); }
#define TYPE_S11 "QBBBB$"
static XLOPER12 *adapt_S12(int32_t (*function)(double, double, double, double *, rm_orbit_error_detail *), double a0, double a1, double a2) {  double output = {0}; const int32_t status = function(a0, a1, a2, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S12(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2); XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2) { return adapt_S12(rm_orbit_##name, a0, a1, a2); }
#define TYPE_S12 "QBBB$"
static XLOPER12 *adapt_S13(int32_t (*function)(double, double, double, double, double, double *, rm_orbit_error_detail *), double a0, double a1, double a2, double a3, double a4) {  double output = {0}; const int32_t status = function(a0, a1, a2, a3, a4, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S13(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3, double a4); XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3, double a4) { return adapt_S13(rm_orbit_##name, a0, a1, a2, a3, a4); }
#define TYPE_S13 "QBBBBB$"
static XLOPER12 *adapt_S14(int32_t (*function)(double, double, double, double, double, double, double *, rm_orbit_error_detail *), double a0, double a1, double a2, double a3, double a4, double a5) {  double output = {0}; const int32_t status = function(a0, a1, a2, a3, a4, a5, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S14(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3, double a4, double a5); XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3, double a4, double a5) { return adapt_S14(rm_orbit_##name, a0, a1, a2, a3, a4, a5); }
#define TYPE_S14 "QBBBBBB$"
static XLOPER12 *adapt_S15(int32_t (*function)(const double *, const double *, double, double, int32_t, rm_orbit_lambert_result *, rm_orbit_error_detail *), XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4) { double v0[3]; if (!read_range(a0, v0, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } double v1[3]; if (!read_range(a1, v1, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } if (!(a4 >= INT32_MIN && a4 <= INT32_MAX) || (double)(int32_t)a4 != a4) { return finish_result(RM_ORBIT_INVALID_INPUT, NULL, 0); } rm_orbit_lambert_result output = {0}; const int32_t status = function(v0, v1, a2, a3, (int32_t)a4, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S15(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4) { return adapt_S15(rm_orbit_##name, a0, a1, a2, a3, a4); }
#define TYPE_S15 "QQQBBB$"
static XLOPER12 *adapt_S16(int32_t (*function)(const rm_orbit_classical *, double, rm_orbit_delaunay *, rm_orbit_error_detail *), XLOPER12 *a0, double a1) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_classical in0; memcpy(&in0, v0, sizeof in0); rm_orbit_delaunay output = {0}; const int32_t status = function(&in0, a1, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S16(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1) { return adapt_S16(rm_orbit_##name, a0, a1); }
#define TYPE_S16 "QQB$"
static XLOPER12 *adapt_S17(int32_t (*function)(const rm_orbit_delaunay *, double, rm_orbit_classical *, rm_orbit_error_detail *), XLOPER12 *a0, double a1) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_delaunay in0; memcpy(&in0, v0, sizeof in0); rm_orbit_classical output = {0}; const int32_t status = function(&in0, a1, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S17(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1) { return adapt_S17(rm_orbit_##name, a0, a1); }
#define TYPE_S17 "QQB$"
static XLOPER12 *adapt_S18(int32_t (*function)(double, double, double, double, double *, rm_orbit_error_detail *), double a0, double a1, double a2, double a3) {  double output = {0}; const int32_t status = function(a0, a1, a2, a3, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S18(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3); XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3) { return adapt_S18(rm_orbit_##name, a0, a1, a2, a3); }
#define TYPE_S18 "QBBBB$"
static XLOPER12 *adapt_S19(int32_t (*function)(const double *, const double *, double, double, int32_t, uint32_t, int32_t, rm_orbit_lambert_result *, rm_orbit_error_detail *), XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, double a5, double a6) { double v0[3]; if (!read_range(a0, v0, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } double v1[3]; if (!read_range(a1, v1, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } if (!(a4 >= INT32_MIN && a4 <= INT32_MAX) || (double)(int32_t)a4 != a4) { return finish_result(RM_ORBIT_INVALID_INPUT, NULL, 0); } if (!(a5 >= 0 && a5 <= UINT32_MAX) || (double)(uint32_t)a5 != a5) { return finish_result(RM_ORBIT_INVALID_INPUT, NULL, 0); } if (!(a6 >= INT32_MIN && a6 <= INT32_MAX) || (double)(int32_t)a6 != a6) { return finish_result(RM_ORBIT_INVALID_INPUT, NULL, 0); } rm_orbit_lambert_result output = {0}; const int32_t status = function(v0, v1, a2, a3, (int32_t)a4, (uint32_t)a5, (int32_t)a6, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S19(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, double a5, double a6); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, double a5, double a6) { return adapt_S19(rm_orbit_##name, a0, a1, a2, a3, a4, a5, a6); }
#define TYPE_S19 "QQQBBBBB$"
static XLOPER12 *adapt_S20(int32_t (*function)(const double *, const double *, double, int32_t, rm_orbit_pair *, rm_orbit_error_detail *), XLOPER12 *a0, XLOPER12 *a1, double a2, double a3) { double v0[3]; if (!read_range(a0, v0, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } double v1[3]; if (!read_range(a1, v1, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } if (!(a3 >= INT32_MIN && a3 <= INT32_MAX) || (double)(int32_t)a3 != a3) { return finish_result(RM_ORBIT_INVALID_INPUT, NULL, 0); } rm_orbit_pair output = {0}; const int32_t status = function(v0, v1, a2, (int32_t)a3, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S20(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2, double a3); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2, double a3) { return adapt_S20(rm_orbit_##name, a0, a1, a2, a3); }
#define TYPE_S20 "QQQBB$"
static XLOPER12 *adapt_S21(int32_t (*function)(const double *, const double *, double, int32_t, double *, rm_orbit_error_detail *), XLOPER12 *a0, XLOPER12 *a1, double a2, double a3) { double v0[3]; if (!read_range(a0, v0, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } double v1[3]; if (!read_range(a1, v1, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } if (!(a3 >= INT32_MIN && a3 <= INT32_MAX) || (double)(int32_t)a3 != a3) { return finish_result(RM_ORBIT_INVALID_INPUT, NULL, 0); } double output = {0}; const int32_t status = function(v0, v1, a2, (int32_t)a3, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S21(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2, double a3); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2, double a3) { return adapt_S21(rm_orbit_##name, a0, a1, a2, a3); }
#define TYPE_S21 "QQQBB$"
static XLOPER12 *adapt_S22(int32_t (*function)(double, double, uint32_t, double, rm_orbit_hohmann_result *, rm_orbit_error_detail *), double a0, double a1, double a2, double a3) { if (!(a2 >= 0 && a2 <= UINT32_MAX) || (double)(uint32_t)a2 != a2) { return finish_result(RM_ORBIT_INVALID_INPUT, NULL, 0); } rm_orbit_hohmann_result output = {0}; const int32_t status = function(a0, a1, (uint32_t)a2, a3, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S22(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3); XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3) { return adapt_S22(rm_orbit_##name, a0, a1, a2, a3); }
#define TYPE_S22 "QBBBB$"
static XLOPER12 *adapt_S23(int32_t (*function)(const rm_orbit_classical *, double, double, double, double, rm_orbit_classical *, rm_orbit_error_detail *), XLOPER12 *a0, double a1, double a2, double a3, double a4) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_classical in0; memcpy(&in0, v0, sizeof in0); rm_orbit_classical output = {0}; const int32_t status = function(&in0, a1, a2, a3, a4, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S23(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1, double a2, double a3, double a4); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1, double a2, double a3, double a4) { return adapt_S23(rm_orbit_##name, a0, a1, a2, a3, a4); }
#define TYPE_S23 "QQBBBB$"
static XLOPER12 *adapt_S24(int32_t (*function)(const double *, const double *, rm_orbit_vector *, rm_orbit_error_detail *), XLOPER12 *a0, XLOPER12 *a1) { double v0[3]; if (!read_range(a0, v0, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } double v1[3]; if (!read_range(a1, v1, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_vector output = {0}; const int32_t status = function(v0, v1, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S24(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1) { return adapt_S24(rm_orbit_##name, a0, a1); }
#define TYPE_S24 "QQQ$"
static XLOPER12 *adapt_S25(int32_t (*function)(double, const double *, rm_orbit_vector *, rm_orbit_error_detail *), double a0, XLOPER12 *a1) { double v1[3]; if (!read_range(a1, v1, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_vector output = {0}; const int32_t status = function(a0, v1, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S25(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, XLOPER12 *a1); XLOPER12 *__stdcall xll_##name(double a0, XLOPER12 *a1) { return adapt_S25(rm_orbit_##name, a0, a1); }
#define TYPE_S25 "QBQ$"
static XLOPER12 *adapt_S26(int32_t (*function)(const double *, const double *, double *, rm_orbit_error_detail *), XLOPER12 *a0, XLOPER12 *a1) { double v0[3]; if (!read_range(a0, v0, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } double v1[3]; if (!read_range(a1, v1, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } double output = {0}; const int32_t status = function(v0, v1, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S26(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1) { return adapt_S26(rm_orbit_##name, a0, a1); }
#define TYPE_S26 "QQQ$"
static XLOPER12 *adapt_S27(int32_t (*function)(const double *, double *, rm_orbit_error_detail *), XLOPER12 *a0) { double v0[3]; if (!read_range(a0, v0, 3)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } double output = {0}; const int32_t status = function(v0, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S27(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0) { return adapt_S27(rm_orbit_##name, a0); }
#define TYPE_S27 "QQ$"
/* Text arguments: Excel gives counted UTF-16; the core takes ASCII bytes. Returns 1 for text, 0 when Excel cannot give text, 2 for text that is long or not ASCII. */
static int read_text(XLOPER12 *input, char text[256], uint64_t *length) {
    if (excel == NULL || input == NULL) { return 0; }
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeStr, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &type};
    if (excel(xlCoerce, 2, args, &coerced) != xlretSuccess) { return 0; }
    int state = coerced.xltype == xltypeStr && coerced.val.str != NULL ? 1 : 0;
    if (state == 1) {
        const size_t count = coerced.val.str[0];
        if (count > 255) { state = 2; }
        for (size_t i = 0; state == 1 && i < count; ++i) {
            const XCHAR unit = coerced.val.str[i + 1];
            if (unit > 127) { state = 2; } else { text[i] = (char)unit; }
        }
        *length = count;
    }
    XLOPER12 *release[] = {&coerced};
    if (excel(xlFree, 1, release, NULL) != xlretSuccess) { state = 0; }
    return state;
}
static XLOPER12 *text_error(int state) { return finish_result(state == 2 ? RM_ORBIT_INVALID_INPUT : RM_ORBIT_NULL_POINTER, NULL, 0); }
static XLOPER12 *adapt_T0(int32_t (*function)(const char *, uint64_t, uint8_t *, rm_orbit_error_detail *), XLOPER12 *a0) {
    char text[256] = {0}; uint64_t length = 0; const int state = read_text(a0, text, &length);
    if (state != 1) { return text_error(state); }
    uint8_t digit = 0; const int32_t status = function(text, length, &digit, NULL);
    const double output = digit; return finish_result(status, &output, sizeof output);
}
#define DEFINE_T0(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0) { return adapt_T0(rm_orbit_##name, a0); }
#define TYPE_T0 "QQ$"
/* One row of 17 cells in the order of rm_orbit_tle; the class letter and the designator are text cells. */
static XLOPER12 *adapt_T1(int32_t (*function)(const char *, uint64_t, const char *, uint64_t, rm_orbit_tle *, rm_orbit_error_detail *), XLOPER12 *a0, XLOPER12 *a1) {
    static _Thread_local XLOPER12 result; static _Thread_local XLOPER12 cells[17]; static _Thread_local XCHAR letter[2]; static _Thread_local XCHAR designator[9];
    char first[256] = {0}; char second[256] = {0}; uint64_t first_length = 0; uint64_t second_length = 0;
    int state = read_text(a0, first, &first_length); if (state != 1) { return text_error(state); }
    state = read_text(a1, second, &second_length); if (state != 1) { return text_error(state); }
    rm_orbit_tle tle = {0}; const int32_t status = function(first, first_length, second, second_length, &tle, NULL);
    if (rm_orbit_error_kind(status) != RM_ORBIT_OK) { return finish_result(status, NULL, 0); }
    const double numbers[17] = {tle.satnum, 0, 0, tle.epoch_year, tle.epoch_day, tle.ndot, tle.nddot, tle.bstar, tle.ephemeris_type, tle.element_number,
        tle.inclination, tle.raan, tle.eccentricity, tle.arg_perigee, tle.mean_anomaly, tle.mean_motion, tle.rev_number};
    for (size_t i = 0; i < 17; ++i) { cells[i] = (XLOPER12){.xltype = xltypeNum, .val.num = numbers[i]}; }
    letter[0] = 1; letter[1] = tle.classification; cells[1] = (XLOPER12){.xltype = xltypeStr, .val.str = letter};
    size_t used = 0; while (used < 8 && tle.designator[used] != 0) { ++used; }
    while (used > 0 && tle.designator[used - 1] == ' ') { --used; }
    designator[0] = (XCHAR)used; for (size_t i = 0; i < used; ++i) { designator[i + 1] = tle.designator[i]; }
    cells[2] = (XLOPER12){.xltype = xltypeStr, .val.str = designator};
    result = (XLOPER12){.xltype = xltypeMulti}; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = 17;
    return &result;
}
#define DEFINE_T1(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, XLOPER12 *a1) { return adapt_T1(rm_orbit_##name, a0, a1); }
#define TYPE_T1 "QQQ$"
static XLOPER12 *adapt_S28(int32_t (*function)(uint32_t, uint32_t, double, double, double *, rm_orbit_error_detail *), double a0, double a1, double a2, double a3) { if (!(a0 >= 0 && a0 <= UINT32_MAX) || (double)(uint32_t)a0 != a0 || !(a1 >= 0 && a1 <= UINT32_MAX) || (double)(uint32_t)a1 != a1) { return finish_result(RM_ORBIT_INVALID_INPUT, NULL, 0); } double output = {0}; const int32_t status = function((uint32_t)a0, (uint32_t)a1, a2, a3, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S28(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3); XLOPER12 *__stdcall xll_##name(double a0, double a1, double a2, double a3) { return adapt_S28(rm_orbit_##name, a0, a1, a2, a3); }
#define TYPE_S28 "QBBBB$"
static XLOPER12 *adapt_S29(int32_t (*function)(double, double, double *, rm_orbit_error_detail *), double a0, double a1) { double output[36] = {0}; const int32_t status = function(a0, a1, output, NULL); return finish_shaped(status, output, sizeof output, 6); }
#define DEFINE_S29(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a0, double a1); XLOPER12 *__stdcall xll_##name(double a0, double a1) { return adapt_S29(rm_orbit_##name, a0, a1); }
#define TYPE_S29 "QBB$"
static XLOPER12 *adapt_S30(int32_t (*function)(const rm_orbit_state *, double, double, rm_orbit_lambert_result *, rm_orbit_error_detail *), XLOPER12 *a0, double a1, double a2) { double v0[6]; if (!read_range(a0, v0, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } rm_orbit_state in0; memcpy(&in0, v0, sizeof in0); rm_orbit_lambert_result output = {0}; const int32_t status = function(&in0, a1, a2, &output, NULL); return finish_result(status, &output, sizeof output); }
#define DEFINE_S30(name) __declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1, double a2); XLOPER12 *__stdcall xll_##name(XLOPER12 *a0, double a1, double a2) { return adapt_S30(rm_orbit_##name, a0, a1, a2); }
#define TYPE_S30 "QQBB$"
static XLOPER12 string_operand(const char *text, XCHAR buffer[256]);
#include "udf_b_defs.h"
#include "udf_u_run.h"
#define UDF(name, id, shape, help, args, ...) DEFINE_##shape(name)
#include "udf_list.h"
#include "udf_list_u.h"
#include "udf_list_r.h"
#include "udf_list_b.h"
#undef UDF
static XLOPER12 string_operand(const char *text, XCHAR buffer[256]) {
    const size_t length = strlen(text);
    if (length > 255) { return (XLOPER12){.val.err = xlerrValue, .xltype = xltypeErr}; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    buffer[0] = (XCHAR)length;
    return (XLOPER12){.val.str = buffer, .xltype = xltypeStr};
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *name, const char *signature,
                        const char *help, const char *arguments, const char *const *argument_help, size_t count) {
    enum { max_operands = 40 };
    if (count > max_operands - 10) { return 0; }
    XCHAR buffers[max_operands][256]; XLOPER12 values[max_operands]; XLOPER12 *operands[max_operands];
    const char *texts[] = {procedure, signature, name, arguments, "", "ricemath orbit", "", "", help};
    operands[0] = module;
    for (size_t i = 0; i < 9; ++i) { values[i + 1] = string_operand(texts[i], buffers[i + 1]); operands[i + 1] = &values[i + 1]; }
    values[5] = (XLOPER12){.val.num = 1.0, .xltype = xltypeNum};
    for (size_t i = 0; i < count; ++i) { values[i + 10] = string_operand(argument_help[i], buffers[i + 10]); operands[i + 10] = &values[i + 10]; }
    XLOPER12 result = {0};
    return excel(xlfRegister, (int)(10 + count), operands, &result) == xlretSuccess && result.xltype == xltypeNum;
}
__declspec(dllexport) int __stdcall xlAutoOpen(void);
__declspec(dllexport) int __stdcall xlAutoClose(void);
__declspec(dllexport) XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action);
int __stdcall xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&excel, (const void *)&address, sizeof excel);
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int success = 1;
#define UDF(name, id, shape, help, args, ...) \
    success &= register_udf(&module, "xll_" #name, "ORBIT." #id, TYPE_##shape, help, args, (const char *const[]){__VA_ARGS__}, sizeof((const char *const[]){__VA_ARGS__}) / sizeof(const char *));
#include "udf_list.h"
#include "udf_list_u.h"
#include "udf_list_r.h"
#include "udf_list_b.h"
#undef UDF
    XLOPER12 *release[] = {&module};
    if (excel(xlFree, 1, release, NULL) != xlretSuccess) { success = 0; }
    return success;
}
int __stdcall xlAutoClose(void) { return 1; }
XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XLOPER12 result;
    static _Thread_local XCHAR buffer[256];
    result = (XLOPER12){.val.err = xlerrValue, .xltype = xltypeErr};
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1.0) ||
        (action->xltype == xltypeInt && action->val.w == 1))) {
        result = string_operand("ricemath orbit", buffer);
    }
    return &result;
}
