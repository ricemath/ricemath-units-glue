/* .Call wrappers over the C library of capi/. Each wrapper returns a list and never stops R. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_unitsglue.h"
#include "ricemath_unitsglue_uncertain.h"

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


/* One bulk call for a whole column: one call of the C library, however many rows. `inputs` is a
   list of numeric vectors, `rows` the number of rows. The result list is: code, outputs, status. */
SEXP C_call_batch(SEXP function, SEXP inputs, SEXP rows_in) {
  if (TYPEOF(function) != INTSXP || XLENGTH(function) != 1 || TYPEOF(inputs) != VECSXP ||
      TYPEOF(rows_in) != REALSXP || XLENGTH(rows_in) != 1)
    return bad_argument();
  const int32_t shape = rm_unitsglue_bulk_shape((uint32_t)INTEGER(function)[0]);
  size_t rows = (size_t)REAL(rows_in)[0];
  size_t n_in = (size_t)XLENGTH(inputs);
  if (shape < 0 || n_in != (size_t)(shape & 255) || n_in > 8) return bad_argument();
  size_t n_out = (size_t)(shape >> 8);
  if (n_out > 8) return bad_argument();
  const double *in_ptr[8];
  size_t in_len[8];
  double *out_ptr[8];
  for (size_t i = 0; i < n_in; i++) {
    SEXP col = VECTOR_ELT(inputs, (R_xlen_t)i);
    if (TYPEOF(col) != REALSXP) return bad_argument();
    in_ptr[i] = REAL(col);
    in_len[i] = (size_t)XLENGTH(col);
  }
  SEXP outs = PROTECT(allocVector(VECSXP, (R_xlen_t)n_out));
  for (size_t j = 0; j < n_out; j++) {
    SEXP col = allocVector(REALSXP, (R_xlen_t)rows);
    SET_VECTOR_ELT(outs, (R_xlen_t)j, col);
    out_ptr[j] = REAL(col);
  }
  SEXP status = PROTECT(allocVector(INTSXP, (R_xlen_t)rows));
  int32_t c = rm_unitsglue_call_batch((uint32_t)INTEGER(function)[0], rows, in_ptr, in_len,
                                      out_ptr, INTEGER(status));
  SEXP payload = PROTECT(allocVector(VECSXP, 2));
  SET_VECTOR_ELT(payload, 0, outs);
  SET_VECTOR_ELT(payload, 1, status);
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  SEXP res = make_result(c < 0 ? RM_UNITSGLUE_INVALID_INPUT : c, &d, c < 0 ? R_NilValue : payload);
  UNPROTECT(3);
  return res;
}

/* Statistics of one result column in a bulk call. Each part is optional; the library fills it. */
#define MAX_LIMITS 16
#define MAX_BINS 512
typedef struct {
  int has_summary;
  RmUnitsglueSummary summary;
  RmUnitsglueLimit limits[MAX_LIMITS];
  size_t nlimits;
  uint64_t counts[MAX_BINS];
  size_t bins;
  RmUnitsglueStats stats;
} ColumnStats;

static void column_link(ColumnStats *c, double low, double high, uint64_t below, uint64_t above) {
  memset(&c->stats, 0, sizeof c->stats);
  c->stats.size = sizeof c->stats;
  c->stats.summary = c->has_summary ? &c->summary : NULL;
  c->stats.limits = c->nlimits ? c->limits : NULL;
  c->stats.limit_count = c->nlimits;
  c->stats.hist_counts = c->bins ? c->counts : NULL;
  c->stats.hist_bins = c->bins;
  c->stats.hist_low = low;
  c->stats.hist_high = high;
  c->stats.hist_below = below;
  c->stats.hist_above = above;
}

/* An R list element by name, or NULL. */
static SEXP list_get(SEXP list, const char *name) {
  SEXP names = getAttrib(list, R_NamesSymbol);
  for (R_xlen_t i = 0; i < XLENGTH(list); i++)
    if (strcmp(CHAR(STRING_ELT(names, i)), name) == 0) return VECTOR_ELT(list, i);
  return R_NilValue;
}

