/* Own declarations of interface facts; 64-bit Windows only. No SDK header. */
#ifndef UNITSGLUE_XLL_ABI_H
#define UNITSGLUE_XLL_ABI_H
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#if !defined(_WIN64)
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The reference union's largest member is 24 bytes; a 4-byte type follows.
 * Eight-byte union alignment rounds the resulting 28 bytes up to 32. */
_Static_assert(sizeof(void *) == 8, "64-bit pointers required");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeInt = 0x800, xltypeErr = 0x10,
       xltypeMulti = 0x40, xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = 2 | xlSpecial,
       xlGetName = 9 | xlSpecial, xlfRegister = 149 };
typedef int (WINAPI *ExcelCallback)(int, XLOPER12 *, int, XLOPER12 **);
#define TYPE_pair "QQQ$"
#define TYPE_integer "QQB$"
#endif
