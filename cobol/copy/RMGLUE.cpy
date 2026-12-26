      *> Status codes, detail bits and structs of ricemath_unitsglue.h.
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
      *> RmUnitsglueErrorDetail (208 bytes).
       01 DETAIL-AREA.
          05 DETAIL-CODE           USAGE BINARY-LONG.
          05 DETAIL-SET            USAGE BINARY-LONG UNSIGNED.
          05 DETAIL-EXPECTED       USAGE BINARY-DOUBLE UNSIGNED.
          05 DETAIL-FOUND          USAGE BINARY-DOUBLE UNSIGNED.
          05 DETAIL-INDEX          USAGE BINARY-DOUBLE UNSIGNED.
          05 DETAIL-EXPECTED-VALUE USAGE COMP-2.
          05 DETAIL-FOUND-VALUE    USAGE COMP-2.
          05 DETAIL-FIELD          PIC X(32).
          05 DETAIL-REASON         PIC X(128).
      *> RmUnitsglueUnit (104 bytes, double value).
       01 UNIT-A.
          05 UA-EXPONENT           USAGE BINARY-LONG OCCURS 7 TIMES.
          05 UA-PI                 USAGE BINARY-LONG.
          05 UA-FACTOR-NUM-LO      USAGE BINARY-DOUBLE UNSIGNED.
          05 UA-FACTOR-NUM-HI      USAGE BINARY-DOUBLE.
          05 UA-FACTOR-DEN-LO      USAGE BINARY-DOUBLE UNSIGNED.
          05 UA-FACTOR-DEN-HI      USAGE BINARY-DOUBLE.
          05 UA-OFFSET-NUM-LO      USAGE BINARY-DOUBLE UNSIGNED.
          05 UA-OFFSET-NUM-HI      USAGE BINARY-DOUBLE.
          05 UA-OFFSET-DEN-LO      USAGE BINARY-DOUBLE UNSIGNED.
          05 UA-OFFSET-DEN-HI      USAGE BINARY-DOUBLE.
          05 UA-VALUE              USAGE COMP-2.
      *> RmUnitsglueRational (32 bytes).
       01 RATIONAL.
          05 RAT-NUM-LO            USAGE BINARY-DOUBLE UNSIGNED.
          05 RAT-NUM-HI            USAGE BINARY-DOUBLE.
          05 RAT-DEN-LO            USAGE BINARY-DOUBLE UNSIGNED.
          05 RAT-DEN-HI            USAGE BINARY-DOUBLE.
      *> RmUnitsglueText (16 bytes): pointer and byte length.
       01 TEXT-OUT.
          05 TXT-PTR               USAGE POINTER.
          05 TXT-LEN               USAGE BINARY-DOUBLE UNSIGNED.
      *> rm_measured_out (16 bytes): result of the calls with the ending _u.
       01 MEASURED-OUT.
          05 MEAS-VALUE            USAGE COMP-2.
          05 MEAS-STD-DEV          USAGE COMP-2.
