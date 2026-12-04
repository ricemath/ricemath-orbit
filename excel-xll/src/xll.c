#include <windows.h> // NOLINT(misc-include-cleaner): Win32 headers require umbrella prerequisites.
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_orbit.h"
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static Excel12Callback excel;
typedef int32_t (*ScalarBB)(double, double, double *, rm_orbit_error_detail *);
static XLOPER12 *scalar_bb(ScalarBB function, double first, double second) {
    static _Thread_local XLOPER12 result;
    double value = 0.0;
    const int32_t kind = rm_orbit_error_kind(function(first, second, &value, NULL));
    result = (XLOPER12){0};
    if (kind == RM_ORBIT_OK) { result.xltype = xltypeNum; result.val.num = value; }
    else {
        result.xltype = xltypeErr;
        result.val.err = kind == RM_ORBIT_INVALID_INPUT || kind == RM_ORBIT_NO_VALUE ? xlerrNum : xlerrValue;
    }
    return &result;
}
#define UDF(name, id, shape, help, args, first, second) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a, double b); \
    XLOPER12 *__stdcall xll_##name(double a, double b) { return scalar_##shape(rm_orbit_##name, a, b); }
#define scalar_BB scalar_bb
#include "udf_list.h"
#undef UDF
#undef scalar_BB

static XLOPER12 string_operand(const char *text, XCHAR buffer[256]) {
    const size_t length = strlen(text);
    if (length > 255) { return (XLOPER12){.val.err = xlerrValue, .xltype = xltypeErr}; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    buffer[0] = (XCHAR)length;
    return (XLOPER12){.val.str = buffer, .xltype = xltypeStr};
}
static int register_bb(XLOPER12 *module, const char *procedure, const char *name,
                       const char *help, const char *arguments, const char *first, const char *second) {
    XCHAR buffers[9][256];
    XLOPER12 proc = string_operand(procedure, buffers[0]);
    XLOPER12 type = string_operand("QBB$", buffers[1]);
    XLOPER12 id = string_operand(name, buffers[2]);
    XLOPER12 args = string_operand(arguments, buffers[3]);
    XLOPER12 category = string_operand("ricemath orbit", buffers[4]);
    XLOPER12 description = string_operand(help, buffers[5]);
    XLOPER12 first_help = string_operand(first, buffers[6]);
    XLOPER12 second_help = string_operand(second, buffers[7]);
    XLOPER12 empty = string_operand("", buffers[8]);
    XLOPER12 macro = {.val.num = 1.0, .xltype = xltypeNum};
    XLOPER12 result = {0};
    XLOPER12 *operands[] = {module, &proc, &type, &id, &args, &macro,
        &category, &empty, &empty, &description, &first_help, &second_help};
    return excel(xlfRegister, 12, operands, &result) == xlretSuccess && result.xltype == xltypeNum;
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
#define UDF(name, id, shape, help, args, first, second) \
    success = register_bb(&module, "xll_" #name, "ORBIT." #id, help, args, first, second) && success;
#include "udf_list.h"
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
