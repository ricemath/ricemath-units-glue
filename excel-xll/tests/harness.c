/* Given an Excel callback host, registration and UDF results match the C ABI. */
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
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
static unsigned seen[18];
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
/* Given an ABI transcript, UDF calls must preserve exact fields and f64 bits. */
static const char *const operations[] = {"product","quotient","power","root","factor_value","conversion","convert","convert_exact","format_base","symbol_of","find_unit","find_prefix","parse_unit","convert_text","arguments","find_argument","check_argument"};
static XLOPER12 arena[8192];
static XCHAR characters[8192][256];
static size_t used;
static XLOPER12 *new_cells(size_t n) { if (n > 8192 - used) { return NULL; } XLOPER12 *p = arena + used; used += n; (void)memset(p, 0, n * sizeof(*p)); return p; }
static XLOPER12 number(double v) { XLOPER12 p = {0}; p.xltype = xltypeNum; p.val.num = v; return p; }
static XLOPER12 matrix(XLOPER12 *p, size_t n, size_t columns) { XLOPER12 v = {0}; v.xltype = xltypeMulti; v.val.array.lparray = p; v.val.array.rows = (int32_t)(n / columns); v.val.array.columns = (int32_t)columns; return v; }
static XLOPER12 integer_text(const double **raw) {
    uint32_t limbs[4]; for (size_t i = 0; i < 4; ++i) { limbs[i] = (uint32_t)*(*raw)++; }
    const int negative = (limbs[3] & UINT32_C(0x80000000)) != 0;
    if (negative) { uint64_t carry = 1; for (size_t i = 0; i < 4; ++i) { carry += ~limbs[i]; limbs[i] = (uint32_t)carry; carry >>= 32; } }
    char reverse[40]; char bytes[42]; size_t n = 0; size_t at = 0;
    do { uint64_t carry = 0; for (size_t j = 4; j > 0; --j) { const uint64_t v = (carry << 32) | limbs[j - 1]; limbs[j - 1] = (uint32_t)(v / 10); carry = v % 10; } reverse[n++] = (char)('0' + carry); } while ((limbs[0] | limbs[1] | limbs[2] | limbs[3]) != 0);
    if (negative) { bytes[at++] = '-'; } while (n > 0) { bytes[at++] = reverse[--n]; } bytes[at] = 0;
    const XLOPER12 *slot = new_cells(1); if (slot == NULL) { return number(0); } return text(characters[(size_t)(slot - arena)], bytes);
}
static XLOPER12 raw_text(const double **raw, size_t n) {
    char bytes[4096]; const XLOPER12 *slot = new_cells(1); if (n > sizeof(bytes) || slot == NULL) { return number(0); }
    for (size_t i = 0; i < n; ++i) { bytes[i] = (char)(uint8_t)*(*raw)++; }
    XCHAR *s = characters[(size_t)(slot - arena)]; const int count = n == 0 ? 0 : MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, bytes, (int)n, (WCHAR *)(s + 1), 255);
    s[0] = (XCHAR)count; XLOPER12 v = {0}; v.xltype = xltypeStr; v.val.str = s; return v;
}
static XLOPER12 raw_unit(const double **raw) {
    XLOPER12 *p = new_cells(13); if (p == NULL) { return number(0); }
    for (size_t i = 0; i < 8; ++i) { p[i] = number(*(*raw)++); }
    for (size_t i = 8; i < 12; ++i) { p[i] = integer_text(raw); } p[12] = number(*(*raw)++); return matrix(p, 13, 13);
}
static XLOPER12 raw_map(const double **raw) {
    XLOPER12 *p = new_cells(5); if (p == NULL) { return number(0); }
    p[0] = integer_text(raw); p[1] = integer_text(raw); p[2] = number(*(*raw)++); p[3] = integer_text(raw); p[4] = integer_text(raw); return matrix(p, 5, 5);
}
static XLOPER12 raw_rational(const double **raw) { XLOPER12 *p = new_cells(2); if (p == NULL) { return number(0); } p[0] = integer_text(raw); p[1] = integer_text(raw); return matrix(p, 2, 2); }
static void raw_argument(const double **raw, XLOPER12 *p) {
    p[0] = number(*(*raw)++); const XLOPER12 unit = raw_unit(raw); (void)memcpy(p + 1, unit.val.array.lparray, 13 * sizeof(*p));
    for (size_t i = 14; i < 20; ++i) { const size_t n = (size_t)*(*raw)++; p[i] = raw_text(raw, n); }
}
static int scalar_equal(const XLOPER12 *a, const XLOPER12 *b) {
    if (a == NULL || a->xltype != b->xltype) { return 0; }
    if (a->xltype == xltypeNum) { uint64_t x; uint64_t y; (void)memcpy(&x, &a->val.num, 8); (void)memcpy(&y, &b->val.num, 8); return x == y; }
    if (a->xltype == xltypeStr) { return a->val.str != NULL && b->val.str != NULL && a->val.str[0] == b->val.str[0] && memcmp(a->val.str, b->val.str, ((size_t)b->val.str[0] + 1) * sizeof(XCHAR)) == 0; }
    if (a->xltype == xltypeErr) { return a->val.err == b->val.err; }
    return 0;
}
static int equal(const XLOPER12 *a, const XLOPER12 *b) {
    if (a == NULL) { return 0; } if (b->xltype != xltypeMulti) { return scalar_equal(a, b); }
    if (a->xltype != xltypeMulti || a->val.array.rows != b->val.array.rows || a->val.array.columns != b->val.array.columns || a->val.array.lparray == NULL) { return 0; }
    const size_t n = (size_t)b->val.array.rows * (size_t)b->val.array.columns;
    for (size_t i = 0; i < n; ++i) { if (!scalar_equal(a->val.array.lparray + i, b->val.array.lparray + i)) { return 0; } } return 1;
}
static size_t hex_numbers(char *text_value, double *out) {
    if (strcmp(text_value, "-") == 0) { return 0; } size_t n = 0; char *context = NULL;
    for (const char *p = strtok_s(text_value, ",", &context); p != NULL && n < 8192; p = strtok_s(NULL, ",", &context)) { char *end = NULL; const uint64_t bits = strtoull(p, &end, 16); if (strlen(p) != 16 || end == NULL || *end != 0) { return SIZE_MAX; } (void)memcpy(&out[n++], &bits, 8); } return n;
}
static XLOPER12 expected_result(unsigned f, const double *raw, size_t n) {
    if (f < 4 || f == 10 || f == 12) { return raw_unit(&raw); }
    if (f == 5 || f == 16) { return raw_map(&raw); } if (f == 7) { return raw_rational(&raw); }
    if (f == 4 || f == 6 || f == 13) { return number(*raw); }
    if (f == 8 || f == 9) { return raw_text(&raw, n); }
    if (f == 11) { XLOPER12 *p = new_cells(3); if (p == NULL) { return number(0); } p[2] = number(*raw++); const size_t size = (size_t)*raw++; p[0] = raw_text(&raw, size); p[1] = raw_text(&raw, n - 2 - size); return matrix(p, 3, 3); }
    const size_t count = f == 14 ? (size_t)*raw++ : 1; XLOPER12 *p = new_cells(count * 20); if (p == NULL) { return number(0); }
    for (size_t i = 0; i < count; ++i) { raw_argument(&raw, p + i * 20); } return matrix(p, count * 20, 20);
}
static const XLOPER12 *invoke(HMODULE dll, unsigned f, const double *raw, size_t n) {
    char name[64]; (void)snprintf(name, sizeof(name), "xll_%s", operations[f]);
    union { FARPROC address; XLOPER12 *(WINAPI *one)(XLOPER12 *); XLOPER12 *(WINAPI *two)(XLOPER12 *, XLOPER12 *); XLOPER12 *(WINAPI *integer)(XLOPER12 *, double); XLOPER12 *(WINAPI *scalar)(double, XLOPER12 *, XLOPER12 *); XLOPER12 *(WINAPI *three)(XLOPER12 *, XLOPER12 *, XLOPER12 *); XLOPER12 *(WINAPI *four)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *); } fn = {GetProcAddress(dll, name)};
    if (fn.address == NULL) { return NULL; } const double *start = raw; static XLOPER12 a; static XLOPER12 b; static XLOPER12 c; static XLOPER12 d; double value = 0;
    switch (f) {
    case 0: case 1: case 5: a = raw_unit(&raw); b = raw_unit(&raw); return fn.two(&a, &b);
    case 2: case 3: a = raw_unit(&raw); return fn.integer(&a, *raw);
    case 4: case 9: a = raw_unit(&raw); return fn.one(&a);
    case 6: value = *raw++; a = raw_unit(&raw); b = raw_unit(&raw); return fn.scalar(value, &a, &b);
    case 7: a = raw_rational(&raw); b = raw_unit(&raw); c = raw_unit(&raw); return fn.three(&a, &b, &c);
    case 8: { XLOPER12 *p = new_cells(7); if (p == NULL) { return NULL; } for (size_t i = 0; i < 7; ++i) { p[i] = number(*raw++); } a = matrix(p, 7, 7); return fn.integer(&a, *raw); }
    case 10: case 11: case 12: a = raw_text(&raw, n); return fn.one(&a);
    case 16: { XLOPER12 *p = new_cells(20); if (p == NULL) { return NULL; } p[0] = number(0); a = raw_unit(&raw); (void)memcpy(p + 1, a.val.array.lparray, 13 * sizeof(*p)); a = matrix(p, 20, 20); b = raw_unit(&raw); return fn.two(&a, &b); }
    default: break;
    }
    if (f == 13) { value = *raw++; } size_t size = (size_t)*raw++; a = raw_text(&raw, size);
    if (f == 13) { b = raw_text(&raw, n - (size_t)(raw - start)); return fn.scalar(value, &a, &b); }
    size = (size_t)*raw++; b = raw_text(&raw, size);
    if (f == 14) { c = raw_text(&raw, n - (size_t)(raw - start)); return fn.three(&a, &b, &c); }
    size = (size_t)*raw++; c = raw_text(&raw, size); d = raw_text(&raw, n - (size_t)(raw - start)); return fn.four(&a, &b, &c, &d);
}

