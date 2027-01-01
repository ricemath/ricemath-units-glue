/* Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_unitsglue.h"
#include "ricemath_unitsglue_uncertain.h"
typedef struct { char *texts[32]; size_t count; mxArray **error; } Context;
typedef mxArray *(*Caller)(Context *, const mxArray **, const mwIndex *);
typedef struct { const char *name; int nargs; int whole; Caller wide; Caller narrow; } Entry;
static void require(int yes, const char *message) { if (!yes) { mexErrMsgIdAndTxt("ricemath:unitsglue:invalid_input", "%s", message); } }
static char *read_text(Context *ctx, const mxArray *a) { require(mxIsChar(a) && mxGetM(a) <= 1, "Expected a text row");
    require(ctx->count < 32, "Too many text fields");
    char *s = mxArrayToString(a);
    require(s != NULL, "Cannot encode text");
    for (size_t j = 0; j < mxGetNumberOfElements(a); ++j) {
        require(mxGetChars(a)[j] != 0, "Text must not contain NUL"); }
    ctx->texts[ctx->count++] = s;
    return s; }
static const mxArray *field(const mxArray *a, mwIndex i, const char *name) { require(mxIsStruct(a), "Expected a C field struct");
    const mxArray *v = mxGetField(a, i, name);
    require(v != NULL, "Missing C struct field");
    return v; }
static mxArray *string(const uint8_t *ptr, size_t len) { char *s = mxMalloc(len + 1);
    memcpy(s, ptr, len); s[len] = '\0';
    mxArray *a = mxCreateString(s); mxFree(s); return a; }
static void leaf(const mxArray *a, mwIndex i, void *v, mxClassID cls) { require(mxIsNumeric(a) && !mxIsComplex(a) && !mxIsSparse(a) &&
            (size_t)i < mxGetNumberOfElements(a), "Expected a full real numeric array");
    if (mxGetClassID(a) == cls) {
        memcpy(v, (const char *)mxGetData(a) + (size_t)i * mxGetElementSize(a), mxGetElementSize(a)); } else {
        require(mxIsDouble(a) || mxIsSingle(a), "Integer fields require their exact C class");
        double d = mxIsDouble(a) ? ((const double *)mxGetData(a))[i] :
                                  (double)((const float *)mxGetData(a))[i];
        if (cls == mxINT32_CLASS) {
            require(isfinite(d) && d >= INT32_MIN && d <= INT32_MAX && trunc(d) == d,
                    "Expected an int32 exponent");
            int32_t n = (int32_t)d; memcpy(v, &n, sizeof(n)); } else if (cls == mxSINGLE_CLASS) {
            float n = (float)d; memcpy(v, &n, sizeof(n)); } else {
            require(cls == mxDOUBLE_CLASS, "Integer limbs require int64 or uint64");
            memcpy(v, &d, sizeof(d));
        } } }
static int finish(Context *ctx, int32_t code, const RmUnitsglueErrorDetail *detail) {
    for (size_t j = 0; j < ctx->count; ++j) { mxFree(ctx->texts[j]); }
    ctx->count = 0;
    if (code == 0) { return 0; }
    const char *names[] = {"status", "kind_name", "position", "field", "reason"};
    mxArray *err = mxCreateStructMatrix(1, 1, 5, names);
    mxSetField(err, 0, "status", mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL));
    memcpy(mxGetData(mxGetField(err, 0, "status")), &code, sizeof(code));
    mxSetField(err, 0, "kind_name", mxCreateString(rm_unitsglue_error_kind_name(code)));
    int32_t position = code / 256 - 1;
    mxSetField(err, 0, "position", mxCreateDoubleScalar((double)position));
    mxSetField(err, 0, "field", mxCreateString(detail->field));
    mxSetField(err, 0, "reason", mxCreateString(detail->reason));
    const char *numeric[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    const double floats[] = {detail->expected_value, detail->found_value};
    for (unsigned j = 0; j < 5; ++j) {
        if ((detail->set & (1u << j)) != 0) {
            mxAddField(err, numeric[j]);
            mxArray *v = mxCreateNumericMatrix(1, 1, j < 3 ? mxUINT64_CLASS : mxDOUBLE_CLASS, mxREAL);
            if (j < 3) { memcpy(mxGetData(v), &integers[j], sizeof(uint64_t)); }
            else { memcpy(mxGetData(v), &floats[j - 3], sizeof(double)); }
            mxSetField(err, 0, numeric[j], v);
        }
    }
    *ctx->error = err; return 1;
}
static size_t read_capacity(const mxArray *a) {
    require(mxIsDouble(a) && !mxIsComplex(a) && !mxIsSparse(a) &&
            mxGetNumberOfElements(a) == 1, "Expected a scalar double capacity");
    double d = mxGetScalar(a);
    require(isfinite(d) && d >= 0 && d < (double)SIZE_MAX && trunc(d) == d,
            "Expected a nonnegative integral capacity");
    return (size_t)d;
}
#include "ricemath_unitsglue_mex_table.h"
static int narrow(const mxArray *a) { if (mxIsSingle(a)) { return 1; }
    if (mxIsStruct(a) && mxGetNumberOfElements(a) > 0) {
        for (int j = 0; j < mxGetNumberOfFields(a); ++j) {
            const mxArray *v = mxGetFieldByNumber(a, 0, j);
            if (v != NULL && narrow(v)) { return 1; }
        } }
    return 0; }
static mwSize extent(const mxArray *a, mwSize d) { if (mxIsChar(a)) { return 1; }
    return d < mxGetNumberOfDimensions(a) ? mxGetDimensions(a)[d] : 1; }
static mwIndex index_of(const mxArray *a, mwIndex index, const mwSize *shape, mwSize nd) { mwIndex result = 0; mwSize stride = 1;
    for (mwSize d = 0; d < nd; ++d) {
        mwSize size = extent(a, d);
        result += (size == 1 ? 0 : index % shape[d]) * stride;
        stride *= size; index /= shape[d]; }
    return result; }
static mxArray *broadcast(const Entry *entry, const mxArray **a, mxArray **error) { mwSize nd = 2; int single = 0;
    for (int j = 0; j < entry->nargs; ++j) {
        if (mxGetNumberOfDimensions(a[j]) > nd) { nd = mxGetNumberOfDimensions(a[j]); }
        single = single || narrow(a[j]); }
    mwSize *shape = mxMalloc((size_t)nd * sizeof(*shape)); mwSize count = 1;
    for (mwSize d = 0; d < nd; ++d) {
        shape[d] = 1;
        for (int j = 0; j < entry->nargs; ++j) {
            mwSize size = extent(a[j], d);
            require(size == 1 || shape[d] == 1 || size == shape[d], "Incompatible array shapes");
            if (size != 1) { shape[d] = size; } }
        count *= shape[d]; }
    if (count == 0) {
        mxArray *empty = mxCreateNumericArray(nd, shape, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
        mxFree(shape); return empty; }
    mxArray *cells = mxCreateCellArray(nd, shape); mxFree(shape);
    Caller caller = single ? entry->narrow : entry->wide;
    for (mwIndex i = 0; i < count; ++i) {
        mwIndex ix[8] = {0}; Context ctx = {{NULL}, 0, error};
        for (int j = 0; j < entry->nargs; ++j) {
            ix[j] = index_of(a[j], i, mxGetDimensions(cells), nd); }
        mxSetCell(cells, i, caller(&ctx, a, ix));
        if (*error != NULL) { mxDestroyArray(cells); return mxCreateDoubleMatrix(0, 0, mxREAL); } }
    return cells; }
static mxArray *batch(const Entry *entry, const mxArray **a, mxArray **error) {
    if (entry->whole) {
        mwIndex ix[8] = {0}; Context ctx = {{NULL}, 0, error};
        return (narrow(a[0]) ? entry->narrow : entry->wide)(&ctx, a, ix);
    }
    return broadcast(entry, a, error); }
static mxArray *convert_text_u(Context *ctx, const mxArray **a, int count) { require(count == 4, "Wrong argument count");
    require(mxIsDouble(a[0]) && mxIsDouble(a[1]) && !mxIsComplex(a[0]) && !mxIsComplex(a[1]) &&
            !mxIsSparse(a[0]) && !mxIsSparse(a[1]) &&
            mxGetNumberOfElements(a[0]) == mxGetNumberOfElements(a[1]), "Expected real double arrays of one size");
    const char *from = read_text(ctx, a[2]);
    const char *to = read_text(ctx, a[3]);
    size_t n = mxGetNumberOfElements(a[0]);
    mxArray *value = mxCreateNumericArray(mxGetNumberOfDimensions(a[0]), mxGetDimensions(a[0]), mxDOUBLE_CLASS, mxREAL);
    mxArray *spread = mxCreateNumericArray(mxGetNumberOfDimensions(a[0]), mxGetDimensions(a[0]), mxDOUBLE_CLASS, mxREAL);
    for (size_t i = 0; i < n; ++i) {
        rm_measured m = {0.0, 0.0};
        RmUnitsglueErrorDetail detail;
        memset(&detail, 0, sizeof(detail));
        int32_t code = rm_unitsglue_convert_text_u(mxGetPr(a[0])[i], mxGetPr(a[1])[i], (const uint8_t *)from, strlen(from),
                                                   (const uint8_t *)to, strlen(to), &m, &detail);
        if (code != 0) {
            mxDestroyArray(value); mxDestroyArray(spread);
            finish(ctx, code, &detail);
            return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxGetPr(value)[i] = m.value;
        mxGetPr(spread)[i] = m.std_dev; }
    (void)finish(ctx, 0, NULL);
    const char *names[] = {"value", "std_dev"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, names);
    mxSetField(result, 0, "value", value);
    mxSetField(result, 0, "std_dev", spread);
    return result; }
static mxArray *call_batch_command(Context *ctx, const mxArray **a, int count) { require(count >= 1, "Expected a function name");
    const char *name = read_text(ctx, a[0]);
    int32_t id = rm_unitsglue_bulk_find((const uint8_t *)name, strlen(name));
    require(id >= 0, "Unknown bulk function");
    int32_t shape = rm_unitsglue_bulk_shape((uint32_t)id);
    size_t n_in = (size_t)(shape & 255);
    size_t n_out = (size_t)(shape >> 8);
    require(n_in <= 8 && n_out <= 8 && (size_t)(count - 1) == n_in, "Wrong number of bulk inputs");
    const double *ins[8] = {NULL};
    size_t lens[8] = {0};
    double *outs[8] = {NULL};
    const mxArray *shaped = NULL; size_t rows = 1;
    for (size_t j = 0; j < n_in; ++j) { const mxArray *c = a[j + 1];
        require(mxIsDouble(c) && !mxIsComplex(c) && !mxIsSparse(c), "Expected full real double arrays");
        ins[j] = mxGetPr(c); lens[j] = mxGetNumberOfElements(c);
        if (lens[j] != 1 && shaped == NULL) { shaped = c; rows = lens[j]; } }
    mwSize nd = shaped != NULL ? mxGetNumberOfDimensions(shaped) : 2;
    mwSize dims[2] = {1, 1};
    const mwSize *shape_dims = shaped != NULL ? mxGetDimensions(shaped) : dims;
    mxArray *result = mxCreateCellMatrix(1, (mwSize)(n_out + 1));
    for (size_t j = 0; j < n_out; ++j) {
        mxArray *column = mxCreateNumericArray(nd, shape_dims, mxDOUBLE_CLASS, mxREAL);
        mxSetCell(result, (mwIndex)j, column); outs[j] = mxGetPr(column); }
    mxArray *status = mxCreateNumericArray(nd, shape_dims, mxINT32_CLASS, mxREAL);
    mxSetCell(result, (mwIndex)n_out, status);
    int32_t code = rm_unitsglue_call_batch((uint32_t)id, rows, ins, lens, outs, (int32_t *)mxGetData(status));
    if (code != 0) { mxDestroyArray(result); finish(ctx, 1, &(RmUnitsglueErrorDetail){0});
        return mxCreateDoubleMatrix(0, 0, mxREAL); }
    finish(ctx, 0, NULL);
    return result; }
/* Statistics of one result column of a bulk call; the library fills the parts that are present. */
#define MAX_LIMITS 16
#define MAX_BINS 512
typedef struct { int has_summary; RmUnitsglueSummary summary; RmUnitsglueLimit limits[MAX_LIMITS]; size_t nlimits;
    uint64_t counts[MAX_BINS]; size_t bins; RmUnitsglueStats stats; } ColumnStats;
