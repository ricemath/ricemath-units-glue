#ifndef RICEMATH_UNITSGLUE_UNCERTAIN_H
#define RICEMATH_UNITSGLUE_UNCERTAIN_H

/*
 * The calls of a value with its standard deviation. The plain header is not changed.
 * The code rule, the error kinds and the detail struct are those of ricemath_unitsglue.h.
 * std_dev has the unit of its number. For a temperature unit it is a difference: it is
 * multiplied by the absolute value of the factor and the offset is never added.
 * std_dev 0 means an exact value. A std_dev that is negative, infinite or NaN gives
 * INVALID_INPUT at the parameter std_dev. A converted std_dev that is not finite gives
 * INVALID_INPUT with the field std_dev. The value has the bits of the plain call.
 */

#include "ricemath_unitsglue.h"

#ifdef __cplusplus
extern "C" {
#endif

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
/* A value with its standard deviation (double). */
typedef struct rm_measured {
    double value;
    double std_dev;
} rm_measured;
/* The result of a call: written once, only on success. */
typedef rm_measured rm_measured_out;
/* The same for float. */
typedef struct rm_measured_f32 {
    float value;
    float std_dev;
} rm_measured_f32;
typedef rm_measured_f32 rm_measured_f32_out;
#endif

/* Converts value with std_dev from one unit to another. */
int32_t rm_unitsglue_convert_u(double value, double std_dev, const RmUnitsglueUnit *from, const RmUnitsglueUnit *to, rm_measured_out *out, RmUnitsglueErrorDetail *detail);
int32_t rm_unitsglue_convert_u_f32(float value, float std_dev, const RmUnitsglueUnit_f32 *from, const RmUnitsglueUnit_f32 *to, rm_measured_f32_out *out, RmUnitsglueErrorDetail *detail);
/* Converts value with std_dev between two unit expressions. */
int32_t rm_unitsglue_convert_text_u(double value, double std_dev, const uint8_t *from, size_t from_len, const uint8_t *to, size_t to_len, rm_measured_out *out, RmUnitsglueErrorDetail *detail);
int32_t rm_unitsglue_convert_text_u_f32(float value, float std_dev, const uint8_t *from, size_t from_len, const uint8_t *to, size_t to_len, rm_measured_f32_out *out, RmUnitsglueErrorDetail *detail);

#ifdef __cplusplus
}
#endif

#endif