static int coverage(HMODULE dll) {
    static const char *const registered[] = {
#define UDF(name, id, shape, help) #name,
#include "udf_list.h"
#undef UDF
    }; int failed = 0;
    for (size_t i = 0; i < 17; ++i) { int found = 0; for (size_t j = 0; j < sizeof(registered) / sizeof(*registered); ++j) { found |= strcmp(operations[i], registered[j]) == 0; } char name[64]; (void)snprintf(name, sizeof(name), "xll_%s", operations[i]); if (!found || GetProcAddress(dll, name) == NULL) { (void)printf("Missing C export row: rm_unitsglue_%s\n", operations[i]); ++failed; } } return failed;
}
struct Replay { size_t rows; size_t count; size_t skipped; int failed; unsigned valid[17]; };
static int read_fields(char *line, char **fields) {
    char *context = NULL; size_t columns = 0;
    for (char *p = strtok_s(line, "\t\r\n", &context); p != NULL && columns < 8; p = strtok_s(NULL, "\t\r\n", &context)) { fields[columns++] = p; }
    return columns == 8 && strcmp(fields[0], "R") == 0;
}
static void replay_row(HMODULE dll, char **fields, struct Replay *r) {
    static double args[8192]; static double values[8192]; ++r->rows;
    if (strcmp(fields[1], "f32") == 0) { ++r->skipped; return; }
    const unsigned f = (unsigned)strtoul(fields[2], NULL, 10); if (f >= 17) { ++r->skipped; return; }
    const size_t n = hex_numbers(fields[4], args); const size_t m = hex_numbers(fields[5], values);
    if (n == SIZE_MAX || m == SIZE_MAX) { ++r->failed; return; }
    used = 0; const int32_t status = (int32_t)strtol(fields[6], NULL, 10); XLOPER12 expected = {0};
    if (status == 0) { expected = expected_result(f, values, m); } else { expected.xltype = xltypeErr; const int kind = status & 255; expected.val.err = kind == 1 || kind == 7 ? xlerrNum : xlerrValue; }
    const XLOPER12 *actual = invoke(dll, f, args, n); ++r->count;
    if (equal(actual, &expected)) { r->valid[f] += status == 0 ? 1u : 0u; return; }
    if (r->failed < 10) { (void)printf("Replay difference: %s %s case %s status %d\n", fields[1], operations[f], fields[3], status); } ++r->failed;
}
static int replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)puts("FAIL: missing replay results"); return 1; }
    static char line[262144]; struct Replay r = {0}; r.failed = coverage(dll); size_t end_count = SIZE_MAX;
    while (fgets(line, (int)sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end_count = (size_t)strtoull(line + 4, NULL, 10); break; }
        char *fields[8]; if (!read_fields(line, fields)) { ++r.failed; continue; } replay_row(dll, fields, &r);
    }
    if (ferror(file) != 0 || r.rows != end_count || r.count == 0) { ++r.failed; } (void)fclose(file);
    for (size_t i = 0; i < 17; ++i) { if (r.valid[i] == 0) { (void)printf("No valid replay: rm_unitsglue_%s\n", operations[i]); ++r.failed; } }
    (void)printf("XLL replay: %llu rows, %llu skipped (f32 or unregistered), %d differences\n", (unsigned long long)r.count, (unsigned long long)r.skipped, r.failed); return r.failed;
}
/* Given the Rust measured rows, the measured UDF gives equal bits or the number error. */
static int measured_number(const char *hex, double *out) {
    char *end = NULL; const uint64_t bits = strtoull(hex, &end, 16);
    if (strlen(hex) != 16 || end == NULL || *end != 0) { return 1; } (void)memcpy(out, &bits, sizeof(*out)); return 0;
}
typedef XLOPER12 *(WINAPI *MeasuredFn)(double, double, XLOPER12 *, XLOPER12 *);
static const XLOPER12 *measured_call(MeasuredFn fn, double value, double deviation, const char *from, const char *to) {
    static XCHAR from_buffer[256]; static XCHAR to_buffer[256];
    if (strlen(from) > 255 || strlen(to) > 255) { return NULL; }
    static XLOPER12 a; static XLOPER12 b; a = text(from_buffer, from); b = text(to_buffer, to); return fn(value, deviation, &a, &b);
}
static int measured_is_error(const XLOPER12 *actual) { return actual != NULL && actual->xltype == xltypeErr && actual->val.err == xlerrNum; }
static int measured_matches(const XLOPER12 *actual, double value, double deviation) {
    if (actual == NULL || actual->xltype != xltypeMulti || actual->val.array.rows != 1 || actual->val.array.columns != 2 || actual->val.array.lparray == NULL) { return 0; }
    const XLOPER12 first = number(value); const XLOPER12 second = number(deviation);
    return scalar_equal(actual->val.array.lparray, &first) && scalar_equal(actual->val.array.lparray + 1, &second);
}
static int measured_edges(MeasuredFn fn) {
    int failed = 0; double plain = 0;
    const XLOPER12 *exact_row = measured_call(fn, 68, 0, "degF", "degC");
    check(rm_unitsglue_convert_text(68, (const uint8_t *)"degF", 4, (const uint8_t *)"degC", 4, &plain, NULL) == 0);
    if (!measured_matches(exact_row, plain, 0)) { (void)puts("FAIL: std_dev 0 is not exact"); ++failed; }
    const XLOPER12 *diff = measured_call(fn, 68, 1.8, "degF", "degC");
    if (diff == NULL || diff->xltype != xltypeMulti || diff->val.array.lparray == NULL || diff->val.array.lparray[1].val.num < 0.999999999999 || diff->val.array.lparray[1].val.num > 1.000000000001) { (void)puts("FAIL: temperature std_dev has an offset"); ++failed; }
    const uint64_t bad_bits[] = {UINT64_C(0xbff0000000000000), UINT64_C(0x7ff0000000000000), UINT64_C(0xfff0000000000000), UINT64_C(0x7ff8000000000000)};
    for (size_t i = 0; i < 4; ++i) { double bad; (void)memcpy(&bad, &bad_bits[i], sizeof(bad)); if (!measured_is_error(measured_call(fn, 1, bad, "m", "km"))) { (void)puts("FAIL: bad std_dev gives no number error"); ++failed; } }
    return failed;
}
static int measured_row(MeasuredFn fn, char *line) {
    char *fields[8]; char *context = NULL; size_t columns = 0; double value; double deviation; double out_value = 0; double out_deviation = 0;
    for (char *p = strtok_s(line, "\t\r\n", &context); p != NULL && columns < 8; p = strtok_s(NULL, "\t\r\n", &context)) { fields[columns++] = p; }
    if ((columns != 8 && columns != 6) || measured_number(fields[3], &value) != 0 || measured_number(fields[4], &deviation) != 0) { return 1; }
    const XLOPER12 *actual = measured_call(fn, value, deviation, fields[1], fields[2]);
    if (strcmp(fields[5], "ok") != 0) { return measured_is_error(actual) ? 0 : 1; }
    const int parsed = columns == 8 && measured_number(fields[6], &out_value) == 0 && measured_number(fields[7], &out_deviation) == 0;
    return parsed && measured_matches(actual, out_value, out_deviation) ? 0 : 1;
}
static int measured_replay(HMODULE dll, const char *path) {
    union { FARPROC address; MeasuredFn call; } fn = {GetProcAddress(dll, "xll_convert_text_u")};
    if (fn.address == NULL) { (void)puts("FAIL: missing measured function"); return 1; }
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)puts("FAIL: missing measured results"); return 1; }
    static char line[1024]; size_t rows = 0; size_t end_count = SIZE_MAX; int failed = 0;
    while (fgets(line, (int)sizeof(line), file) != NULL && strncmp(line, "END ", 4) != 0) { ++rows; failed += measured_row(fn.call, line); }
    if (strncmp(line, "END ", 4) == 0) { end_count = (size_t)strtoull(line + 4, NULL, 10); }
    (void)fclose(file); failed += measured_edges(fn.call);
    if (rows != end_count || rows < 1000) { ++failed; }
    (void)printf("XLL measured replay: %llu rows, %d differences\n", (unsigned long long)rows, failed); return failed;
}
/* Given the registered XLL, its documented names and example must agree. */
static int example_number(char *line, size_t capacity, const char *label, const XLOPER12 *value) {
    if (value == NULL || value->xltype != xltypeNum) { return 1; }
    const int n = snprintf(line, capacity, "%s: %.12g", label, value->val.num);
    return n < 0 || (size_t)n >= capacity;
}
static int example_lines(HMODULE dll, char lines[4][128]) {
    union { FARPROC address; XLOPER12 *(WINAPI *call)(double, XLOPER12 *, XLOPER12 *); } convert_fn = {GetProcAddress(dll, "xll_convert")};
    union { FARPROC address; XLOPER12 *(WINAPI *call)(XLOPER12 *); } factor_fn = {GetProcAddress(dll, "xll_factor_value")};
    union { FARPROC address; XLOPER12 *(WINAPI *call)(XLOPER12 *, double); } format_fn = {GetProcAddress(dll, "xll_format_base")}, root_fn = {GetProcAddress(dll, "xll_root")};
    if (convert_fn.address == NULL || factor_fn.address == NULL || format_fn.address == NULL || root_fn.address == NULL) { return 1; }
    XCHAR foot_buffer[8]; XCHAR metre_buffer[8]; XLOPER12 foot = text(foot_buffer, "ft"); XLOPER12 metre = text(metre_buffer, "m");
    if (example_number(lines[0], 128, "3 ft in m", convert_fn.call(3, &foot, &metre)) != 0 || example_number(lines[1], 128, "foot factor", factor_fn.call(&foot)) != 0) { return 1; }
    XLOPER12 exponents[7] = {0}; const double force[] = {1, 1, -2, 0, 0, 0, 0};
    for (size_t i = 0; i < 7; ++i) { exponents[i] = number(force[i]); }
    XLOPER12 dimension = matrix(exponents, 7, 7);
    const XLOPER12 *base = format_fn.call(&dimension, 64);
    if (base == NULL || base->xltype != xltypeStr || base->val.str == NULL || base->val.str[0] > 80) { return 1; }
    char output[81]; const size_t n = base->val.str[0];
    for (size_t i = 0; i < n; ++i) { if (base->val.str[i + 1] > 127) { return 1; } output[i] = (char)base->val.str[i + 1]; }
    output[n] = '\0'; (void)snprintf(lines[2], 128, "force base: %s", output);
    const XLOPER12 *error = root_fn.call(&metre, 0);
    if (error == NULL || error->xltype != xltypeErr || error->val.err != xlerrNum) { return 1; }
    (void)snprintf(lines[3], 128, "root(m, 0): #NUM!"); return 0;
}
static int doc_line(FILE *file, char *line, size_t capacity, size_t *line_number) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    ++*line_number; const size_t n = strcspn(line, "\r\n"); if (n == capacity - 1) { return 0; }
    line[n] = '\0'; return 1;
}
static int doc_example(FILE *file, size_t *line_number, const char *const expected[4]) {
    char line[2048];
    for (size_t i = 0; i < 6; ++i) {
        const char *wanted = "```"; if (i == 0) { wanted = "```text"; } else if (i < 5) { wanted = expected[i - 1]; }
        if (doc_line(file, line, sizeof(line), line_number) == 0) { (void)printf("FAIL: docs/excel-xll.md after line %llu: expected %s\n", (unsigned long long)*line_number, wanted); return 1; }
        if (strcmp(line, wanted) != 0) { (void)printf("FAIL: docs/excel-xll.md:%llu\n  document: %s\n  harness:  %s\n", (unsigned long long)*line_number, line, wanted); return 1; }
    }
    return 0;
}
static int doc_contents(FILE *file, const char *const expected[4]) {
    static const char *const names[] = {
#define UDF(name, id, shape, help) "| `UNITSGLUE." #id "` |",
#include "udf_list.h"
#undef UDF
    };
    unsigned found[sizeof(names) / sizeof(*names)] = {0}; char line[2048]; size_t line_number = 0; unsigned examples = 0;
    while (doc_line(file, line, sizeof(line), &line_number) != 0) {
        for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) { if (strncmp(line, names[i], strlen(names[i])) == 0) { ++found[i]; } }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) { ++examples; if (doc_example(file, &line_number, expected) != 0) { return 1; } }
    }
    if (ferror(file) != 0 || feof(file) == 0 || examples != 1) { (void)puts("FAIL: docs/excel-xll.md: unreadable or missing/duplicate example marker"); return 1; }
    for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) { if (found[i] != 1) { (void)printf("FAIL: docs/excel-xll.md: expected one function row %s\n", names[i]); return 1; } }
    return 0;
}
static int documentation(HMODULE dll) {
    char lines[4][128]; if (example_lines(dll, lines) != 0) { (void)puts("FAIL: XLL documentation example calls"); return 1; }
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r"); if (file == NULL) { (void)puts("FAIL: missing docs/excel-xll.md"); return 1; }
    const char *const expected[] = {lines[0], lines[1], lines[2], lines[3]};
    const int failed = doc_contents(file, expected); (void)fclose(file); return failed;
}
int main(int argc, char **argv) {
    if (argc < 5) { return 2; }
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
    check(open_fn.call() == 1); check(registrations == 18);
    for (size_t i = 0; i < 18; ++i) { check(seen[i] == 1); }
    failures += documentation(dll);
    failures += replay(dll, argv[2]);
    failures += measured_replay(dll, argv[4]);
    XCHAR a_text[16]; XCHAR b_text[16];
    XLOPER12 a = text(a_text, "m^2"); XLOPER12 b = text(b_text, "s");
    RmUnitsglueUnit u; RmUnitsglueUnit v; RmUnitsglueUnit expected;
    check(rm_unitsglue_parse_unit((const uint8_t *)"m^2", 3, &u, NULL) == 0);
    check(rm_unitsglue_parse_unit((const uint8_t *)"s", 1, &v, NULL) == 0);
    test_product(dll, &a, &b, &u, &v, &expected);
    test_quotient(dll, &a, &b, &u, &v, &expected);
    test_power(dll, &a, &u, &expected);
    test_root(dll, &a, &u, &expected); lifecycle(dll);
    (void)printf("XLL harness: %d failures; 18 registrations, 18 UDFs\n", failures);
    return failures == 0 ? 0 : 1;
}