static void column_link(ColumnStats *c, double low, double high, double below, double above) {
    memset(&c->stats, 0, sizeof c->stats);
    c->stats.size = sizeof c->stats;
    c->stats.summary = c->has_summary ? &c->summary : NULL;
    c->stats.limits = c->nlimits > 0 ? c->limits : NULL;
    c->stats.limit_count = c->nlimits;
    c->stats.hist_counts = c->bins > 0 ? c->counts : NULL;
    c->stats.hist_bins = c->bins;
    c->stats.hist_low = low; c->stats.hist_high = high;
    c->stats.hist_below = (uint64_t)below; c->stats.hist_above = (uint64_t)above; }
static const double *real_part(const mxArray *a, size_t *count) { require(mxIsDouble(a) && !mxIsComplex(a) && !mxIsSparse(a),
        "Expected a full real double array");
    *count = mxGetNumberOfElements(a); return mxGetPr(a); }
/* Fills a column from a request struct (summary, limits, histogram) with all counts at zero. */
static void column_request(ColumnStats *c, const mxArray *request) { memset(c, 0, sizeof *c);
    const mxArray *sum = mxGetField(request, 0, "summary");
    c->has_summary = sum != NULL && mxIsLogicalScalarTrue(sum);
    if (c->has_summary) { (void)rm_unitsglue_summary_init(&c->summary); }
    size_t n = 0; const mxArray *lim = mxGetField(request, 0, "limits");
    if (lim != NULL && !mxIsEmpty(lim)) { const double *v = real_part(lim, &n);
        require(n <= MAX_LIMITS, "At most 16 limits");
        for (size_t i = 0; i < n; ++i) { c->limits[i].limit = v[i]; }
        c->nlimits = n; }
    double low = 0;
    double high = 0;
    const mxArray *hist = mxGetField(request, 0, "histogram");
    if (hist != NULL && !mxIsEmpty(hist)) { const double *v = real_part(hist, &n);
        require(n == 3 && v[2] >= 1 && v[2] <= MAX_BINS, "The histogram is [low high bins] with 1 to 512 bins");
        low = v[0]; high = v[1]; c->bins = (size_t)v[2]; }
    column_link(c, low, high, 0, 0); }
