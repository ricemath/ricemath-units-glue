#include <stddef.h>
#include <stdint.h>
#include <windows.h> // NOLINT(misc-include-cleaner): MinGW provides Windows API through this umbrella.
#include "xll_abi.h"
#include "ricemath_unitsglue.h"
#include <limits.h>
#include <string.h>
static ExcelCallback excel;
static _Thread_local XLOPER12 result, cells[13];
static _Thread_local XCHAR digits[4][42];
static XLOPER12 string(XCHAR *buffer, const char *value) {
    const size_t n = strlen(value); // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)value[i]; }
    buffer[0] = (XCHAR)n;
    XLOPER12 out = {0}; out.xltype = xltypeStr; out.val.str = buffer; return out;
}
static XLOPER12 *error(int32_t code) {
    const int32_t kind = rm_unitsglue_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_UNITSGLUE_INVALID_INPUT || kind == RM_UNITSGLUE_NO_VALUE ? xlerrNum : xlerrValue;
    return &result;
}
/* Decimal conversion by four base-2^32 limbs keeps all 128 integer bits. */
static void decimal(RmUnitsglueI128 value, XCHAR *out) {
    uint64_t high; (void)memcpy(&high, &value.hi, sizeof(high));
    uint64_t low = value.lo;
    const int negative = value.hi < 0;
    if (negative) { low = ~low + 1; high = ~high + (low == 0 ? 1u : 0u); }
    uint32_t limbs[4] = {(uint32_t)(high >> 32), (uint32_t)high, (uint32_t)(low >> 32), (uint32_t)low};
    XCHAR reverse[40]; size_t n = 0; // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    do {
        uint64_t carry = 0;
        for (size_t i = 0; i < 4; ++i) { const uint64_t part = (carry << 32) | limbs[i]; limbs[i] = (uint32_t)(part / 10); carry = part % 10; }
        if (n >= 40) { return; } reverse[n++] = (XCHAR)('0' + carry);
    } while ((limbs[0] | limbs[1] | limbs[2] | limbs[3]) != 0);
    size_t at = 1; if (negative) { out[at++] = '-'; }
    while (n > 0) { out[at++] = reverse[--n]; } out[0] = (XCHAR)(at - 1);
}
static XLOPER12 *unit_result(int32_t code, const RmUnitsglueUnit *unit) {
    if (code != 0) { return error(code); }
    for (size_t i = 0; i < 13; ++i) { cells[i].xltype = xltypeNum; }
    for (size_t i = 0; i < 7; ++i) { cells[i].val.num = unit->exponents[i]; }
    cells[7].val.num = unit->pi; cells[12].val.num = unit->value;
    const RmUnitsglueI128 parts[] = {unit->factor_num, unit->factor_den, unit->offset_num, unit->offset_den};
    for (size_t i = 0; i < 4; ++i) { decimal(parts[i], digits[i]); cells[i + 8].xltype = xltypeStr; cells[i + 8].val.str = digits[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = 13; return &result;
}
static int32_t unit_input(XLOPER12 *input, RmUnitsglueUnit *unit) {
    XLOPER12 coerced = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeStr;
    XLOPER12 *args[] = {input, &type};
    if (excel == NULL || input == NULL || excel(xlCoerce, &coerced, 2, args) != xlretSuccess) { return RM_UNITSGLUE_INVALID_INPUT; }
    int32_t code = RM_UNITSGLUE_INVALID_INPUT;
    if ((coerced.xltype & 0xfffU) == xltypeStr && coerced.val.str != NULL) {
        char bytes[4096]; const int n = coerced.val.str[0];
        if (n > 0 && n <= 2048) {
            const int length = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, (const WCHAR *)(coerced.val.str + 1), n, bytes, (int)sizeof(bytes), NULL, NULL); // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
            if (length > 0) { code = rm_unitsglue_parse_unit((const uint8_t *)bytes, (size_t)length, unit, NULL); }
        }
    }
    XLOPER12 *release[] = {&coerced}; (void)excel(xlFree, NULL, 1, release); return code;
}
typedef int32_t (*Pair)(const RmUnitsglueUnit *, const RmUnitsglueUnit *, RmUnitsglueUnit *, RmUnitsglueErrorDetail *);
typedef int32_t (*Integer)(const RmUnitsglueUnit *, int32_t, RmUnitsglueUnit *, RmUnitsglueErrorDetail *);
static XLOPER12 *pair(Pair fn, XLOPER12 *a, XLOPER12 *b) {
    RmUnitsglueUnit u = {0}; RmUnitsglueUnit v = {0}; RmUnitsglueUnit out = {0}; int32_t code = unit_input(a, &u);
    if (code == 0) { code = unit_input(b, &v); } if (code == 0) { code = fn(&u, &v, &out, NULL); }
    return unit_result(code, &out);
}
static XLOPER12 *integer(Integer fn, XLOPER12 *a, double k) {
    if (!(k >= INT32_MIN && k <= INT32_MAX) || k != (double)(int32_t)k) { return error(RM_UNITSGLUE_INVALID_INPUT); }
    RmUnitsglueUnit u = {0}; RmUnitsglueUnit out = {0}; int32_t code = unit_input(a, &u);
    if (code == 0) { code = fn(&u, (int32_t)k, &out, NULL); } return unit_result(code, &out);
}
#define DECL_pair(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b) // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
#define DECL_integer(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double b) // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
#define UDF(name, id, shape, help) DECL_##shape(name); DECL_##shape(name) { return shape(rm_unitsglue_##name, a, b); }
#include "udf_list.h"
#undef UDF
__declspec(dllexport) int WINAPI xlAutoOpen(void); // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
__declspec(dllexport) int WINAPI xlAutoClose(void); // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action); // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
static int register_udf(XLOPER12 *module, const char *procedure, const char *type, const char *name, const char *help) {
    XCHAR storage[10][256]; XLOPER12 values[11] = {0};
    const char *texts[] = {procedure, type, name, "a,b", "", "ricemath unitsglue", "", "", help, "Linear unit expression (SI)", "Unit expression or dimensionless integer"};
    XLOPER12 *args[12] = {module};
    for (size_t i = 0; i < 11; ++i) {
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        else { const size_t j = i < 4 ? i : i - 1; values[i] = string(storage[j], texts[i]); }
        args[i + 1] = &values[i];
    }
    XLOPER12 registration = {0};
    return excel(xlfRegister, &registration, 12, args) == xlretSuccess && registration.xltype == xltypeNum;
}
int WINAPI xlAutoOpen(void) { // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    union { FARPROC address; ExcelCallback call; } callback = {GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12")}; // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    excel = callback.call; if (excel == NULL) { return 0; }
    XLOPER12 module = {0}; if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) ok &= register_udf(&module, "xll_" #name, TYPE_##shape, "UNITSGLUE." #id, help);
#include "udf_list.h"
#undef UDF
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, NULL, 1, release); return ok;
}
int WINAPI xlAutoClose(void) { return 1; } // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action) { // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    static XCHAR label[] = {18, 'r','i','c','e','m','a','t','h',' ','u','n','i','t','s','g','l','u','e'};
    if (action != NULL && action->xltype == xltypeNum && action->val.num == 1) { result.xltype = xltypeStr; result.val.str = label; return &result; }
    return error(RM_UNITSGLUE_UNKNOWN_ERROR);
}
