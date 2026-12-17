/* .Call wrappers over the C library of capi/. Each wrapper returns a list and never stops R. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>

#include "ricemath_unitsglue.h"

#define UNIT_SIZE sizeof(RmUnitsglueUnit)

static double i128_double(RmUnitsglueI128 v) {
  return (double)v.hi * 18446744073709551616.0 + (double)v.lo;
}

/* The result list: code, detail index (-1 when not set), field, reason, payload. */
static SEXP make_result(int32_t code, const RmUnitsglueErrorDetail *d, SEXP payload) {
  PROTECT(payload);
  SEXP res = PROTECT(allocVector(VECSXP, 5));
  SEXP names = PROTECT(allocVector(STRSXP, 5));
  const char *nm[5] = {"code", "index", "field", "reason", "value"};
  for (int i = 0; i < 5; i++) SET_STRING_ELT(names, i, mkChar(nm[i]));
  setAttrib(res, R_NamesSymbol, names);
  SET_VECTOR_ELT(res, 0, ScalarInteger(code));
  SET_VECTOR_ELT(res, 1, ScalarReal((d->set & RM_UNITSGLUE_DETAIL_INDEX) ? (double)d->index : -1.0));
  SET_VECTOR_ELT(res, 2, mkString(d->field));
  SET_VECTOR_ELT(res, 3, mkString(d->reason));
  SET_VECTOR_ELT(res, 4, payload);
  UNPROTECT(3);
  return res;
}

static SEXP unit_raw(const RmUnitsglueUnit *u) {
  SEXP r = allocVector(RAWSXP, (R_xlen_t)UNIT_SIZE);
  memcpy(RAW(r), u, UNIT_SIZE);
  return r;
}

/* A unit argument; false when it is not a raw vector of the right size. */
static int get_unit(SEXP x, RmUnitsglueUnit *u) {
  if (TYPEOF(x) != RAWSXP || (size_t)XLENGTH(x) != UNIT_SIZE) return 0;
  memcpy(u, RAW(x), UNIT_SIZE);
  return 1;
}

static SEXP bad_argument(void) {
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  return make_result(RM_UNITSGLUE_INVALID_INPUT, &d, R_NilValue);
}

static int get_text(SEXP x, const uint8_t **p, size_t *n) {
  if (TYPEOF(x) != STRSXP || XLENGTH(x) != 1 || STRING_ELT(x, 0) == NA_STRING) return 0;
  const char *s = CHAR(STRING_ELT(x, 0));
  *p = (const uint8_t *)s;
  *n = strlen(s);
  return 1;
}

static SEXP text_text(const uint8_t *p, size_t n) {
  return ScalarString(mkCharLen((const char *)p, (int)n));
}

typedef int32_t (*text_unit_fn)(const uint8_t *, size_t, RmUnitsglueUnit *, RmUnitsglueErrorDetail *);

static SEXP text_unit(SEXP x, text_unit_fn f) {
  const uint8_t *p;
  size_t n;
  if (!get_text(x, &p, &n)) return bad_argument();
  RmUnitsglueUnit out;
  RmUnitsglueErrorDetail d;
  memset(&out, 0, sizeof out);
  memset(&d, 0, sizeof d);
  int32_t c = f(p, n, &out, &d);
  return make_result(c, &d, c == 0 ? unit_raw(&out) : R_NilValue);
}

SEXP C_find_unit(SEXP s) { return text_unit(s, rm_unitsglue_find_unit); }
SEXP C_parse_unit(SEXP s) { return text_unit(s, rm_unitsglue_parse_unit); }

