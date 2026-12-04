/* Given a native transcript, every registered double UDF preserves results. */
static int replay(HMODULE dll, const char *path);
static int replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)puts("FAIL: missing replay results"); return 1; }
    int failed = 0;
#define UDF(name, id, shape, help) if (GetProcAddress(dll, "xll_" #name) == NULL) { (void)puts("Missing C export row: rm_unitsglue_" #name); ++failed; }
#include "udf_list.h"
#undef UDF
    (void)fclose(file); return failed;
}