/* Builds the structure from the R list that column_export made (or a fresh request). */
static int column_import(ColumnStats *c, SEXP s) {
  SEXP sum = list_get(s, "state");
  SEXP lim = list_get(s, "limits");
  SEXP cnt = list_get(s, "counts");
  SEXP ed = list_get(s, "edges");
  memset(c, 0, sizeof *c);
  c->has_summary = TYPEOF(sum) == RAWSXP && (size_t)XLENGTH(sum) == sizeof c->summary;
  if (c->has_summary) memcpy(&c->summary, RAW(sum), sizeof c->summary);
  if (TYPEOF(lim) == REALSXP) {
    size_t n = (size_t)XLENGTH(lim) / 3;
    if (n > MAX_LIMITS) return 0;
    c->nlimits = n;
    for (size_t i = 0; i < n; i++) {
      c->limits[i].limit = REAL(lim)[i];
      c->limits[i].below = (uint64_t)REAL(lim)[n + i];
      c->limits[i].at_or_above = (uint64_t)REAL(lim)[2 * n + i];
    }
  }
  double low = 0, high = 0, below = 0, above = 0;
  if (TYPEOF(cnt) == REALSXP && TYPEOF(ed) == REALSXP && XLENGTH(ed) == 4) {
    size_t n = (size_t)XLENGTH(cnt);
    if (n > MAX_BINS) return 0;
    c->bins = n;
    for (size_t i = 0; i < n; i++) c->counts[i] = (uint64_t)REAL(cnt)[i];
    low = REAL(ed)[0];
    high = REAL(ed)[1];
    below = REAL(ed)[2];
    above = REAL(ed)[3];
  }
  column_link(c, low, high, (uint64_t)below, (uint64_t)above);
  return 1;
}

static SEXP column_export(ColumnStats *c) {
  const char *nm[] = {"state", "limits", "counts", "edges", "view"};
  SEXP r = PROTECT(allocVector(VECSXP, 5));
  SEXP names = PROTECT(allocVector(STRSXP, 5));
  for (int i = 0; i < 5; i++) SET_STRING_ELT(names, i, mkChar(nm[i]));
  setAttrib(r, R_NamesSymbol, names);
  if (c->has_summary) {
    SEXP raw = allocVector(RAWSXP, (R_xlen_t)sizeof c->summary);
    SET_VECTOR_ELT(r, 0, raw);
    memcpy(RAW(raw), &c->summary, sizeof c->summary);
    /* count, failed, mean, std_dev, min row, min value, max row, max value (NA when none) */
    SEXP v = allocVector(REALSXP, 8);
    SET_VECTOR_ELT(r, 4, v);
    double *d = REAL(v);
    uint64_t row;
    double x;
    d[0] = (double)rm_unitsglue_summary_count(&c->summary);
    d[1] = (double)rm_unitsglue_summary_failed(&c->summary);
    d[2] = rm_unitsglue_summary_mean(&c->summary, &x) == 0 ? x : NA_REAL;
    d[3] = rm_unitsglue_summary_std_dev(&c->summary, &x) == 0 ? x : NA_REAL;
    int low = rm_unitsglue_summary_min(&c->summary, &row, &x) == 0;
    d[4] = low ? (double)row : NA_REAL;
    d[5] = low ? x : NA_REAL;
    int high = rm_unitsglue_summary_max(&c->summary, &row, &x) == 0;
    d[6] = high ? (double)row : NA_REAL;
    d[7] = high ? x : NA_REAL;
  }
  if (c->nlimits) {
    size_t n = c->nlimits;
    SEXP lim = allocVector(REALSXP, (R_xlen_t)(3 * n));
    SET_VECTOR_ELT(r, 1, lim);
    for (size_t i = 0; i < n; i++) {
      REAL(lim)[i] = c->limits[i].limit;
      REAL(lim)[n + i] = (double)c->limits[i].below;
      REAL(lim)[2 * n + i] = (double)c->limits[i].at_or_above;
    }
  }
  if (c->bins) {
    SEXP cnt = allocVector(REALSXP, (R_xlen_t)c->bins);
    SET_VECTOR_ELT(r, 2, cnt);
    for (size_t i = 0; i < c->bins; i++) REAL(cnt)[i] = (double)c->counts[i];
    SEXP ed = allocVector(REALSXP, 4);
    SET_VECTOR_ELT(r, 3, ed);
    REAL(ed)[0] = c->stats.hist_low;
    REAL(ed)[1] = c->stats.hist_high;
    REAL(ed)[2] = (double)c->stats.hist_below;
    REAL(ed)[3] = (double)c->stats.hist_above;
  }
  UNPROTECT(2);
  return r;
}