static double cell_or_nan(int ok, double v) { return ok ? v : (double)NAN; }
static void set_scalar(mxArray *s, const char *name, double v) { mxSetField(s, 0, name, mxCreateDoubleScalar(v)); }
/* The struct of one column: named fields, plus the raw state that the merge needs. */
static mxArray *column_export(const ColumnStats *c) {
    const char *names[] = {"count", "failed", "mean", "std_dev", "min_row", "min_value", "max_row", "max_value",
                           "limits", "counts", "edges", "state"};
    mxArray *s = mxCreateStructMatrix(1, 1, 12, names);
    mxArray *state = mxCreateNumericMatrix(1, 10, mxUINT64_CLASS, mxREAL);
    if (c->has_summary) { uint64_t row = 0; double x = 0;
        memcpy(mxGetData(state), &c->summary, sizeof c->summary);
        set_scalar(s, "count", (double)rm_unitsglue_summary_count(&c->summary));
        set_scalar(s, "failed", (double)rm_unitsglue_summary_failed(&c->summary));
        int got = rm_unitsglue_summary_mean(&c->summary, &x) == 0;
        set_scalar(s, "mean", cell_or_nan(got, x));
        got = rm_unitsglue_summary_std_dev(&c->summary, &x) == 0;
        set_scalar(s, "std_dev", cell_or_nan(got, x));
        got = rm_unitsglue_summary_min(&c->summary, &row, &x) == 0;
        set_scalar(s, "min_row", cell_or_nan(got, (double)row)); set_scalar(s, "min_value", cell_or_nan(got, x));
        got = rm_unitsglue_summary_max(&c->summary, &row, &x) == 0;
        set_scalar(s, "max_row", cell_or_nan(got, (double)row)); set_scalar(s, "max_value", cell_or_nan(got, x)); }
    mxSetField(s, 0, "state", state);
    mxArray *lim = mxCreateDoubleMatrix((mwSize)c->nlimits, 3, mxREAL);
    for (size_t i = 0; i < c->nlimits; ++i) { double *p = mxGetPr(lim);
        p[i] = c->limits[i].limit; p[c->nlimits + i] = (double)c->limits[i].below;
        p[2 * c->nlimits + i] = (double)c->limits[i].at_or_above; }
    mxSetField(s, 0, "limits", lim);
    mxArray *cnt = mxCreateDoubleMatrix(1, (mwSize)c->bins, mxREAL);
    for (size_t i = 0; i < c->bins; ++i) { mxGetPr(cnt)[i] = (double)c->counts[i]; }
    mxSetField(s, 0, "counts", cnt);
    mxArray *ed = mxCreateDoubleMatrix(1, (mwSize)(c->bins > 0 ? 4 : 0), mxREAL);
    if (c->bins > 0) { double *p = mxGetPr(ed); p[0] = c->stats.hist_low; p[1] = c->stats.hist_high;
        p[2] = (double)c->stats.hist_below; p[3] = (double)c->stats.hist_above; }
    mxSetField(s, 0, "edges", ed);
    return s; }
