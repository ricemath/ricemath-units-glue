/* Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_unitsglue.h"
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
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) { require(nlhs <= 2 && nrhs >= 1, "Expected a command and at most two outputs");
    mxArray *err = NULL; mxArray **error = &err;
    Context ctx = {{NULL}, 0, error}; char *name = read_text(&ctx, prhs[0]); mxArray *out = NULL;
    if (strcmp(name, "version") == 0) {
        require(nrhs == 1, "version takes no inputs"); out = mxCreateString(rm_unitsglue_version()); } else if (strcmp(name, "functions") == 0) {
        require(nrhs == 1, "functions takes no inputs");
        out = mxCreateCellMatrix(1, (mwSize)(sizeof(entries) / sizeof(entries[0])));
        for (mwIndex j = 0; j < (mwIndex)(sizeof(entries) / sizeof(entries[0])); ++j) {
            mxSetCell(out, j, mxCreateString(entries[j].name)); } } else {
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