/* A bulk call with statistics: one call of the C library. `request` is a list with `summary`
   (logical), `limits` (numeric) and `histogram` (numeric low, high, bins, or NULL). The payload
   is: outputs, status, one statistics list for each result column. */
SEXP C_call_batch_stats(SEXP function, SEXP inputs, SEXP rows_in, SEXP first_in, SEXP request) {
  if (TYPEOF(function) != INTSXP || XLENGTH(function) != 1 || TYPEOF(inputs) != VECSXP ||
      TYPEOF(rows_in) != REALSXP || XLENGTH(rows_in) != 1 || TYPEOF(first_in) != REALSXP ||
      XLENGTH(first_in) != 1 || TYPEOF(request) != VECSXP)
    return bad_argument();
  const int32_t shape = rm_unitsglue_bulk_shape((uint32_t)INTEGER(function)[0]);
  size_t rows = (size_t)REAL(rows_in)[0];
  size_t n_in = (size_t)XLENGTH(inputs);
  if (shape < 0 || n_in != (size_t)(shape & 255) || n_in > 8) return bad_argument();
  size_t n_out = (size_t)(shape >> 8);
  if (n_out > 8) return bad_argument();
  SEXP want = list_get(request, "summary");
  SEXP lim = list_get(request, "limits");
  SEXP hist = list_get(request, "histogram");
  if (TYPEOF(lim) == REALSXP && XLENGTH(lim) > MAX_LIMITS) return bad_argument();
  if (TYPEOF(hist) == REALSXP && (XLENGTH(hist) != 3 || REAL(hist)[2] < 1 || REAL(hist)[2] > MAX_BINS))
    return bad_argument();
  const double *in_ptr[8];
  size_t in_len[8];
  double *out_ptr[8];
  for (size_t i = 0; i < n_in; i++) {
    SEXP col = VECTOR_ELT(inputs, (R_xlen_t)i);
    if (TYPEOF(col) != REALSXP) return bad_argument();
    in_ptr[i] = REAL(col);
    in_len[i] = (size_t)XLENGTH(col);
  }
  ColumnStats cols[8];
  RmUnitsglueStats *stat_ptr[8];
  for (size_t j = 0; j < n_out; j++) {
    ColumnStats *c = &cols[j];
    memset(c, 0, sizeof *c);
    c->has_summary = TYPEOF(want) == LGLSXP && XLENGTH(want) == 1 && LOGICAL(want)[0] == 1;
    if (c->has_summary) rm_unitsglue_summary_init(&c->summary);
    if (TYPEOF(lim) == REALSXP) {
      c->nlimits = (size_t)XLENGTH(lim);
      for (size_t i = 0; i < c->nlimits; i++) c->limits[i].limit = REAL(lim)[i];
    }
    double low = 0, high = 0;
    if (TYPEOF(hist) == REALSXP) {
      low = REAL(hist)[0];
      high = REAL(hist)[1];
      c->bins = (size_t)REAL(hist)[2];
    }
    column_link(c, low, high, 0, 0);
    stat_ptr[j] = &c->stats;
  }
  SEXP outs = PROTECT(allocVector(VECSXP, (R_xlen_t)n_out));
  for (size_t j = 0; j < n_out; j++) {
    SEXP col = allocVector(REALSXP, (R_xlen_t)rows);
    SET_VECTOR_ELT(outs, (R_xlen_t)j, col);
    out_ptr[j] = REAL(col);
  }
  SEXP status = PROTECT(allocVector(INTSXP, (R_xlen_t)rows));
  int32_t c = rm_unitsglue_call_batch_stats((uint32_t)INTEGER(function)[0], rows,
                                            (uint64_t)REAL(first_in)[0], in_ptr, in_len, out_ptr,
                                            INTEGER(status), stat_ptr);
  SEXP payload = PROTECT(allocVector(VECSXP, 3));
  SET_VECTOR_ELT(payload, 0, outs);
  SET_VECTOR_ELT(payload, 1, status);
  if (c == 0) {
    SEXP all = allocVector(VECSXP, (R_xlen_t)n_out);
    SET_VECTOR_ELT(payload, 2, all);
    for (size_t j = 0; j < n_out; j++) SET_VECTOR_ELT(all, (R_xlen_t)j, column_export(&cols[j]));
  }
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  SEXP res = make_result(c < 0 ? RM_UNITSGLUE_INVALID_INPUT : c, &d, c < 0 ? R_NilValue : payload);
  UNPROTECT(3);
  return res;
}