/* Rebuilds a column from the struct that column_export made. */
static void column_import(ColumnStats *c, const mxArray *s) { require(mxIsStruct(s), "Expected a statistics struct");
    memset(c, 0, sizeof *c);
    const mxArray *state = mxGetField(s, 0, "state");
    const mxArray *lim = mxGetField(s, 0, "limits");
    const mxArray *cnt = mxGetField(s, 0, "counts");
    const mxArray *ed = mxGetField(s, 0, "edges");
    require(state != NULL && lim != NULL && cnt != NULL && ed != NULL, "Expected a statistics struct");
    c->has_summary = mxGetClassID(state) == mxUINT64_CLASS && mxGetNumberOfElements(state) == 10 &&
        !mxIsEmpty(mxGetField(s, 0, "count"));
    if (c->has_summary) { memcpy(&c->summary, mxGetData(state), sizeof c->summary); }
    size_t n = 0; const double *v = real_part(lim, &n); n /= 3;
    require(n <= MAX_LIMITS, "At most 16 limits");
    for (size_t i = 0; i < n; ++i) { c->limits[i].limit = v[i]; c->limits[i].below = (uint64_t)v[n + i];
        c->limits[i].at_or_above = (uint64_t)v[2 * n + i]; }
    c->nlimits = n;
    double low = 0;
    double high = 0;
    double below = 0;
    double above = 0;
    const double *k = real_part(cnt, &n);
    require(n <= MAX_BINS, "At most 512 bins");
    for (size_t i = 0; i < n; ++i) { c->counts[i] = (uint64_t)k[i]; }
    c->bins = n;
    if (n > 0) { size_t m = 0; const double *e = real_part(ed, &m); require(m == 4, "Expected four histogram edges");
        low = e[0]; high = e[1]; below = e[2]; above = e[3]; }
    column_link(c, low, high, below, above); }
