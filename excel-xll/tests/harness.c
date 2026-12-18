/* Given an Excel callback host, registration and UDF results match the C ABI. */
#include <stddef.h>
#include <stdint.h>
#include "xll_abi.h"
#include <stringapiset.h>
#include <_mingw.h>
#include <minwindef.h>
#include <winnt.h>
#include <winnls.h>
#include <libloaderapi.h>
#include <fileapi.h>
#include <errhandlingapi.h>
#include "ricemath_unitsglue.h"
#include <stdio.h>
#include <string.h>
_Static_assert(xlFree == 0x4000 && xlGetName == 0x4009 && xlCoerce == 0x4002, "Special callback numbers");
static unsigned seen[17];
static int failures;
static unsigned registrations;
static void check(int ok) { if (!ok) { ++failures; (void)puts("FAIL: XLL contract"); } }
static int same(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (function == xlFree) { return xlretSuccess; }
    if (function == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (function == xlfRegister && count >= 11 && count <= 14) {
        static const struct { const char *procedure; const char *type; const char *name; const char *help; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, TYPE_##shape, "UNITSGLUE." #id, help},
#include "udf_list.h"
#undef UDF
        };
        ++registrations;
        for (size_t row = 0; row < sizeof(rows) / sizeof(*rows); ++row) {
            if (same(args[1], rows[row].procedure)) { ++seen[row]; check(same(args[2], rows[row].type)); check(same(args[3], rows[row].name)); check(same(args[6], "ricemath unitsglue")); check(same(args[9], rows[row].help)); }
        }
        result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
    }
    return 1;
}
static XLOPER12 text(XCHAR *buffer, const char *value) {
    const size_t n = strlen(value);
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)value[i]; }
    buffer[0] = (XCHAR)n;
    XLOPER12 result = {0}; result.xltype = xltypeStr; result.val.str = buffer; return result;
}
static void compare(const XLOPER12 *actual, const RmUnitsglueUnit *expected) {
    check(actual != NULL);
    if (actual == NULL || actual->xltype != xltypeMulti) { check(0); return; }
    check(actual->val.array.rows == 1 && actual->val.array.columns == 13);
    if (actual->val.array.rows != 1 || actual->val.array.columns != 13 || actual->val.array.lparray == NULL) { return; }
    const XLOPER12 *cells = actual->val.array.lparray;
    for (size_t i = 0; i < 7; ++i) { check(cells[i].xltype == xltypeNum && cells[i].val.num == expected->exponents[i]); }
    check(cells[7].val.num == expected->pi);
    uint64_t actual_bits; uint64_t expected_bits;
    (void)memcpy(&actual_bits, &cells[12].val.num, sizeof(actual_bits));
    (void)memcpy(&expected_bits, &expected->value, sizeof(expected_bits)); check(actual_bits == expected_bits);
    check(same(&cells[8], "1") && same(&cells[9], "1") && same(&cells[10], "0") && same(&cells[11], "1"));
}
#define TEST_PAIR(name) static void test_##name(HMODULE dll, XLOPER12 *a, XLOPER12 *b, const RmUnitsglueUnit *u, const RmUnitsglueUnit *v, RmUnitsglueUnit *expected) { \
    union { FARPROC address; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } fn = {GetProcAddress(dll, "xll_" #name)}; \
    check(fn.address != NULL); if (fn.address != NULL) { \
        check(rm_unitsglue_##name(u, v, expected, NULL) == 0); compare(fn.call(a, b), expected); \
        XCHAR bad_text[16]; XLOPER12 bad = text(bad_text, "degC"); const XLOPER12 *error = fn.call(a, &bad); check(error->xltype == xltypeErr && error->val.err == xlerrNum); \
        bad = text(bad_text, "unknown"); error = fn.call(a, &bad); check(error->xltype == xltypeErr && error->val.err == xlerrValue); \
    } }
    TEST_PAIR(product) TEST_PAIR(quotient)
#define TEST_INTEGER(name) static void test_##name(HMODULE dll, XLOPER12 *a, const RmUnitsglueUnit *u, RmUnitsglueUnit *expected) { \
    union { FARPROC address; XLOPER12 *(WINAPI *call)(XLOPER12 *, double); } fn = {GetProcAddress(dll, "xll_" #name)}; \
    check(fn.address != NULL); if (fn.address != NULL) { \
        check(rm_unitsglue_##name(u, 2, expected, NULL) == 0); compare(fn.call(a, 2), expected); \
        const XLOPER12 *error = fn.call(a, 0.5); check(error->xltype == xltypeErr && error->val.err == xlerrNum); \
        error = fn.call(a, 2147483648.0); check(error->xltype == xltypeErr && error->val.err == xlerrNum); \
        error = fn.call(a, -2147483649.0); check(error->xltype == xltypeErr && error->val.err == xlerrNum); \
        uint64_t nan_bits = UINT64_C(0x7ff8000000000000); double not_finite; (void)memcpy(&not_finite, &nan_bits, sizeof(not_finite)); \
        error = fn.call(a, not_finite); check(error->xltype == xltypeErr && error->val.err == xlerrNum); \
        error = fn.call(a, 2147483647.0); check(error->xltype == xltypeErr && error->val.err == xlerrNum); \
    } }
    TEST_INTEGER(power) TEST_INTEGER(root)
static void lifecycle(HMODULE dll) {
    union { FARPROC address; XLOPER12 *(WINAPI *call)(const XLOPER12 *); } info = {GetProcAddress(dll, "xlAddInManagerInfo12")};
    union { FARPROC address; int (WINAPI *call)(void); } close_fn = {GetProcAddress(dll, "xlAutoClose")};
    check(info.address != NULL && close_fn.address != NULL);
    if (info.address == NULL || close_fn.address == NULL) { return; }
    XLOPER12 action = {0}; action.xltype = xltypeInt; action.val.w = 1;
    check(same(info.call(&action), "ricemath unitsglue")); check(close_fn.call() == 1);
}
#include "replay.c" // NOLINT(bugprone-suspicious-include): tools/gate.sh compiles harness.c as one translation unit and replay.c uses its static helpers.
#include "docs.c" // NOLINT(bugprone-suspicious-include): tools/gate.sh compiles harness.c as one translation unit and docs.c uses its static helpers.
int main(int argc, char **argv) {
    if (argc < 4) { return 2; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 2; }
    /* Resolve the shell path before loading: the DLL loader requires backslashes. */
    WCHAR full_path[1024];
    const DWORD length = GetFullPathNameW(path, 1024, full_path, NULL);
    if (length == 0 || length >= 1024) { return 2; }
    HMODULE dll = LoadLibraryW(full_path);
    if (dll == NULL) { (void)printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Lifecycle)(void);
    union { FARPROC address; Lifecycle call; } open_fn = {GetProcAddress(dll, "xlAutoOpen")};
    check(open_fn.address != NULL);
    if (open_fn.address == NULL) { return 1; }
    check(open_fn.call() == 1); check(registrations == 17);
    for (size_t i = 0; i < 17; ++i) { check(seen[i] == 1); }
    failures += documentation(dll);
    failures += replay(dll, argv[2]);
    XCHAR a_text[16]; XCHAR b_text[16];
    XLOPER12 a = text(a_text, "m^2"); XLOPER12 b = text(b_text, "s");
    RmUnitsglueUnit u; RmUnitsglueUnit v; RmUnitsglueUnit expected;
    check(rm_unitsglue_parse_unit((const uint8_t *)"m^2", 3, &u, NULL) == 0);
    check(rm_unitsglue_parse_unit((const uint8_t *)"s", 1, &v, NULL) == 0);
    test_product(dll, &a, &b, &u, &v, &expected);
    test_quotient(dll, &a, &b, &u, &v, &expected);
    test_power(dll, &a, &u, &expected);
    test_root(dll, &a, &u, &expected); lifecycle(dll);
    (void)printf("XLL harness: %d failures; 17 registrations, 17 UDFs\n", failures);
    return failures == 0 ? 0 : 1;
}
