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

/* Additional silent examples: each call checks success before consuming its output. */
static int scalar_examples_f64(void)
{
    RmUnitsglueUnit metre = {0};
    RmUnitsglueUnit unit = {0};
    RmUnitsglueConversion map = {0};
    RmUnitsgluePrefix prefix = {0};
    RmUnitsglueText text = {0};
    RmUnitsglueRational one = {{1, 0}, {1, 0}};
    RmUnitsglueRational exact = {0};
    RmUnitsglueArgument args[32] = {0};
    RmUnitsglueArgument arg = {0};
    RmUnitsglueErrorDetail detail = {0};
    const int32_t dimension[7] = {0, 1, 0, 0, 0, 0, 0};
    uint8_t buffer[128] = {0};
    size_t count = 0;
    double value = 0.0;
    const uint8_t *krate = (const uint8_t *)"ricemath-psychro";
    const uint8_t *function = (const uint8_t *)"calc_from_rel_hum";
    const uint8_t *variant = (const uint8_t *)"si";
    const uint8_t *name = (const uint8_t *)"pressure";

    if (!checked(rm_unitsglue_find_unit((const uint8_t *)"m", 1, &metre, &detail))) {
        return 0;
    }
    if (!checked(rm_unitsglue_product(&metre, &metre, &unit, &detail))) { return 0; }
    if (!checked(rm_unitsglue_quotient(&metre, &metre, &unit, &detail))) { return 0; }
    if (!checked(rm_unitsglue_power(&metre, 2, &unit, &detail))) { return 0; }
    if (!checked(rm_unitsglue_root(&unit, 2, &unit, &detail))) { return 0; }
    if (!checked(rm_unitsglue_factor_value(&metre, &value, &detail))) { return 0; }
    if (!checked(rm_unitsglue_conversion(&metre, &metre, &map, &detail))) { return 0; }
    if (!checked(rm_unitsglue_convert(1, &metre, &metre, &value, &detail))) { return 0; }
    if (!checked(rm_unitsglue_convert_exact(&one, &metre, &metre, &exact, &detail))) { return 0; }
    if (!checked(rm_unitsglue_format_base(&dimension, buffer, sizeof buffer, &count, &detail))) { return 0; }
    if (!checked(rm_unitsglue_symbol_of(&metre, &text, &detail))) { return 0; }
    if (!checked(rm_unitsglue_find_prefix((const uint8_t *)"k", 1, &prefix, &detail))) { return 0; }
    if (!checked(rm_unitsglue_parse_unit((const uint8_t *)"m", 1, &unit, &detail))) { return 0; }
    if (!checked(rm_unitsglue_convert_text(1, (const uint8_t *)"m", 1, (const uint8_t *)"m", 1, &value, &detail))) { return 0; }
    if (!checked(rm_unitsglue_arguments(krate, 16, function, 17, variant, 2, args, 32, &count, &detail))) { return 0; }
    if (!checked(rm_unitsglue_find_argument(krate, 16, function, 17, variant, 2, name, 8, &arg, &detail))) { return 0; }
    if (!checked(rm_unitsglue_check_argument(&arg, &arg.unit, &map, &detail))) { return 0; }
    return rm_unitsglue_version()[0] != '\0';
}

static int scalar_examples_f32(void)
{
    RmUnitsglueUnit_f32 metre32 = {0};
    RmUnitsglueUnit_f32 unit32 = {0};
    RmUnitsglueConversion map = {0};
    RmUnitsgluePrefix prefix = {0};
    RmUnitsglueText text = {0};
    RmUnitsglueRational one = {{1, 0}, {1, 0}};
    RmUnitsglueRational exact = {0};
    RmUnitsglueArgument_f32 args32[32] = {0};
    RmUnitsglueArgument_f32 arg32 = {0};
    RmUnitsglueErrorDetail detail = {0};
    const int32_t dimension[7] = {0, 1, 0, 0, 0, 0, 0};
    uint8_t buffer[128] = {0};
    size_t count = 0;
    float value32 = 0.0F;
    const uint8_t *krate = (const uint8_t *)"ricemath-psychro";
    const uint8_t *function = (const uint8_t *)"calc_from_rel_hum";
    const uint8_t *variant = (const uint8_t *)"si";
    const uint8_t *name = (const uint8_t *)"pressure";

    if (!checked(rm_unitsglue_find_unit_f32((const uint8_t *)"m", 1, &metre32, &detail))) { return 0; }
    if (!checked(rm_unitsglue_product_f32(&metre32, &metre32, &unit32, &detail))) { return 0; }
    if (!checked(rm_unitsglue_quotient_f32(&metre32, &metre32, &unit32, &detail))) { return 0; }
    if (!checked(rm_unitsglue_power_f32(&metre32, 2, &unit32, &detail))) { return 0; }
    if (!checked(rm_unitsglue_root_f32(&unit32, 2, &unit32, &detail))) { return 0; }
    if (!checked(rm_unitsglue_factor_value_f32(&metre32, &value32, &detail))) { return 0; }
    if (!checked(rm_unitsglue_conversion_f32(&metre32, &metre32, &map, &detail))) { return 0; }
    if (!checked(rm_unitsglue_convert_f32(1, &metre32, &metre32, &value32, &detail))) { return 0; }
    if (!checked(rm_unitsglue_convert_exact_f32(&one, &metre32, &metre32, &exact, &detail))) { return 0; }
    if (!checked(rm_unitsglue_format_base_f32(&dimension, buffer, sizeof buffer, &count, &detail))) { return 0; }
    if (!checked(rm_unitsglue_symbol_of_f32(&metre32, &text, &detail))) { return 0; }
    if (!checked(rm_unitsglue_find_prefix_f32((const uint8_t *)"k", 1, &prefix, &detail))) { return 0; }
    if (!checked(rm_unitsglue_parse_unit_f32((const uint8_t *)"m", 1, &unit32, &detail))) { return 0; }
    if (!checked(rm_unitsglue_convert_text_f32(1, (const uint8_t *)"m", 1, (const uint8_t *)"m", 1, &value32, &detail))) { return 0; }
    if (!checked(rm_unitsglue_arguments_f32(krate, 16, function, 17, variant, 2, args32, 32, &count, &detail))) { return 0; }
    if (!checked(rm_unitsglue_find_argument_f32(krate, 16, function, 17, variant, 2, name, 8, &arg32, &detail))) { return 0; }
    if (!checked(rm_unitsglue_check_argument_f32(&arg32, &arg32.unit, &map, &detail))) { return 0; }
    return 1;
}