/* call_batch_stats(name, request, inputs...) gives {results..., status, statistics}. */
static mxArray *call_batch_stats_command(Context *ctx, const mxArray **a, int count) { require(count >= 3, "Expected a function name and a request");
    const char *name = read_text(ctx, a[0]);
    int32_t id = rm_unitsglue_bulk_find((const uint8_t *)name, strlen(name));
    require(id >= 0, "Unknown bulk function");
    int32_t shape = rm_unitsglue_bulk_shape((uint32_t)id);
    size_t n_in = (size_t)(shape & 255);
    size_t n_out = (size_t)(shape >> 8);
    require(n_in <= 8 && n_out <= 8 && (size_t)(count - 3) == n_in, "Wrong number of bulk inputs");
    require(mxIsStruct(a[1]) && mxIsDouble(a[2]) && mxGetNumberOfElements(a[2]) == 1, "Expected a request and a first row");
    const double *ins[8] = {NULL};
    size_t lens[8] = {0};
    double *outs[8] = {NULL};
    const mxArray *shaped = NULL; size_t rows = 1;
    for (size_t j = 0; j < n_in; ++j) { const mxArray *c = a[j + 3];
        require(mxIsDouble(c) && !mxIsComplex(c) && !mxIsSparse(c), "Expected full real double arrays");
        ins[j] = mxGetPr(c); lens[j] = mxGetNumberOfElements(c);
        if (lens[j] != 1 && shaped == NULL) { shaped = c; rows = lens[j]; } }
    mwSize nd = shaped != NULL ? mxGetNumberOfDimensions(shaped) : 2;
    mwSize dims[2] = {1, 1};
    const mwSize *shape_dims = shaped != NULL ? mxGetDimensions(shaped) : dims;
    ColumnStats cols[8]; RmUnitsglueStats *stat_ptr[8] = {NULL};
    for (size_t j = 0; j < n_out; ++j) { column_request(&cols[j], a[1]); stat_ptr[j] = &cols[j].stats; }
    mxArray *result = mxCreateCellMatrix(1, (mwSize)(n_out + 2));
    for (size_t j = 0; j < n_out; ++j) {
        mxArray *column = mxCreateNumericArray(nd, shape_dims, mxDOUBLE_CLASS, mxREAL);
        mxSetCell(result, (mwIndex)j, column); outs[j] = mxGetPr(column); }
    mxArray *status = mxCreateNumericArray(nd, shape_dims, mxINT32_CLASS, mxREAL);
    mxSetCell(result, (mwIndex)n_out, status);
    int32_t code = rm_unitsglue_call_batch_stats((uint32_t)id, rows, (uint64_t)mxGetScalar(a[2]), ins, lens, outs,
                                                 (int32_t *)mxGetData(status), stat_ptr);
    if (code != 0) { mxDestroyArray(result); finish(ctx, 1, &(RmUnitsglueErrorDetail){0});
        return mxCreateDoubleMatrix(0, 0, mxREAL); }
    mxArray *all = mxCreateCellMatrix(1, (mwSize)n_out);
    for (size_t j = 0; j < n_out; ++j) { mxSetCell(all, (mwIndex)j, column_export(&cols[j])); }
    mxSetCell(result, (mwIndex)(n_out + 1), all);
    finish(ctx, 0, NULL);
    return result; }
