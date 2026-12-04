/* Given an Excel callback host, registration and UDF results match the C ABI. */
#include <stddef.h>
#include <stdint.h>
#include <windows.h> // NOLINT(misc-include-cleaner): MinGW provides Windows API through this umbrella.
#include "xll_abi.h"
#include "ricemath_unitsglue.h"
#include <stdio.h>
#include <string.h>
static unsigned seen[4];
static int failures;
static void check(int ok) { if (!ok) { ++failures; (void)puts("FAIL: XLL contract"); } }
static int same(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text); // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args); // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
int WINAPI MdCallBack12(int function, XLOPER12 *result, int count, XLOPER12 **args) { // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (function == xlFree) { return xlretSuccess; }
    if (function == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (function == xlfRegister && count == 12) {
        unsigned row = 0;
#define UDF(name, id, shape, help) \
        if (same(args[1], "xll_" #name)) { ++seen[row]; check(same(args[2], TYPE_##shape)); check(same(args[3], "UNITSGLUE." #id)); check(same(args[6], "ricemath unitsglue")); check(same(args[9], help)); } \
        ++row;
#include "udf_list.h"
#undef UDF
        result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
    }
    return 1;
}
static XLOPER12 text(XCHAR *buffer, const char *value) {
    const size_t n = strlen(value); // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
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
#define TEST_PAIR(name) static void test_##name(HMODULE dll, XLOPER12 *a, XLOPER12 *b, const RmUnitsglueUnit *u, const RmUnitsglueUnit *v, RmUnitsglueUnit *expected) { /* NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers. */ \
    union { FARPROC address; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } fn = {GetProcAddress(dll, "xll_" #name)}; /* NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers. */ \
    check(fn.address != NULL); if (fn.address != NULL) { \
        check(rm_unitsglue_##name(u, v, expected, NULL) == 0); compare(fn.call(a, b), expected); \
        XCHAR bad_text[16]; XLOPER12 bad = text(bad_text, "degC"); XLOPER12 *error = fn.call(a, &bad); check(error->xltype == xltypeErr && error->val.err == xlerrNum); \
    } }
    TEST_PAIR(product) TEST_PAIR(quotient)
#define TEST_INTEGER(name) static void test_##name(HMODULE dll, XLOPER12 *a, const RmUnitsglueUnit *u, RmUnitsglueUnit *expected) { /* NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers. */ \
    union { FARPROC address; XLOPER12 *(WINAPI *call)(XLOPER12 *, double); } fn = {GetProcAddress(dll, "xll_" #name)}; /* NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers. */ \
    check(fn.address != NULL); if (fn.address != NULL) { \
        check(rm_unitsglue_##name(u, 2, expected, NULL) == 0); compare(fn.call(a, 2), expected); \
        XLOPER12 *error = fn.call(a, 0.5); check(error->xltype == xltypeErr && error->val.err == xlerrNum); \
        error = fn.call(a, 2147483648.0); check(error->xltype == xltypeErr && error->val.err == xlerrNum); \
    } }
    TEST_INTEGER(power) TEST_INTEGER(root)
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[1024]; // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 2; } // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; } // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    typedef int (WINAPI *Lifecycle)(void);
    union { FARPROC address; Lifecycle call; } open_fn = {GetProcAddress(dll, "xlAutoOpen")}; // NOLINT(misc-include-cleaner): MinGW declarations come from umbrella headers.
    check(open_fn.address != NULL);
    if (open_fn.address == NULL) { return 1; }
    check(open_fn.call() == 1);
    for (size_t i = 0; i < 4; ++i) { check(seen[i] == 1); }
    XCHAR a_text[16]; XCHAR b_text[16];
    XLOPER12 a = text(a_text, "m^2"); XLOPER12 b = text(b_text, "s");
    RmUnitsglueUnit u; RmUnitsglueUnit v; RmUnitsglueUnit expected;
    check(rm_unitsglue_parse_unit((const uint8_t *)"m^2", 3, &u, NULL) == 0);
    check(rm_unitsglue_parse_unit((const uint8_t *)"s", 1, &v, NULL) == 0);
    test_product(dll, &a, &b, &u, &v, &expected);
    test_quotient(dll, &a, &b, &u, &v, &expected);
    test_power(dll, &a, &u, &expected);
    test_root(dll, &a, &u, &expected);
    (void)printf("XLL harness: %d failures; 4 registrations, 4 UDFs\n", failures);
    return failures == 0 ? 0 : 1;
}