/* Merges the statistics list `other` into `into` (both from column_export); returns the merge. */
SEXP C_stats_merge(SEXP into, SEXP other) {
  if (TYPEOF(into) != VECSXP || TYPEOF(other) != VECSXP) return bad_argument();
  ColumnStats a, b;
  if (!column_import(&a, into) || !column_import(&b, other)) return bad_argument();
  int32_t c = rm_unitsglue_stats_merge(&a.stats, &b.stats);
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  SEXP payload = PROTECT(c == 0 ? column_export(&a) : R_NilValue);
  SEXP res = make_result(c < 0 ? RM_UNITSGLUE_INVALID_INPUT : c, &d, payload);
  UNPROTECT(1);
  return res;
}

/* The id of a bulk function from its name, or -1. */
SEXP C_bulk_find(SEXP name) {
  const uint8_t *p;
  size_t n;
  if (!get_text(name, &p, &n)) return bad_argument();
  int32_t id = rm_unitsglue_bulk_find(p, n);
  SEXP v = PROTECT(allocVector(INTSXP, 2));
  INTEGER(v)[0] = id;
  INTEGER(v)[1] = id < 0 ? -1 : rm_unitsglue_bulk_shape((uint32_t)id);
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  SEXP res = make_result(0, &d, v);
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

/* The result of a measured conversion is one vector: n values, then n standard deviations. */
static SEXP measured_loop(SEXP value, SEXP dev, const RmUnitsglueUnit *a, const RmUnitsglueUnit *b,
                          const uint8_t *f, size_t fn, const uint8_t *t, size_t tn) {
  if (TYPEOF(value) != REALSXP || TYPEOF(dev) != REALSXP || XLENGTH(dev) != XLENGTH(value))
    return bad_argument();
  R_xlen_t n = XLENGTH(value);
  SEXP out = PROTECT(allocVector(REALSXP, 2 * n));
  RmUnitsglueErrorDetail d;
  memset(&d, 0, sizeof d);
  int32_t c = 0;
  for (R_xlen_t i = 0; i < n && c == 0; i++) {
    rm_measured m;
    memset(&d, 0, sizeof d);
    if (a != NULL)
      c = rm_unitsglue_convert_u(REAL(value)[i], REAL(dev)[i], a, b, &m, &d);
    else
      c = rm_unitsglue_convert_text_u(REAL(value)[i], REAL(dev)[i], f, fn, t, tn, &m, &d);
    REAL(out)[i] = m.value;
    REAL(out)[n + i] = m.std_dev;
  }
  SEXP res = make_result(c, &d, c == 0 ? out : R_NilValue);
  UNPROTECT(1);
  return res;
}

SEXP C_convert_u(SEXP value, SEXP dev, SEXP from, SEXP to) {
  RmUnitsglueUnit a, b;
  if (!get_unit(from, &a) || !get_unit(to, &b)) return bad_argument();
  return measured_loop(value, dev, &a, &b, NULL, 0, NULL, 0);
}

SEXP C_convert_text_u(SEXP value, SEXP dev, SEXP from, SEXP to) {
  const uint8_t *f, *t;
  size_t fn, tn;
  if (!get_text(from, &f, &fn) || !get_text(to, &t, &tn)) return bad_argument();
  return measured_loop(value, dev, NULL, NULL, f, fn, t, tn);
}

/* Exact fractions cross as the text "num/den" (a 128-bit integer has no R type). */
typedef unsigned __int128 u128;

static int parse_i128(const char *s, size_t n, RmUnitsglueI128 *out) {
  size_t i = 0;
  int neg = 0;
  if (i < n && (s[i] == '-' || s[i] == '+')) neg = s[i++] == '-';
  if (i >= n) return 0;
  u128 v = 0;
  const u128 limit = ((u128)1) << 127;
  for (; i < n; i++) {
    if (s[i] < '0' || s[i] > '9') return 0;
    u128 d = (u128)(s[i] - '0');
    if (v > (limit - d) / 10) return 0;
    v = v * 10 + d;
  }
  if (!neg && v >= limit) return 0;
  u128 bits = neg ? (~v + 1) : v;
  out->lo = (uint64_t)bits;
  out->hi = (int64_t)(uint64_t)(bits >> 64);
  return 1;
}

static int parse_rational(SEXP x, RmUnitsglueRational *r) {
  if (TYPEOF(x) != STRSXP || XLENGTH(x) != 1 || STRING_ELT(x, 0) == NA_STRING) return 0;
  const char *s = CHAR(STRING_ELT(x, 0));
  const char *slash = strchr(s, '/');
  size_t n = strlen(s);
  if (slash == NULL) {
    if (!parse_i128(s, n, &r->num)) return 0;
    r->den.lo = 1;
    r->den.hi = 0;
    return 1;
  }
  return parse_i128(s, (size_t)(slash - s), &r->num) && parse_i128(slash + 1, n - (size_t)(slash - s) - 1, &r->den);
}

static size_t format_i128(RmUnitsglueI128 v, char *buf) {
  u128 bits = ((u128)(uint64_t)v.hi << 64) | v.lo;
  int neg = v.hi < 0;
  u128 mag = neg ? (~bits + 1) : bits;
  char tmp[48];
  size_t k = 0, n = 0;
  do {
    tmp[k++] = (char)('0' + (int)(mag % 10));
    mag /= 10;
  } while (mag != 0);
  if (neg) buf[n++] = '-';
  while (k > 0) buf[n++] = tmp[--k];
  buf[n] = '\0';
  return n;
}

static SEXP rational_text(const RmUnitsglueRational *r) {
  char a[48], b[48], all[100];
  format_i128(r->num, a);
  format_i128(r->den, b);
  snprintf(all, sizeof all, "%s/%s", a, b);
  return mkString(all);
}

SEXP C_convert_exact(SEXP value, SEXP from, SEXP to) {
  RmUnitsglueUnit a, b;
  RmUnitsglueRational v, out;
  if (!get_unit(from, &a) || !get_unit(to, &b) || !parse_rational(value, &v)) return bad_argument();
  RmUnitsglueErrorDetail d;
  memset(&out, 0, sizeof out);
  memset(&d, 0, sizeof d);
  int32_t c = rm_unitsglue_convert_exact(&v, &a, &b, &out, &d);
  return make_result(c, &d, c == 0 ? rational_text(&out) : R_NilValue);
}

static SEXP argument_list(const RmUnitsglueArgument *a) {
  const char *nm[8] = {"krate", "function", "variant", "name", "stated", "expression", "role", "unit"};
  SEXP v = PROTECT(allocVector(VECSXP, 8));
  SEXP names = PROTECT(allocVector(STRSXP, 8));
  for (int i = 0; i < 8; i++) SET_STRING_ELT(names, i, mkChar(nm[i]));
  setAttrib(v, R_NamesSymbol, names);
  const RmUnitsglueText *t[6] = {&a->krate, &a->function, &a->variant, &a->name, &a->stated, &a->expression};
  for (int i = 0; i < 6; i++) SET_VECTOR_ELT(v, i, text_text(t[i]->ptr, t[i]->len));
  SET_VECTOR_ELT(v, 6, mkString(a->role == 0 ? "input" : "output"));
  SET_VECTOR_ELT(v, 7, unit_raw(&a->unit));
  UNPROTECT(2);
  return v;
}

#define ARGUMENT_CAP 256

SEXP C_arguments(SEXP krate, SEXP function, SEXP variant) {
  const uint8_t *k, *f, *va;
  size_t kn, fn, vn;
  if (!get_text(krate, &k, &kn) || !get_text(function, &f, &fn) || !get_text(variant, &va, &vn))
    return bad_argument();
  RmUnitsglueArgument rows[ARGUMENT_CAP];
  size_t count = 0;
  RmUnitsglueErrorDetail d;
  memset(rows, 0, sizeof rows);
  memset(&d, 0, sizeof d);
  int32_t c = rm_unitsglue_arguments(k, kn, f, fn, va, vn, rows, ARGUMENT_CAP, &count, &d);
  if (c != 0) return make_result(c, &d, R_NilValue);
  SEXP list = PROTECT(allocVector(VECSXP, (R_xlen_t)count));
  for (size_t i = 0; i < count; i++) SET_VECTOR_ELT(list, (R_xlen_t)i, argument_list(&rows[i]));
  SEXP res = make_result(c, &d, list);
  UNPROTECT(1);
  return res;
}

SEXP C_find_argument(SEXP krate, SEXP function, SEXP variant, SEXP name) {
  const uint8_t *k, *f, *va, *nm;
  size_t kn, fn, vn, nn;
  if (!get_text(krate, &k, &kn) || !get_text(function, &f, &fn) || !get_text(variant, &va, &vn) ||
      !get_text(name, &nm, &nn))
    return bad_argument();
  RmUnitsglueArgument out;
  RmUnitsglueErrorDetail d;
  memset(&out, 0, sizeof out);
  memset(&d, 0, sizeof d);
  int32_t c = rm_unitsglue_find_argument(k, kn, f, fn, va, vn, nm, nn, &out, &d);
  if (c != 0) return make_result(c, &d, R_NilValue);
  SEXP v = PROTECT(argument_list(&out));
  SEXP res = make_result(c, &d, v);
  UNPROTECT(1);
  return res;
}

/* Only the unit of the argument row is used: the text fields stay empty. */
SEXP C_check_argument(SEXP argument, SEXP unit) {
  RmUnitsglueArgument row;
  RmUnitsglueUnit u;
  memset(&row, 0, sizeof row);
  if (!get_unit(argument, &row.unit) || !get_unit(unit, &u)) return bad_argument();
  RmUnitsglueConversion out;
  RmUnitsglueErrorDetail d;
  memset(&out, 0, sizeof out);
  memset(&d, 0, sizeof d);
  int32_t c = rm_unitsglue_check_argument(&row, &u, &out, &d);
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

/* Convert heterogeneous unit texts in one C call, retaining row statuses and the summary. */
SEXP C_convert_table(SEXP values, SEXP from, SEXP to) {
  const uint8_t *target;
  size_t target_len;
  if (TYPEOF(values) != REALSXP || TYPEOF(from) != STRSXP ||
      XLENGTH(values) != XLENGTH(from) || !get_text(to, &target, &target_len)) return bad_argument();
  size_t rows = (size_t)XLENGTH(values);
  const uint8_t **texts = (const uint8_t **)R_alloc(rows + 1, sizeof(*texts));
  size_t *lens = (size_t *)R_alloc(rows + 1, sizeof(*lens));
  for (size_t i = 0; i < rows; ++i) {
    SEXP text = STRING_ELT(from, (R_xlen_t)i);
    if (text == NA_STRING) return bad_argument();
    texts[i] = (const uint8_t *)CHAR(text);
    lens[i] = strlen((const char *)texts[i]);
  }
  SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)rows));
  SEXP status = PROTECT(allocVector(INTSXP, (R_xlen_t)rows));
  RmUnitsglueTableSummary summary = {0};
  RmUnitsglueErrorDetail detail = {0};
  int32_t code = rm_unitsglue_convert_table(REAL(values), rows, texts, lens, target, target_len,
                                          REAL(out), INTEGER(status), &summary, &detail);
  SEXP payload = PROTECT(allocVector(VECSXP, 7));
  SEXP names = PROTECT(allocVector(STRSXP, 7));
  const char *fields[] = {"values", "status", "converted", "failed", "first_failed", "dimension", "has_first_failed"};
  for (int i = 0; i < 7; ++i) SET_STRING_ELT(names, i, mkChar(fields[i]));
  setAttrib(payload, R_NamesSymbol, names);
  SET_VECTOR_ELT(payload, 0, out);
  SET_VECTOR_ELT(payload, 1, status);
  SET_VECTOR_ELT(payload, 2, ScalarReal((double)summary.converted));
  SET_VECTOR_ELT(payload, 3, ScalarReal((double)summary.failed));
  SET_VECTOR_ELT(payload, 4, ScalarReal(summary.has_first_failed ? (double)summary.first_failed : NA_REAL));
  SEXP dimension = PROTECT(allocVector(INTSXP, 7));
  for (int i = 0; i < 7; ++i) INTEGER(dimension)[i] = summary.dimension[i];
  SET_VECTOR_ELT(payload, 5, dimension);
  SET_VECTOR_ELT(payload, 6, ScalarLogical(summary.has_first_failed));
  SEXP result = make_result(code, &detail, code == 0 ? payload : R_NilValue);
  UNPROTECT(5);
  return result;
}