/* stats_merge(into, other) gives the merged statistics struct of one column. */
static mxArray *stats_merge_command(Context *ctx, const mxArray **a, int count) { require(count == 2, "Expected two statistics");
    ColumnStats into;
    ColumnStats other;
    column_import(&into, a[0]); column_import(&other, a[1]);
    int32_t code = rm_unitsglue_stats_merge(&into.stats, &other.stats);
    if (code != 0) { finish(ctx, 1, &(RmUnitsglueErrorDetail){0}); return mxCreateDoubleMatrix(0, 0, mxREAL); }
    finish(ctx, 0, NULL);
    return column_export(&into); }
/* A heterogeneous unit column; the C call supplies row failures and table counts. */
static mxArray *convert_table_command(Context *ctx, const mxArray **a, int count) {
    require(count == 3, "Expected values, source unit texts and target unit text");
    require(mxIsDouble(a[0]) && !mxIsComplex(a[0]) && !mxIsSparse(a[0]), "Expected full real double values");
    size_t rows = mxGetNumberOfElements(a[0]);
    require(mxIsCell(a[1]) && mxGetNumberOfElements(a[1]) == rows, "Expected one unit text per value");
    char *target = read_text(ctx, a[2]);
    uint8_t **texts = (uint8_t **)mxMalloc((rows + 1) * sizeof(*texts));
    size_t *lens = mxMalloc((rows + 1) * sizeof(*lens));
    for (size_t i = 0; i < rows; ++i) {
        const mxArray *text = mxGetCell(a[1], (mwIndex)i);
        require(text != NULL && mxIsChar(text) && mxGetM(text) <= 1, "Expected a unit text row");
        Context item = {{NULL}, 0, ctx->error};
        texts[i] = (uint8_t *)read_text(&item, text);
        lens[i] = strlen((const char *)texts[i]);
    }
    const char *fields[] = {"values", "status", "converted", "failed", "first_failed", "dimension"};
    mxArray *result = mxCreateStructMatrix(1, 1, 6, fields);
    mwSize nd = mxGetNumberOfDimensions(a[0]);
    const mwSize *dims = mxGetDimensions(a[0]);
    mxArray *values = mxCreateNumericArray(nd, dims, mxDOUBLE_CLASS, mxREAL);
    mxArray *status = mxCreateNumericArray(nd, dims, mxINT32_CLASS, mxREAL);
    RmUnitsglueTableSummary summary = {0};
    RmUnitsglueErrorDetail detail = {0};
    int32_t code = rm_unitsglue_convert_table(mxGetData(a[0]), rows, (const uint8_t *const *)texts, lens,
        (const uint8_t *)target, strlen(target), mxGetData(values), mxGetData(status), &summary, &detail);
    for (size_t i = 0; i < rows; ++i) { mxFree(texts[i]); }
    mxFree((void *)texts); mxFree(lens);
    mxSetField(result, 0, "values", values);
    mxSetField(result, 0, "status", status);
    mxSetField(result, 0, "converted", mxCreateDoubleScalar((double)summary.converted));
    mxSetField(result, 0, "failed", mxCreateDoubleScalar((double)summary.failed));
    mxSetField(result, 0, "first_failed", mxCreateDoubleScalar(summary.has_first_failed ? (double)summary.first_failed : mxGetNaN()));
    mxArray *dimension = mxCreateNumericMatrix(1, 7, mxINT32_CLASS, mxREAL);
    memcpy(mxGetData(dimension), summary.dimension, sizeof(summary.dimension));
    mxSetField(result, 0, "dimension", dimension);
    finish(ctx, code, &detail);
    return result;
}
static mxArray *functions_list(int nrhs) {
    require(nrhs == 1, "functions takes no inputs");
    mxArray *out = mxCreateCellMatrix(1, (mwSize)(sizeof(entries) / sizeof(entries[0])));
    for (mwIndex j = 0; j < (mwIndex)(sizeof(entries) / sizeof(entries[0])); ++j) {
        mxSetCell(out, j, mxCreateString(entries[j].name)); }
    return out; }
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) { require(nlhs <= 2 && nrhs >= 1, "Expected a command and at most two outputs");
    mxArray *err = NULL; mxArray **error = &err;
    Context ctx = {{NULL}, 0, error}; char *name = read_text(&ctx, prhs[0]); mxArray *out = NULL;
    if (strcmp(name, "convert_table") == 0) {
        Context inner = {{NULL}, 0, error};
        out = convert_table_command(&inner, prhs + 1, nrhs - 1); } else if (strcmp(name, "version") == 0) {
        require(nrhs == 1, "version takes no inputs"); out = mxCreateString(rm_unitsglue_version()); } else if (strcmp(name, "convert_text_u") == 0) {
        Context inner = {{NULL}, 0, error};
        out = convert_text_u(&inner, prhs + 1, nrhs - 1); } else if (strcmp(name, "call_batch") == 0) {
        Context inner = {{NULL}, 0, error};
        out = call_batch_command(&inner, prhs + 1, nrhs - 1); } else if (strcmp(name, "call_batch_stats") == 0) {
        Context inner = {{NULL}, 0, error};
        out = call_batch_stats_command(&inner, prhs + 1, nrhs - 1); } else if (strcmp(name, "stats_merge") == 0) {
        Context inner = {{NULL}, 0, error};
        out = stats_merge_command(&inner, prhs + 1, nrhs - 1); } else if (strcmp(name, "functions") == 0) {
        out = functions_list(nrhs); } else {
        for (size_t j = 0; j < sizeof(entries) / sizeof(entries[0]); ++j) {
            if (strcmp(name, entries[j].name) == 0) {
                require(nrhs - 1 == entries[j].nargs, "Wrong argument count");
                out = batch(&entries[j], prhs + 1, error); break;
            } }
        require(out != NULL, "Unknown gateway command"); }
    mxFree(name);
    if (nlhs >= 1) { plhs[0] = out; } else { mxDestroyArray(out); }
    if (nlhs == 2) { plhs[1] = err != NULL ? err : mxCreateDoubleMatrix(0, 0, mxREAL); }
    else if (err != NULL) { mxDestroyArray(err); mexErrMsgIdAndTxt("ricemath:unitsglue:status", "Use the public call helper"); } }
