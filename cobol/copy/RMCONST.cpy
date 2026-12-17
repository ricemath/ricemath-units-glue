      *> Status codes and detail bits of ricemath_unitsglue.h.
      *> A function returns 0, or kind + 256 * (position + 1), or the kind alone.
      *> The kind is the code modulo 256 (see rm_unitsglue_error_kind).
       78 RM-OK                    VALUE 0.
       78 RM-INVALID-INPUT         VALUE 1.
       78 RM-SYNTAX                VALUE 2.
       78 RM-UNKNOWN-UNIT          VALUE 3.
       78 RM-PREFIX-NOT-ALLOWED    VALUE 4.
       78 RM-AFFINE-IN-COMPOUND    VALUE 5.
       78 RM-DIMENSION-MISMATCH    VALUE 6.
       78 RM-NO-VALUE              VALUE 7.
       78 RM-NULL-POINTER          VALUE 8.
       78 RM-PANIC                 VALUE 9.
       78 RM-UNKNOWN-ERROR         VALUE 10.
       78 RM-DETAIL-EXPECTED       VALUE 1.
       78 RM-DETAIL-FOUND          VALUE 2.
       78 RM-DETAIL-INDEX          VALUE 4.
       78 RM-DETAIL-EXPECTED-VALUE VALUE 8.
       78 RM-DETAIL-FOUND-VALUE    VALUE 16.