static const R_CallMethodDef calls[] = {
    {"C_convert_table", (DL_FUNC)&C_convert_table, 3},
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
    {"C_call_batch", (DL_FUNC)&C_call_batch, 3},
    {"C_bulk_find", (DL_FUNC)&C_bulk_find, 1},
    {"C_call_batch_stats", (DL_FUNC)&C_call_batch_stats, 5},
    {"C_stats_merge", (DL_FUNC)&C_stats_merge, 2},
    {"C_convert_text", (DL_FUNC)&C_convert_text, 3},
    {"C_convert_u", (DL_FUNC)&C_convert_u, 4},
    {"C_convert_text_u", (DL_FUNC)&C_convert_text_u, 4},
    {"C_convert_exact", (DL_FUNC)&C_convert_exact, 3},
    {"C_arguments", (DL_FUNC)&C_arguments, 3},
    {"C_find_argument", (DL_FUNC)&C_find_argument, 4},
    {"C_check_argument", (DL_FUNC)&C_check_argument, 2},
    {"C_format_base", (DL_FUNC)&C_format_base, 1},
    {"C_symbol_of", (DL_FUNC)&C_symbol_of, 1},
    {"C_error_kind_name", (DL_FUNC)&C_error_kind_name, 1},
    {"C_version", (DL_FUNC)&C_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathunitsglue(DllInfo *info) {
  R_registerRoutines(info, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(info, FALSE);
}
