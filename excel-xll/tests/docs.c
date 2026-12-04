/* Given the registered XLL, its documented names and example must agree. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
static int example_number(char *line, size_t capacity, const char *label,
                          const XLOPER12 *value) {
    if (value == NULL || value->xltype != xltypeNum) { return 1; }
    const int n = snprintf(line, capacity, "%s: %.12g", label, value->val.num);
    return n < 0 || (size_t)n >= capacity;
}

static int example_lines(HMODULE dll, char lines[4][128]) {
    union { FARPROC address; XLOPER12 *(WINAPI *call)(double, XLOPER12 *, XLOPER12 *); }
        convert_fn = {GetProcAddress(dll, "xll_convert")};
    union { FARPROC address; XLOPER12 *(WINAPI *call)(XLOPER12 *); }
        factor_fn = {GetProcAddress(dll, "xll_factor_value")};
    union { FARPROC address; XLOPER12 *(WINAPI *call)(XLOPER12 *, double); }
        format_fn = {GetProcAddress(dll, "xll_format_base")},
        root_fn = {GetProcAddress(dll, "xll_root")};
    if (convert_fn.address == NULL || factor_fn.address == NULL ||
        format_fn.address == NULL || root_fn.address == NULL) { return 1; }
    XCHAR foot_buffer[8]; XCHAR metre_buffer[8];
    XLOPER12 foot = text(foot_buffer, "ft");
    XLOPER12 metre = text(metre_buffer, "m");
    if (example_number(lines[0], 128, "3 ft in m", convert_fn.call(3, &foot, &metre)) != 0 ||
        example_number(lines[1], 128, "foot factor", factor_fn.call(&foot)) != 0) { return 1; }
    XLOPER12 exponents[7] = {0};
    const double force[] = {1, 1, -2, 0, 0, 0, 0};
    for (size_t i = 0; i < 7; ++i) { exponents[i].xltype = xltypeNum; exponents[i].val.num = force[i]; }
    XLOPER12 dimension = {0}; dimension.xltype = xltypeMulti;
    dimension.val.array.lparray = exponents;
    dimension.val.array.rows = 1; dimension.val.array.columns = 7;
    const XLOPER12 *base = format_fn.call(&dimension, 64);
    if (base == NULL || base->xltype != xltypeStr || base->val.str == NULL ||
        base->val.str[0] > 80) { return 1; }
    char output[81]; const size_t n = base->val.str[0];
    for (size_t i = 0; i < n; ++i) {
        if (base->val.str[i + 1] > 127) { return 1; }
        output[i] = (char)base->val.str[i + 1];
    }
    output[n] = '\0';
    (void)snprintf(lines[2], 128, "force base: %s", output);
    const XLOPER12 *error = root_fn.call(&metre, 0);
    if (error == NULL || error->xltype != xltypeErr || error->val.err != xlerrNum) { return 1; }
    (void)snprintf(lines[3], 128, "root(m, 0): #NUM!");
    return 0;
}

static int doc_line(FILE *file, char *line, size_t capacity, size_t *line_number) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    ++*line_number;
    const size_t n = strcspn(line, "\r\n");
    if (n == capacity - 1) { return 0; }
    line[n] = '\0'; return 1;
}

static int doc_example(FILE *file, size_t *line_number, const char *const expected[4]) {
    char line[2048];
    for (size_t i = 0; i < 6; ++i) {
        const char *wanted = "```";
        if (i == 0) { wanted = "```text"; }
        else if (i < 5) { wanted = expected[i - 1]; }
        if (doc_line(file, line, sizeof(line), line_number) == 0) {
            (void)printf("FAIL: docs/excel-xll.md after line %llu: expected %s\n",
                         (unsigned long long)*line_number, wanted); return 1;
        }
        if (strcmp(line, wanted) != 0) {
            (void)printf("FAIL: docs/excel-xll.md:%llu\n  document: %s\n  harness:  %s\n",
                         (unsigned long long)*line_number, line, wanted); return 1;
        }
    }
    return 0;
}

static int doc_contents(FILE *file, const char *const expected[4]) {
    static const char *const names[] = {
#define UDF(name, id, shape, help) "| `UNITSGLUE." #id "` |",
#include "udf_list.h"
#undef UDF
    };
    unsigned found[sizeof(names) / sizeof(*names)] = {0};
    char line[2048]; size_t line_number = 0; unsigned examples = 0;
    while (doc_line(file, line, sizeof(line), &line_number) != 0) {
        for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
            if (strncmp(line, names[i], strlen(names[i])) == 0) { ++found[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++examples;
            if (doc_example(file, &line_number, expected) != 0) { return 1; }
        }
    }
    if (ferror(file) != 0 || feof(file) == 0 || examples != 1) {
        (void)puts("FAIL: docs/excel-xll.md: unreadable or missing/duplicate example marker"); return 1;
    }
    for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
        if (found[i] != 1) {
            (void)printf("FAIL: docs/excel-xll.md: expected one function row %s\n", names[i]); return 1;
        }
    }
    return 0;
}

static int documentation(HMODULE dll) {
    char lines[4][128];
    if (example_lines(dll, lines) != 0) { (void)puts("FAIL: XLL documentation example calls"); return 1; }
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)puts("FAIL: missing docs/excel-xll.md"); return 1; }
    const char *const expected[] = {lines[0], lines[1], lines[2], lines[3]};
    const int failed = doc_contents(file, expected);
    (void)fclose(file);
    return failed;
}