/* Ratio and integer inputs use the same checked conversion as double inputs. */
static int number_form_examples(void)
{
    RmUnitsglueUnit metre = {0};
    RmUnitsglueUnit kilometre = {0};
    RmUnitsglueErrorDetail detail = {0};
    const rm_ratio ratio = {1000, 2};
    double expected = 0.0;
    double value = 0.0;

    if (!checked(rm_unitsglue_find_unit((const uint8_t *)"m", 1, &metre, &detail)) ||
        !checked(rm_unitsglue_parse_unit((const uint8_t *)"km", 2, &kilometre, &detail)) ||
        !checked(rm_unitsglue_convert(500.0, &metre, &kilometre, &expected, &detail))) { return 0; }
    if (!checked(rm_unitsglue_convert_ratio(ratio, &metre, &kilometre, &value, &detail)) ||
        value != expected) { return 0; }
    if (!checked(rm_unitsglue_convert_i64(500, &metre, &kilometre, &value, &detail)) ||
        value != expected) { return 0; }
    if (!checked(rm_unitsglue_convert_text_ratio(ratio, (const uint8_t *)"m", 1,
                                                (const uint8_t *)"km", 2, &value, &detail)) ||
        value != expected) { return 0; }
    if (!checked(rm_unitsglue_convert_text_i64(500, (const uint8_t *)"m", 1,
                                              (const uint8_t *)"km", 2, &value, &detail)) ||
        value != expected) { return 0; }
    return 1;
}

/* Whole-column calls use unit-table indices, not repeated text parsing. */
static int column_examples(void)
{
    const double values[2] = {1.0, 2.0};
    double out[2] = {0.0, 0.0};
    const float values32[2] = {1.0F, 2.0F};
    float out32[2] = {0.0F, 0.0F};
    const uint8_t *from[2] = {(const uint8_t *)"m", (const uint8_t *)"m"};
    const size_t lengths[2] = {1, 1};
    int32_t status[2] = {0, 0};
    RmUnitsglueTableSummary table = {0};
    RmUnitsglueErrorDetail detail = {0};
    RmUnitsglueSummary summary = {{0}};
    RmUnitsglueSummary empty = {{0}};
    RmUnitsglueStats stats = {0};
    RmUnitsglueStats other = {0};
    RmUnitsglueStats *stats_list[1] = {&stats};
    double indices[2] = {0.0, 0.0};
    const double *inputs[1] = {indices};
    const size_t input_lengths[1] = {2};
    double *outputs[1] = {out};
    uint64_t row = 0;
    double value = 0.0;
    int32_t id = rm_unitsglue_bulk_find((const uint8_t *)"factor_value", 12);
    if (id < 0 || rm_unitsglue_bulk_shape((uint32_t)id) != 257) { return 0; }
    if (!checked(rm_unitsglue_convert_table(values, 2, from, lengths, (const uint8_t *)"m", 1,
                                           out, status, &table, &detail)) ||
        !checked(rm_unitsglue_convert_table_f32(values32, 2, from, lengths, (const uint8_t *)"m", 1,
                                               out32, status, &table, &detail))) { return 0; }
    if (table.converted != 2 || table.failed != 0 || out[1] != 2.0 || out32[1] != 2.0F) { return 0; }
    if (rm_unitsglue_call_batch((uint32_t)id, 2, inputs, input_lengths, outputs, status) != 0 ||
        status[0] != 0 || status[1] != 0) { return 0; }
    if (rm_unitsglue_summary_init(&summary) != 0 || rm_unitsglue_summary_init(&empty) != 0) { return 0; }
    stats.size = sizeof stats;
    stats.summary = &summary;
    other.size = sizeof other;
    other.summary = &empty;
    if (rm_unitsglue_call_batch_stats((uint32_t)id, 2, 0, inputs, input_lengths,
                                      outputs, status, stats_list) != 0 ||
        rm_unitsglue_summary_count(&summary) != 2 || rm_unitsglue_summary_failed(&summary) != 0 ||
        rm_unitsglue_summary_mean(&summary, &value) != 0 ||
        rm_unitsglue_summary_std_dev(&summary, &value) != 0 ||
        rm_unitsglue_summary_min(&summary, &row, &value) != 0 ||
        rm_unitsglue_summary_max(&summary, &row, &value) != 0 ||
        rm_unitsglue_summary_merge(&summary, &empty) != 0 ||
        rm_unitsglue_stats_merge(&stats, &other) != 0) { return 0; }
    return 1;
}

int main(void)
{
    if (!scalar_examples_f64() || !scalar_examples_f32() ||
        !number_form_examples() || !column_examples()) { return EXIT_FAILURE; }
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