SEXP C_find_prefix(SEXP s) {
  const uint8_t *p;
  size_t n;
  if (!get_text(s, &p, &n)) return bad_argument();
  RmUnitsgluePrefix out;
  RmUnitsglueErrorDetail d;
  memset(&out, 0, sizeof out);
  memset(&d, 0, sizeof d);
  int32_t c = rm_unitsglue_find_prefix(p, n, &out, &d);
  if (c != 0) return make_result(c, &d, R_NilValue);
  SEXP v = PROTECT(allocVector(VECSXP, 3));
  SET_VECTOR_ELT(v, 0, text_text(out.symbol.ptr, out.symbol.len));
  SET_VECTOR_ELT(v, 1, text_text(out.name.ptr, out.name.len));
  SET_VECTOR_ELT(v, 2, ScalarInteger(out.exponent));
  SEXP nm = PROTECT(allocVector(STRSXP, 3));
  SET_STRING_ELT(nm, 0, mkChar("symbol"));
  SET_STRING_ELT(nm, 1, mkChar("name"));
  SET_STRING_ELT(nm, 2, mkChar("exponent"));
  setAttrib(v, R_NamesSymbol, nm);
  SEXP res = make_result(c, &d, v);
  UNPROTECT(2);
  return res;
}

typedef int32_t (*binary_fn)(const RmUnitsglueUnit *, const RmUnitsglueUnit *, RmUnitsglueUnit *,
                             RmUnitsglueErrorDetail *);

static SEXP binary(SEXP a, SEXP b, binary_fn f) {
  RmUnitsglueUnit ua, ub, out;
  if (!get_unit(a, &ua) || !get_unit(b, &ub)) return bad_argument();
  RmUnitsglueErrorDetail d;
  memset(&out, 0, sizeof out);
  memset(&d, 0, sizeof d);
  int32_t c = f(&ua, &ub, &out, &d);
  return make_result(c, &d, c == 0 ? unit_raw(&out) : R_NilValue);
}

SEXP C_product(SEXP a, SEXP b) { return binary(a, b, rm_unitsglue_product); }
SEXP C_quotient(SEXP a, SEXP b) { return binary(a, b, rm_unitsglue_quotient); }

typedef int32_t (*int_fn)(const RmUnitsglueUnit *, int32_t, RmUnitsglueUnit *, RmUnitsglueErrorDetail *);

static SEXP with_int(SEXP u, SEXP k, int_fn f) {
  RmUnitsglueUnit un, out;
  if (!get_unit(u, &un) || TYPEOF(k) != INTSXP || XLENGTH(k) != 1 || INTEGER(k)[0] == NA_INTEGER)
    return bad_argument();
  RmUnitsglueErrorDetail d;
  memset(&out, 0, sizeof out);
  memset(&d, 0, sizeof d);
  int32_t c = f(&un, INTEGER(k)[0], &out, &d);
  return make_result(c, &d, c == 0 ? unit_raw(&out) : R_NilValue);
}

SEXP C_power(SEXP u, SEXP k) { return with_int(u, k, rm_unitsglue_power); }
SEXP C_root(SEXP u, SEXP n) { return with_int(u, n, rm_unitsglue_root); }

SEXP C_factor_value(SEXP u) {
  RmUnitsglueUnit un;
  if (!get_unit(u, &un)) return bad_argument();
  double out = 0.0;
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  int32_t c = rm_unitsglue_factor_value(&un, &out, &d);
  return make_result(c, &d, c == 0 ? ScalarReal(out) : R_NilValue);
}

SEXP C_conversion(SEXP from, SEXP to) {
  RmUnitsglueUnit a, b;
  if (!get_unit(from, &a) || !get_unit(to, &b)) return bad_argument();
  RmUnitsglueConversion out;
  RmUnitsglueErrorDetail d;
  memset(&out, 0, sizeof out);
  memset(&d, 0, sizeof d);
  int32_t c = rm_unitsglue_conversion(&a, &b, &out, &d);
  if (c != 0) return make_result(c, &d, R_NilValue);
  SEXP v = PROTECT(allocVector(REALSXP, 5));
  REAL(v)[0] = i128_double(out.ratio.num);
  REAL(v)[1] = i128_double(out.ratio.den);
  REAL(v)[2] = (double)out.pi;
  REAL(v)[3] = i128_double(out.zero.num);
  REAL(v)[4] = i128_double(out.zero.den);
  SEXP res = make_result(c, &d, v);
  UNPROTECT(1);
  return res;
}

