/* C99 ABI checks. Exact expectations come from tests/fixtures/{exact,values}.tsv. */
#include "ricemath_unitsglue.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static size_t checks;
static int result;

static void check(int ok, const char *name)
{
    ++checks;
    if (!ok) {
        (void)printf("FAIL: %s\n", name);
        result = 1;
    }
}

#define CHECK(expr) check((expr), #expr)
#define OFFSET(type, field, bytes) CHECK(offsetof(type, field) == (bytes))
#define TEXT(s) (const uint8_t *)(s), sizeof(s) - 1U
#define FN(name, suffix) rm_unitsglue_##name##suffix

static int text_is(RmUnitsglueText text, const char *want)
{
    return text.ptr != NULL && text.len == strlen(want) &&
        memcmp(text.ptr, want, text.len) == 0;
}

static int integer_is(RmUnitsglueI128 value, uint64_t want)
{
    return value.lo == want && value.hi == 0;
}

static int rational_is(RmUnitsglueRational value, uint64_t num, uint64_t den)
{
    return integer_is(value.num, num) && integer_is(value.den, den);
}

static void error_is(const RmUnitsglueErrorDetail *d, int32_t code,
                     const char *field, const char *reason, uint32_t set,
                     uint64_t index)
{
    CHECK(d->code == code);
    CHECK(strcmp(d->field, field) == 0);
    CHECK(strcmp(d->reason, reason) == 0);
    CHECK(d->set == set);
    CHECK(d->index == index);
    CHECK(d->expected == 0 && d->found == 0);
    CHECK(d->expected_value == 0 && d->found_value == 0);
}

/* Compare bytes only to prove zeroing or absence of writes, including padding. */
static int bytes_equal(const void *a, const void *b, size_t len)
{
    return memcmp(a, b, len) == 0;
}

/* Given valid and invalid calls, check success, failure atomicity and nulls. */
#define PROBE(type, object, good, bad, pos, output_field, code, field, reason, set, index) do { \
    typedef type Output; \
    Output *out = &(object); \
    RmUnitsglueErrorDetail d; \
    const RmUnitsglueErrorDetail zero = {0}; \
    RmUnitsglueErrorDetail *detail = &d; \
    uint8_t before[sizeof(object)]; \
    (void)memset(&d, 0x5a, sizeof(d)); \
    CHECK((good) == 0); \
    CHECK(bytes_equal(&d, &zero, sizeof(d))); \
    (void)memcpy(before, &(object), sizeof(object)); \
    CHECK((bad) == (code)); \
    error_is(&d, code, field, reason, set, index); \
    CHECK(bytes_equal(before, &(object), sizeof(object))); \
    detail = NULL; \
    CHECK((bad) == (code)); \
    CHECK(bytes_equal(before, &(object), sizeof(object))); \
    CHECK((good) == 0); \
    (void)memcpy(before, &(object), sizeof(object)); \
    out = NULL; \
    detail = &d; \
    CHECK((good) == 8 + 256 * ((pos) + 1)); \
    error_is(&d, 8 + 256 * ((pos) + 1), output_field, \
             "the pointer is null", 0, 0); \
    detail = NULL; \
    CHECK((good) == 8 + 256 * ((pos) + 1)); \
    CHECK(bytes_equal(before, &(object), sizeof(object))); \
} while (0)

static void common_layouts(void)
{
    CHECK(sizeof(RmUnitsglueErrorDetail) == 208);
    OFFSET(RmUnitsglueErrorDetail, code, 0);
    OFFSET(RmUnitsglueErrorDetail, set, 4);
    OFFSET(RmUnitsglueErrorDetail, expected, 8);
    OFFSET(RmUnitsglueErrorDetail, found, 16);
    OFFSET(RmUnitsglueErrorDetail, index, 24);
    OFFSET(RmUnitsglueErrorDetail, expected_value, 32);
    OFFSET(RmUnitsglueErrorDetail, found_value, 40);
    OFFSET(RmUnitsglueErrorDetail, field, 48);
    OFFSET(RmUnitsglueErrorDetail, reason, 80);
    CHECK(sizeof(RmUnitsglueI128) == 16);
    OFFSET(RmUnitsglueI128, lo, 0);
    OFFSET(RmUnitsglueI128, hi, 8);
    CHECK(sizeof(RmUnitsglueText) == 16);
    OFFSET(RmUnitsglueText, ptr, 0);
    OFFSET(RmUnitsglueText, len, 8);
    CHECK(sizeof(RmUnitsglueRational) == 32);
    OFFSET(RmUnitsglueRational, num, 0);
    OFFSET(RmUnitsglueRational, den, 16);
    CHECK(sizeof(RmUnitsglueConversion) == 72);
    OFFSET(RmUnitsglueConversion, ratio, 0);
    OFFSET(RmUnitsglueConversion, pi, 32);
    OFFSET(RmUnitsglueConversion, zero, 40);
    CHECK(sizeof(RmUnitsgluePrefix) == 40);
    OFFSET(RmUnitsgluePrefix, symbol, 0);
    OFFSET(RmUnitsgluePrefix, name, 16);
    OFFSET(RmUnitsgluePrefix, exponent, 32);
}

