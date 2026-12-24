/* Own interface declarations, for 64-bit Windows only. No SDK header is used. */
#ifndef ORBIT_XLL_ABI_H
#define ORBIT_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error The XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t xbool;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The value union occupies 24 bytes with alignment 8; the 4-byte type at 24
 * and 4 bytes of trailing alignment padding give the 32-byte Win64 operand. */
_Static_assert(sizeof(XCHAR) == 2, "UTF-16 code unit");
_Static_assert(sizeof(XLOPER12) == 32, "Win64 XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Win64 XLOPER12 type offset");
enum { xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeBool = 0x0004,
       xltypeInt = 0x0800, xltypeErr = 0x0010, xltypeMulti = 0x0040, xltypeMissing = 0x0080,
       xlerrValue = 15, xlerrNA = 42, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (__stdcall *Excel12Callback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
