#include "ricemath_unitsglue.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static int checked(int32_t code)
{
    if (code != RM_UNITSGLUE_OK) {
        (void)fprintf(stderr, "unexpected error: %s\n", rm_unitsglue_error_kind_name(code));
        return 0;
    }
    return 1;
}

int main(void)
{
    RmUnitsglueUnit foot = {0};
    RmUnitsglueUnit metre = {0};
    RmUnitsglueUnit force = {0};
    RmUnitsglueUnit area = {0};
    RmUnitsglueErrorDetail detail = {0};
    double value = 0.0;
    float value_f32 = 0.0F;
    int32_t code = 0;

    if (!checked(rm_unitsglue_find_unit((const uint8_t *)"ft", 2, &foot, &detail))) {
        return EXIT_FAILURE;
    }
    (void)printf("foot factor: %.15g\n", foot.value);
    if (!checked(rm_unitsglue_parse_unit((const uint8_t *)"kg*m/s^2", 8, &force, &detail))) {
        return EXIT_FAILURE;
    }
    (void)printf("force factor: %.15g\n", force.value);
    if (!checked(rm_unitsglue_power(&foot, 2, &area, &detail))) {
        return EXIT_FAILURE;
    }
    (void)printf("square foot factor: %.15g\n", area.value);
    if (!checked(rm_unitsglue_find_unit((const uint8_t *)"m", 1, &metre, &detail)) ||
        !checked(rm_unitsglue_convert(3.0, &foot, &metre, &value, &detail))) {
        return EXIT_FAILURE;
    }
    (void)printf("3 ft in m: %.15g\n", value);
    if (!checked(rm_unitsglue_convert_text_f32(32.0F, (const uint8_t *)"degF", 4,
                                              (const uint8_t *)"degC", 4, &value_f32, &detail))) {
        return EXIT_FAILURE;
    }
    (void)printf("32 degF in degC (f32): %.6g\n", (double)value_f32);
    code = rm_unitsglue_root(&foot, 0, &area, &detail);
    if (code == RM_UNITSGLUE_OK) {
        return EXIT_FAILURE;
    }
    (void)printf("root error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
                 " field=%s reason=%s\n", code, rm_unitsglue_error_kind(code),
                 rm_unitsglue_error_kind_name(code), code / 256 - 1, detail.field, detail.reason);
    return EXIT_SUCCESS;
}