#define AFFINE "an affine unit (degC, degF) cannot enter a product, quotient, power or root"
#define KRATE TEXT("ricemath-psychro")
#define FUNCTION TEXT("calc_from_rel_hum")
#define VARIANT TEXT("si")

/* One definition emits all checks for both C float interfaces. */
#define TWIN(suffix, value_type, unit_type, arg_type) \
static void layouts##suffix(void) \
{ \
    CHECK(sizeof(unit_type) == 104); \
    OFFSET(unit_type, exponents, 0); \
    OFFSET(unit_type, pi, 28); \
    OFFSET(unit_type, factor_num, 32); \
    OFFSET(unit_type, factor_den, 48); \
    OFFSET(unit_type, offset_num, 64); \
    OFFSET(unit_type, offset_den, 80); \
    OFFSET(unit_type, value, 96); \
    CHECK(sizeof(arg_type) == 208); \
    OFFSET(arg_type, krate, 0); \
    OFFSET(arg_type, function, 16); \
    OFFSET(arg_type, variant, 32); \
    OFFSET(arg_type, name, 48); \
    OFFSET(arg_type, stated, 64); \
    OFFSET(arg_type, expression, 80); \
    OFFSET(arg_type, role, 96); \
    OFFSET(arg_type, unit, 104); \
} \
static unit_type unit##suffix(const char *symbol) \
{ \
    unit_type u = {0}; \
    CHECK(FN(find_unit, suffix)((const uint8_t *)symbol, strlen(symbol), &u, NULL) == 0); \
    return u; \
} \
static unit_type square_unit##suffix(void) \
{ \
    unit_type u = {0}; \
    CHECK(FN(parse_unit, suffix)(TEXT("m^2"), &u, NULL) == 0); \
    return u; \
} \
static void algebra##suffix(void) \
{ \
    const unit_type m = unit##suffix("m"); \
    const unit_type n = unit##suffix("N"); \
    const unit_type hot = unit##suffix("degC"); \
    const unit_type square = square_unit##suffix(); \
    unit_type u = {0}; \
    value_type value = 0; \
    PROBE(unit_type, u, FN(product, suffix)(&n, &m, out, detail), \
          FN(product, suffix)(&hot, &m, out, detail), 2, "out", 257, "a", AFFINE, 0, 0); \
    CHECK(u.exponents[0] == 1 && u.exponents[1] == 2 && u.exponents[2] == -2); \
    CHECK(integer_is(u.factor_num, 1) && integer_is(u.factor_den, 1) && u.value == 1); \
    PROBE(unit_type, u, FN(quotient, suffix)(&n, &m, out, detail), \
          FN(quotient, suffix)(&hot, &m, out, detail), 2, "out", 257, "a", AFFINE, 0, 0); \
    CHECK(u.exponents[0] == 1 && u.exponents[1] == 0 && u.exponents[2] == -2); \
    PROBE(unit_type, u, FN(power, suffix)(&m, 0, out, detail), \
          FN(power, suffix)(&hot, 0, out, detail), 2, "out", 257, "u", AFFINE, 0, 0); \
    CHECK(u.exponents[1] == 0 && u.pi == 0 && u.value == 1); \
    PROBE(unit_type, u, FN(root, suffix)(&square, 2, out, detail), \
          FN(root, suffix)(&hot, 2, out, detail), 2, "out", 257, "u", AFFINE, 0, 0); \
    CHECK(u.exponents[1] == 1 && u.value == 1); \
    PROBE(value_type, value, FN(factor_value, suffix)(&m, out, detail), \
          FN(factor_value, suffix)(&hot, out, detail), 1, "out", 257, "u", AFFINE, 0, 0); \
    CHECK(value == 1); \
} \
static void convert##suffix(void) \
{ \
    const unit_type atm = unit##suffix("atm"); \
    const unit_type torr = unit##suffix("torr"); \
    const unit_type m = unit##suffix("m"); \
    const unit_type s = unit##suffix("s"); \
    const RmUnitsglueRational one = {{1, 0}, {1, 0}}; \
    RmUnitsglueRational exact = {{0, 0}, {1, 0}}; \
    RmUnitsglueConversion map = {0}; \
    value_type value = 0; \
    PROBE(RmUnitsglueConversion, map, FN(conversion, suffix)(&atm, &torr, out, detail), \
          FN(conversion, suffix)(&m, &s, out, detail), 2, "out", 6, "", "", 0, 0); \
    CHECK(rational_is(map.ratio, 760, 1) && map.pi == 0 && rational_is(map.zero, 0, 1)); \
    PROBE(value_type, value, FN(convert, suffix)(1, &atm, &torr, out, detail), \
          FN(convert, suffix)(1, &m, &s, out, detail), 3, "out", 6, "", "", 0, 0); \
    CHECK(value == 760); \
    PROBE(RmUnitsglueRational, exact, FN(convert_exact, suffix)(&one, &atm, &torr, out, detail), \
          FN(convert_exact, suffix)(&one, &m, &s, out, detail), 3, "out", 6, "", "", 0, 0); \
    CHECK(rational_is(exact, 760, 1)); \
    PROBE(value_type, value, FN(convert_text, suffix)(100, TEXT("degC"), TEXT("degF"), out, detail), \
          FN(convert_text, suffix)(NAN, TEXT("atm"), TEXT("torr"), out, detail), \
          5, "out", 257, "value", "must be finite", 0, 0); \
    CHECK(value == 212); \
} \
static void lookup##suffix(void) \
{ \
    unit_type u = {0}; \
    RmUnitsgluePrefix prefix = {0}; \
    PROBE(unit_type, u, FN(find_unit, suffix)(TEXT("m"), out, detail), \
          FN(find_unit, suffix)(TEXT("zzz"), out, detail), 2, "out", 3, "", "", 4, 0); \
    CHECK(u.exponents[1] == 1 && u.value == 1); \
    PROBE(RmUnitsgluePrefix, prefix, FN(find_prefix, suffix)(TEXT("k"), out, detail), \
          FN(find_prefix, suffix)(TEXT("zz"), out, detail), 2, "out", 3, "", "", 4, 0); \
    CHECK(text_is(prefix.symbol, "k") && text_is(prefix.name, "kilo") && prefix.exponent == 3); \
    PROBE(unit_type, u, FN(parse_unit, suffix)(TEXT("m/s/s"), out, detail), \
          FN(parse_unit, suffix)(TEXT("m/"), out, detail), \
          2, "out", 2, "", "a unit, '1' or '(' is expected", 4, 2); \
    CHECK(u.exponents[1] == 1 && u.exponents[2] == -2 && u.value == 1); \
} \
static void format##suffix(void) \
{ \
    const int32_t dims[7] = {0, 1, 0, 0, 0, 0, 0}; \
    const unit_type m = unit##suffix("m"); \
    const unit_type km = unit##suffix("km"); \
    uint8_t buf[16] = {0}; \
    size_t len = 99; \
    RmUnitsglueText symbol = {0}; \
    PROBE(size_t, len, FN(format_base, suffix)(&dims, buf, sizeof(buf), out, detail), \
          FN(format_base, suffix)(&dims, buf, 0, out, detail), \
          3, "out", 513, "buf", "is too short for the text", 0, 0); \
    CHECK(len == 1 && buf[0] == 'm'); \
    PROBE(RmUnitsglueText, symbol, FN(symbol_of, suffix)(&m, out, detail), \
          FN(symbol_of, suffix)(&km, out, detail), \
          1, "out", 257, "u", "no unit of the table is equal", 0, 0); \
    CHECK(text_is(symbol, "m")); \
} \
static void signature##suffix(void) \
{ \
    arg_type rows[10] = {0}; \
    arg_type argument = {0}; \
    size_t count = 99; \
    RmUnitsglueConversion map = {0}; \
    const unit_type one = unit##suffix("rad"); \
    const unit_type hot = unit##suffix("degC"); \
    PROBE(size_t, count, FN(arguments, suffix)(KRATE, FUNCTION, VARIANT, rows, 10, out, detail), \
          FN(arguments, suffix)(TEXT("zz"), FUNCTION, VARIANT, rows, 10, out, detail), \
          8, "count", 257, "krate", "not in the signature table", 0, 0); \
    CHECK(count == 10 && text_is(rows[0].name, "t_dry_bulb") && rows[0].role == 0); \
    PROBE(arg_type, argument, \
          FN(find_argument, suffix)(KRATE, FUNCTION, VARIANT, TEXT("hum_ratio"), out, detail), \
          FN(find_argument, suffix)(TEXT("zz"), FUNCTION, VARIANT, TEXT("hum_ratio"), out, detail), \
          8, "out", 257, "krate", "not in the signature table", 0, 0); \
    CHECK(text_is(argument.krate, "ricemath-psychro") && text_is(argument.function, "calc_from_rel_hum")); \
    CHECK(text_is(argument.variant, "si") && text_is(argument.name, "hum_ratio") && argument.role == 1); \
    PROBE(RmUnitsglueConversion, map, FN(check_argument, suffix)(&argument, &one, out, detail), \
          FN(check_argument, suffix)(&argument, &hot, out, detail), \
          2, "out", 513, "unit", AFFINE, 0, 0); \
    CHECK(rational_is(map.ratio, 1, 1) && map.pi == 0 && rational_is(map.zero, 0, 1)); \
} \
static void adverse##suffix(void) \
{ \
    const unit_type m = unit##suffix("m"); \
    const unit_type hot = unit##suffix("degF"); \
    const uint8_t invalid_utf8[] = {0xff}; \
    const RmUnitsglueRational invalid = {{1, 0}, {0, 0}}; \
    RmUnitsglueRational exact = {{37, 0}, {41, 0}}; \
    const RmUnitsglueRational valid = {{37, 0}, {41, 0}}; \
    unit_type u = m; \
    PROBE(unit_type, u, FN(parse_unit, suffix)(TEXT("m"), out, detail), \
          FN(parse_unit, suffix)(TEXT("s*kft"), out, detail), \
          2, "out", 4, "", "", 4, 2); \
    PROBE(unit_type, u, FN(parse_unit, suffix)(TEXT("m"), out, detail), \
          FN(parse_unit, suffix)(TEXT("s*degF"), out, detail), \
          2, "out", 5, "", "", 4, 2); \
    PROBE(unit_type, u, FN(parse_unit, suffix)(TEXT("m"), out, detail), \
          FN(parse_unit, suffix)(TEXT("deg^5"), out, detail), \
          2, "out", 7, "", "the power of pi of the unit is larger than 4", 0, 0); \
    PROBE(unit_type, u, FN(product, suffix)(&m, &m, out, detail), \
          FN(product, suffix)(&m, &hot, out, detail), \
          2, "out", 513, "b", AFFINE, 0, 0); \
    PROBE(unit_type, u, FN(quotient, suffix)(&m, &m, out, detail), \
          FN(quotient, suffix)(&m, &hot, out, detail), \
          2, "out", 513, "b", AFFINE, 0, 0); \
    PROBE(unit_type, u, FN(find_unit, suffix)(TEXT("m"), out, detail), \
          FN(find_unit, suffix)(invalid_utf8, sizeof(invalid_utf8), out, detail), \
          2, "out", 1, "", "must be UTF-8", 0, 0); \
    PROBE(RmUnitsglueRational, exact, FN(convert_exact, suffix)(&valid, &m, &m, out, detail), \
          FN(convert_exact, suffix)(&invalid, &m, &m, out, detail), \
          3, "out", 1, "", "must not be zero", 0, 0); \
}

