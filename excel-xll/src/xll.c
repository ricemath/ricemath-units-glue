#include <stddef.h>
#include <stdint.h>
#include "xll_abi.h"
#include <stringapiset.h>
#include <_mingw.h>
#include <minwindef.h>
#include <winnt.h>
#include <winnls.h>
#include <libloaderapi.h>
#include "ricemath_unitsglue.h"
#include "ricemath_unitsglue_uncertain.h"
#include <limits.h>
#include <string.h>
static ExcelCallback excel;
/* MdCallBack12 takes count/arguments before the result, unlike Excel12v. */
static int Excel12v(int function, XLOPER12 *out, int count, XLOPER12 **args) {
    return excel(function, count, args, out);
}
static _Thread_local XLOPER12 result, cells[13];
static _Thread_local XCHAR digits[4][42];
static XLOPER12 string(XCHAR *buffer, const char *value) {
    const size_t n = strlen(value);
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
    if (negative) { high = ~high + (low == 0 ? 1u : 0u); low = 0u - low; }
    uint32_t limbs[4] = {(uint32_t)(high >> 32), (uint32_t)high, (uint32_t)(low >> 32), (uint32_t)low};
    XCHAR reverse[40]; size_t n = 0;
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
static int32_t unit_cells(XLOPER12 *input, RmUnitsglueUnit *out);
static int32_t unit_input(XLOPER12 *input, RmUnitsglueUnit *unit) {
    if (input != NULL) { const int32_t code = unit_cells(input, unit); if (code == 0 || input->xltype == xltypeMulti) { return code; } }
    XLOPER12 coerced = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeStr;
    XLOPER12 *args[] = {input, &type};
    if (excel == NULL || input == NULL || Excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return RM_UNITSGLUE_INVALID_INPUT; }
    int32_t code = RM_UNITSGLUE_INVALID_INPUT;
    if ((coerced.xltype & 0xfffU) == xltypeStr && coerced.val.str != NULL) {
        const int n = coerced.val.str[0];
        if (n > 0 && n <= 2048) {
            char bytes[4096];
            const int length = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, (const WCHAR *)(coerced.val.str + 1), n, bytes, (int)sizeof(bytes), NULL, NULL);
            if (length > 0) { code = rm_unitsglue_parse_unit((const uint8_t *)bytes, (size_t)length, unit, NULL); }
        }
    }
    XLOPER12 *release[] = {&coerced}; (void)Excel12v(xlFree, NULL, 1, release); return code;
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
/* Multi inputs are copied before xlFree; exact integers stay decimal strings. */
static int32_t multi(XLOPER12 *input, XLOPER12 *out, size_t n) {
    static _Thread_local XCHAR copies[4][20][256]; static _Thread_local unsigned bank; bank = (bank + 1) % 4;
    XLOPER12 value = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel == NULL || Excel12v(xlCoerce, &value, 2, args) != 0) { return RM_UNITSGLUE_INVALID_INPUT; }
    int32_t code = RM_UNITSGLUE_INVALID_INPUT;
    if (value.xltype == xltypeMulti && value.val.array.rows > 0 && value.val.array.columns > 0 && (size_t)value.val.array.rows * (size_t)value.val.array.columns == n && value.val.array.lparray != NULL) { (void)memcpy(out, value.val.array.lparray, n * sizeof(*out)); code = 0; }
    if (code == 0) { for (size_t i = 0; i < n; ++i) { if (out[i].xltype == xltypeStr) { if (out[i].val.str == NULL || out[i].val.str[0] > 255 || n > 20) { code = RM_UNITSGLUE_INVALID_INPUT; break; } (void)memcpy(copies[bank][i], out[i].val.str, ((size_t)out[i].val.str[0] + 1) * sizeof(XCHAR)); out[i].val.str = copies[bank][i]; } } }
    XLOPER12 *release[] = {&value}; (void)Excel12v(xlFree, NULL, 1, release); return code;
}
static int32_t big_input(const XLOPER12 *v, RmUnitsglueI128 *out) {
    if (v->xltype != xltypeStr || v->val.str == NULL) { return RM_UNITSGLUE_INVALID_INPUT; }
    const XCHAR *s = v->val.str; size_t at = 1; const int negative = s[0] > 0 && s[1] == '-'; if (negative) { ++at; }
    uint32_t limbs[4] = {0}; if (at > s[0]) { return RM_UNITSGLUE_INVALID_INPUT; }
    for (; at <= s[0]; ++at) {
        if (s[at] < '0' || s[at] > '9') { return RM_UNITSGLUE_INVALID_INPUT; }
        uint64_t carry = (uint64_t)(s[at] - '0');
        for (size_t j = 0; j < 4; ++j) { carry += (uint64_t)limbs[j] * 10; limbs[j] = (uint32_t)carry; carry >>= 32; }
        if (carry != 0) { return RM_UNITSGLUE_INVALID_INPUT; }
    }
    uint64_t hi = ((uint64_t)limbs[3] << 32) | limbs[2]; uint64_t lo = ((uint64_t)limbs[1] << 32) | limbs[0];
    if (hi > UINT64_C(0x7fffffffffffffff) && !(negative && hi == UINT64_C(0x8000000000000000) && lo == 0)) { return RM_UNITSGLUE_INVALID_INPUT; }
    if (negative) { hi = ~hi + (lo == 0 ? 1u : 0u); lo = 0u - lo; } out->lo = lo; (void)memcpy(&out->hi, &hi, sizeof(hi)); return 0;
}
static int32_t checked_int(const XLOPER12 *v, int32_t *out) {
    if (v->xltype != xltypeNum || !(v->val.num >= INT32_MIN && v->val.num <= INT32_MAX) || v->val.num != (double)(int32_t)v->val.num) { return RM_UNITSGLUE_INVALID_INPUT; } *out = (int32_t)v->val.num; return 0;
}
static int32_t unit_cells(XLOPER12 *input, RmUnitsglueUnit *out) {
    XLOPER12 v[13]; int32_t code = multi(input, v, 13); if (code != 0) { return code; }
    for (size_t i = 0; i < 7 && code == 0; ++i) { code = checked_int(&v[i], &out->exponents[i]); }
    if (code == 0) { code = checked_int(&v[7], &out->pi); }
    RmUnitsglueI128 *parts[] = {&out->factor_num, &out->factor_den, &out->offset_num, &out->offset_den};
    for (size_t i = 0; i < 4 && code == 0; ++i) { code = big_input(&v[i + 8], parts[i]); } return code;
}
static int32_t text_input(XLOPER12 *input, uint8_t *bytes, size_t *length) {
    XLOPER12 value = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeStr; XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel == NULL || Excel12v(xlCoerce, &value, 2, args) != 0) { return RM_UNITSGLUE_INVALID_INPUT; }
    int32_t code = RM_UNITSGLUE_INVALID_INPUT;
    if (value.xltype == xltypeStr && value.val.str != NULL) {
        const int n = value.val.str[0]; int count = 0;
        if (n > 0) { count = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, (const WCHAR *)(value.val.str + 1), n, (char *)bytes, 4096, NULL, NULL); }
        if (n == 0 || count > 0) { *length = (size_t)count; code = 0; }
    }
    XLOPER12 *release[] = {&value}; (void)Excel12v(xlFree, NULL, 1, release); return code;
}
static _Thread_local XLOPER12 output[6400];
static _Thread_local XCHAR strings[6400][256];
static XLOPER12 *array_result(size_t n, size_t columns) {
    result.xltype = xltypeMulti; result.val.array.lparray = output; result.val.array.columns = (int32_t)columns; result.val.array.rows = (int32_t)(n / columns); return &result;
}
static void number_cell(size_t i, double value) { output[i].xltype = xltypeNum; output[i].val.num = value; }
static void big_cell(size_t i, RmUnitsglueI128 value) { decimal(value, strings[i]); output[i].xltype = xltypeStr; output[i].val.str = strings[i]; }
static void text_cell(size_t i, RmUnitsglueText value) {
    int n = 0; if (value.len > 0 && value.len <= INT_MAX) { n = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, (const char *)value.ptr, (int)value.len, (WCHAR *)(strings[i] + 1), 255); }
    strings[i][0] = (XCHAR)n; output[i].xltype = xltypeStr; output[i].val.str = strings[i];
}
static XLOPER12 *map_result(int32_t code, const RmUnitsglueConversion *v) {
    if (code != 0) { return error(code); } big_cell(0, v->ratio.num); big_cell(1, v->ratio.den); number_cell(2, v->pi); big_cell(3, v->zero.num); big_cell(4, v->zero.den); return array_result(5, 5);
}
static void argument_cells(size_t at, const RmUnitsglueArgument *v) {
    number_cell(at, v->role); const XLOPER12 *u = unit_result(0, &v->unit);
    for (size_t i = 0; i < 13; ++i) { output[at + i + 1] = u->val.array.lparray[i]; }
    const RmUnitsglueI128 parts[] = {v->unit.factor_num, v->unit.factor_den, v->unit.offset_num, v->unit.offset_den};
    for (size_t i = 0; i < 4; ++i) { big_cell(at + i + 9, parts[i]); }
    const RmUnitsglueText texts[] = {v->krate, v->function, v->variant, v->name, v->stated, v->expression};
    for (size_t i = 0; i < 6; ++i) { text_cell(at + 14 + i, texts[i]); }
}
static XLOPER12 *unary(int operation, XLOPER12 *a) {
    RmUnitsglueUnit u = {0}; RmUnitsglueText t = {0}; double value = 0; int32_t code;
    if (operation == 10 || operation == 11 || operation == 12) {
        uint8_t bytes[4096]; size_t n = 0; code = text_input(a, bytes, &n); if (code != 0) { return error(code); }
        if (operation == 11) { RmUnitsgluePrefix p = {0}; code = rm_unitsglue_find_prefix(bytes, n, &p, NULL); if (code != 0) { return error(code); } text_cell(0, p.symbol); text_cell(1, p.name); number_cell(2, p.exponent); return array_result(3, 3); }
        code = operation == 10 ? rm_unitsglue_find_unit(bytes, n, &u, NULL) : rm_unitsglue_parse_unit(bytes, n, &u, NULL); return unit_result(code, &u);
    }
    code = unit_input(a, &u); if (code != 0) { return error(code); }
    if (operation == 4) { code = rm_unitsglue_factor_value(&u, &value, NULL); if (code != 0) { return error(code); } result.xltype = xltypeNum; result.val.num = value; return &result; }
    code = rm_unitsglue_symbol_of(&u, &t, NULL); if (code != 0) { return error(code); } text_cell(0, t); result = output[0]; return &result;
}
static XLOPER12 *pairmap(int operation, XLOPER12 *a, XLOPER12 *b) {
    RmUnitsglueUnit u = {0}; RmUnitsglueUnit v = {0}; RmUnitsglueConversion out = {0}; RmUnitsglueArgument arg = {0}; int32_t code;
    if (operation == 16) { XLOPER12 row[20]; code = multi(a, row, 20); if (code != 0) { return error(code); } XLOPER12 unit = {0}; unit.xltype = xltypeMulti; unit.val.array.lparray = row + 1; unit.val.array.rows = 1; unit.val.array.columns = 13; code = unit_cells(&unit, &arg.unit); }
    else { code = unit_input(a, &u); }
    if (code == 0) { code = unit_input(b, &v); }
    if (code == 0) { code = operation == 16 ? rm_unitsglue_check_argument(&arg, &v, &out, NULL) : rm_unitsglue_conversion(&u, &v, &out, NULL); } return map_result(code, &out);
}
static XLOPER12 *scalar(int operation, double value, XLOPER12 *a, XLOPER12 *b) {
    double out = 0; int32_t code;
    if (operation == 13) { uint8_t from[4096]; uint8_t to[4096]; size_t n = 0; size_t m = 0; code = text_input(a, from, &n); if (code == 0) { code = text_input(b, to, &m); } if (code == 0) { code = rm_unitsglue_convert_text(value, from, n, to, m, &out, NULL); } }
    else { RmUnitsglueUnit u = {0}; RmUnitsglueUnit v = {0}; code = unit_input(a, &u); if (code == 0) { code = unit_input(b, &v); } if (code == 0) { code = rm_unitsglue_convert(value, &u, &v, &out, NULL); } }
    if (code != 0) { return error(code); } result.xltype = xltypeNum; result.val.num = out; return &result;
}
static XLOPER12 *measured(double value, double std_dev, XLOPER12 *a, XLOPER12 *b) {
    uint8_t from[4096]; uint8_t to[4096]; size_t n = 0; size_t m = 0; rm_measured_out out = {0, 0}; int32_t code = text_input(a, from, &n);
    if (code == 0) { code = text_input(b, to, &m); }
    if (code == 0) { code = rm_unitsglue_convert_text_u(value, std_dev, from, n, to, m, &out, NULL); }
    if (code != 0) { return error(code); } number_cell(0, out.value); number_cell(1, out.std_dev); return array_result(2, 2);
}
static XLOPER12 *exact(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c) {
    XLOPER12 v[2]; RmUnitsglueRational r = {0}; RmUnitsglueRational out = {0}; RmUnitsglueUnit u = {0}; RmUnitsglueUnit w = {0}; int32_t code = multi(a, v, 2);
    if (code == 0) { code = big_input(&v[0], &r.num); } if (code == 0) { code = big_input(&v[1], &r.den); }
    if (code == 0) { code = unit_input(b, &u); } if (code == 0) { code = unit_input(c, &w); } if (code == 0) { code = rm_unitsglue_convert_exact(&r, &u, &w, &out, NULL); }
    if (code != 0) { return error(code); } big_cell(0, out.num); big_cell(1, out.den); return array_result(2, 2);
}
static XLOPER12 *format(XLOPER12 *a, double capacity) {
    XLOPER12 v[7]; XLOPER12 cap = {0}; cap.xltype = xltypeNum; cap.val.num = capacity; int32_t size = 0; int32_t d[7] = {0}; int32_t code = checked_int(&cap, &size);
    if (code != 0 || size < 0) { return error(RM_UNITSGLUE_INVALID_INPUT); } code = multi(a, v, 7);
    for (size_t i = 0; i < 7 && code == 0; ++i) { code = checked_int(&v[i], &d[i]); }
    uint8_t bytes[4096]; size_t n = 0; if (code == 0) { code = rm_unitsglue_format_base((const int32_t (*)[7])&d, bytes, (size_t)(size > 4096 ? 4096 : size), &n, NULL); }
    if (code != 0) { return error(code); } const RmUnitsglueText t = {bytes, n}; text_cell(0, t); result = output[0]; return &result;
}
static XLOPER12 *signature(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d) {
    XLOPER12 *inputs[] = {a,b,c,d}; uint8_t bytes[4][4096]; size_t n[4] = {0}; int32_t code = 0;
    for (size_t i = 0; i < (d == NULL ? 3u : 4u) && code == 0; ++i) { code = text_input(inputs[i], bytes[i], &n[i]); }
    if (code != 0) { return error(code); } RmUnitsglueArgument rows[314]; size_t count = 1;
    if (d == NULL) { code = rm_unitsglue_arguments(bytes[0], n[0], bytes[1], n[1], bytes[2], n[2], rows, 314, &count, NULL); }
    else { code = rm_unitsglue_find_argument(bytes[0], n[0], bytes[1], n[1], bytes[2], n[2], bytes[3], n[3], rows, NULL); }
    if (code != 0) { return error(code); } for (size_t i = 0; i < count; ++i) { argument_cells(i * 20, &rows[i]); } return array_result(count * 20, 20);
}
#define DECL_pair(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b)
#define DECL_integer(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double b)
enum { OP_product = 0, OP_quotient = 1, OP_power = 2, OP_root = 3, OP_factor_value = 4, OP_conversion = 5, OP_convert = 6, OP_convert_exact = 7, OP_format_base = 8, OP_symbol_of = 9, OP_find_unit = 10, OP_find_prefix = 11, OP_parse_unit = 12, OP_convert_text = 13, OP_arguments = 14, OP_find_argument = 15, OP_check_argument = 16 };
#define DECL_unary(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a)
#define DECL_pairmap(name) DECL_pair(name)
#define DECL_scalar(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double value, XLOPER12 *a, XLOPER12 *b)
#define DECL_measured(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double value, double std_dev, XLOPER12 *a, XLOPER12 *b)
#define DECL_exact(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c)
#define DECL_format(name) DECL_integer(name)
#define DECL_triple(name) DECL_exact(name)
#define DECL_four(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d)
#define CALL_pair(name) pair(rm_unitsglue_##name, a, b)
#define CALL_integer(name) integer(rm_unitsglue_##name, a, b)
#define CALL_unary(name) unary(OP_##name, a)
#define CALL_pairmap(name) pairmap(OP_##name, a, b)
#define CALL_scalar(name) scalar(OP_##name, value, a, b)
#define CALL_measured(name) measured(value, std_dev, a, b)
#define CALL_exact(name) exact(a, b, c)
#define CALL_format(name) format(a, b)
#define CALL_triple(name) signature(a, b, c, NULL)
#define CALL_four(name) signature(a, b, c, d)
#define UDF(name, id, shape, help) DECL_##shape(name); DECL_##shape(name) { return CALL_##shape(name); }
#include "udf_list.h"
#undef UDF
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#define NAMES_pair "a,b"
#define NAMES_integer "unit,integer"
#define NAMES_unary "unit_or_text"
#define NAMES_pairmap "from,to"
#define NAMES_scalar "value,from,to"
#define NAMES_measured "value,std_dev,from,to"
#define NAMES_exact "fraction,from,to"
#define NAMES_format "exponents,capacity"
#define NAMES_triple "krate,function,variant"
#define NAMES_four "krate,function,variant,name"
static int register_udf(XLOPER12 *module, const char *procedure, const char *type, const char *name, const char *names, const char *help) {
    XCHAR storage[12][256]; XLOPER12 values[13] = {0};
    const size_t count = strlen(type) - 2;
    const char *texts[] = {procedure, type, name, names, "", "ricemath unitsglue", "", "", help};
    XLOPER12 *args[14] = {module};
    for (size_t i = 0; i < 9 + count; ++i) {
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        else { const size_t j = i < 4 ? i : i - 1; values[i] = string(storage[j], i < 9 ? texts[i] : "Unit expression or row; SI units; exact integers as decimal text."); }
        args[i + 1] = &values[i];
    }
    XLOPER12 registration = {0};
    return Excel12v(xlfRegister, &registration, (int)(10 + count), args) == xlretSuccess && registration.xltype == xltypeNum;
}
int WINAPI xlAutoOpen(void) {
    union { FARPROC address; ExcelCallback call; } callback = {GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12")};
    excel = callback.call; if (excel == NULL) { return 0; }
    XLOPER12 module = {0}; if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) ok &= register_udf(&module, "xll_" #name, TYPE_##shape, "UNITSGLUE." #id, NAMES_##shape, help);
#include "udf_list.h"
#undef UDF
    XLOPER12 *release[] = {&module}; (void)Excel12v(xlFree, NULL, 1, release); return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR label[] = {18, 'r','i','c','e','m','a','t','h',' ','u','n','i','t','s','g','l','u','e'};
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1) || (action->xltype == xltypeInt && action->val.w == 1))) { result.xltype = xltypeStr; result.val.str = label; return &result; }
    return error(RM_UNITSGLUE_UNKNOWN_ERROR);
}
