/* Given an ABI transcript, UDF calls must preserve exact fields and f64 bits. */
#include <stdlib.h>
#include <inttypes.h>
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