TWIN(, double, RmUnitsglueUnit, RmUnitsglueArgument)
TWIN(_f32, float, RmUnitsglueUnit_f32, RmUnitsglueArgument_f32)

int main(void)
{
    const char *const names[] = {"ok", "invalid_input", "syntax", "unknown_unit",
        "prefix_not_allowed", "affine_in_compound", "dimension_mismatch", "no_value",
        "null_pointer", "panic", "unknown"};
    /* Given all status kinds, helper mapping is safe even for panic/unknown:
       no invalid pointers or deliberate boundary panic are needed. */
    for (size_t kind = 0; kind < sizeof(names) / sizeof(names[0]); ++kind) {
        const int32_t code = (int32_t)kind + 256 * 7;
        CHECK(rm_unitsglue_error_kind(code) == (int32_t)kind);
        CHECK(strcmp(rm_unitsglue_error_kind_name(code), names[kind]) == 0);
    }
    adverse();
    adverse_f32();
    common_layouts();
    layouts();
    layouts_f32();
    algebra();
    algebra_f32();
    convert();
    convert_f32();
    lookup();
    lookup_f32();
    format();
    format_f32();
    signature();
    signature_f32();
    CHECK(rm_unitsglue_error_kind(520) == 8);
    CHECK(strcmp(rm_unitsglue_error_kind_name(257), "invalid_input") == 0);
    CHECK(strcmp(rm_unitsglue_error_kind_name(255), "unknown") == 0);
    CHECK(strcmp(rm_unitsglue_version(), "0.1.0") == 0);
    (void)printf("%zu checks\n", checks);
    return result;
}