SEXP C_convert(SEXP value, SEXP from, SEXP to) {
  RmUnitsglueUnit a, b;
  if (!get_unit(from, &a) || !get_unit(to, &b) || TYPEOF(value) != REALSXP) return bad_argument();
  R_xlen_t n = XLENGTH(value);
  SEXP out = PROTECT(allocVector(REALSXP, n));
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  int32_t c = 0;
  for (R_xlen_t i = 0; i < n && c == 0; i++) {
    memset(&d, 0, sizeof d);
    c = rm_unitsglue_convert(REAL(value)[i], &a, &b, &REAL(out)[i], &d);
  }
  SEXP res = make_result(c, &d, c == 0 ? out : R_NilValue);
  UNPROTECT(1);
  return res;
}

SEXP C_convert_text(SEXP value, SEXP from, SEXP to) {
  const uint8_t *f, *t;
  size_t fn, tn;
  if (!get_text(from, &f, &fn) || !get_text(to, &t, &tn) || TYPEOF(value) != REALSXP)
    return bad_argument();
  R_xlen_t n = XLENGTH(value);
  SEXP out = PROTECT(allocVector(REALSXP, n));
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  int32_t c = 0;
  for (R_xlen_t i = 0; i < n && c == 0; i++) {
    memset(&d, 0, sizeof d);
    c = rm_unitsglue_convert_text(REAL(value)[i], f, fn, t, tn, &REAL(out)[i], &d);
  }
  SEXP res = make_result(c, &d, c == 0 ? out : R_NilValue);
  UNPROTECT(1);
  return res;
}

SEXP C_format_base(SEXP e) {
  if (TYPEOF(e) != INTSXP || XLENGTH(e) != 7) return bad_argument();
  int32_t dim[7];
  for (int i = 0; i < 7; i++) {
    if (INTEGER(e)[i] == NA_INTEGER) return bad_argument();
    dim[i] = INTEGER(e)[i];
  }
  uint8_t buf[256];
  size_t n = 0;
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  int32_t c = rm_unitsglue_format_base((const int32_t(*)[7]) & dim, buf, sizeof buf, &n, &d);
  return make_result(c, &d, c == 0 ? text_text(buf, n) : R_NilValue);
}

SEXP C_symbol_of(SEXP u) {
  RmUnitsglueUnit un;
  if (!get_unit(u, &un)) return bad_argument();
  RmUnitsglueText out;
  memset(&out, 0, sizeof out);
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  int32_t c = rm_unitsglue_symbol_of(&un, &out, &d);
  return make_result(c, &d, c == 0 ? text_text(out.ptr, out.len) : R_NilValue);
}

SEXP C_error_kind_name(SEXP code) {
  if (TYPEOF(code) != INTSXP || XLENGTH(code) != 1) return mkString("INVALID_INPUT");
  return mkString(rm_unitsglue_error_kind_name(INTEGER(code)[0]));
}

SEXP C_version(void) { return mkString(rm_unitsglue_version()); }

static const R_CallMethodDef calls[] = {
    {"C_find_unit", (DL_FUNC)&C_find_unit, 1},
    {"C_parse_unit", (DL_FUNC)&C_parse_unit, 1},
    {"C_find_prefix", (DL_FUNC)&C_find_prefix, 1},
    {"C_product", (DL_FUNC)&C_product, 2},
    {"C_quotient", (DL_FUNC)&C_quotient, 2},
    {"C_power", (DL_FUNC)&C_power, 2},
    {"C_root", (DL_FUNC)&C_root, 2},
    {"C_factor_value", (DL_FUNC)&C_factor_value, 1},
    {"C_conversion", (DL_FUNC)&C_conversion, 2},
    {"C_convert", (DL_FUNC)&C_convert, 3},
    {"C_convert_text", (DL_FUNC)&C_convert_text, 3},
    {"C_format_base", (DL_FUNC)&C_format_base, 1},
    {"C_symbol_of", (DL_FUNC)&C_symbol_of, 1},
    {"C_error_kind_name", (DL_FUNC)&C_error_kind_name, 1},
    {"C_version", (DL_FUNC)&C_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathunitsglue(DllInfo *info) {
  R_registerRoutines(info, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(info, FALSE);
}
